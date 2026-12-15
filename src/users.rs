use serde::{Serialize, Deserialize};
use sha2::{Sha256, Digest};
use std::collections::HashMap;
use std::fs;

#[derive(Serialize, Deserialize, Clone)]
pub struct User { pub username: String, pub password_hash: String, pub is_admin: bool, pub wallpaper: String }

pub struct UserManager {
    pub users: HashMap<String, User>,
    pub current: Option<String>,
}

impl UserManager {
    pub fn load() -> Self {
        if let Ok(data) = fs::read_to_string("museos_disk/system/users.json") {
            if let Ok(users) = serde_json::from_str::<HashMap<String, User>>(&data) {
                return Self { users, current: None };
            }
        }
        let mut m = Self { users: HashMap::new(), current: None };
        m.create_user("admin", "muse123", true);
        m.save();
        m
    }
    pub fn save(&self) {
        let _ = fs::create_dir_all("museos_disk/system");
        let _ = fs::write("museos_disk/system/users.json", serde_json::to_string_pretty(&self.users).unwrap());
    }
    fn hash(pw: &str) -> String { let mut h = Sha256::new(); h.update(pw.as_bytes()); format!("{:x}", h.finalize()) }
    pub fn create_user(&mut self, u: &str, p: &str, admin: bool) {
        self.users.insert(u.to_string(), User { username: u.to_string(), password_hash: Self::hash(p), is_admin: admin, wallpaper: "default".to_string() });
        self.save();
    }
    pub fn login(&mut self, u: &str, p: &str) -> bool {
        if let Some(user) = self.users.get(u) {
            if user.password_hash == Self::hash(p) { self.current = Some(u.to_string()); return true; }
        }
        false
    }
}
