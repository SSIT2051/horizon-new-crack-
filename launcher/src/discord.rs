//! Discord Rich Presence for the launcher: "Horizon" on the player's Discord profile while the
//! launcher is open. A thread of its own talks to the Discord app on this computer through its
//! local IPC socket (Discord's RPC docs: `discord-ipc-N`, frames of opcode u32 LE + length u32 LE
//! + JSON). It connects when Discord runs, retries every 15 s when it doesn't, keeps under
//! Discord's update limit and clears the activity on quit.
//!
//! The game has its own presence (`horizon_client::discord_presence`): the launcher shows "In the
//! launcher" only while no game runs, so the two never fight over the same Discord application.
//! Nothing is sent with the setting off, or with `HORIZON_NO_DISCORD=1`.
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::sync::{Condvar, Mutex, OnceLock};
use std::thread::Thread;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

/// The "Horizon" application on Discord's developer portal, the same one the game uses.
pub const DISCORD_APP_ID: &str = "1563857609738690560";
/// Points the launcher at a test's fake Discord (a folder holding `discord-ipc-0`).
const IPC_DIR_ENV: &str = "HORIZON_DISCORD_IPC_DIR";

/// Discord drops activity updates beyond 5 in 20 seconds.
const BURST: usize = 5;
const WINDOW: Duration = Duration::from_secs(20);
/// Between two tries to reach Discord while it isn't running.
const RETRY: Duration = Duration::from_secs(15);
/// The activity is sent again this often, so a Discord restarted meanwhile gets it back.
const REFRESH: Duration = Duration::from_secs(60);

const HANDSHAKE: u32 = 0;
const FRAME: u32 = 1;
const CLOSE: u32 = 2;
const PING: u32 = 3;
const PONG: u32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// The player turned Rich Presence off, or a game is running and shows its own.
    Off,
    /// The launcher is open with nothing playing.
    Launcher,
}

struct Shared {
    wanted: Status,
    /// The account or offline name that plays, shown on Discord so the profile is recognizable.
    account: Option<String>,
    stop: bool,
    stopped: bool,
}
static SHARED: Mutex<Shared> = Mutex::new(Shared {
    wanted: Status::Launcher,
    account: None,
    stop: false,
    stopped: false,
});
static STOPPED: Condvar = Condvar::new();
static THREAD: OnceLock<Thread> = OnceLock::new();

/// Starts the presence thread, once: when the launcher starts. `enabled` is the setting; the
/// thread stays parked with Rich Presence off until [`set`] wakes it.
pub fn start(enabled: bool) {
    if THREAD.get().is_some() || std::env::var_os("HORIZON_NO_DISCORD").is_some_and(|v| v != "0") {
        return;
    }
    if !enabled {
        lock().wanted = Status::Off;
    }
    if let Ok(handle) = std::thread::Builder::new()
        .name("Discord presence".into())
        .spawn(run)
    {
        let _ = THREAD.set(handle.thread().clone());
    }
}

/// What the launcher shows now; only a change wakes the thread. Free without [`start`].
pub fn set(status: Status) {
    set_account(status, None);
}

/// [`set`] with the name that plays, so Discord shows which profile is in use.
pub fn set_account(status: Status, account: Option<String>) {
    let Some(thread) = THREAD.get() else {
        return;
    };
    let mut shared = lock();
    if shared.wanted == status && shared.account == account {
        return;
    }
    shared.wanted = status;
    shared.account = account;
    drop(shared);
    thread.unpark();
}

/// On quit: clears the activity, waiting at most a moment for Discord.
pub fn stop() {
    let Some(thread) = THREAD.get() else {
        return;
    };
    let mut shared = lock();
    shared.stop = true;
    thread.unpark();
    let _ = STOPPED.wait_timeout_while(shared, Duration::from_millis(300), |s| !s.stopped);
}

fn lock() -> std::sync::MutexGuard<'static, Shared> {
    SHARED.lock().unwrap_or_else(|e| e.into_inner())
}

