// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! sigmaos-email — SigmaOS local mail reader.
//!
//! Reads maildir (~/.local/share/sigmaos/mail or any Maildir) and mbox
//! files: list / count / read with RFC-5322 header parsing, MIME
//! text/plain extraction, quoted-printable and base64 decoding.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const VERSION: &str = "sigmaos-email 0.2.0";

const USAGE: &str = "\
sigmaos-email — SigmaOS local mail reader (maildir + mbox)

USAGE:
    sigmaos-email list <maildir|mbox> [N]     List messages (default 20, newest first)
    sigmaos-email read <maildir|mbox> <N>    Print message N (1-based)
    sigmaos-email count <maildir|mbox>       Count messages
    sigmaos-email --help | --version

MAILDIR: pass a maildir root (new/, cur/) or an mbox file; detected
automatically. Default mailbox: $MAILDIR or ~/Maildir.
";

#[derive(Debug, Clone)]
struct Message {
    raw: String,
    headers: Vec<(String, String)>,
}

impl Message {
    fn header(&self, name: &str) -> Option<&str> {
        let want = name.to_ascii_lowercase();
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(&want))
            .map(|(_, v)| v.as_str())
    }

    fn subject(&self) -> &str {
        self.header("Subject").unwrap_or("(no subject)")
    }

    fn from(&self) -> &str {
        self.header("From").unwrap_or("(unknown)")
    }

    fn date(&self) -> &str {
        self.header("Date").unwrap_or("")
    }
}

/// Split raw message into unfolded (name, value) header pairs and body.
fn parse_message(raw: &str) -> (Vec<(String, String)>, &str) {
    let mut headers = Vec::new();
    let mut in_headers = true;
    let mut cur: Option<(String, String)> = None;
    let mut body_start = raw.len();

    for (i, line) in raw.split_inclusive('\n').enumerate() {
        let trimmed_end = line.trim_end_matches(['\r', '\n']);
        if in_headers {
            if trimmed_end.is_empty() {
                in_headers = false;
                body_start = raw[..]
                    .split_inclusive('\n')
                    .take(i + 1)
                    .map(str::len)
                    .sum();
                if let Some(h) = cur.take() {
                    headers.push(h);
                }
                continue;
            }
            if line.starts_with(' ') || line.starts_with('\t') {
                if let Some((_, v)) = cur.as_mut() {
                    v.push(' ');
                    v.push_str(trimmed_end.trim());
                }
            } else if let Some((k, v)) = trimmed_end.split_once(':') {
                if let Some(h) = cur.take() {
                    headers.push(h);
                }
                cur = Some((k.trim().to_string(), v.trim().to_string()));
            }
        }
    }
    if in_headers {
        if let Some(h) = cur.take() {
            headers.push(h);
        }
    }
    (headers, &raw[body_start.min(raw.len())..])
}

fn message_from_raw(raw: &str) -> Message {
    let (headers, _) = parse_message(raw);
    Message {
        raw: raw.to_string(),
        headers,
    }
}

// ---------- mailbox readers ----------

/// maildir: messages live in new/ and cur/ as individual files.
fn read_maildir(dir: &Path) -> Vec<Message> {
    let mut out = Vec::new();
    for sub in ["new", "cur"] {
        let d = dir.join(sub);
        if let Ok(entries) = fs::read_dir(&d) {
            let mut files: Vec<PathBuf> = entries
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| {
                    p.is_file()
                        && !p
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .starts_with('.')
                })
                .collect();
            files.sort();
            for f in files {
                if let Ok(body) = fs::read_to_string(&f) {
                    if !body.is_empty() {
                        out.push(message_from_raw(&body));
                    }
                }
            }
        }
    }
    out
}

/// mbox: messages separated by lines starting with "From ".
fn read_mbox(path: &Path) -> Vec<Message> {
    let Ok(body) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut started = false;
    for line in body.split_inclusive('\n') {
        if line.starts_with("From ") {
            if started {
                out.push(message_from_raw(&cur));
            }
            cur.clear();
            started = true;
        } else if started {
            cur.push_str(line);
        }
    }
    if started && !cur.trim().is_empty() {
        out.push(message_from_raw(&cur));
    }
    out
}

fn read_mailbox(path: &Path) -> Vec<Message> {
    if path.is_dir() {
        read_maildir(path)
    } else {
        read_mbox(path)
    }
}

fn default_mailbox() -> PathBuf {
    if let Ok(m) = env::var("MAILDIR") {
        if !m.is_empty() {
            return PathBuf::from(m);
        }
    }
    env::var_os("HOME")
        .map(|h| PathBuf::from(h).join("Maildir"))
        .unwrap_or_else(|| PathBuf::from("Maildir"))
}

