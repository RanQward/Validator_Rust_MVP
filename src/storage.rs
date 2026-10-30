use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
  
#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct User {
    pub email: String,
    pub password_hash: String,
    pub city: String,
}

const DB_FILE: &str = "users.json";

pub fn save_user(user: &User) -> Result<(), std::io::Error> {
    let json_data = serde_json::to_string_pretty(user)?;
    fs::write(DB_FILE, json_data)?;
    Ok(())
}

pub fn load_user() -> Option<User> {
    if !Path::new(DB_FILE).exists() {
        return None;
    }
    let data = fs::read_to_string(DB_FILE).ok()?;
    let user: User = serde_json::from_str(&data).ok()?;
    Some(user)
}