fn run() {
    let mut client: Option<Client> = None;
    let mut sent: Option<(Status, Option<String>, Instant)> = None;
    let mut last_try: Option<Instant> = None;
    let mut limit = RateLimit::default();
    loop {
        let (wanted, account, stop) = {
            let s = lock();
            (s.wanted, s.account.clone(), s.stop)
        };
        if stop || wanted == Status::Off {
            if let Some(mut c) = client.take() {
                let _ = c.set_activity(None);
                c.close();
            }
            sent = None;
            if stop {
                lock().stopped = true;
                STOPPED.notify_all();
                return;
            }
            std::thread::park();
            continue;
        }
        let now = Instant::now();
        if client.is_none() {
            if let Some(wait) = last_try.and_then(|t| RETRY.checked_sub(now - t)) {
                std::thread::park_timeout(wait);
                continue;
            }
            last_try = Some(now);
            client = Client::connect();
            if client.is_none() {
                continue;
            }
        }
        let due = sent
            .as_ref()
            .is_none_or(|(w, a, at)| *w != wanted || *a != account || now - *at >= REFRESH);
        if !due {
            let at = sent.as_ref().expect("sent").2;
            std::thread::park_timeout(REFRESH - (now - at));
            continue;
        }
        let wait = limit.wait(now);
        if !wait.is_zero() {
            std::thread::park_timeout(wait);
            continue;
        }
        limit.record(now);
        let c = client.as_mut().expect("connected");
        match c.set_activity(activity(wanted, account.as_deref())) {
            Ok(()) => sent = Some((wanted, account.clone(), now)),
            Err(_) => {
                client = None;
                sent = None;
            }
        }
    }
}

/// The activity Discord shows for `status`; `None` clears it. Only the launcher's own state and
/// the name that plays are sent: never a world, a server or a token.
fn activity(status: Status, account: Option<&str>) -> Option<Value> {
    match status {
        Status::Off => None,
        Status::Launcher => Some(json!({
            "details": "In the launcher",
            "state": account.map(|a| format!("Playing as {a}")).unwrap_or_else(|| "No account selected".into()),
            "assets": {"large_image": "horizon", "large_text": "Horizon"},
        })),
    }
}

/// At most [`BURST`] updates in any [`WINDOW`].
#[derive(Default)]
struct RateLimit {
    sent: Vec<Instant>,
}
impl RateLimit {
    /// How long until the next update may go.
    fn wait(&self, now: Instant) -> Duration {
        if self.sent.len() < BURST {
            return Duration::ZERO;
        }
        (self.sent[0] + WINDOW).saturating_duration_since(now)
    }
    fn record(&mut self, now: Instant) {
        if self.sent.len() == BURST {
            self.sent.remove(0);
        }
        self.sent.push(now);
    }
}

fn encode(op: u32, payload: &Value) -> Vec<u8> {
    let body = payload.to_string();
    let mut frame = Vec::with_capacity(8 + body.len());
    frame.extend_from_slice(&op.to_le_bytes());
    frame.extend_from_slice(&(body.len() as u32).to_le_bytes());
    frame.extend_from_slice(body.as_bytes());
    frame
}

fn read_frame(r: &mut impl Read) -> io::Result<(u32, Value)> {
    let mut header = [0; 8];
    r.read_exact(&mut header)?;
    let op = u32::from_le_bytes(header[..4].try_into().expect("4 bytes"));
    let len = u32::from_le_bytes(header[4..].try_into().expect("4 bytes")) as usize;
    if len > 1 << 20 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "frame too large",
        ));
    }
    let mut body = vec![0; len];
    r.read_exact(&mut body)?;
    Ok((op, serde_json::from_slice(&body)?))
}

trait Pipe: Read + Write + Send {}
impl<T: Read + Write + Send> Pipe for T {}

