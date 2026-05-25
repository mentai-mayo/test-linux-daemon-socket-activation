use std::error::Error;
use std::io::{Read as _, Write as _};
use std::os::fd::FromRawFd as _;
use std::os::unix::net::{UnixListener, UnixStream};

use systemd::daemon::{self, ListenFds};

const LISTEN_FDS_START: i32 = 3;

fn main() -> Result<(), Box<dyn Error>> {
    println!("[sock-act-daemon] Starting...");

    // systemdからfdを受け取る
    let fds: ListenFds = daemon::listen_fds(false)?;

    let listener: UnixListener = if !fds.is_empty() {
        println!("[sock-act-daemon] Detect socket-activation.");
        unsafe { UnixListener::from_raw_fd(LISTEN_FDS_START) }
    } else {
        // 今回は Socket Activation のテストなのでここはエラーを返して終了
        Err(FdNotProvidedErr::new())?;
        unreachable!()
    };

    println!("[sock-act-daemon] Listening...");

    let (mut stream, peer_addr) = listener.accept()?;

    // 接続を1件のみ処理して終了
    println!("[sock-act-deamon] Client connected: {:?}", peer_addr);

    let mut buf: [u8; 1024] = [0; 1024];
    let bytes: usize = stream.read(&mut buf)?;

    if bytes > 0 {
        let msg = String::from_utf8_lossy(&buf[..bytes]);
        println!("[sock-act-daemon] Received message: {}", msg);

        // 応答
        stream.write_all("Hello, from sock-act-daemon!".as_bytes())?;
    }

    println!("[sock-act-daemon] Done.");
    Ok(())
}

#[derive(Debug)]
struct FdNotProvidedErr {}
impl Error for FdNotProvidedErr {}
impl std::fmt::Display for FdNotProvidedErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "FileDescriptor not provided")
    }
}
impl FdNotProvidedErr {
    fn new() -> Self {
        Self {}
    }
}
