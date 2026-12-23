use std::{io::{self, Write}, process::{Command, Stdio}};

use crate::ui::log;


fn run_command(command: &str, output: bool) -> bool {
    let mut parts = command.split_whitespace();
    let program = match parts.next() {
        Some(p) => p,
        None => {
            if output {
                println!("{} empty command", log("FAILED"));
            }
            return false;
        }
    };

    let mut cmd = Command::new(program);
    cmd.args(parts);

    // silent mode: hide the command's own stdout/stderr
    if !output {
        cmd.stdout(Stdio::null()).stderr(Stdio::null());
    }

    let success = match cmd.status() {
        Ok(status) => status.success(),
        Err(e) => {
            if output {
                println!("{} could not run `{}`: {}", log("FAILED"), program, e);
            }
            return false;
        }
    };

    if output {
        if success {
            println!("{} Command Executed!", log("OK"));
        } else {
            println!("{} failed to run command", log("FAILED"));
        }
    }

    success
}

fn get_ssid() -> String {
    let mut ssid = String::new();
    while ssid.is_empty(){
        print!("Enter a SSID for the hotspot~# ");
        io::stdout().flush().expect("Failed to flush");
        io::stdin().read_line(&mut ssid).expect("Failed to read line");
        ssid = ssid.trim().to_string();
        if ssid.is_empty(){
            println!("{} Cannot enter empty SSID, try again.", log("WARN"));
        }
    }
    return ssid;
}

fn get_password()-> String {
    let mut password = String::new();
    while password.is_empty(){
        print!("Enter a PASSWORD for the hotspot~# ");
        io::stdout().flush().expect("Failed to flush");
        io::stdin().read_line(&mut password).expect("Failed to read line");
        let tmppassword = password.trim().to_string();
        if tmppassword.len() < 8 || password.len() > 63 {
            println!("{} Password must be 8-63 characters.", log("FAILED"));
            return "".to_string();
        } else {
            password = password.trim().to_string();
        }
        if password.is_empty(){
            println!("{} Cannot enter empty PASSWORD, try again.", log("WARN"));
        }
    }
    return password;
} 

fn display_menu(ssid: &str, password: &str) -> String {
    return format!("[1] Start hotspot\n[2] Stop hotspot\n[3] Exit\n\n Current SSID: {}\n Current PASSWORD: {}\n", ssid, password).to_string();

}

// ——— Linux Based Systems ————————————

fn get_adapter() -> String {
    let mut adapter = String::new();
    let result = Command::new("ip").args(["-o", "link", "show"]).output().expect("Failed to run Command");
    let output = String::from_utf8_lossy(&result.stdout).to_string();
    println!("{}", String::from_utf8_lossy(&result.stdout));
    while adapter.is_empty()
    {
        print!("Enter a useable wifi adapter~# ");
        io::stdout().flush().expect("Failed to flush");
        io::stdin().read_line(&mut adapter).expect("Failed to read line");
        adapter = adapter.trim().to_string();
        if adapter.is_empty(){
            println!("{} Cannot enter empty adapter", log("WARN"));
        }
        let exists = output
            .split_whitespace()
            .any(|word| word.trim_end_matches(':') == adapter);

        if !exists{
            println!("{} adapter does not exist.\ntry again 'returned'.", log("FAILED"));
            return "".to_string();
        }
        
    }
    return adapter.to_string();
}

fn start_hotspot(adapter: &str, ssid: &str, password: &str){
    run_command("nmcli connection delete id Hotspot", false); // clear up the hotspot before so it doesnt effect any new hotspot opened.
    let command = format!("nmcli device wifi hotspot ifname {} ssid {} password {}", adapter, ssid, password);
    run_command(&command, true);
}

fn stop_hotspot(){
    run_command("nmcli connection down Hotspot", true);
}

// ——— Windows Systems ——————————

fn w_start_hotspot(ssid: &str, password: &str){
    let command = format!("netsh wlan set hostednetwork mode=allow ssid={ssid} key={password}");
    run_command(&command, true);
}

fn w_stop_hotspot(){
    run_command("netsh wlan stop hostednetwork", true);
}


// the main block of the code.

pub fn main(){
    if  cfg!(target_os = "linux"){
        if which::which("nmcli").is_ok(){
            // does nothing
        }
        else{
            println!("{} this tool require a binary called: nmcli", log("WARN"));
            return;
        }
    }
    let ssid_binding = get_ssid();
    let ssid = ssid_binding.as_str();
    
    let passord_binding = get_password();
    if passord_binding.is_empty(){
        return;
    }
    let password = passord_binding.as_str();

    let adapter_binding = get_adapter();
    if adapter_binding.is_empty(){
        return;
    }
    let adapter = &adapter_binding.as_str();
    println!("{}", display_menu(ssid, password));
    loop{
        print!("choose a option~# ");
        io::stdout().flush().expect("Failed to flush.");
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read line");
        let input = input.trim();
        match input {
            "" => println!("Cannot enter air"),
            "1" => {
                if cfg!(target_os = "windows"){
                    w_start_hotspot(ssid, password);
                } else{
                    start_hotspot(adapter, ssid, password);
                }
            },
            "2" => {
                if cfg!(target_os = "windows"){
                    w_stop_hotspot();
                } else{
                    stop_hotspot();
                }
            },
            "3" => {
                break;
            },
            _ => println!("invalid input"),
        }

    }
}