struct Client {
    pipe: Box<dyn Pipe>,
    nonce: u64,
}
impl Client {
    /// The first Discord socket that answers the handshake with READY.
    fn connect() -> Option<Self> {
        sockets().into_iter().find_map(|path| {
            let mut client = Client {
                pipe: open(&path).ok()?,
                nonce: 0,
            };
            client.handshake().is_ok().then_some(client)
        })
    }
    fn handshake(&mut self) -> io::Result<()> {
        let hello = json!({"v": 1, "client_id": DISCORD_APP_ID});
        self.pipe.write_all(&encode(HANDSHAKE, &hello))?;
        self.reply(|frame| frame["evt"] == "READY")
    }
    fn set_activity(&mut self, activity: Option<Value>) -> io::Result<()> {
        self.nonce += 1;
        let nonce = self.nonce.to_string();
        let command = json!({
            "cmd": "SET_ACTIVITY",
            "args": {"pid": std::process::id(), "activity": activity},
            "nonce": nonce,
        });
        self.pipe.write_all(&encode(FRAME, &command))?;
        self.reply(|frame| frame["nonce"] == nonce.as_str())
    }
    /// Reads until the frame `ours` picks, answering pings; an ERROR is not fatal.
    fn reply(&mut self, ours: impl Fn(&Value) -> bool) -> io::Result<()> {
        loop {
            match read_frame(&mut self.pipe)? {
                (FRAME, frame) if ours(&frame) => return Ok(()),
                (PING, frame) => self.pipe.write_all(&encode(PONG, &frame))?,
                (CLOSE, frame) => {
                    return Err(io::Error::new(
                        io::ErrorKind::ConnectionAborted,
                        frame["message"].as_str().unwrap_or("closed").to_owned(),
                    ));
                }
                _ => {}
            }
        }
    }
    fn close(mut self) {
        let _ = self.pipe.write_all(&encode(CLOSE, &json!({})));
    }
}

/// Where Discord listens: `discord-ipc-0..9` in the temporary folders (and Flatpak's and Snap's
/// subfolders) on Linux and macOS, named pipes on Windows.
fn sockets() -> Vec<PathBuf> {
    sockets_with(|key| std::env::var_os(key), cfg!(windows))
}

