use chrono::{DateTime, NaiveDate, NaiveDateTime};
use std::collections::HashMap;
use std::fmt;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;
use crate::ui::log;

const IANA: &str = "whois.iana.org";
const TIMEOUT: Duration = Duration::from_secs(10);
const MAX_RESPONSE: u64 = 4 * 1024 * 1024; // don't let a bad server feed us forever

// ---------- logging (swap these for your T.LOG_* theme) ----------
fn log_success(msg: &str) {
    println!("{} {msg}", log("OK"));
}
fn log_warn(msg: &str) {
    println!("{} {msg}", log("WARN"));
}

// ---------- errors ----------
#[derive(Debug)]
enum WhoisError {
    Io(std::io::Error),
    NoServer(String),
    NoData,
}

impl fmt::Display for WhoisError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WhoisError::Io(e) => write!(f, "network error: {e}"),
            WhoisError::NoServer(tld) => write!(f, "no WHOIS server found for .{tld}"),
            WhoisError::NoData => write!(f, "No WHOIS data found for this domain"),
        }
    }
}

impl std::error::Error for WhoisError {}

// lets us use `?` on io errors inside functions returning WhoisError
impl From<std::io::Error> for WhoisError {
    fn from(e: std::io::Error) -> Self {
        WhoisError::Io(e)
    }
}

// ---------- result type (replaces the Python dict) ----------
#[derive(Debug)]
struct WhoisInfo {
    domain_name: Option<String>,
    registrar: Option<String>,
    creation_date: Option<String>,
    expiration_date: Option<String>,
    updated_date: Option<String>,
    name_servers: Vec<String>,
    status: Vec<String>,
    country: Option<String>,
    org: Option<String>,
}

// ---------- layer 1: the raw protocol ----------
fn query(server: &str, q: &str) -> Result<String, WhoisError> {
    let addr = (server, 43)
        .to_socket_addrs()?
        .next()
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "could not resolve server"))?;

    let mut stream = TcpStream::connect_timeout(&addr, TIMEOUT)?;
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;

    stream.write_all(format!("{q}\r\n").as_bytes())?;

    let mut buf = Vec::new();
    stream.take(MAX_RESPONSE).read_to_end(&mut buf)?;
    // lossy: some registries send non-UTF-8 bytes
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

// ---------- layer 2: parsing "Key: Value" lines ----------
type Fields = HashMap<String, Vec<String>>;

fn parse(text: &str) -> Fields {
    let mut map: Fields = HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with(&['%', '#', '>'][..]) {
            continue; // comments / legal footer
        }
        if let Some((k, v)) = line.split_once(':') {
            let key = k.trim().to_lowercase();
            let val = v.trim();
            if !val.is_empty() {
                map.entry(key).or_default().push(val.to_string());
            }
        }
    }
    map
}

// first value found under any of the candidate keys (this is clean_value's "flatten list" part)
fn first_of(f: &Fields, keys: &[&str]) -> Option<String> {
    keys.iter()
        .find_map(|k| f.get(*k).and_then(|v| v.first()).cloned())
}

// every value under any of the candidate keys, normalised and de-duplicated
fn all_of(f: &Fields, keys: &[&str], norm: impl Fn(&str) -> String) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for k in keys {
        if let Some(vals) = f.get(*k) {
            for v in vals {
                let v = norm(v);
                if !v.is_empty() && !out.contains(&v) {
                    out.push(v);
                }
            }
        }
    }
    out
}

// this is clean_value's "datetime -> string" part
fn format_date(raw: &str) -> String {
    const OUT: &str = "%Y-%m-%d %H:%M:%S";

    if let Ok(dt) = DateTime::parse_from_rfc3339(raw) {
        return dt.format(OUT).to_string();
    }
    for fmt in ["%Y-%m-%dT%H:%M:%S", "%Y-%m-%d %H:%M:%S"] {
        if let Ok(dt) = NaiveDateTime::parse_from_str(raw, fmt) {
            return dt.format(OUT).to_string();
        }
    }
    for fmt in ["%Y-%m-%d", "%d-%b-%Y"] {
        if let Ok(d) = NaiveDate::parse_from_str(raw, fmt) {
            if let Some(dt) = d.and_hms_opt(0, 0, 0) {
                return dt.format(OUT).to_string();
            }
        }
    }
    raw.to_string() // unknown format: keep the original text
}

