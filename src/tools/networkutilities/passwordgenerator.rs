use std::fs::File;
use std::io::{self, BufWriter, Write};
use crate::ui::log;
// ---------- CONFIG (defaults; all editable from the menu) ----------
struct Config {
    output_path: String,
    prefixes: Vec<String>,
    symbols_after_prefix: Vec<String>,
    digit_length: u32,
    trailing_symbols: Vec<String>,
    additional_separators: Vec<String>,
    max_allowed_combinations: u64,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            output_path: "Genarated_Password.txt".to_string(),
            prefixes: vec!["Example".to_string()],
            symbols_after_prefix: vec!["@", "#", "$", "!"]
                .into_iter()
                .map(String::from)
                .collect(),
            digit_length: 4,
            trailing_symbols: vec!["".to_string(), "!".to_string()],
            additional_separators: vec!["".to_string()],
            max_allowed_combinations: 5_000_000,
        }
    }
}

fn prompt(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().ok();
    let mut s = String::new();
    if io::stdin().read_line(&mut s).is_err() {
        return String::new();
    }
    s.trim_end_matches(['\n', '\r']).to_string()
}

fn strip_spaces(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

fn estimate_total(cfg: &Config) -> u64 {
    let range_count = 10u64.pow(cfg.digit_length);
    (cfg.prefixes.len() as u64)
        * (cfg.symbols_after_prefix.len() as u64)
        * range_count
        * (cfg.trailing_symbols.len() as u64)
        * (cfg.additional_separators.len() as u64)
}

fn menu_text(cfg: &Config) -> String {
    format!(
        "\n[1] Change Prefix {:?}\n[2] Change Symbols {:?}\n[3] Change Digit Length (Default = 4) {}\n[4] Change Max Allowed Combinations (Default = 5M [5_000_000]) {}\n[5] Change Output Path + File Name ({})\n\n     [6] Exit Program\n\n[00] Start Generating   [menu] for printing menu\n",
        cfg.prefixes, cfg.symbols_after_prefix, cfg.digit_length, cfg.max_allowed_combinations, cfg.output_path
    )
}

fn password_generator_main(cfg: &Config) {
    let range_count = 10u64.pow(cfg.digit_length);
    let total = estimate_total(cfg);

    println!("Estimated combinations: {}", total);
    if total > cfg.max_allowed_combinations {
        println!("{} : estimated combination count exceeds safety cap.", log("FAILED"));
        println!("Either narrow your charset/length or increase max_allowed_combinations.");
        return;
    }

    let exists = std::path::Path::new(&cfg.output_path).exists();
    if exists {
        println!("Overwriting existing file: {}", cfg.output_path);
    } else {
        println!("Creating file: {}", cfg.output_path);
    }

    let file = match File::create(&cfg.output_path) {
        Ok(f) => f,
        Err(e) => {
            println!("[-] Failed to create output file: {}", e);
            return;
        }
    };
    let mut writer = BufWriter::new(file);
    let mut written: u64 = 0;

    for prefix in &cfg.prefixes {
        for sep in &cfg.additional_separators {
            for sym in &cfg.symbols_after_prefix {
                for num in 0..range_count {
                    let num_str = format!("{:0width$}", num, width = cfg.digit_length as usize);
                    for trail in &cfg.trailing_symbols {
                        if let Err(e) = writeln!(writer, "{}{}{}{}{}", prefix, sep, sym, num_str, trail) {
                            println!("{} Write error: {}", log("FAILED"), e);
                            return;
                        }
                        written += 1;
                    }
                }
            }
        }
    }

    if let Err(e) = writer.flush() {
        println!("{} Flush error: {}", log("FAILED"), e);
        return;
    }

    println!("Done. File written: {}", cfg.output_path);
    println!("Final count written: {}", written);
}

fn handle_prefix(cfg: &mut Config) {
    println!("Available Prefixes: {}", cfg.prefixes.len());
    if cfg.prefixes.is_empty() {
        println!("No Current Prefixes to Display");
    } else {
        println!("Prefixes: {:?}", cfg.prefixes);
    }
    println!("[1] Change prefix, [2] Add Prefix, [3] Remove Prefix, [4] Return");

    loop {
        let choice = prompt("Enter Options~$ ");
        match choice.as_str() {
            "1" => {
                let change = strip_spaces(&prompt("Enter a prefix to Change~# "));
                let replacement = strip_spaces(&prompt("Enter a Replacement Prefix~# "));
                match cfg.prefixes.iter().position(|p| p == &change) {
                    None => {
                        println!("The Prefix: {} Doesn't Exist to Replace", change);
                        return;
                    }
                    Some(idx) => {
                        cfg.prefixes.remove(idx);
                        println!("{} {} Has Been Removed.",log("OK"), change);
                        cfg.prefixes.push(replacement.clone());
                        println!("{} {} Has Been Added.",log("OK"), replacement);
                        return;
                    }
                }
            }
            "2" => {
                let add = strip_spaces(&prompt("Enter a Prefix to add~$ "));
                if add.is_empty() {
                    println!("{} Please Enter a valid Prefix to Add.", log("FAILED"));
                } else {
                    cfg.prefixes.push(add.clone());
                    println!("{} Prefix Has been Added: {}",log("FAILED"), add);
                }
            }
            "3" => {
                let rem = strip_spaces(&prompt("Enter a Prefix to Remove~# "));
                if rem.is_empty() {
                    println!("{} Please Enter a valid Prefix to Remove.",log("FAILED"));
                } else if let Some(idx) = cfg.prefixes.iter().position(|p| p == &rem) {
                    cfg.prefixes.remove(idx);
                    println!("{}  {} Has Been Removed.", log("OK"), rem);
                } else {
                    println!("{} Prefix not found.", log("FAILED"));
                }
            }
            "4" => return,
            _ => println!("{} Invalid Option.",log("FAILED")),
        }
    }
}

fn handle_symbols(cfg: &mut Config) {
    println!("Available symbols: {}", cfg.symbols_after_prefix.len());
    if cfg.symbols_after_prefix.is_empty() {
        println!("No Current symbols to Display");
    } else {
        println!("Symbols: {:?}", cfg.symbols_after_prefix);
    }
    println!("[1] Change symbol, [2] Add symbol, [3] Remove symbol, [4] Return");

    loop {
        let choice = prompt("Enter Options~# ");
        match choice.as_str() {
            "1" => {
                let change = strip_spaces(&prompt("Enter a symbol to Change~# "));
                let replacement = strip_spaces(&prompt("Enter a Replacement symbol~# "));
                match cfg.symbols_after_prefix.iter().position(|s| s == &change) {
                    None => {
                        println!("The Symbol: {} Doesn't Exist to Replace", change);
                        return;
                    }
                    Some(idx) => {
                        cfg.symbols_after_prefix.remove(idx);
                        println!("{} {} Has Been Removed.",log("OK"), change);
                        cfg.symbols_after_prefix.push(replacement.clone());
                        println!("{} {} Has Been Added.",log("OK"), replacement);
                        return;
                    }
                }
            }
            "2" => {
                let add = strip_spaces(&prompt("Enter a Symbol to add~# "));
                if add.is_empty() {
                    println!("{} Please Enter a valid Symbol to Add.", log("FAILED"));
                } else {
                    cfg.symbols_after_prefix.push(add.clone());
                    println!("{} Symbol has been Added: {}",log("OK"), add);
                }
            }
            "3" => {
                let rem = strip_spaces(&prompt("Enter a Symbol to Remove~# "));
                if rem.is_empty() {
                    println!("{} Please Enter a valid Symbol to Remove.", log("FAILED"));
                } else if let Some(idx) = cfg.symbols_after_prefix.iter().position(|s| s == &rem) {
                    cfg.symbols_after_prefix.remove(idx);
                    println!("{} {} Has Been Removed.", log("OK"), rem);
                } else {
                    println!("{} Symbol not found." , log("FAILED"));
                }
            }
            "4" => return,
            _ => println!("{} Invalid Option.", log("FAILED")),
        }
    }
}

fn handle_digit_length(cfg: &mut Config) {
    println!("Current Digit Length: {}", cfg.digit_length);
    let input = prompt("Enter a new Digit Length: ");
    match input.trim().parse::<u32>() {
        Ok(n) if n > 0 && n <= 18 => {
            cfg.digit_length = n;
            println!("{} Task Finished Successfully.", log("OK"));
        }
        _ => println!("{} Invalid digit length (must be a positive integer, max 18).", log("FAILED")),
    }
    println!("{}", menu_text(cfg));
}

fn handle_max_allowed_combinations(cfg: &mut Config) {
    println!("Current Max Allowed Combinations: {}", cfg.max_allowed_combinations);
    let input = prompt("Enter new Max Allowed Combinations: ");
    let cleaned: String = input.chars().filter(|c| !c.is_whitespace() && *c != '_').collect();
    match cleaned.parse::<u64>() {
        Ok(n) => {
            cfg.max_allowed_combinations = n;
            println!("{} Task Finished Successfully.", log("OK"));
        }
        _ => println!("{} Invalid number.", log("FAILED")),
    }
    println!("{}", menu_text(cfg));
}

fn handle_output_file(cfg: &mut Config) {
    println!("Current File Name/Path: {}", cfg.output_path);
    println!("[1] Change File Name, [2] Change Path");
    loop {
        let choice = prompt("Enter a Choice~# ");
        match choice.as_str() {
            "1" => {
                let name = prompt("Enter a new File Output Name: ")
                    .replace(' ', "_")
                    .replace('/', "")
                    .replace('\\', "");
                if name.is_empty() {
                    println!("{} Please Enter a valid input", log("FAILED"));
                } else {
                    cfg.output_path = name.clone();
                    println!("{} Task Finished successfully.", log("OK"));
                    println!("{} New Name: {}", log("Ok"), cfg.output_path);
                    println!("{}", menu_text(cfg));
                    return;
                }
            }
            "2" => {
                let new_path = strip_spaces(&prompt("Enter a New File Output Path: "));
                let current = cfg.output_path.clone();
                cfg.output_path = format!("{}{}", new_path, current);
                println!("{} Task Finished successfully.", log("OK"));
                println!("{} New Path: {}", log("OK"), cfg.output_path);
                println!("{}", menu_text(cfg));
                return;
            }
            _ => println!("{} Invalid Option.", log("FAILED")),
        }
    }
}

pub fn main() {
    let mut cfg = Config::default();
    println!("{}", menu_text(&cfg));

    loop {
        let choice = prompt("Password Generator~# ");
        match choice.as_str() {
            "1" => handle_prefix(&mut cfg),
            "2" => handle_symbols(&mut cfg),
            "3" => handle_digit_length(&mut cfg),
            "4" => handle_max_allowed_combinations(&mut cfg),
            "5" => handle_output_file(&mut cfg),
            "6" => return,
            "00" => password_generator_main(&cfg),
            "menu" | "Menu" | "MENU" => println!("{}", menu_text(&cfg)),
            _ => println!("[-] Invalid User Input."),
        }
    }
}