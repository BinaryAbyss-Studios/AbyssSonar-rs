use pcap::{Capture, Device};
use std::sync::atomic::{Ordering};
use etherparse::{NetSlice, SlicedPacket, TransportSlice};
use crate::state::{IN_TOOL, STOP};

fn describe(data: &[u8]) -> Option<String> {
    let parsed = SlicedPacket::from_ethernet(data).ok()?;

    // Where it came from / where it's going (IP level)
    let (src, dst) = match parsed.net? {
        NetSlice::Ipv4(ip) => {
            let h = ip.header();
            (h.source_addr().to_string(), h.destination_addr().to_string())
        }
        NetSlice::Ipv6(ip) => {
            let h = ip.header();
            (h.source_addr().to_string(), h.destination_addr().to_string())
        }
        _ => return None,
    };

    // Protocol and ports (transport level)
    let (proto, ports) = match parsed.transport {
        Some(TransportSlice::Tcp(t)) => ("TCP", format!(":{} -> :{}", t.source_port(), t.destination_port())),
        Some(TransportSlice::Udp(u)) => ("UDP", format!(":{} -> :{}", u.source_port(), u.destination_port())),
        Some(TransportSlice::Icmpv4(_)) | Some(TransportSlice::Icmpv6(_)) => ("ICMP", String::new()),
        _ => ("OTHER", String::new()),
    };

    Some(format!("{proto:<5} {src} -> {dst} {ports}"))
}


pub fn view_packets() {
    STOP.store(false, Ordering::SeqCst);
    IN_TOOL.store(true, Ordering::SeqCst);
    
    let dev = Device::lookup().unwrap().expect("no device found");
    let mut cap = Capture::from_device(dev)
        .unwrap()
        .promisc(true)
        .snaplen(65535)
        .timeout(500)
        .open()
        .unwrap();

    while !STOP.load(Ordering::SeqCst) 
    {
        match cap.next_packet() {
            Ok(packet) => {
                if let Some(line) = describe(packet.data) {
                    println!("{line}");
                }
            },
            Err(badpacket) => println!("{}", badpacket),
        }
    }
    IN_TOOL.store(false, Ordering::SeqCst);
    println!("\x1b[0m\nStopped.");
}