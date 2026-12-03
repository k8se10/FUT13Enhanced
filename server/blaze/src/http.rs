//! HTTP responder on 127.0.0.1:80 for the files the game downloads by URL
//! from its client config (see handlers::CLIENT_URLS).
//!
//! Every request is logged in full (request line, headers, body size) and
//! every reply is logged. Unknown paths get a 404 and are logged UNHANDLED,
//! so new downloads show up in the log just as unknown Blaze commands do.

use crate::Logger;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

pub const HTTP_PORT: u16 = 80;

/// FUT boot config, parsed by the Fut2Adapter (0x00984EC0 -> 0x00982DE0).
/// Layout and checks, from the parser code:
/// - <cfgVersion>: decimal, stored at +0x140; must be non-zero (0 sets the
///   error byte +0x13C at </FutCfg>).
/// - <futDlc><fut12> (0x0097E820 -> 0x009781C0):
///   - <minorVersion>: +0x11C, must be non-zero, and must equal the
///     installed package's fut_version (dlc\dlc_CardsDLL\info.dlc,
///     FUTDLC01: "1"), else the gate sets bit 4, "download update".
///   - <bootString>: string at +0x12C.
///   - <futNotAvailable>: non-zero sets +0x150, gate bit 0x20,
///     "try again later". Must be 0.
///   - <revision> (0x00973E90): <futSubVersion> then <Language>
///     (0x0096C410): <dimeUniqueId> hex -> +0x120 (only when futSubVersion ==
///     minorVersion; must be non-zero), <size> decimal -> +0x128.
///   - <key> (0x008F11D0): <dimeUniqueId> hex -> +0x148 (must be non-zero),
///     <futKeyType> decimal -> +0x154 (0: no key check, gate bit 2).
/// The dimeUniqueId values are this project's own ids (no EA DIME store).
pub const FUT_BOOT_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<FutCfg>
	<cfgVersion>1</cfgVersion>
	<futDlc>
		<fut12>
			<minorVersion>1</minorVersion>
			<bootString>FUT13</bootString>
			<futNotAvailable>0</futNotAvailable>
			<key>
				<dimeUniqueId>13000001</dimeUniqueId>
				<futKeyType>0</futKeyType>
			</key>
			<revision>
				<futSubVersion>1</futSubVersion>
				<Language>
					<dimeUniqueId>13000002</dimeUniqueId>
					<size>1</size>
				</Language>
			</revision>
		</fut12>
	</futDlc>
</FutCfg>
"#;

/// (path, content type, body) for every file served.
fn route(path: &str) -> Option<(&'static str, &'static str)> {
    let path = path.split('?').next().unwrap_or(path);
    match path {
        "/fut/futBoot.xml" => Some(("text/xml", FUT_BOOT_XML)),
        _ => None,
    }
}

pub async fn run(log: Arc<Logger>) {
    let listener = match TcpListener::bind((crate::HOST, HTTP_PORT)).await {
        Ok(l) => l,
        Err(e) => {
            log.log(&format!("HTTP: cannot bind {}:{HTTP_PORT}: {e}", crate::HOST));
            return;
        }
    };
    log.log(&format!("HTTP server listening on {}:{HTTP_PORT}", crate::HOST));
    let mut conn_id = 0u32;
    loop {
        let (stream, addr) = match listener.accept().await {
            Ok(a) => a,
            Err(e) => {
                log.log(&format!("HTTP accept error: {e}"));
                continue;
            }
        };
        conn_id += 1;
        let name = format!("http#{conn_id}");
        log.log(&format!("[{name}] connection from {addr}"));
        let log = log.clone();
        tokio::spawn(async move { serve(stream, &name, &log).await });
    }
}

