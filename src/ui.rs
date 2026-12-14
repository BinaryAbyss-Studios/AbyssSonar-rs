/*
This Program / Module File Contains ui utilites and Menus. to change any ui elements , which contain the elemts its inside
the assets folder.


PUBLIC MODULE FILE.
*/
use std::process::Command;
use std::io::{self, Write};

pub fn clear_screen() {
    if cfg!(target_os = "windows") {
        Command::new("cmd").args(["/C", "cls"]).status().unwrap();
    } else {
        Command::new("clear").status().unwrap();
    }
}

pub fn log(content: &str)-> String{
    return format!("[1;31m[ {} ][0m", content).to_string();
}
pub fn default_welcome(){
    let banner = include_str!("assets/banner.txt").replace('\r', "");
    let menu = include_str!("assets/menu.txt").replace('\r', "");

    println!("{banner}\x1b[0m");
    println!("{menu}\x1b[0m");
}

pub fn more_options(){
    let options = "[1] View github repo, [2] View Studios Website, [3] Return.";
    let mut option_state: bool = false;
    println!("{}", options);
    while option_state == false{
        print!("+options~# ");
        io::stdout().flush().expect("Failed to flush.");
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read");
        let input = input.trim();
        match input{
            "1" => println!("Website: https://github.com/BinaryAbyss-Studios/NetVitals-rs"),
            "2" => println!("Website: https://lobby.binaryabyssstudios.workers.dev/"),
            "3" => {
                println!("Returning..");
                option_state = true;
            }
            _ => println!("Invalid input.")
        }
    }
}