//! SSL probe for FIFA 13's Blaze redirector connection (port 42127).
//!
//! Accepts the game's SSLv3 connection using blaze-ssl-async's built-in
//! certificate (made to get past older EA ProtoSSL verification), then
//! logs whether the handshake succeeded and hex-dumps every decrypted packet.
//! It never replies with game data: it only answers one question, whether
//! the cert gets past FIFA 13's verification, and captures the first
//! plaintext Blaze request.
//!
//! Logs: D:\FUT 13\server\logs\ssl_probe-<timestamp>.log (+ stdout)

use blaze_ssl_async::{BlazeListener, BlazeServerContext};
use std::fs::OpenOptions;
use std::io::Write as _;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::AsyncReadExt;

const PORT: u16 = 42127;
const LOG_DIR: &str = r"D:\FUT 13\server\logs";

struct Logger {
    file: Mutex<std::fs::File>,
}

impl Logger {
    fn log(&self, msg: &str) {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let line = format!("[{}.{:03}] {}", now.as_secs(), now.subsec_millis(), msg);
        println!("{line}");
        if let Ok(mut f) = self.file.lock() {
            let _ = writeln!(f, "{line}");
            let _ = f.flush();
        }
    }
}

fn hexdump(data: &[u8]) -> String {
    let mut out = String::new();
    for (i, chunk) in data.chunks(16).enumerate() {
        let hx: Vec<String> = chunk.iter().map(|b| format!("{b:02x}")).collect();
        let asc: String = chunk
            .iter()
            .map(|&b| if (32..127).contains(&b) { b as char } else { '.' })
            .collect();
        out.push_str(&format!("    {:06x}  {:<47}  {}\n", i * 16, hx.join(" "), asc));
    }
    out
}

/// Best-effort decode of a Blaze (Fire) packet header. The layout is assumed,
/// not yet confirmed for FIFA 13:
/// u16 length, u16 component, u16 command, u16 error, u16 type/flags, u16 id
fn describe_blaze_header(data: &[u8]) -> String {
    if data.len() < 12 {
        return "too short for a 12-byte Blaze header".into();
    }
    let rd = |o: usize| u16::from_be_bytes([data[o], data[o + 1]]);
    format!(
        "assumed Blaze header: len={} component=0x{:04x} command=0x{:04x} error=0x{:04x} type=0x{:04x} id=0x{:04x}",
        rd(0), rd(2), rd(4), rd(6), rd(8), rd(10)
    )
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    std::fs::create_dir_all(LOG_DIR)?;
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    let path = format!(r"{LOG_DIR}\ssl_probe-{stamp}.log");
    let logger = Arc::new(Logger {
        file: Mutex::new(OpenOptions::new().create(true).append(true).open(&path)?),
    });

    let context: Arc<BlazeServerContext> = Default::default();
    let listener = BlazeListener::bind(("127.0.0.1", PORT), context).await?;
    logger.log(&format!("ssl_probe listening on 127.0.0.1:{PORT}, logging to {path}"));

    loop {
        let accept = listener.accept().await?;
        let logger = logger.clone();
        tokio::spawn(async move {
            logger.log("TCP connection accepted, starting SSLv3 handshake");
            let (mut stream, addr) = match accept.finish_accept().await {
                Ok(v) => v,
                Err(e) => {
                    logger.log(&format!(
                        "HANDSHAKE FAILED: {e} (game likely rejected the certificate, or alert received)"
                    ));
                    return;
                }
            };
            logger.log(&format!("HANDSHAKE OK with {addr}: certificate accepted by the game"));

            let mut buf = vec![0u8; 65536];
            loop {
                match tokio::time::timeout(Duration::from_secs(60), stream.read(&mut buf)).await {
                    Ok(Ok(0)) => {
                        logger.log("client closed the connection");
                        break;
                    }
                    Ok(Ok(n)) => {
                        let data = &buf[..n];
                        logger.log(&format!(
                            "{n} decrypted bytes; {}\n{}",
                            describe_blaze_header(data),
                            hexdump(data)
                        ));
                    }
                    Ok(Err(e)) => {
                        logger.log(&format!("read error: {e}"));
                        break;
                    }
                    Err(_) => {
                        logger.log("no data for 60s, closing");
                        break;
                    }
                }
            }
        });
    }
}
