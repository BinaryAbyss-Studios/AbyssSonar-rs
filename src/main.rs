use std::io::{self, Write};
use std::sync::atomic::{Ordering};
use std::path::Path;

mod ui;
mod tools;
mod state;
mod universal_checker;

#[cfg(unix)]
fn is_root() -> bool {
    unsafe { libc::geteuid() == 0 }
}

#[cfg(windows)]
fn is_root() -> bool {
    is_elevated::is_elevated()
}
#[cfg(windows)]
pub fn enable_ansi() {
    use std::ffi::c_void;

    const STD_OUTPUT_HANDLE: u32 = -11i32 as u32;
    const ENABLE_VIRTUAL_TERMINAL_PROCESSING: u32 = 0x0004;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetStdHandle(n: u32) -> *mut c_void;
        fn GetConsoleMode(handle: *mut c_void, mode: *mut u32) -> i32;
        fn SetConsoleMode(handle: *mut c_void, mode: u32) -> i32;
    }

    unsafe {
        let handle = GetStdHandle(STD_OUTPUT_HANDLE);
        let mut mode = 0u32;
        if GetConsoleMode(handle, &mut mode) != 0 {
            SetConsoleMode(handle, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING);
        }
    }
}

#[cfg(not(windows))]
pub fn enable_ansi() {}

