use std::error::Error;
use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::time::{Duration, Instant};

use rustls::pki_types::ServerName;
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const MAX_RESPONSE: u64 = 10 * 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(10);

struct Url {
    https: bool,
    host: String,
    port: u16,
    path: String,
}

struct Response {
    status_line: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Response {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

fn parse_url(input: &str) -> Result<Url> {
    if input.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("URL contains spaces or control characters".into());
    }
    let (https, rest) = if let Some(r) = input.strip_prefix("https://") {
        (true, r)
    } else if let Some(r) = input.strip_prefix("http://") {
        (false, r)
    } else {
        (false, input) // no scheme: use true here to default to HTTPS
    };
    let rest = rest.split('#').next().unwrap_or("");
    let split = rest.find(['/', '?']).unwrap_or(rest.len());
    let (authority, path) = rest.split_at(split);
    let default_port = if https { 443 } else { 80 };
    let (host, port) = match authority.rsplit_once(':') {
        // The ']' check avoids splitting inside an IPv6 address like [::1]
        Some((h, p)) if !p.contains(']') => (h, p.parse()?),
        _ => (authority, default_port),
    };
    let host = host.trim_start_matches('[').trim_end_matches(']');
    if host.is_empty() {
        return Err("missing host".into());
    }
    let path = if path.starts_with('/') {
        path.to_string()
    } else {
        format!("/{path}")
    };
    Ok(Url { https, host: host.to_string(), port, path })
}

fn exchange<S: Read + Write>(mut stream: S, url: &Url) -> Result<Vec<u8>> {
    let mut host = if url.host.contains(':') {
        format!("[{}]", url.host)
    } else {
        url.host.clone()
    };
    if url.port != if url.https { 443 } else { 80 } {
        host = format!("{host}:{}", url.port);
    }
    let request = format!(
        "GET {} HTTP/1.1\r\nHost: {host}\r\nUser-Agent: httpinspect/0.1\r\n\
         Accept: */*\r\nAccept-Encoding: identity\r\nConnection: close\r\n\r\n",
        url.path
    );
    stream.write_all(request.as_bytes())?;
    stream.flush()?;

    let mut raw = Vec::new();
    match stream.take(MAX_RESPONSE + 1).read_to_end(&mut raw) {
        Ok(_) => {}
        // Some servers close without a TLS goodbye; parse() checks for truncation
        Err(e) if e.kind() == io::ErrorKind::UnexpectedEof && !raw.is_empty() => {}
        Err(e) => return Err(e.into()),
    }
    if raw.len() as u64 > MAX_RESPONSE {
        return Err("response is larger than the size limit".into());
    }
    Ok(raw)
}

fn fetch(url: &Url) -> Result<Vec<u8>> {
    let tcp = TcpStream::connect((url.host.as_str(), url.port))?;
    tcp.set_read_timeout(Some(TIMEOUT))?;
    tcp.set_write_timeout(Some(TIMEOUT))?;
    if !url.https {
        return exchange(tcp, url);
    }
    let roots = RootCertStore {
        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
    };
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let config = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .with_root_certificates(roots)
        .with_no_client_auth();
    let name = ServerName::try_from(url.host.clone())?;
    let conn = ClientConnection::new(Arc::new(config), name)?;
    exchange(StreamOwned::new(conn, tcp), url)
}

fn find(data: &[u8], needle: &[u8]) -> Option<usize> {
    data.windows(needle.len()).position(|w| w == needle)
}

fn decode_chunked(mut data: &[u8]) -> Result<Vec<u8>> {
    let mut body = Vec::new();
    loop {
        let end = find(data, b"\r\n").ok_or("truncated chunk size")?;
        let line = std::str::from_utf8(&data[..end])?;
        let size = usize::from_str_radix(line.split(';').next().unwrap_or("").trim(), 16)?;
        data = &data[end + 2..];
        if size == 0 {
            return Ok(body);
        }
        if size > data.len() || !data[size..].starts_with(b"\r\n") {
            return Err("truncated or malformed chunk".into());
        }
        body.extend_from_slice(&data[..size]);
        data = &data[size + 2..];
    }
}

fn parse(mut raw: &[u8]) -> Result<Response> {
    loop {
        let end = find(raw, b"\r\n\r\n").ok_or("incomplete response headers")?;
        let head = String::from_utf8_lossy(&raw[..end]);
        let rest = &raw[end + 4..];
        let mut lines = head.split("\r\n");
        let status_line = lines.next().unwrap_or("").to_string();
        if !status_line.starts_with("HTTP/") {
            return Err("not an HTTP response".into());
        }
        let code: u16 = status_line.split(' ').nth(1).ok_or("missing status code")?.parse()?;
        // Skip interim responses such as 100 Continue or 103 Early Hints
        if (100..200).contains(&code) && code != 101 {
            raw = rest;
            continue;
        }
        let headers = lines
            .filter_map(|l| l.split_once(':'))
            .map(|(k, v)| (k.to_string(), v.trim().to_string()))
            .collect();
        let mut response = Response { status_line, headers, body: Vec::new() };

        response.body = if matches!(code, 101 | 204 | 304) {
            Vec::new()
        } else if response
            .header("transfer-encoding")
            .is_some_and(|v| v.to_ascii_lowercase().ends_with("chunked"))
        {
            decode_chunked(rest)?
        } else if let Some(len) = response.header("content-length") {
            let len: usize = len.parse()?;
            rest.get(..len).ok_or("body shorter than Content-Length")?.to_vec()
        } else {
            rest.to_vec()
        };
        return Ok(response);
    }
}

/// Stops a server from injecting terminal escape codes into our output
fn clean(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_control() && c != '\n' && c != '\t' {
                c.escape_default().to_string()
            } else {
                c.to_string()
            }
        })
        .collect()
}

fn run(target: &str) -> Result<()> {
    let url = parse_url(target)?;

    let start = Instant::now();
    let raw = fetch(&url)?;
    let elapsed = start.elapsed();
    let response = parse(&raw)?;

    println!("{}", clean(&response.status_line));
    println!("Time: {} ms", elapsed.as_millis());
    println!("\n--- Headers ({}) ---", response.headers.len());
    for (name, value) in &response.headers {
        println!("{}: {}", clean(name), clean(value));
    }
    println!("\n--- Body ({} bytes) ---", response.body.len());
    let preview: String = String::from_utf8_lossy(&response.body).chars().take(500).collect();
    println!("{}", clean(&preview.replace("\r\n", "\n")));
    Ok(())
}

pub fn main(domain: &str) {
    // Put your website here
    if let Err(e) = run(domain) {
        eprintln!("error: {}", clean(&e.to_string()));
        std::process::exit(1);
    }
}