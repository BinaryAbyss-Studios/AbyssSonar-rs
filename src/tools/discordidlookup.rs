use serde_json::Value;
use gethostname::gethostname;
use std::time::Duration;
use crate::ui::log;

pub fn get_user(id: &str, token: &str){
    let gateway = format!("https://discord.com/api/v10/users/{id}") ;
    let host = gethostname().to_string_lossy().to_string();
    let useragent = format!("AbyssSonar/{} ({host})", env!("CARGO_PKG_VERSION"));
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(5))
        .user_agent(useragent)
        .build()
        .expect("Failed to build client.");

    
    let resp = client
        .get(gateway)
        .header("Authorization", format!("Bot {}", token))
        .send();

    match resp {
        Ok(r) => {
            let status = r.status();
            if status == 404{
                println!("{} , Failed to get user profile, Status: 404 NOT FOUND.", log("FAILED"));
                return;
            }
            match r.text() {
                Ok(body) => {
                    let data: Value = serde_json::from_str(&body).unwrap();
                    
                    println!("Username: {}", data.get("username").and_then(|v| v.as_str()).unwrap_or("Unknown"));
                    println!("Id: {}", data.get("id").and_then(|v| v.as_str()).unwrap_or("Unknown"));
                    println!("Bio: {}", data.get("bio").and_then(|v| v.as_str()).unwrap_or("Unknown"));
                    let banner = data.get("banner")
                        .and_then(|v| v.as_str())
                        .unwrap_or("Unknown");

                    let avatar = data.get("avatar")
                        .and_then(|v| v.as_str())
                        .unwrap_or("Unknown");

                    if banner != "Unknown" {
                        if banner.starts_with("a_") {
                            let extension = "gif";
                            let banner_url = format!(
                                "https://cdn.discordapp.com/banners/{id}/{banner}.{extension}"
                            );
                            println!("banner url: {}", banner_url);
                        } else {
                            let extension = "png";
                            let banner_url = format!(
                                "https://cdn.discordapp.com/banners/{id}/{banner}.{extension}"
                            );
                            println!("banner url: {}", banner_url);
                        }
                    }
                    else{
                        println!("Banner: Unknown.");
                    }

                    if avatar != "Unknown" {
                        if avatar.starts_with("a_") {
                            let extension = "gif";
                            let avatar_url = format!(
                                "https://cdn.discordapp.com/avatars/{id}/{avatar}.{extension}"
                            );
                            println!("avatar url: {}", avatar_url);
                        } else {
                            let extension = "png";
                            let avatar_url = format!(
                                "https://cdn.discordapp.com/avatars/{id}/{avatar}.{extension}"
                            );
                            println!("avatar url: {}", avatar_url);
                        }
                    }
                    else{
                        println!("Avatar: Unknwon.");
                    }
                }

                Err(e) => {
                    println!("Failed reading response body: {:?}", e);
                }
            }
        }

        Err(e) => {
            println!("Request Failed: {:?}", e);
        }
    }
}