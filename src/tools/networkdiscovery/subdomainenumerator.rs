use std::fs;
use std::io::{self, Write};
use std::net::{IpAddr, ToSocketAddrs};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use crate::ui::log;

// defaullt domains for the search.
pub const DEFAULT_DOMAINS: &[&str] = &["www", "mail", "remote", "blog", "webmail", "server", "ns1", "ns2", 
    "smtp", "vpn", "secure", "test", "dev", "api", "admin", "shop", 
    "cloud", "app", "staging", "ftp", "portal", "mysql", "m", "support", 
    "beta", "hosting", "vps", "email", "status", "cdn", "crm", "static", 
    "demo", "alpha", "git", "gitlab", "jira", "wiki", "docs", "forum", 
    "help", "analytics", "tools", "panel", "panel-admin", "manage", "manager", 
    "dashboard", "login", "signin", "auth", "oauth", "sso", "register", 
    "signup", "account", "accounts", "user", "users", "profile", "payment", 
    "billing", "invoice", "store", "cart", "checkout", "market", 
    "internal", "intranet", "corp", "office", "hr", "payroll", "staff", 
    "employee", "work", "local", "localhost", "db", "database", "sql", 
    "phpmyadmin", "backup", "backups", "archive", "storage", "files", 
    "download", "downloads", "media", "images", "img", "video", "assets", 
    "public", "private", "hidden", "secret"
];

pub fn load_domains(domain: &str, wordlist: &str) {
    if !wordlist.is_empty(){
        let contents = match fs::read_to_string(wordlist) {
            Ok(c) => c,
            Err(e) => {
                println!("{} Could not read wordlist '{}': {}", log("INFO") , wordlist, e);
                return;
            }
        };

        let subdomains: Vec<&str> = contents
            .lines()
            .map(|line| line.trim())
            .filter(|line| !line.is_empty())
            .collect();

        check_subdomains(domain, &subdomains);
    }
    else{
        check_subdomains(domain, DEFAULT_DOMAINS);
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

    // 4. Final summary
    println!(
        "\n\n{} Scan complete! Found {} active subdomains.", log("OK"),
        discovered.len()
    );
}