fn main() {
    ctrlc::set_handler(|| {
        if state::IN_TOOL.load(Ordering::SeqCst) {
            state::STOP.store(true, Ordering::SeqCst);   // a tool is running: tell it to stop
        } else {
            println!("\n{} {}", ui::log("INFO") ,"KeyboardInterrupt!");              // at the menu: really exit
            std::process::exit(0);
        }
    })
    .expect("Failed to set Ctrl+C handler");
    enable_ansi();
    ui::clear_screen();
    universal_checker::check();
    ui::default_welcome();
    loop{
        print!("CommandLine~$ ");
        io::stdout().flush().expect("Failed to flush.");
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read.");
        let input = input.trim().to_lowercase();

        match input.as_str(){
            "" => println!("{} {}", ui::log("INFO") ,"Cannot enter air."),
            "1" => {
                print!("IP~# ");
                io::stdout().flush().expect("Failed to flush");
                let mut ip = String::new();
                io::stdin().read_line(&mut ip).expect("Failed to read");
                let ip = ip.trim();
                if !ip.is_empty(){
                    tools::networkdiscovery::iplookup::getdata(ip);
                } else {
                    println!("{} {}", ui::log("INFO") ,"Cannot enter air.")
                }
            }
            "2" => {
                print!("URL(e.g , github.com)~# ");
                io::stdout().flush().expect("Failed to flush");
                let mut domain = String::new();
                io::stdin().read_line(&mut domain).expect("Failed to read");
                let domain = domain.trim();
                if !domain.is_empty(){
                    let resolved_domain = tools::networkdiscovery::urllookup::resolve_domain(domain);
                    tools::networkdiscovery::iplookup::getdata(&resolved_domain.to_string());
                }
                else{
                    println!("{} {}", ui::log("INFO") ,"Cannot enter empty url.")
                }
            }
            "3" => {
                print!("ID~# ");
                io::stdout().flush().expect("Failed to flush");
                let mut id = String::new();
                io::stdin().read_line(&mut id).expect("Failed to read");
                let id = id.trim();
                if !id.is_empty(){
                    println!("for Authorization reasons , discord requires a bot token to Authorize.");
                    print!("TOKEN~# ");
                    io::stdout().flush().expect("Failed to flush");
                    let mut token = String::new();
                    io::stdin().read_line(&mut token).expect("Failed to read");
                    let token = token.trim();
                    if !token.is_empty(){
                        tools::networkdiscovery::discordidlookup::get_user(id, token);
                    }
                    else {
                        println!("{} {}", ui::log("INFO") ,"Cannot enter empty token.");
                    }
                } 
                else{
                    println!("{} {}", ui::log("INFO") ,"Cannot enter empty id.");
                }
            }
            "4" => {
                print!("DOMAIN/URL~# ");
                io::stdout().flush().expect("Failed to flush");
                let mut domain = String::new();
                io::stdin().read_line(&mut domain).expect("Failed to read");
                let domain = domain.trim();
                let domain = domain
                    .strip_prefix("https://")
                    .or_else(|| domain.strip_prefix("http://"))
                    .unwrap_or(domain);

                if !domain.is_empty(){
                    tools::networkdiscovery::whoislookup::get_domain(domain);
                }
                else{
                    println!("{} Cannot enter empty domain.", ui::log("INFO"));
                }
            }
            "5" => {
                print!("DOMAIN/URL~# ");
                io::stdout().flush().expect("Failed to flush");
                let mut domain = String::new();
                io::stdin().read_line(&mut domain).expect("Failed to read");
                let domain = domain.trim();
                let domain = domain
                    .strip_prefix("https://")
                    .or_else(|| domain.strip_prefix("http://"))
                    .unwrap_or(domain);

                if !domain.is_empty(){
                    print!("wordlist path/[enter for default built-in wordlist]~# ");
                    io::stdout().flush().expect("Failed to flush");
                    let mut path = String::new();
                    io::stdin().read_line(&mut path).expect("Failed to read");
                    let path = path.trim();

                    if !path.is_empty(){
                        match Path::new(path).try_exists(){
                            Ok(true) => {
                                println!("Found wordlist.");
                                tools::networkdiscovery::subdomainenumerator::load_domains(domain, path);
                            },
                            Ok(false) => println!("Dosen't Exist."),
                            Err(e) => println!("Could'nt check: {}", e),
                        }
                    }
                    else{
                        tools::networkdiscovery::subdomainenumerator::load_domains(domain, "");
                    }

                }
                else{
                    println!("{} {}", ui::log("INFO") ,"Cannot enter empty domain."); // the "{} {}", ui::log("INFO") are for the UI theme and log coloring.
                }
            }
            "6" => {
                if is_root() == false {
                    println!("{} {}", ui::log("WARN") ,"This tool need root privligies.");
                    continue;
                }
                println!("{} {}", ui::log("INFO") ,"Starting Sniffing.");
                tools::networkdiscovery::sniffer::view_packets();
            }
            "7" => {
                tools::networkdiscovery::port_sccanner::main();
            } 
            "8" => {
                tools::networkdiscovery::ip_intelligence::main();
            }
            "9" =>{
                print!("URL (e.g, https://github.com)~# ");
                io::stdout().flush().expect("Failed to flush");
                let mut url = String::new();
                io::stdin().read_line(&mut url).expect("Failed to read");
                let url = url.trim();

                if url.is_empty(){
                    println!("{} cannot enter emptu url", ui::log("WARN"));
                    continue;
                }
                if !url.contains("https://") && !url.contains("http://"){
                    println!("{} Url should contain http:// or https://", ui::log("WARN"));
                }
                tools::networkanalysis::httpresponseinspector::main(&url);
            }   
            "10" => {
                tools::networkutilities::passwordgenerator::main();
            }
            "11" => {
                tools::networkutilities::hotspot::main();
            }
            "12" => {
                print!("generate limits (e.g, 300)~# ");
                io::stdout().flush().expect("Failed to flush");
                let mut input = String::new();
                io::stdin().read_line(&mut input).expect("Failed to read line");
                let input = input.trim();

                if input.is_empty(){
                    println!("{} cannot enter empty limit", ui::log("WARN"));
                    continue;
                }

                if input.chars().any(|c| c.is_alphabetic()){
                    println!("{} enter a valid number", ui::log("FAILED"));
                    continue;
                }

                tools::networkutilities::randomipgenerator::generate(input.parse().expect("Failed to parse input."));
            }
            "quit" => {
                println!("{} {}", ui::log("INFO"),"Bye.");
                break;
            }
            "exit" => {
                println!("{} {}", ui::log("INFO"),"Bye.");
                break;
            }
            "menu" => {
                ui::default_welcome();
            }
            "+options" => {
                ui::more_options();
            }
                _ => println!("{} {}", ui::log("FAILED"),"Invalid Input."),
        }
    }
}