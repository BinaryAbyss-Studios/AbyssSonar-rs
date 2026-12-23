use std::net::{ToSocketAddrs, IpAddr};

pub fn resolve_domain(domain: &str) -> String {
    let addresses: Vec<_> = match (domain, 80).to_socket_addrs() {
        Ok(addresses) => addresses.collect(),
        Err(_) => return String::new(),
    };

    println!("found {} addresses", addresses.len());

    if addresses.len() == 0{
        println!("no addresses found for this domain!.");
        return String::new();
    }
    for address in &addresses {
        if let IpAddr::V4(ipv4) = address.ip() {
            println!("IPV4: {ipv4}");
            return ipv4.to_string();
        }
    }

    String::new()
} 