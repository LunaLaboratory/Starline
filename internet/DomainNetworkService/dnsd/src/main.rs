//! alice-dnsd: self-built DNS server (DomainNetworkService).
//!
//! Milestone 1: UDP query parse + static stub reply + tests.
//! Authority / forwarding / cache / DoH measures follow in later milestones.

use std::net::UdpSocket;

const STUB_IP: [u8; 4] = [10, 10, 10, 1];
const STUB_TTL: u32 = 60;
const ADMIN_IP: [u8; 4] = [10, 10, 10, 50];
const ADMIN_TTL: u32 = 300;
const INTERNAL_SUFFIX: &str = "internal.nekomakura.space";
const ADMIN_NAME: &str = "admin.internal.nekomakura.space";

#[derive(Debug, PartialEq)]
struct Question {
    name: String,
    qtype: u16,
    qclass: u16,
    /// Byte offset just past the question section (start of nothing else).
    end: usize,
}

/// Read a possibly-compressed domain name at `off`. Returns (name, next_off)
/// where next_off is the offset after the name bytes at the original position
/// (following pointers does not advance it past the jump target).
fn read_name(msg: &[u8], off: usize) -> Result<(String, usize), &'static str> {
    let mut labels = Vec::new();
    let mut pos = off;
    let mut next = off;
    let mut jumped = false;
    let mut steps = 0;
    loop {
        if steps > 64 {
            return Err("name loop");
        }
        steps += 1;
        let len = *msg.get(pos).ok_or("name oob")?;
        if len & 0xC0 == 0xC0 {
            let b2 = *msg.get(pos + 1).ok_or("ptr oob")? as usize;
            let target = (((len & 0x3F) as usize) << 8) | b2;
            if !jumped {
                next = pos + 2;
            }
            pos = target;
            jumped = true;
        } else if len == 0 {
            if !jumped {
                next = pos + 1;
            }
            break;
        } else {
            let end = pos + 1 + len as usize;
            let bytes = msg.get(pos + 1..end).ok_or("label oob")?;
            labels.push(String::from_utf8_lossy(bytes).into_owned());
            pos = end;
            if !jumped {
                next = end;
            }
        }
    }
    Ok((labels.join("."), next))
}

fn u16_at(msg: &[u8], off: usize) -> Result<u16, &'static str> {
    let b = msg.get(off..off + 2).ok_or("u16 oob")?;
    Ok(u16::from_be_bytes([b[0], b[1]]))
}

fn parse_query(msg: &[u8]) -> Result<(u16, Question), &'static str> {
    if msg.len() < 12 {
        return Err("short header");
    }
    let id = u16::from_be_bytes([msg[0], msg[1]]);
    let flags = u16::from_be_bytes([msg[2], msg[3]]);
    if flags & 0x8000 != 0 {
        return Err("not a query");
    }
    let qd = u16::from_be_bytes([msg[4], msg[5]]);
    if qd != 1 {
        return Err("qdcount != 1");
    }
    let (name, mut pos) = read_name(msg, 12)?;
    let qtype = u16_at(msg, pos)?;
    pos += 2;
    let qclass = u16_at(msg, pos)?;
    pos += 2;
    Ok((id, Question { name, qtype, qclass, end: pos }))
}

/// Build a reply.
/// - internal.nekomakura.space zone: authoritative (AA=1).
///   admin name + A -> ADMIN_IP, other names in zone -> NXDOMAIN.
/// - anything else: static stub answer for A/IN (m3 forwarding replaces this),
///   NOTIMP otherwise. Question section is echoed verbatim.
fn build_reply(msg: &[u8], id: u16, q: &Question) -> Vec<u8> {
    let lname = q.name.to_ascii_lowercase();
    let in_zone = lname == INTERNAL_SUFFIX
        || lname.ends_with(&format!(".{INTERNAL_SUFFIX}"));
    if in_zone {
        return build_authority(msg, id, q, &lname);
    }
    let mut out = Vec::with_capacity(msg.len() + 32);
    out.extend_from_slice(&id.to_be_bytes());
    let rcode: u16 = if q.qtype == 1 && q.qclass == 1 { 0 } else { 4 };
    let flags: u16 = 0x8000 | 0x0080 | rcode; // QR + RA + RCODE
    out.extend_from_slice(&flags.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes()); // QDCOUNT
    let ancount: u16 = if rcode == 0 { 1 } else { 0 };
    out.extend_from_slice(&ancount.to_be_bytes()); // ANCOUNT
    out.extend_from_slice(&[0, 0, 0, 0]); // NSCOUNT + ARCOUNT
    out.extend_from_slice(&msg[12..q.end]); // echo question
    if rcode == 0 {
        // NAME as compression pointer to the question name (offset 12).
        out.extend_from_slice(&[0xC0, 0x0C]);
        out.extend_from_slice(&1u16.to_be_bytes()); // TYPE A
        out.extend_from_slice(&1u16.to_be_bytes()); // CLASS IN
        out.extend_from_slice(&STUB_TTL.to_be_bytes());
        out.extend_from_slice(&4u16.to_be_bytes()); // RDLENGTH
        out.extend_from_slice(&STUB_IP);
    }
    out
}