async fn serve(mut stream: TcpStream, name: &str, log: &Logger) {
    let mut buf = Vec::new();
    loop {
        // Read one request: headers up to \r\n\r\n, then Content-Length bytes.
        let head_end = loop {
            if let Some(i) = find(&buf, b"\r\n\r\n") {
                break i + 4;
            }
            let mut chunk = [0u8; 4096];
            match stream.read(&mut chunk).await {
                Ok(0) => {
                    if !buf.is_empty() {
                        log.log(&format!("[{name}] closed mid-request: {:?}", String::from_utf8_lossy(&buf)));
                    } else {
                        log.log(&format!("[{name}] client closed connection"));
                    }
                    return;
                }
                Ok(n) => buf.extend_from_slice(&chunk[..n]),
                Err(e) => {
                    log.log(&format!("[{name}] read error: {e}"));
                    return;
                }
            }
        };
        let head = String::from_utf8_lossy(&buf[..head_end]).into_owned();
        let clen = head
            .lines()
            .find_map(|l| {
                let (k, v) = l.split_once(':')?;
                k.eq_ignore_ascii_case("content-length").then(|| v.trim().parse::<usize>().ok())?
            })
            .unwrap_or(0);
        while buf.len() < head_end + clen {
            let mut chunk = [0u8; 4096];
            match stream.read(&mut chunk).await {
                Ok(0) => break,
                Ok(n) => buf.extend_from_slice(&chunk[..n]),
                Err(e) => {
                    log.log(&format!("[{name}] read error: {e}"));
                    return;
                }
            }
        }
        let body_end = (head_end + clen).min(buf.len());
        let body = buf[head_end..body_end].to_vec();
        buf.drain(..body_end);

        log.log(&format!(
            "[{name}] <<< HTTP REQUEST\n{}{}",
            head,
            if body.is_empty() { String::new() } else { format!("[body {} bytes] {:?}\n", body.len(), String::from_utf8_lossy(&body)) }
        ));

        let mut parts = head.lines().next().unwrap_or("").split_whitespace();
        let method = parts.next().unwrap_or("");
        let path = parts.next().unwrap_or("");
        let keep_alive = !head.to_ascii_lowercase().contains("connection: close");

        let (status, ctype, payload): (&str, &str, &str) = match route(path) {
            Some((ctype, body)) => ("200 OK", ctype, body),
            None => {
                log.log(&format!("[{name}] UNHANDLED HTTP {method} {path}, sending 404"));
                ("404 Not Found", "text/plain", "")
            }
        };
        let send_body = method != "HEAD";
        let resp = format!(
            "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: {}\r\n\r\n{}",
            payload.len(),
            if keep_alive { "keep-alive" } else { "close" },
            if send_body { payload } else { "" }
        );
        log.log(&format!("[{name}] >>> HTTP {status} {path} ({} bytes)\n{}", payload.len(), if send_body { payload } else { "" }));
        if let Err(e) = stream.write_all(resp.as_bytes()).await {
            log.log(&format!("[{name}] write error: {e}"));
            return;
        }
        if !keep_alive {
            let _ = stream.shutdown().await;
            log.log(&format!("[{name}] closed (Connection: close)"));
            return;
        }
    }
}

fn find(h: &[u8], n: &[u8]) -> Option<usize> {
    h.windows(n.len()).position(|w| w == n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fut_boot_routes_and_holds_gate_values() {
        let (ctype, body) = route("/fut/futBoot.xml?x=1").unwrap();
        assert_eq!(ctype, "text/xml");
        // minorVersion must match the installed fut_version ("1") and
        // futSubVersion must equal minorVersion for +0x120 to be set.
        assert!(body.contains("<minorVersion>1</minorVersion>"));
        assert!(body.contains("<futSubVersion>1</futSubVersion>"));
        assert!(body.contains("<futNotAvailable>0</futNotAvailable>"));
        assert!(body.contains("<cfgVersion>1</cfgVersion>"));
        // minorVersion is parsed before revision (the Language id is kept
        // only when futSubVersion == the already-parsed minorVersion).
        assert!(body.find("<minorVersion>").unwrap() < body.find("<revision>").unwrap());
        assert!(route("/nope").is_none());
    }
}
