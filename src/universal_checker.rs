use crate::ui::log;

pub fn check(){
    if cfg!(target_os = "linux"){
        // Linux section to check for certain programs.

        if which::which("nmcli").is_ok(){
            println!("{} found nmcli binary.", log("OK"));
        } else {
            println!("{} nmcli binary does not exist.", log("WARN"))
        }
    }
    println!();
}