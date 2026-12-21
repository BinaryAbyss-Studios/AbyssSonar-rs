use std::io::{self, Write};
use std::net::{IpAddr, SocketAddr, TcpStream};
use std::time::Duration;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;

use crate::ui::log;

const TIMEOUT_MS: u64 = 500;

pub fn is_open(addr: SocketAddr) -> bool {
    TcpStream::connect_timeout(&addr, Duration::from_millis(TIMEOUT_MS)).is_ok()
}

fn get_ip() -> IpAddr {
    loop {
        print!("Enter IpAddress~# ");
        io::stdout().flush().expect("Failed to flush");

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read line");
        let input = input.trim();

        if input.is_empty() {
            println!("{} Cannot enter empty ip address", log("WARN"));
            continue;
        }

        match input.parse::<IpAddr>() {
            Ok(ip) => return ip,
            Err(_) => println!("{} enter a valid ip address.", log("FAILED")),
        }
    }
}

fn get_ports_to_scan() -> u16 {
    loop {
        print!("How many ports do you wish to scan (1-65535) [press enter to scan all]~# ");
        io::stdout().flush().expect("Failed to flush");

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read line");
        let input = input.trim();

        if input.is_empty() {
            return 65535;
        }

        match input.parse::<u16>() {
            Ok(n) if n >= 1 => return n,
            _ => println!("{} enter a number between 1 and 65535.", log("FAILED")),
        }
    }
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

pub fn main() {
    let ip = get_ip();
    let total = get_ports_to_scan() as usize;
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