/// Authoritative answer for the internal zone.
fn build_authority(msg: &[u8], id: u16, q: &Question, lname: &str) -> Vec<u8> {
    let hit = lname == ADMIN_NAME && q.qtype == 1 && q.qclass == 1;
    let rcode: u16 = if hit { 0 } else { 3 }; // NOERROR or NXDOMAIN
    let mut out = Vec::with_capacity(msg.len() + 32);
    out.extend_from_slice(&id.to_be_bytes());
    let flags: u16 = 0x8000 | 0x0400 | 0x0080 | rcode; // QR + AA + RA
    out.extend_from_slice(&flags.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes()); // QDCOUNT
    let ancount: u16 = if hit { 1 } else { 0 };
    out.extend_from_slice(&ancount.to_be_bytes());
    out.extend_from_slice(&[0, 0, 0, 0]);
    out.extend_from_slice(&msg[12..q.end]);
    if hit {
        out.extend_from_slice(&[0xC0, 0x0C]);
        out.extend_from_slice(&1u16.to_be_bytes()); // TYPE A
        out.extend_from_slice(&1u16.to_be_bytes()); // CLASS IN
        out.extend_from_slice(&ADMIN_TTL.to_be_bytes());
        out.extend_from_slice(&4u16.to_be_bytes());
        out.extend_from_slice(&ADMIN_IP);
    }
    out
}

fn main() {
    let bind = std::env::args().nth(1).unwrap_or("127.0.0.1:5353".into());
    let sock = UdpSocket::bind(&bind).expect("bind");
    eprintln!("alice-dnsd m1 listening on {bind}");
    let mut buf = [0u8; 512];
    loop {
        let (n, src) = match sock.recv_from(&mut buf) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("recv: {e}");
                continue;
            }
        };
        let reply = match parse_query(&buf[..n]) {
            Ok((id, q)) => {
                eprintln!("query {src} id={id:04x} {} type={} class={}",
                    q.name, q.qtype, q.qclass);
                build_reply(&buf[..n], id, &q)
            }
            Err(e) => {
                eprintln!("parse error from {src}: {e}");
                continue;
            }
        };
        if let Err(e) = sock.send_to(&reply, src) {
            eprintln!("send: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query_bytes(name: &str, qtype: u16) -> Vec<u8> {
        let mut v = vec![0x12, 0x34, 0x01, 0x00, 0x00, 0x01,
                         0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
        for part in name.split('.') {
            v.push(part.len() as u8);
            v.extend_from_slice(part.as_bytes());
        }
        v.push(0);
        v.extend_from_slice(&qtype.to_be_bytes());
        v.extend_from_slice(&1u16.to_be_bytes());
        v
    }

    #[test]
    fn parse_a_query() {
        let m = query_bytes("example.com", 1);
        let (id, q) = parse_query(&m).unwrap();
        assert_eq!(id, 0x1234);
        assert_eq!(q.name, "example.com");
        assert_eq!((q.qtype, q.qclass), (1, 1));
    }

    #[test]
    fn parse_compressed_name() {
        // question at 12: "example.com", second name = pointer to 12.
        let mut m = query_bytes("example.com", 1);
        let ptr_pos = m.len();
        m.extend_from_slice(&[0xC0, 0x0C]);
        let (name, next) = read_name(&m, ptr_pos).unwrap();
        assert_eq!(name, "example.com");
        assert_eq!(next, ptr_pos + 2);
    }

    #[test]
    fn reply_a_has_one_answer() {
        let m = query_bytes("example.com", 1);
        let (id, q) = parse_query(&m).unwrap();
        let r = build_reply(&m, id, &q);
        assert_eq!(&r[0..2], &[0x12, 0x34]); // ID echo
        assert_eq!(r[2] & 0x80, 0x80); // QR
        assert_eq!(u16::from_be_bytes([r[6], r[7]]), 1); // ANCOUNT
        assert_eq!(&r[r.len() - 4..], &STUB_IP); // RDATA
    }

    #[test]
    fn reply_non_a_is_notimp() {
        let m = query_bytes("example.com", 28); // AAAA
        let (id, q) = parse_query(&m).unwrap();
        let r = build_reply(&m, id, &q);
        assert_eq!(r[3] & 0x0F, 4); // RCODE NOTIMP
        assert_eq!(u16::from_be_bytes([r[6], r[7]]), 0);
    }

    #[test]
    fn reject_short_and_response() {
        assert!(parse_query(&[0u8; 5]).is_err());
        let mut m = query_bytes("example.com", 1);
        m[2] |= 0x80; // QR set -> response
        assert!(parse_query(&m).is_err());
    }

    #[test]
    fn authority_admin_returns_50_with_aa() {
        let m = query_bytes("admin.internal.nekomakura.space", 1);
        let (id, q) = parse_query(&m).unwrap();
        let r = build_reply(&m, id, &q);
        assert_eq!(r[3] & 0x0F, 0); // NOERROR
        assert_eq!(r[2] & 0x04, 0x04); // AA
        assert_eq!(u16::from_be_bytes([r[6], r[7]]), 1);
        assert_eq!(&r[r.len() - 4..], &[10, 10, 10, 50]);
    }

    #[test]
    fn authority_case_insensitive() {
        let m = query_bytes("ADMIN.Internal.Nekomakura.Space", 1);
        let (id, q) = parse_query(&m).unwrap();
        let r = build_reply(&m, id, &q);
        assert_eq!(&r[r.len() - 4..], &[10, 10, 10, 50]);
    }

    #[test]
    fn authority_unknown_name_is_nxdomain() {
        let m = query_bytes("nope.internal.nekomakura.space", 1);
        let (id, q) = parse_query(&m).unwrap();
        let r = build_reply(&m, id, &q);
        assert_eq!(r[3] & 0x0F, 3); // NXDOMAIN
        assert_eq!(r[2] & 0x04, 0x04); // AA
        assert_eq!(u16::from_be_bytes([r[6], r[7]]), 0);
    }

    #[test]
    fn non_zone_still_stub_without_aa() {
        let m = query_bytes("example.com", 1);
        let (id, q) = parse_query(&m).unwrap();
        let r = build_reply(&m, id, &q);
        assert_eq!(r[2] & 0x04, 0); // no AA outside zone
        assert_eq!(&r[r.len() - 4..], &[10, 10, 10, 1]);
    }
}