fn sockets_with(var: impl Fn(&str) -> Option<std::ffi::OsString>, windows: bool) -> Vec<PathBuf> {
    let names = (0..10).map(|n| format!("discord-ipc-{n}"));
    if let Some(dir) = var(IPC_DIR_ENV) {
        return names.map(|n| PathBuf::from(&dir).join(n)).collect();
    }
    if windows {
        return names.map(|n| PathBuf::from(r"\\?\pipe\").join(n)).collect();
    }
    let mut dirs: Vec<PathBuf> = ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"]
        .into_iter()
        .filter_map(&var)
        .map(PathBuf::from)
        .collect();
    dirs.push("/tmp".into());
    dirs.dedup();
    let mut paths = Vec::new();
    for dir in dirs {
        for sub in ["", "app/com.discordapp.Discord", "snap.discord"] {
            paths.extend(names.clone().map(|n| dir.join(sub).join(n)));
        }
    }
    paths
}

#[cfg(unix)]
fn open(path: &std::path::Path) -> io::Result<Box<dyn Pipe>> {
    let stream = std::os::unix::net::UnixStream::connect(path)?;
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    Ok(Box::new(stream))
}

#[cfg(windows)]
fn open(path: &std::path::Path) -> io::Result<Box<dyn Pipe>> {
    let pipe = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)?;
    Ok(Box::new(pipe))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The folders a real Discord listens in: `$TMPDIR` on macOS, `$XDG_RUNTIME_DIR` on Linux (and
    /// its Flatpak and Snap subfolders), named pipes on Windows.
    #[test]
    fn sockets_cover_where_discord_listens() {
        let env = |pairs: &'static [(&'static str, &'static str)]| {
            move |key: &str| {
                pairs
                    .iter()
                    .find(|(k, _)| *k == key)
                    .map(|(_, v)| std::ffi::OsString::from(v))
            }
        };
        let linux = sockets_with(
            env(&[("XDG_RUNTIME_DIR", "/run/user/1000"), ("TMPDIR", "/tmp")]),
            false,
        );
        assert_eq!(linux[0], PathBuf::from("/run/user/1000/discord-ipc-0"));
        for path in [
            "/run/user/1000/app/com.discordapp.Discord/discord-ipc-0",
            "/run/user/1000/snap.discord/discord-ipc-0",
            "/tmp/discord-ipc-0",
        ] {
            assert!(linux.contains(&PathBuf::from(path)), "{path}");
        }
        assert_eq!(linux.len(), 2 * 3 * 10, "/tmp is listed once");
        let bare = sockets_with(env(&[]), false);
        assert_eq!(bare[0], PathBuf::from("/tmp/discord-ipc-0"));
        let windows = sockets_with(env(&[("TEMP", r"C:\Temp")]), true);
        assert_eq!(windows.len(), 10);
        let fake = sockets_with(
            env(&[("HORIZON_DISCORD_IPC_DIR", "/tmp/hz"), ("TMPDIR", "/x")]),
            false,
        );
        assert_eq!(fake.len(), 10);
        assert_eq!(fake[0], PathBuf::from("/tmp/hz/discord-ipc-0"));
    }

    #[test]
    fn frames_round_trip() {
        let frame = encode(FRAME, &json!({"cmd": "SET_ACTIVITY"}));
        assert_eq!(&frame[..4], &[1, 0, 0, 0]);
        assert_eq!(frame[4..8], (frame.len() as u32 - 8).to_le_bytes());
        let (op, value) = read_frame(&mut frame.as_slice()).unwrap();
        assert_eq!((op, value), (FRAME, json!({"cmd": "SET_ACTIVITY"})));
        assert!(read_frame(&mut &frame[..6]).is_err());
        let huge = [1, 0, 0, 0, 0, 0, 0, 2];
        assert!(read_frame(&mut huge.as_slice()).is_err());
    }

    #[test]
    fn activities_show_the_launcher_and_the_name_that_plays() {
        assert_eq!(activity(Status::Off, None), None);
        let launcher = activity(Status::Launcher, None).unwrap();
        assert_eq!(launcher["details"], "In the launcher");
        assert_eq!(launcher["state"], "No account selected");
        assert_eq!(launcher["assets"]["large_image"], "horizon");
        let named = activity(Status::Launcher, Some("Steve")).unwrap();
        assert_eq!(named["state"], "Playing as Steve");
        assert_eq!(named["assets"]["large_image"], "horizon");
    }

    #[test]
    fn at_most_five_updates_in_twenty_seconds() {
        let t = Instant::now();
        let mut limit = RateLimit::default();
        for i in 0..5 {
            let now = t + Duration::from_secs(i);
            assert_eq!(limit.wait(now), Duration::ZERO);
            limit.record(now);
        }
        assert_eq!(
            limit.wait(t + Duration::from_secs(5)),
            Duration::from_secs(15)
        );
        assert_eq!(limit.wait(t + WINDOW), Duration::ZERO);
    }

    /// A fake Discord: answers the handshake with READY, each command with its nonce, after a ping.
    #[cfg(unix)]
    #[test]
    fn talks_to_discord_over_its_socket() {
        let dir =
            std::env::temp_dir().join(format!("horizon-launcher-discord-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("discord-ipc-0");
        let _ = std::fs::remove_file(&path);
        let listener = std::os::unix::net::UnixListener::bind(&path).unwrap();
        let server = std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let (op, hello) = read_frame(&mut s).unwrap();
            assert_eq!((op, &hello["v"]), (HANDSHAKE, &json!(1)));
            let ready = json!({"cmd": "DISPATCH", "evt": "READY", "data": {"v": 1}});
            s.write_all(&encode(FRAME, &ready)).unwrap();
            let (op, cmd) = read_frame(&mut s).unwrap();
            assert_eq!(op, FRAME);
            s.write_all(&encode(PING, &json!({"n": 1}))).unwrap();
            assert_eq!(read_frame(&mut s).unwrap(), (PONG, json!({"n": 1})));
            let reply = json!({"cmd": "SET_ACTIVITY", "nonce": cmd["nonce"], "data": null});
            s.write_all(&encode(FRAME, &reply)).unwrap();
            cmd
        });
        let mut client = Client {
            pipe: open(&path).unwrap(),
            nonce: 0,
        };
        client.handshake().unwrap();
        let shown = activity(Status::Launcher, Some("Steve"));
        client.set_activity(shown.clone()).unwrap();
        let got = server.join().unwrap();
        assert_eq!(got["cmd"], "SET_ACTIVITY");
        assert_eq!(got["args"]["pid"], std::process::id());
        assert_eq!(got["args"]["activity"], shown.unwrap());
        let _ = std::fs::remove_dir_all(dir);
    }
}