// ---------- MIME body extraction ----------

fn decode_quoted_printable(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'=' {
            if i + 1 < bytes.len() && bytes[i + 1] == b'\n' {
                i += 2;
                continue;
            }
            if i + 2 < bytes.len() {
                if let Ok(v) = u8::from_str_radix(&input[i + 1..i + 3], 16) {
                    out.push(v);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn decode_base64(input: &str) -> Vec<u8> {
    fn val(b: u8) -> Option<u8> {
        match b {
            b'A'..=b'Z' => Some(b - b'A'),
            b'a'..=b'z' => Some(b - b'a' + 26),
            b'0'..=b'9' => Some(b - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let clean: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    let mut out = Vec::with_capacity(clean.len() * 3 / 4);
    let mut acc = 0u32;
    let mut nbits = 0u32;
    for &b in &clean {
        if b == b'=' {
            break;
        }
        if let Some(v) = val(b) {
            acc = (acc << 6) | v as u32;
            nbits += 6;
            if nbits >= 8 {
                nbits -= 8;
                out.push((acc >> nbits) as u8);
            }
        }
    }
    out
}

/// Extract the first text/plain (or text/*) body part, decoding
/// quoted-printable/base64 transfer encodings.
fn body_text(msg: &Message) -> String {
    let (_, body) = parse_message(&msg.raw);
    let ctype = msg.header("Content-Type").unwrap_or("text/plain");
    let cte = msg
        .header("Content-Transfer-Encoding")
        .unwrap_or("")
        .to_ascii_lowercase();

    // Minimal multipart handling: pick first text/plain part.
    let effective_body;
    let effective_ctype;
    let effective_cte;
    if ctype.to_ascii_lowercase().starts_with("multipart/") {
        if let Some(boundary) = extract_boundary(ctype) {
            if let Some(part) = first_text_part(body, &boundary) {
                effective_body = part.0;
                effective_ctype = part.1;
                effective_cte = part.2;
            } else {
                return String::new();
            }
        } else {
            return String::new();
        }
    } else {
        effective_body = body.to_string();
        effective_ctype = ctype.to_string();
        effective_cte = cte;
    }

    let decoded = match effective_cte.as_str() {
        "quoted-printable" => decode_quoted_printable(&effective_body),
        "base64" => String::from_utf8_lossy(&decode_base64(&effective_body)).into_owned(),
        _ => effective_body,
    };
    // Charset: only handle utf-8/ascii/us-ascii cleanly; otherwise lossy.
    if effective_ctype.to_ascii_lowercase().contains("text/") {
        decoded
    } else {
        String::new()
    }
}

fn extract_boundary(ctype: &str) -> Option<String> {
    for part in ctype.split(';') {
        let p = part.trim();
        if let Some(rest) = p.strip_prefix("boundary=") {
            return Some(rest.trim_matches('"').to_string());
        }
    }
    None
}

fn first_text_part(body: &str, boundary: &str) -> Option<(String, String, String)> {
    let delim = format!("--{boundary}");
    let mut sections = body.split(&delim);
    sections.next()?; // preamble
    for section in sections {
        if section.trim_start().starts_with("--") {
            break; // closing delimiter
        }
        let trimmed = section.trim_start_matches(['\r', '\n']);
        let (headers, part_body) = parse_message(trimmed);
        let ctype = headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("content-type"))
            .map(|(_, v)| v.clone())
            .unwrap_or_else(|| "text/plain".into());
        if ctype.to_ascii_lowercase().starts_with("text/plain") {
            let cte = headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case("content-transfer-encoding"))
                .map(|(_, v)| v.to_ascii_lowercase())
                .unwrap_or_default();
            return Some((part_body.to_string(), ctype, cte));
        }
    }
    None
}

// ---------- commands ----------

fn resolve_path(arg: Option<&str>) -> PathBuf {
    match arg {
        Some(a) => PathBuf::from(a),
        None => default_mailbox(),
    }
}

fn cmd_list(path: &Path, n: usize) {
    let msgs = read_mailbox(path);
    if msgs.is_empty() {
        eprintln!("sigmaos-email: no messages in {}", path.display());
        return;
    }
    for (i, m) in msgs.iter().rev().take(n).enumerate() {
        let idx = msgs.len() - i;
        let subj: String = m.subject().chars().take(60).collect();
        let from: String = m.from().chars().take(30).collect();
        println!("{idx:>5}  {from:<30}  {subj}  {}", m.date());
    }
}

fn cmd_read(path: &Path, n: usize) -> Result<(), String> {
    let msgs = read_mailbox(path);
    let msg = msgs
        .get(n.wrapping_sub(1))
        .filter(|_| n >= 1)
        .ok_or_else(|| format!("no message #{n} (mailbox has {})", msgs.len()))?;
    println!("From: {}", msg.from());
    println!("Subject: {}", msg.subject());
    println!("Date: {}", msg.date());
    println!("{}", "-".repeat(60));
    let body = body_text(msg);
    if body.trim().is_empty() {
        println!("(no text/plain body)");
    } else {
        print!("{body}");
        if !body.ends_with('\n') {
            println!();
        }
    }
    Ok(())
}

fn cmd_count(path: &Path) {
    println!("{}", read_mailbox(path).len());
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("list") => {
            let path = resolve_path(args.next().as_deref());
            let n = args
                .next()
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(20);
            cmd_list(&path, n);
            Ok(())
        }
        Some("read") => {
            let path = resolve_path(args.next().as_deref());
            let n = args
                .next()
                .and_then(|s| s.parse::<usize>().ok())
                .ok_or_else(|| "read requires a message number".to_string())?;
            cmd_read(&path, n)
        }
        Some("count") => {
            let path = resolve_path(args.next().as_deref());
            cmd_count(&path);
            Ok(())
        }
        Some("--help") | Some("-h") | Some("help") => {
            print!("{USAGE}");
            Ok(())
        }
        Some("--version") | Some("-V") => {
            println!("{VERSION}");
            Ok(())
        }
        Some(other) => Err(format!("unknown command '{other}'\n\n{USAGE}")),
        None => {
            print!("{USAGE}");
            Ok(())
        }
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("sigmaos-email: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "From: Alice <alice@example.com>\r\n\
        To: bob@example.com\r\n\
        Subject: Hello there\r\n\
        Date: Mon, 01 Jan 2024 10:00:00 +0000\r\n\
        Content-Type: text/plain; charset=utf-8\r\n\
        \r\n\
        Line one\r\n\
        Line two\r\n";

    #[test]
    fn parse_headers_and_body() {
        let (headers, body) = parse_message(SAMPLE);
        assert_eq!(headers.len(), 5);
        assert!(body.contains("Line one"));
        let m = message_from_raw(SAMPLE);
        assert_eq!(m.subject(), "Hello there");
        assert_eq!(m.from(), "Alice <alice@example.com>");
    }

    #[test]
    fn folded_header_unfolds() {
        let raw = "Subject: long\r\n\tfolded subject\r\nFrom: a@b\r\n\r\nbody\r\n";
        let m = message_from_raw(raw);
        assert_eq!(m.subject(), "long folded subject");
    }

    #[test]
    fn mbox_splits_on_from_lines() {
        let dir = env::temp_dir().join(format!("sigmaos-mail-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("mbox");
        let content = format!(
            "From sender@x Mon Jan  1 00:00:00 2024\n{SAMPLE}\nFrom sender@y Mon Jan  2 00:00:00 2024\nFrom: B <b@x>\nSubject: Second\n\nbody2\n"
        );
        fs::write(&path, content).unwrap();
        let msgs = read_mbox(&path);
        assert_eq!(msgs.len(), 2);
        assert_eq!(msgs[0].subject(), "Hello there");
        assert_eq!(msgs[1].subject(), "Second");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn maildir_reads_new_and_cur() {
        let dir = env::temp_dir().join(format!("sigmaos-maildir-{}", std::process::id()));
        fs::create_dir_all(dir.join("new")).unwrap();
        fs::create_dir_all(dir.join("cur")).unwrap();
        fs::write(dir.join("new/1:2,S"), SAMPLE).unwrap();
        fs::write(
            dir.join("cur/3:4,S"),
            "From: c@d\nSubject: Cur msg\n\ncur body\n",
        )
        .unwrap();
        let msgs = read_maildir(&dir);
        assert_eq!(msgs.len(), 2);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn quoted_printable_decodes() {
        assert_eq!(decode_quoted_printable("a=20b=\n=C3=A9"), "a b\u{e9}");
    }

    #[test]
    fn base64_decodes() {
        assert_eq!(decode_base64("aGVsbG8gd29ybGQ="), b"hello world");
    }

    #[test]
    fn body_extracts_text_plain_from_multipart() {
        let raw = "From: a@b\nSubject: mp\nContent-Type: multipart/mixed; boundary=\"XYZ\"\n\n\
                   --XYZ\nContent-Type: text/plain\nContent-Transfer-Encoding: quoted-printable\n\n\
                   Hello=20World\n--XYZ\nContent-Type: application/pdf\n\n\
                   binary\n--XYZ--\n";
        let m = message_from_raw(raw);
        assert_eq!(body_text(&m), "Hello World\n");
    }

    #[test]
    fn usage_lists_commands() {
        for cmd in ["list", "read", "count"] {
            assert!(USAGE.contains(cmd));
        }
    }
}