// ---------- layer 3: finding the right server ----------
fn find_server(domain: &str) -> Result<String, WhoisError> {
    let tld = domain.rsplit('.').next().unwrap_or(domain);
    let fields = parse(&query(IANA, tld)?);
    first_of(&fields, &["whois", "refer"]).ok_or_else(|| WhoisError::NoServer(tld.to_string()))
}

// ---------- the actual port of whois_lookup ----------
fn whois_lookup(domain: &str) -> Result<WhoisInfo, WhoisError> {
    let domain = domain.trim().to_lowercase();

    let server = find_server(&domain)?;
    let mut fields = parse(&query(&server, &domain)?);
    log_success("Request Made.");

    // thin registries (like .com) point at the registrar for the full record
    if let Some(raw) = first_of(&fields, &["registrar whois server", "whois server"]) {
        let next = raw
            .trim()
            .trim_start_matches("whois://")
            .trim_end_matches('/')
            .to_lowercase();
        if !next.is_empty() && next != server.to_lowercase() {
            match query(&next, &domain) {
                // registrar data overrides the registry's thin data key by key
                Ok(text) => fields.extend(parse(&text)),
                Err(e) => log_warn(&format!("referral to {next} failed: {e}")),
            }
        }
    }

    if first_of(&fields, &["domain name", "domain"]).is_none() {
        return Err(WhoisError::NoData);
    }

    let date = |keys: &[&str]| first_of(&fields, keys).map(|s| format_date(&s));
    let first_token = |s: &str| s.split_whitespace().next().unwrap_or("").to_string();

    Ok(WhoisInfo {
        domain_name: first_of(&fields, &["domain name", "domain"]).map(|s| s.to_lowercase()),
        registrar: first_of(&fields, &["registrar"]),
        creation_date: date(&["creation date", "created", "created on", "registered on"]),
        expiration_date: date(&[
            "registry expiry date",
            "registrar registration expiration date",
            "expiry date",
            "expiration date",
            "paid-till",
        ]),
        updated_date: date(&["updated date", "last updated", "last-modified", "modified"]),
        name_servers: all_of(&fields, &["name server", "nserver", "nameserver"], |s| {
            first_token(s).to_lowercase() // drops glue IPs after the hostname
        }),
        // status lines look like "clientTransferProhibited https://icann.org/..." -> keep the code only
        status: all_of(&fields, &["domain status", "status"], |s| first_token(s)),
        country: first_of(&fields, &["registrant country", "country"]),
        org: first_of(&fields, &["registrant organization", "org", "organization"]),
    })
}

// ---------- output ----------
fn show(label: &str, value: &Option<String>) {
    println!("{label:<16} {}", value.as_deref().unwrap_or("-"));
}

fn show_list(label: &str, values: &[String]) {
    if values.is_empty() {
        println!("{label:<16} -");
    } else {
        println!("{label:<16} {}", values.join(", "));
    }
}

/// Call this from anywhere: `run("example.com");`
pub fn get_domain(domain: &str) {
    match whois_lookup(domain) {
        Ok(info) => {
            show("domain_name", &info.domain_name);
            show("registrar", &info.registrar);
            show("creation_date", &info.creation_date);
            show("expiration_date", &info.expiration_date);
            show("updated_date", &info.updated_date);
            show_list("name_servers", &info.name_servers);
            show_list("status", &info.status);
            show("country", &info.country);
            show("org", &info.org);
        }
        Err(WhoisError::NoData) => log_warn("No WHOIS data found for this domain"),
        Err(e) => log_warn(&e.to_string()),
    }
}
