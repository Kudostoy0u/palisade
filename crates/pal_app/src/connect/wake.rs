//! The address that starts the server (docs/ONLINE.md section 8): shows it the player's invitation until the server is up, then knows where it is and has the keys.
//! Asked with the `curl` that is part of macOS, on a thread of its own. It is only ever asked when the player opens the party panel.
use pal_line::keys::{Pair, Public};
use pal_net::road::{Keys, Place};
use std::io::Write;
use std::net::{IpAddr, SocketAddr};
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

/// Between two questions, and until it is given up. The address refuses whoever asks more often than every two seconds.
const AGAIN: Duration = Duration::from_secs(5);
const HOPELESS: Duration = Duration::from_secs(230);
/// Longest answer that is read.
const LONGEST: usize = 2000;

/// `PLACE.SEAL`: where the address is, and what it recognises an invited player by. A secret like a key to a house.
#[derive(Clone, PartialEq, Eq)]
pub struct Invitation {
    place: String,
    seal: String,
}

impl Invitation {
    pub fn parse(text: &str) -> Option<Invitation> {
        let (place, seal) = text.trim().split_once('.')?;
        let plain = |s: &str, sizes: std::ops::RangeInclusive<usize>| sizes.contains(&s.len()) && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit());
        (plain(place, 10..=63) && plain(seal, 44..=44)).then(|| Invitation { place: place.into(), seal: seal.into() })
    }

    pub fn text(&self) -> String {
        format!("{}.{}", self.place, self.seal)
    }

    /// The region and the end of the address are fixed: an invitation cannot send anybody to another site.
    fn address(&self) -> String {
        format!("https://{}.lambda-url.us-east-2.on.aws/", self.place)
    }
}

/// Never the whole of it, so that it does not get into a log.
impl std::fmt::Debug for Invitation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Invitation({}...)", self.place.get(..4).unwrap_or(""))
    }
}

#[derive(Clone, Debug)]
pub enum News {
    /// The server is up.
    Ready(Place),
    /// Not today, or not this month. Seconds until it is possible again, if that is known.
    Closed(Option<u32>),
    /// The server runs another version of the game.
    OtherBuild,
    /// The address does not know this invitation: it has ended or was taken back.
    Unknown,
    /// No answer, or none that makes sense.
    Silent,
}

/// The service address is fixed at build time, and may never use plaintext HTTP.
pub fn public_url() -> Option<&'static str> {
    option_env!("PALISADE_LOBBY_URL").filter(|url| url.starts_with("https://") && url.len() > 8)
}

const PUBLIC_CA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/lobby.pem"));

/// Private invitations and public discovery share the same encrypted match transport.
/// Dropping the returned sender interrupts the retry loop when a player stops waiting.
pub fn wake(invitation: Option<Invitation>) -> (Receiver<News>, Sender<()>) {
    let (cancel, cancelled) = channel();
    let (tell, news) = channel();
    let started = std::thread::Builder::new().name("wake the server".into()).spawn(move || ask_until_news(invitation.as_ref(), &tell, cancelled));
    if let Err(e) = started {
        crate::warn!("online", "the server cannot be asked for: {e}");
    }
    (news, cancel)
}

fn ask_until_news(invitation: Option<&Invitation>, tell: &Sender<News>, cancelled: Receiver<()>) {
    let begin = Instant::now();
    let mut failures = 0;
    loop {
        let news = match ask(invitation) {
            Some(answer) => {
                failures = 0;
                read(&answer, now())
            }
            None => {
                failures += 1;
                if failures >= 3 { Reading::News(News::Silent) } else { Reading::Again }
            } // no network for a moment is no reason to give up
        };
        let news = match news {
            Reading::News(n) => n,
            Reading::Again if begin.elapsed() < HOPELESS => {
                if !matches!(cancelled.recv_timeout(AGAIN), Err(std::sync::mpsc::RecvTimeoutError::Timeout)) {
                    return;
                }
                continue;
            }
            Reading::Again => News::Silent,
        };
        // nobody listens any more: the player has left the panel
        let _ = tell.send(news);
        return;
    }
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

// curl needs a path for a private service CA. Use a fresh file in the user's
// temporary directory and never allow a previous file to supply trust roots.
struct Certificate(std::path::PathBuf);

impl Certificate {
    fn create(bytes: &[u8]) -> std::io::Result<Self> {
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
        let path = std::env::temp_dir().join(format!("palisade-{}-{nonce}.pem", std::process::id()));
        let mut file = std::fs::File::create_new(&path)?;
        let ca = Certificate(path);
        file.write_all(bytes)?;
        Ok(ca)
    }
}
impl Drop for Certificate {
    fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); }
}

