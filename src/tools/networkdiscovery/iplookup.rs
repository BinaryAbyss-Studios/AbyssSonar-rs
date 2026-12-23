use::std::time::Duration;
use gethostname::gethostname;
use serde_json::Value;
use std::{net::IpAddr};
use crate::ui::log;

pub fn getdata(ip: &str){
    let gateway = format!("https://ipinfo.io/{ip}/json");
    let host = gethostname().to_string_lossy().to_string();
    let useragent = format!("AbyssSonar/{} ({host})", env!("CARGO_PKG_VERSION"));
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(5))
        .user_agent(useragent)
        .build()
        .expect("Failed to build client.");

    let resp = client
        .get(gateway)
        .header("Accept", "application/json")
        .send();
     if let Ok(_) = ip.parse::<IpAddr>() {

    } else{
        println!("{} Enter a valid ip", log("FAILED"));
        return;
    }
    match resp {
        Ok(r) =>{
            let status = r.status();
            match r.text() {
                Ok(body) => {
                    println!("{} Status: {status}\n{} Body: {body}", log("INFO"), log("INFO"));
                    let data: Value = serde_json::from_str(&body).unwrap();
                    let location = data.get("loc").and_then(|v| v.as_str()).unwrap_or("Unknown");
                    println!("{} Estimated geolocation: https://www.google.com/maps?q={:?} \n", log("INFO") , location);

                }
                Err(e) => println!("Failed to read body: {e}"),
            }
        },
        Err(e) => println!("Failed: {e}"),
    }
}       