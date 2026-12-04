//! FUT 13 Revival — local Blaze server for FIFA 13 (PC).
//!
//! Three listeners:
//! - Redirector, 127.0.0.1:42127, SSLv3 (blaze-ssl-async's certificate,
//!   accepted by FIFA 13's ProtoSSL, confirmed live 2026-12-03). Answers
//!   Redirector::getServerInstance and points the game at the main server.
//! - Main Blaze server, 127.0.0.1:MAIN_PORT, plain TCP. Every packet is
//!   decoded and logged. Known commands get real replies; unknown ones get
//!   an empty success reply and are logged as UNHANDLED, so we can see what
//!   the game asks for next.
//!
//! - HTTP, 127.0.0.1:80: files the game downloads by config URL (http.rs).
//!
//! Logs: server/logs/blaze-<unix time>.log (+ stdout)

mod handlers;
mod art;
mod big;
mod cards;
mod club;
mod competitions;
mod market;
mod dime;
mod easw;
mod http;
mod json;
mod matches;
mod packet;
mod seasons;
mod settings;
mod shop;
mod store;
mod strings;
mod tdf;
mod totw;

use blaze_ssl_async::{BlazeListener, BlazeServerContext};
use packet::Packet;
use std::fs::OpenOptions;
use std::io::Write as _;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpListener;

pub const HOST: &str = "127.0.0.1";
pub const REDIRECTOR_PORT: u16 = 42127;
pub const MAIN_PORT: u16 = 10041;
const LOG_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../logs");

pub struct Logger {
    file: Mutex<std::fs::File>,
}

impl Logger {
    pub fn log(&self, msg: &str) {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let line = format!("[{}.{:03}] {}", now.as_secs(), now.subsec_millis(), msg);
        println!("{line}");
        if let Ok(mut f) = self.file.lock() {
            let _ = writeln!(f, "{line}");
            let _ = f.flush();
        }
    }
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    std::fs::create_dir_all(LOG_DIR)?;
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    let path = format!(r"{LOG_DIR}\blaze-{stamp}.log");
    let log = Arc::new(Logger {
        file: Mutex::new(OpenOptions::new().create(true).append(true).open(&path)?),
    });
    log.log(&format!("logging to {path}"));

    // HTTP file server (FUT boot config, ...)
    match cards::init() {
        Ok(db) => log.log(&format!(
            "card database: {} players, {} managers, {} kits (from the game install), {} special cards (from data/specials.txt)",
            db.players.len(), db.managers.len(), db.kits.len(), db.specials.len()
        )),
        Err(e) => log.log(&format!("card database NOT loaded, FUT card content will 404: {e}")),
    }
    tokio::spawn(http::run(log.clone()));

    // Redirector (SSLv3)
    let ctx: Arc<BlazeServerContext> = Default::default();
    let redirector = BlazeListener::bind((HOST, REDIRECTOR_PORT), ctx).await?;
    log.log(&format!("redirector listening on {HOST}:{REDIRECTOR_PORT} (SSLv3)"));
    {
        let log = log.clone();
        tokio::spawn(async move {
            let mut conn_id = 0u32;
            loop {
                let accept = match redirector.accept().await {
                    Ok(a) => a,
                    Err(e) => {
                        log.log(&format!("redirector accept error: {e}"));
                        continue;
                    }
                };
                conn_id += 1;
                let log = log.clone();
                let name = format!("redir#{conn_id}");
                tokio::spawn(async move {
                    match accept.finish_accept().await {
                        Ok((stream, addr)) => {
                            log.log(&format!("[{name}] SSL handshake OK from {addr}"));
                            serve(stream, &name, &log).await;
                        }
                        Err(e) => log.log(&format!("[{name}] SSL handshake FAILED: {e}")),
                    }
                });
            }
        });
    }

    // Main Blaze server (plain TCP)
    let main_listener = TcpListener::bind((HOST, MAIN_PORT)).await?;
    log.log(&format!("main blaze server listening on {HOST}:{MAIN_PORT} (plain TCP)"));
    let mut conn_id = 0u32;
    loop {
        let (stream, addr) = main_listener.accept().await?;
        let _ = stream.set_nodelay(true);
        conn_id += 1;
        let name = format!("main#{conn_id}");
        log.log(&format!("[{name}] connection from {addr}"));
        let log = log.clone();
        tokio::spawn(async move { serve(stream, &name, &log).await });
    }
}

/// Read packets, log them, dispatch, write replies, until the client leaves.
async fn serve<S: AsyncRead + AsyncWrite + Unpin>(mut stream: S, name: &str, log: &Logger) {
    let mut session = handlers::Session::default();
    loop {
        let pkt = match Packet::read(&mut stream).await {
            Ok(Some(p)) => p,
            Ok(None) => {
                log.log(&format!("[{name}] client closed connection"));
                return;
            }
            Err(e) => {
                log.log(&format!("[{name}] read error: {e}"));
                return;
            }
        };
        log.log(&format!("[{name}] <<< {}\n{}", pkt.describe(), tdf::pretty(&pkt.body)));

        let replies = handlers::dispatch(&pkt, &mut session, log, name);
        for r in replies {
            log.log(&format!("[{name}] >>> {}\n{}", r.describe(), tdf::pretty(&r.body)));
            if let Err(e) = stream.write_all(&r.encode()).await {
                log.log(&format!("[{name}] write error: {e}"));
                return;
            }
        }
        if let Err(e) = stream.flush().await {
            log.log(&format!("[{name}] flush error: {e}"));
            return;
        }
    }
}
