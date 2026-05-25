use std::error::Error;
use std::io::{Read as _, Write as _};
use std::os::unix::net::UnixStream;

fn main() -> Result<(), Box<dyn Error>> {
    println!("Connect to daemon...");

    println!("Connect to daemon...");
    let mut stream: UnixStream = UnixStream::connect("/run/sock-act-daemon.sock")?;

    // メッセージ送信
    stream.write_all("Hello, systemd!".as_bytes())?;

    // メッセージ受信
    let mut response = String::new();
    stream.read_to_string(&mut response)?;
    println!("Response: {}", response);

    Ok(())
}
