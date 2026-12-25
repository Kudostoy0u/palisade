//! What both sides agree on, and which keys count. TLS 1.3 only, keys without certificates (RFC 7250): there is nothing in a certificate that we would use.
use crate::keys::{Pair, Public};
use crate::steady::Steady;
use quinn_proto::crypto::rustls::{QuicClientConfig, QuicServerConfig};
use quinn_proto::{ClientConfig, ServerConfig, TransportConfig, VarInt};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::client::AlwaysResolvesClientRawPublicKeys;
use rustls::crypto::{verify_tls13_signature_with_raw_key, CryptoProvider, WebPkiSupportedAlgorithms};
use rustls::pki_types::{CertificateDer, ServerName, SubjectPublicKeyInfoDer, UnixTime};
use rustls::server::danger::{ClientCertVerified, ClientCertVerifier};
use rustls::server::AlwaysResolvesServerRawPublicKeys;
use rustls::sign::CertifiedKey;
use rustls::{CertificateError, DigitallySignedStruct, DistinguishedName, Error, SignatureScheme};
use std::sync::Arc;
use std::time::Duration;

/// The name of our protocol inside TLS. Another one is refused.
const PROTOCOL: &[u8] = b"palisade/1";
/// Stands where a web address would stand. The key decides, not the name.
pub(crate) const NAME: &str = "palisade";
/// Without a word for this long the line is closed.
const SILENCE: Duration = Duration::from_secs(12);
/// A quiet client says something this often, so that home routers keep the way open.
const ALIVE: Duration = Duration::from_secs(3);
/// Messages waiting to be sent, in bytes; when there are more, the oldest are dropped. What is late is worthless.
const WAITING: usize = 24_000;

/// The cryptography, all of it from `ring`. rustls calls it deprecated because it has no exchange that holds against a quantum computer:
/// nobody will want to read a game's packets in twenty years, and the alternative is a second, much larger library.
#[allow(deprecated)]
fn provider() -> Arc<CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

/// Accepts exactly one key, and only if the other side proves that it has the secret half.
#[derive(Debug)]
struct Only {
    key: SubjectPublicKeyInfoDer<'static>,
    algorithms: WebPkiSupportedAlgorithms,
}

impl Only {
    fn new(key: &Public, provider: &CryptoProvider) -> Arc<Only> {
        Arc::new(Only { key: key.0.clone(), algorithms: provider.signature_verification_algorithms })
    }

    fn check(&self, shown: &CertificateDer<'_>, more: &[CertificateDer<'_>]) -> Result<(), Error> {
        if more.is_empty() && shown.as_ref() == self.key.as_ref() {
            Ok(())
        } else {
            Err(Error::InvalidCertificate(CertificateError::ApplicationVerificationFailure))
        }
    }

    /// Checked against our copy of the key, not against what was shown.
    fn proof(&self, message: &[u8], signed: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, Error> {
        verify_tls13_signature_with_raw_key(message, &self.key, signed, &self.algorithms)
    }
}

fn no_old_tls() -> Result<HandshakeSignatureValid, Error> {
    Err(Error::General("only TLS 1.3 is spoken here".into()))
}

impl ServerCertVerifier for Only {
    fn verify_server_cert(&self, shown: &CertificateDer<'_>, more: &[CertificateDer<'_>], _name: &ServerName<'_>, _ocsp: &[u8], _now: UnixTime) -> Result<ServerCertVerified, Error> {
        self.check(shown, more).map(|()| ServerCertVerified::assertion())
    }
    fn verify_tls12_signature(&self, _message: &[u8], _shown: &CertificateDer<'_>, _signed: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, Error> {
        no_old_tls()
    }
    fn verify_tls13_signature(&self, message: &[u8], _shown: &CertificateDer<'_>, signed: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, Error> {
        self.proof(message, signed)
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        vec![SignatureScheme::ED25519]
    }
    fn requires_raw_public_keys(&self) -> bool {
        true
    }
}