/// Private invitations go through standard input so they never appear on the command line.
fn ask(invitation: Option<&Invitation>) -> Option<String> {
    let build = pal_net::build_name();
    let (url, body, ca) = match invitation {
        Some(i) => (i.address(), format!(r#"{{"i":"{}","b":"{build}"}}"#, i.seal), None),
        None => {
            let ca = if PUBLIC_CA.is_empty() { None } else { Some(Certificate::create(PUBLIC_CA).ok()?) };
            (public_url()?.to_owned(), format!(r#"{{"b":"{build}"}}"#), ca)
        }
    };
    let mut request = Command::new("/usr/bin/curl");
    request.args(["-q", "--proto", "=https", "--tlsv1.2", "--max-time", "12", "--max-filesize", &LONGEST.to_string(),
        "--silent", "--write-out", "\n%{http_code}", "--header", "content-type: application/json", "--data-binary", "@-"]);
    if let Some(cert) = &ca { request.arg("--cacert").arg(&cert.0); }
    let mut curl = request.arg("--url").arg(url).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let wrote = curl.stdin.take().map(|mut i| i.write_all(body.as_bytes()));
    let done = curl.wait_with_output().ok()?;
    (done.status.success() && matches!(wrote, Some(Ok(())))).then(|| String::from_utf8_lossy(&done.stdout).into_owned())
}

enum Reading {
    News(News),
    Again,
}

/// The answer, then a line with the number of the kind of answer (200, 404 ...). Anything can stand in it.
fn read(answer: &str, now: u64) -> Reading {
    let (body, code) = answer.rsplit_once('\n').unwrap_or(("", answer));
    match code.trim() {
        "200" if body.len() <= LONGEST => {}
        "404" | "403" => return Reading::News(News::Unknown),
        _ => return Reading::Again, // too many questions at once, or trouble at the other end
    }
    match text(body, "s") {
        Some("ready") => ready(body).map_or(Reading::Again, |p| Reading::News(News::Ready(p))),
        Some("closed") => {
            let until = number(body, "again").filter(|t| *t > now).map(|t| (t - now).min(90 * 86400) as u32);
            Reading::News(News::Closed(until))
        }
        Some("other") => Reading::News(News::OtherBuild),
        _ => Reading::Again,
    }
}

fn ready(body: &str) -> Option<Place> {
    let ip: IpAddr = text(body, "a")?.parse().ok()?;
    let port = u16::try_from(number(body, "p")?).ok().filter(|p| *p >= 1024)?;
    let keys = Keys { server: Public::from_text(text(body, "c")?).ok()?, tonight: Pair::from_text(text(body, "k")?).ok()? };
    Some(Place { at: SocketAddr::new(ip, port), keys: Some(keys) })
}

/// The keys as a server writes them for the guard of its machine. For tests without the address.
pub fn door(file: &str) -> Option<Keys> {
    Some(Keys { server: Public::from_text(text(file, "cert")?).ok()?, tonight: Pair::from_text(text(file, "ckey")?).ok()? })
}

/// What follows `"name":` in a flat object without spaces, as the address writes it.
fn value<'a>(body: &'a str, name: &str) -> Option<&'a str> {
    let key = format!("\"{name}\":");
    let (before, after) = body.split_once(&key)?;
    before.ends_with(['{', ',']).then_some(after)
}

fn text<'a>(body: &'a str, name: &str) -> Option<&'a str> {
    let inside = value(body, name)?.strip_prefix('"')?;
    inside.split_once('"').map(|t| t.0).filter(|t| !t.contains('\\'))
}

