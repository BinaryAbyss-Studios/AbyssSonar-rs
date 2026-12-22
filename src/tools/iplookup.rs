use::std::time::Duration;
use gethostname::gethostname;
use serde_json::Value;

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

    match resp {
        Ok(r) =>{
            let status = r.status();
            match r.text() {
                Ok(body) => {
                    println!("{status}\n{body}");
                    let data: Value = serde_json::from_str(&body).unwrap();
                    let location = data.get("loc").and_then(|v| v.as_str()).unwrap_or("Unknown");
                    println!("google maps geolocation: https://www.google.com/maps?q={:?} \n", location);

                }
                Err(e) => println!("Failed to read body: {e}"),
            }
        },
        Err(e) => println!("Failed: {e}"),
    }
}       