impl ClientCertVerifier for Only {
    fn root_hint_subjects(&self) -> &[DistinguishedName] {
        &[]
    }
    fn client_auth_mandatory(&self) -> bool {
        true
    }
    fn verify_client_cert(&self, shown: &CertificateDer<'_>, more: &[CertificateDer<'_>], _now: UnixTime) -> Result<ClientCertVerified, Error> {
        self.check(shown, more).map(|()| ClientCertVerified::assertion())
    }
    fn verify_tls12_signature(&self, _message: &[u8], _shown: &CertificateDer<'_>, _signed: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, Error> {
        no_old_tls()
    }
    fn verify_tls13_signature(&self, message: &[u8], _shown: &CertificateDer<'_>, signed: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, Error> {
        self.proof(message, signed)
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        vec![SignatureScheme::ED25519]
    }
    fn requires_raw_public_keys(&self) -> bool {
        true
    }
}

fn shown(pair: &Pair) -> Arc<CertifiedKey> {
    let key = CertificateDer::from(pair.public().0.as_ref().to_vec());
    Arc::new(CertifiedKey::new(vec![key], pair.signer.clone()))
}

fn transport() -> TransportConfig {
    let mut t = TransportConfig::default();
    // only single messages, no streams: nothing a stranger could fill our memory with
    t.max_concurrent_bidi_streams(0u8.into()).max_concurrent_uni_streams(0u8.into());
    t.receive_window(VarInt::from_u32(0)).stream_receive_window(VarInt::from_u32(0));
    t.datagram_receive_buffer_size(Some(64 * 1024)).datagram_send_buffer_size(WAITING);
    // every packet has the size that works everywhere; nobody has to find out a larger one
    t.initial_mtu(1200).mtu_discovery_config(None);
    t.congestion_controller_factory(Arc::new(Steady));
    t.max_idle_timeout(SILENCE.try_into().ok());
    t
}

/// The server: shows its own key, accepts only holders of `guests`.
pub(crate) fn server(own: &Pair, guests: &Public) -> Result<ServerConfig, Error> {
    let provider = provider();
    let mut tls = rustls::ServerConfig::builder_with_provider(provider.clone())
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .with_client_cert_verifier(Only::new(guests, &provider))
        .with_cert_resolver(Arc::new(AlwaysResolvesServerRawPublicKeys::new(shown(own))));
    tls.alpn_protocols = vec![PROTOCOL.to_vec()];
    // every line proves its keys anew: no tickets, no early data
    tls.send_tls13_tickets = 0;
    tls.max_early_data_size = 0;
    let crypto = QuicServerConfig::try_from(tls).map_err(|e| Error::General(e.to_string()))?;
    let mut config = ServerConfig::with_crypto(Arc::new(crypto));
    config.transport_config(Arc::new(transport()));
    config.max_incoming(64).incoming_buffer_size(8 * 1024).incoming_buffer_size_total(256 * 1024);
    config.retry_token_lifetime(Duration::from_secs(10));
    Ok(config)
}

/// A player: accepts only `server`, shows tonight's key.
pub(crate) fn client(server: &Public, tonight: &Pair) -> Result<ClientConfig, Error> {
    let provider = provider();
    let mut tls = rustls::ClientConfig::builder_with_provider(provider.clone())
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .dangerous() // rustls calls every check that is not the web's dangerous; `Only` is stricter than the web's
        .with_custom_certificate_verifier(Only::new(server, &provider))
        .with_client_cert_resolver(Arc::new(AlwaysResolvesClientRawPublicKeys::new(shown(tonight))));
    tls.alpn_protocols = vec![PROTOCOL.to_vec()];
    tls.resumption = rustls::client::Resumption::disabled();
    tls.enable_early_data = false;
    let crypto = QuicClientConfig::try_from(tls).map_err(|e| Error::General(e.to_string()))?;
    let mut config = ClientConfig::new(Arc::new(crypto));
    let mut t = transport();
    t.keep_alive_interval(Some(ALIVE));
    config.transport_config(Arc::new(t));
    Ok(config)
}
