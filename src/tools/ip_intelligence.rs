/*this current osint tool aren't fully completed yet, this is the prototype or you can call it "Beta" */

use std::io::{self, Write};
use std::net::{IpAddr, SocketAddr, ToSocketAddrs};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;
use std::sync::{Mutex, mpsc};

use crate::tools::{subdomainenumerator};
use crate::tools::port_sccanner::is_open;
use crate::tools::iplookup::getdata;
use crate::tools::urllookup::resolve_domain;
use crate::tools::whoislookup::get_domain;
use crate::ui::log;

struct Target {
    domain: Option<String>,
    ip: IpAddr, 
}
fn get_input() -> Option<Target> {
    loop {
        print!("IP/DOMAIN/URL~# ");
        io::stdout().flush().expect("Failed to flush");

        let mut input = String::new();
        if io::stdin().read_line(&mut input).expect("Failed to read line") == 0 {
            return None;
        }

        let input = input.trim();
        let input = input
            .strip_prefix("https://")
            .or_else(|| input.strip_prefix("http://"))
            .unwrap_or(input);
        let input = input.split('/').next().unwrap_or(input);

        if input.is_empty() {
            println!("{} Cannot enter empty input", log("WARN"));
            continue;
        }

        // Typed an IP directly
        if let Ok(ip) = input.parse::<IpAddr>() {
            return Some(Target { domain: None, ip });
        }

        // Typed a domain: keep the name AND the resolved IP
        if input.chars().any(|c| c.is_alphabetic()) {
            if let Ok(ip) = resolve_domain(input).parse::<IpAddr>() {
                return Some(Target { domain: Some(input.to_string()), ip });
            }
            println!("{} Could not resolve {}", log("FAILED"), input);
            continue;
        }

        println!("{} Enter a valid ip or domain", log("FAILED"));
    }
}
 

fn convert_to_hostname(ip: &str) -> String {
    let reverse_ip = format!(
        "{}.in-addr.arpa",
        ip.split('.').rev().collect::<Vec<_>>().join(".")
    );

    let url = format!(
        "https://dns.google/resolve?name={}&type=PTR",
        reverse_ip
    );

    let response = match reqwest::blocking::get(url) {
        Ok(response) => response,
        Err(e) => {
            println!("HTTP request failed: {e}");
            return "Lookup failed".to_string();
        }
    };

    let data: serde_json::Value = match response.json() {
        Ok(data) => data,
        Err(e) => {
            println!("JSON parsing failed: {e}");
            return "Lookup failed".to_string();
        }
    };

    match data["Answer"][0]["data"].as_str() {
        Some(hostname) => hostname.to_string(),
        None => "No hostname found".to_string(),
    }
}

fn lookup_with_timeout(host: String, timeout: Duration) -> Option<IpAddr> {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let result = (host.as_str(), 0)
            .to_socket_addrs()
            .ok()
            .and_then(|mut addrs| addrs.find(|a| a.is_ipv4()))
            .map(|a| a.ip());
        let _ = tx.send(result);
    });

    rx.recv_timeout(timeout).ok().flatten()
}

fn check_subdomains(target_domain: &str, subdomain_list: &[&str]) {
    let total_subs = subdomain_list.len();
    let bar_length = 20;
    let mut discovered: Vec<String> = Vec::new();

    println!("\n{} Starting scan on: {}", log("INFO") , target_domain);
    println!("{} Scanning {} subdomains...\n", log("OK"),total_subs);

    for (i, sub) in subdomain_list.iter().enumerate() {
        let index = i + 1; // like enumerate(start=1)
        let full_url = format!("{}.{}", sub, target_domain);

        // 1. Progress percentage and bar width
        let percent = index * 100 / total_subs;
        let filled = bar_length * index / total_subs;
        let bar = "#".repeat(filled) + &"-".repeat(bar_length - filled);

        // 2. Draw the bar on the same line
        print!("\rProgress: |{}| {}% ({}/{})", bar, percent, index, total_subs);
        io::stdout().flush().unwrap();

        // 3. DNS lookup (Rust's version of socket.gethostbyname)
        if let Some(ip) = lookup_with_timeout(full_url.clone(), Duration::from_secs(3)) {
            print!("\r\x1b[2K");
            println!("{} Found: {} -> {}", log("INFO") , full_url, ip);
            discovered.push(format!("{} -> {}", full_url, ip));
        }
    }

    println!(
        "\n\n{} Scan complete! Found {} active subdomains.", log("OK"),
        discovered.len()
    );
}

const THREADS: usize = 500;

fn draw_bar(done: usize, total: usize) {
    let bar_length = 50;
    let percent = done * 100 / total;
    let filled = bar_length * done / total;
    let bar = "#".repeat(filled) + &"-".repeat(bar_length - filled);
    print!("\rProgress: |{}| {}% ({}/{})", bar, percent, done, total);
    io::stdout().flush().unwrap();
}

fn portscan(ip: IpAddr) {
    let total = 65535;
    println!("{} starting port scanning", log("INFO"));

    let next_port = AtomicUsize::new(1); // next port a worker should grab
    let done = AtomicUsize::new(0);      // how many ports finished
    let open_ports: Mutex<Vec<u16>> = Mutex::new(Vec::new());

    thread::scope(|s| {
        // Workers: each one keeps grabbing the next port until none are left
        for _ in 0..THREADS.min(total) {
            s.spawn(|| loop {
                let port = next_port.fetch_add(1, Ordering::Relaxed);
                if port > total {
                    break;
                }
                if is_open(SocketAddr::new(ip, port as u16)) {
                    open_ports.lock().unwrap().push(port as u16);
                }
                done.fetch_add(1, Ordering::Relaxed);
            });
        }

        // Main thread: redraw the progress bar while workers run
        loop {
            let d = done.load(Ordering::Relaxed);
            draw_bar(d, total);
            if d >= total {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }
    });
    println!();

    let mut open_ports = open_ports.into_inner().unwrap();
    open_ports.sort();

    if open_ports.is_empty() {
        println!("{} no open ports found on {}", log("INFO"), ip);
    } else {
        for port in &open_ports {
            println!("{} port {} is open", log("INFO"), port);
        }
    }
}

pub fn main() {
    let Some(target) = get_input() else {
        println!("{} No input", log("WARN"));
        return;
    };

    println!("{} Starting to Analyze", log("LOADING"));

    let hostname = convert_to_hostname(&target.ip.to_string());

    match &target.domain {
        Some(domain) => println!("{} {} -> {} ({})", log("INFO"), domain, target.ip, hostname),
        None => println!("{} {} -> {}", log("INFO"), target.ip, hostname),
    }

    if let Some(domain) = &target.domain{
        check_subdomains(domain, subdomainenumerator::DEFAULT_DOMAINS);
        get_domain(domain.as_str());
    }
    getdata(&target.ip.to_string());
    portscan(target.ip);
}