use crate::state::{IN_TOOL, STOP};
use crate::ui::log;
use etherparse::{NetSlice, SlicedPacket, TransportSlice};
use std::sync::atomic::Ordering;
use std::fs;
use std::io::Write;
const PATH: &str = "capture.txt";

/// Turn a parsed packet into one printable line.
fn summarize(parsed: SlicedPacket<'_>) -> Option<String> {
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
        Some(TransportSlice::Tcp(t)) => (
            "TCP",
            format!(":{} -> :{}", t.source_port(), t.destination_port()),
        ),
        Some(TransportSlice::Udp(u)) => (
            "UDP",
            format!(":{} -> :{}", u.source_port(), u.destination_port()),
        ),
        Some(TransportSlice::Icmpv4(_)) | Some(TransportSlice::Icmpv6(_)) => {
            ("ICMP", String::new())
        }
        _ => ("OTHER", String::new()),
    };

    Some(format!("{proto:<5} {src} -> {dst} {ports}"))
}

/// Linux and macOS hand us full Ethernet frames.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn describe_ethernet(data: &[u8]) -> Option<String> {
    summarize(SlicedPacket::from_ethernet(data).ok()?)
}

/// Windows raw sockets hand us packets that start at the IP header.
#[cfg(windows)]
fn describe_ip(data: &[u8]) -> Option<String> {
    summarize(SlicedPacket::from_ip(data).ok()?)
}