fn number(body: &str, name: &str) -> Option<u64> {
    let v = value(body, name)?;
    v.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An address reserved for examples (RFC 5737).
    const HOST: std::net::Ipv4Addr = std::net::Ipv4Addr::new(192, 0, 2, 7);

    const SEAL: &str = "aeaqcaibaeaqcaibaeaqcaibaeaqcaibaeaqcaibaeaq";

    #[test]
    fn an_invitation_leads_only_to_our_kind_of_address() {
        let good = format!(" abcdefghij0123456789.{SEAL}\n");
        let i = Invitation::parse(&good).unwrap();
        assert_eq!(i.address(), "https://abcdefghij0123456789.lambda-url.us-east-2.on.aws/");
        assert_eq!(i.text(), good.trim());
        assert!(!format!("{i:?}").contains(SEAL));
        for bad in ["", ".", "abc", SEAL, "evil.example/x", &format!("evil.example/.{SEAL}"), &format!("abcdefghij\"\nurl=.{SEAL}"), &format!("ABCDEFGHIJKL.{SEAL}"), &format!("abcdefghijkl.{SEAL}a")] {
            assert!(Invitation::parse(bad).is_none(), "{bad}");
        }
    }

    #[test]
    #[ignore = "requires a local HTTPS discovery stub answering other"]
    fn local_discovery() {
        assert!(public_url().unwrap().starts_with("https://127.0.0.1:"));
        assert!(matches!(read(&ask(None).unwrap(), now()), Reading::News(News::OtherBuild)));
    }

    #[test]
    fn answers_are_understood() {
        let (own, tonight) = (Pair::new().unwrap(), Pair::new().unwrap());
        let up = format!("{{\"s\":\"ready\",\"a\":\"{HOST}\",\"p\":7177,\"c\":\"{}\",\"k\":\"{}\"}}\n200", own.public().text(), tonight.secret_text());
        let Reading::News(News::Ready(p)) = read(&up, 0) else { panic!("not understood") };
        assert_eq!(p.at, (HOST, 7177).into());
        assert_eq!(&p.keys.unwrap().server, own.public());

        assert!(matches!(read("{\"s\":\"waking\"}\n200", 0), Reading::Again));
        assert!(matches!(read("{\"s\":\"slow\"}\n200", 0), Reading::Again));
        assert!(matches!(read("{\"s\":\"other\",\"build\":\"x\"}\n200", 0), Reading::News(News::OtherBuild)));
        assert!(matches!(read("{\"s\":\"closed\",\"why\":\"day\",\"again\":4600}\n200", 1000), Reading::News(News::Closed(Some(3600)))));
        assert!(matches!(read("{\"s\":\"closed\",\"why\":\"month\",\"again\":0}\n200", 1000), Reading::News(News::Closed(None))));
        assert!(matches!(read("\n404", 0), Reading::News(News::Unknown)));
        assert!(matches!(read("\n429", 0), Reading::Again));
    }

    #[test]
    fn broken_answers_harm_nobody() {
        let up = &format!("{{\"s\":\"ready\",\"a\":\"{HOST}\",\"p\":7177,\"c\":\"00\",\"k\":\"11\"}}\n200");
        assert!(matches!(read(up, 0), Reading::Again), "keys that are none");
        for end in 0..up.len() {
            read(&up[..end], 0);
            read(&format!("{}\n200", &up[..end]), 0);
        }
        for odd in ["", "\n", "200", "\n200", "{\"s\":\n200", "{\"s\":\"\n200", "{\"s\":\"closed\",\"again\":99999999999999999999999}\n200", "\u{1F600}\n200"] {
            read(odd, 5);
        }
    }
}
