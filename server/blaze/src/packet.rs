//! Blaze 3 packet framing.
//!
//! 12-byte header, big-endian u16 fields:
//!   length, component, command, error, type/flags, id
//! - type/flags high nibble: 0x0 request, 0x1 response, 0x2 notification,
//!   0x3 error reply
//! - flag 0x0010: extended length; a further u16 follows the header and
//!   holds the high 16 bits of the body length.
//! Confirmed against FIFA 13's redirector request (len=179 matched the body).

use tokio::io::{AsyncRead, AsyncReadExt};

pub const TYPE_REQUEST: u16 = 0x0000;
pub const TYPE_RESPONSE: u16 = 0x1000;
pub const TYPE_NOTIFY: u16 = 0x2000;
pub const TYPE_ERROR: u16 = 0x3000;
const FLAG_EXT_LEN: u16 = 0x0010;

#[derive(Clone)]
pub struct Packet {
    pub component: u16,
    pub command: u16,
    pub error: u16,
    pub ptype: u16,
    pub id: u16,
    pub body: Vec<u8>,
}

impl Packet {
    pub async fn read<S: AsyncRead + Unpin>(s: &mut S) -> std::io::Result<Option<Packet>> {
        let mut h = [0u8; 12];
        match s.read_exact(&mut h).await {
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(None),
            Err(e) => return Err(e),
        }
        let rd = |o: usize| u16::from_be_bytes([h[o], h[o + 1]]);
        let mut len = rd(0) as usize;
        let ptype = rd(8);
        if ptype & FLAG_EXT_LEN != 0 {
            let mut x = [0u8; 2];
            s.read_exact(&mut x).await?;
            len |= (u16::from_be_bytes(x) as usize) << 16;
        }
        let mut body = vec![0u8; len];
        s.read_exact(&mut body).await?;
        Ok(Some(Packet {
            component: rd(2),
            command: rd(4),
            error: rd(6),
            ptype,
            id: rd(10),
            body,
        }))
    }

    pub fn encode(&self) -> Vec<u8> {
        let len = self.body.len();
        let ext = len > 0xFFFF;
        let ptype = if ext { self.ptype | FLAG_EXT_LEN } else { self.ptype & !FLAG_EXT_LEN };
        let mut out = Vec::with_capacity(14 + len);
        for v in [(len & 0xFFFF) as u16, self.component, self.command, self.error, ptype, self.id] {
            out.extend_from_slice(&v.to_be_bytes());
        }
        if ext {
            out.extend_from_slice(&((len >> 16) as u16).to_be_bytes());
        }
        out.extend_from_slice(&self.body);
        out
    }

    /// Successful reply to this request, same component/command/id.
    pub fn response(&self, body: Vec<u8>) -> Packet {
        Packet {
            component: self.component,
            command: self.command,
            error: 0,
            ptype: TYPE_RESPONSE,
            id: self.id,
            body,
        }
    }

    /// Error reply to this request. `code` is the high 16 bits of the
    /// BlazeSDK error (e.g. 0x00C8 for UTIL_USS_RECORD_NOT_FOUND = 0x00C80009).
    pub fn error_reply(&self, code: u16) -> Packet {
        Packet {
            component: self.component,
            command: self.command,
            error: code,
            ptype: TYPE_ERROR,
            id: self.id,
            body: Vec::new(),
        }
    }

    pub fn notify(component: u16, command: u16, body: Vec<u8>) -> Packet {
        Packet { component, command, error: 0, ptype: TYPE_NOTIFY, id: 0, body }
    }

    pub fn describe(&self) -> String {
        let kind = match self.ptype & 0xF000 {
            TYPE_REQUEST => "REQUEST",
            TYPE_RESPONSE => "RESPONSE",
            TYPE_NOTIFY => "NOTIFY",
            TYPE_ERROR => "ERROR",
            _ => "TYPE?",
        };
        format!(
            "{kind} {} (comp=0x{:04x} cmd=0x{:04x}) id={} err=0x{:04x} flags=0x{:04x} len={}",
            if self.ptype & 0xF000 == TYPE_NOTIFY {
                crate::handlers::notify_name(self.component, self.command)
            } else {
                crate::handlers::name_of(self.component, self.command)
            },
            self.component,
            self.command,
            self.id,
            self.error,
            self.ptype,
            self.body.len()
        )
    }
}
