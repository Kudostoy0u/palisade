//! The cryptography gives the published answers. Matters most for the Mac program: the C part of `ring` in it is built apart from everything else
//! (docs/ONLINE.md section 7), and two sides with the same fault would still understand each other.
#![cfg(any(not(target_os = "macos"), feature = "mac_line"))]
use ring::{aead, digest, signature, signature::KeyPair};

fn bytes(hex: &str) -> Vec<u8> {
    (0..hex.len() / 2).map(|k| u8::from_str_radix(&hex[2 * k..2 * k + 2], 16).unwrap()).collect()
}

/// FIPS 180-2, appendix B.1.
#[test]
fn sha256() {
    let sum = digest::digest(&digest::SHA256, b"abc");
    assert_eq!(sum.as_ref(), bytes("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"));
}

/// RFC 8032, 7.1, test 1.
#[test]
fn ed25519() {
    let seed = bytes("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60");
    let public = bytes("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a");
    let pair = signature::Ed25519KeyPair::from_seed_and_public_key(&seed, &public).expect("the public half belongs to the seed");
    let signed = pair.sign(b"");
    assert_eq!(pair.public_key().as_ref(), public);
    let known = "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b";
    assert_eq!(signed.as_ref(), bytes(known));
    let check = signature::UnparsedPublicKey::new(&signature::ED25519, &public);
    assert!(check.verify(b"", signed.as_ref()).is_ok());
    assert!(check.verify(b"x", signed.as_ref()).is_err());
}

/// The GCM specification (McGrew, Viega), test cases 2 and 14: key, nonce and one block, all zero.
#[test]
fn aes_gcm() {
    let cases = [
        (&aead::AES_128_GCM, "0388dace60b6a392f328c2b971b2fe78ab6e47d42cec13bdf53a67b21257bddf"),
        (&aead::AES_256_GCM, "cea7403d4d606b6e074ec5d3baf39d18d0d1c8a799996bf0265b98b5d48ab919"),
    ];
    for (kind, known) in cases {
        let key = aead::LessSafeKey::new(aead::UnboundKey::new(kind, &vec![0; kind.key_len()]).unwrap());
        let nonce = || aead::Nonce::assume_unique_for_key([0; 12]);
        let mut block = vec![0; 16];
        key.seal_in_place_append_tag(nonce(), aead::Aad::empty(), &mut block).unwrap();
        assert_eq!(block, bytes(known), "{kind:?}");
        assert_eq!(key.open_in_place(nonce(), aead::Aad::empty(), &mut block).unwrap(), [0; 16]);
    }
}