// ---------------------------------------------------------------------------
// Linux: AF_PACKET raw socket (built into the kernel, no libpcap needed)
// Needs root
// ---------------------------------------------------------------------------
#[cfg(target_os = "linux")]
fn capture() -> Result<(), String> {
    use std::io::{self, ErrorKind};

    unsafe {
        use std::fs::OpenOptions;


        let proto = (libc::ETH_P_ALL as u16).to_be() as libc::c_int;
        let fd = libc::socket(libc::AF_PACKET, libc::SOCK_RAW, proto);
        if fd < 0 {
            return Err(format!(
                "Could not open a raw socket: {}\nRun the sniffer as root (sudo).",
                io::Error::last_os_error()
            ));
        }

        // Wake up every 500 ms so Ctrl+C (STOP) is noticed.
        let tv = libc::timeval {
            tv_sec: 0,
            tv_usec: 500_000,
        };
        libc::setsockopt(
            fd,
            libc::SOL_SOCKET,
            libc::SO_RCVTIMEO,
            &tv as *const libc::timeval as *const libc::c_void,
            std::mem::size_of::<libc::timeval>() as libc::socklen_t,
        );

        if !fs::exists(PATH).unwrap(){
            let _ = fs::File::create(PATH);
            println!("{} capture.txt has been created", log("INFO"))
        }
        let mut file = OpenOptions::new()
                    .append(true)
                    .create(true)
                    .open(PATH)
                    .unwrap();
        file.write_all("NEW CAPTURE RECORD---\n".as_bytes()).unwrap();
        let mut buf = vec![0u8; 65535];
        while !STOP.load(Ordering::SeqCst) {
            let n = libc::recv(fd, buf.as_mut_ptr() as *mut libc::c_void, buf.len(), 0);
            if n < 0 {
                let err = io::Error::last_os_error();
                match err.kind() {
                    ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted => {
                        continue
                    }
                    _ => {
                        libc::close(fd);
                        return Err(format!("{} Capture failed: {err}", log("FAILED")));
                    }
                }
            }
            if let Some(line) = describe_ethernet(&buf[..n as usize]) {
                println!("{line}");
                let formatted_line = format!("{} \n", line);
                file.write_all(formatted_line.as_bytes()).unwrap();
            }
        }
        libc::close(fd);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Windows: raw IPv4 socket + SIO_RCVALL (built into Windows, no Npcap needed)
// Needs an Administrator terminal. IPv4 only, on the main network adapter.
// ---------------------------------------------------------------------------
#[cfg(windows)]
#[link(name = "ws2_32")]
unsafe extern "system" {
    fn WSAIoctl(
        s: usize,
        dw_io_control_code: u32,
        lpv_in_buffer: *mut std::ffi::c_void,
        cb_in_buffer: u32,
        lpv_out_buffer: *mut std::ffi::c_void,
        cb_out_buffer: u32,
        lpcb_bytes_returned: *mut u32,
        lp_overlapped: *mut std::ffi::c_void,
        lp_completion_routine: *mut std::ffi::c_void,
    ) -> i32;
}

#[cfg(windows)]
fn capture() -> Result<(), String> {
    use socket2::{Domain, Protocol, SockAddr, Socket, Type};
    use std::io::ErrorKind;
    use std::mem::MaybeUninit;
    use std::net::{IpAddr, SocketAddrV4, UdpSocket};
    use std::os::windows::io::AsRawSocket;
    use std::ptr::null_mut;
    use std::time::Duration;

    const SIO_RCVALL: u32 = 0x9800_0001;
    const RCVALL_ON: u32 = 1;

    // Find the IPv4 address of the adapter we use to reach the internet.
    // (A UDP "connect" sends nothing, it only picks the route.)
    let local_ip = {
        let probe = UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
        probe
            .connect("8.8.8.8:80")
            .map_err(|_| format!("{} No active IPv4 network connection found.", log("WARN")))?;
        match probe.local_addr().map_err(|e| e.to_string())?.ip() {
            IpAddr::V4(ip) => ip,
            _ => return Err(format!("{} No IPv4 address found on the main adapter.", log("FAILED"))),
        }
    };

    let sock = Socket::new(Domain::IPV4, Type::RAW, Some(Protocol::from(0)))
        .map_err(|e| format!("{} Could not open a raw socket: {e}\n{} Run this in an Administrator terminal.", log("FAILED"), log("INFO")))?;
    sock.bind(&SockAddr::from(SocketAddrV4::new(local_ip, 0)))
        .map_err(|e| format!("Could not bind to {local_ip}: {e}"))?;
    sock.set_read_timeout(Some(Duration::from_millis(500)))
        .map_err(|e| e.to_string())?;

    // Switch the socket to "receive everything".
    let mut flag: u32 = RCVALL_ON;
    let mut returned: u32 = 0;
    let rc = unsafe {
        WSAIoctl(
            sock.as_raw_socket() as usize,
            SIO_RCVALL,
            &mut flag as *mut u32 as *mut std::ffi::c_void,
            std::mem::size_of::<u32>() as u32,
            null_mut(),
            0,
            &mut returned,
            null_mut(),
            null_mut(),
        )
    };
    if rc != 0 {
        return Err(format!(
            "{} Could not enable packet capture: {}\n{} Run this in an Administrator terminal.",
            log("FAILED"),
            std::io::Error::last_os_error(),
            log("INFO"),
        ));
    }

    let mut buf = vec![MaybeUninit::<u8>::uninit(); 65535];
    while !STOP.load(Ordering::SeqCst) {
        match sock.recv(&mut buf) {
            Ok(n) => {
                let data = unsafe { std::slice::from_raw_parts(buf.as_ptr() as *const u8, n) };
                if let Some(line) = describe_ip(data) {
                    println!("{line}");
                }
            }
            Err(e)
                if matches!(
                    e.kind(),
                    ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted
                ) =>
            {
                continue
            }
            Err(e) => return Err(format!("{} Capture failed: {e}", log("FAILED"))),
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// macOS: libpcap ships with the OS, so keep using the pcap crate there.
// ---------------------------------------------------------------------------
#[cfg(target_os = "macos")]
fn capture() -> Result<(), String> {
    use pcap::{Capture, Device};

    let dev = Device::lookup()
        .map_err(|e| e.to_string())?
        .ok_or("No network device found.")?;
    let mut cap = Capture::from_device(dev)
        .map_err(|e| e.to_string())?
        .promisc(true)
        .snaplen(65535)
        .timeout(500)
        .open()
        .map_err(|e| format!("{} Could not start capture: {e}\nRun with sudo.", log("FAILED")))?;

    while !STOP.load(Ordering::SeqCst) {
        match cap.next_packet() {
            Ok(packet) => {
                if let Some(line) = describe_ethernet(packet.data) {
                    println!("{line}");
                }
            }
            Err(pcap::Error::TimeoutExpired) => continue,
            Err(e) => return Err(format!("Capture failed: {e}")),
        }
    }
    Ok(())
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn capture() -> Result<(), String> {
    Err("The sniffer is not supported on this operating system.".to_string())
}

pub fn view_packets() {
    STOP.store(false, Ordering::SeqCst);
    IN_TOOL.store(true, Ordering::SeqCst);

    if let Err(e) = capture() {
        println!("\x1b[31m{e}\x1b[0m");
    }

    IN_TOOL.store(false, Ordering::SeqCst);
    println!("\x1b[0m\nStopped.");
}