use std::error::Error;
use std::os::fd::FromRawFd as _;
use std::time::Duration;

use systemd::daemon::{self, ListenFds};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::UnixListener;
use tokio::time::timeout;

const LISTEN_FDS_START: i32 = 3;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    println!("[sock-act-daemon] Starting...");

    // systemdからfdを受け取る
    let fds: ListenFds = daemon::listen_fds(false)?;

    let listener: UnixListener = if !fds.is_empty() {
        println!("[sock-act-daemon] Detect socket-activation.");
        let listener = unsafe {
            use std::os::unix::net::UnixListener;
            UnixListener::from_raw_fd(LISTEN_FDS_START)
        };
        listener.set_nonblocking(true)?;
        UnixListener::from_std(listener)?
    } else {
        // 今回は Socket Activation のテストなのでここはエラーを返して終了
        Err(FdNotProvidedErr::new())?;
        unreachable!()
    };

    let idle_timeout: Duration = Duration::from_mins(5);

    println!("[sock-act-daemon] Listening...");

    loop {
        match timeout(idle_timeout, listener.accept()).await {
            Ok(Ok((mut stream, _peer_addr))) => {
                println!("[sock-act-daemon] Client connected.");
                tokio::spawn(async move {
                    let mut buf: [u8; 1024] = [0; 1024];
                    match stream.read(&mut buf).await {
                        Ok(bytes) if bytes > 0 => {
                            let msg = String::from_utf8_lossy(&buf[..bytes]);
                            println!("[sock-act-daemon] Received message: {}", msg);
                            // 応答
                            if let Err(err) = stream
                                .write_all("Hello, from sock-act-daemon!".as_bytes())
                                .await
                            {
                                // Errが返ってくるのはどういう場合？
                                eprintln!("[sock-act-daemon] Stream write error: {:?}", err);
                            }
                        }
                        Ok(_) => {}
                        Err(err) => {
                            // Errが返ってくるのはどういう場合？
                            eprintln!("[sock-act-daemon] Stream read error: {:?}", err);
                        }
                    }
                });
            }
            Ok(Err(err)) => {
                eprintln!("[sock-act-daemon] Accept error: {:?}", err);
            }
            Err(_) => {
                // timeout
                println!("[sock-act-daemon] Timeout, sleep.");
                break;
            }
        }
    }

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
