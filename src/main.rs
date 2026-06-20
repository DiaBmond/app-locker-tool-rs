// ==========================================
// Imports
// ==========================================
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use sysinfo::System;

// ==========================================
// Data Structures
// ==========================================
#[derive(Debug, Serialize, Deserialize, Clone)]
struct AppConfig {
    password: Option<String>,
    time_limit_mins: u32,
}

#[derive(Debug, Clone, PartialEq)]
enum AppState {
    Locked,
    Unlocked(Instant),
}

#[derive(Debug, Clone)]
struct AppInstance {
    config: AppConfig,
    state: AppState,
}

// ==========================================
// Methods & Logic
// ==========================================
impl AppInstance {
    fn new() -> Self {
        Self {
            config: AppConfig {
                password: None,
                time_limit_mins: 0,
            },
            state: AppState::Locked,
        }
    }

    fn is_time_expired(&self) -> bool {
        match self.state {
            AppState::Locked => true,
            AppState::Unlocked(start_time) => {
                let elapsed_mins = start_time.elapsed().as_secs() / 60;
                elapsed_mins >= self.config.time_limit_mins as u64
            }
        }
    }
}

const DB_FILE: &str = "database.json";

fn load_database() -> HashMap<String, AppInstance> {
    let mut db = HashMap::new();
    if let Ok(data) = fs::read_to_string(DB_FILE) {
        if let Ok(configs) = serde_json::from_str::<HashMap<String, AppConfig>>(&data) {
            for (name, config) in configs {
                db.insert(
                    name,
                    AppInstance {
                        config,
                        state: AppState::Locked,
                    },
                );
            }
        }
    }
    db
}

fn save_database(db: &HashMap<String, AppInstance>) {
    let mut configs = HashMap::new();
    for (name, instance) in db {
        configs.insert(name.clone(), instance.config.clone());
    }
    if let Ok(json_str) = serde_json::to_string_pretty(&configs) {
        let _ = fs::write(DB_FILE, json_str);
    }
}

fn parse_command(input: &str) -> (String, String) {
    let trimmed = input.trim();
    if let Some(start) = trimmed.find('(') {
        if let Some(end) = trimmed.find(')') {
            let cmd = trimmed[..start].to_string();
            let arg = trimmed[start + 1..end].to_string();
            return (cmd, arg);
        }
    }
    (trimmed.to_string(), String::new())
}

fn get_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}
// ==========================================
// Windows API
// ==========================================
#[cfg(target_os = "windows")]
fn disable_close_button() {
    use windows_sys::Win32::System::Console::GetConsoleWindow;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMenu, RemoveMenu, MF_BYCOMMAND, SC_CLOSE};

    unsafe {
        let hwnd = GetConsoleWindow();
        if hwnd != 0 {
            let hmenu = GetSystemMenu(hwnd, 0);
            if hmenu != 0 {
                RemoveMenu(hmenu, SC_CLOSE, MF_BYCOMMAND);
            }
        }
    }
}

// ==========================================
// Main
// ==========================================
fn main() {

    #[cfg(target_os = "windows")]
    disable_close_button();
    
    println!("🛡️ App Locker Tool is running!");

    let db = load_database();
    let shared_state = Arc::new(Mutex::new(db));

    // Background Thread
    let bg_state = Arc::clone(&shared_state);
    thread::spawn(move || {
        let mut sys = System::new_all();
        loop {
            sys.refresh_all();

            let mut targets_to_kill = Vec::new();

            {
                let mut db_lock = bg_state.lock().unwrap();
                for (name, instance) in db_lock.iter_mut() {
                    if instance.is_time_expired() {
                        targets_to_kill.push(name.to_lowercase());
                        instance.state = AppState::Locked;
                    }
                }
            } 

            for (_pid, process) in sys.processes() {
                let p_name = process.name().to_string_lossy().to_lowercase();
                for target in &targets_to_kill {
                    if p_name.contains(target) {
                        process.kill();
                    }
                }
            }
            thread::sleep(Duration::from_secs(2));
        }
    });

    // UI CLI
    loop {
        let input = get_input("\n> ");
        let (cmd, arg) = parse_command(&input);

        match cmd.as_str() {
            "help" => {
                println!("📌 Commands:");
                println!("  lock(app_name)      - Lock an app");
                println!("  remove(app_name)    - Remove an app from locker");
                println!("  list()              - Show locked apps");
                println!("  detail(app_name)    - Show config of an app");
                println!("  setPassword(app)    - Set or change password");
                println!("  setTime(app)        - Set time limit (minutes)");
                println!("  open(app_name)      - Unlock app with password");
                println!("  exit                - Close App Locker");
            }
            "list" => {
                let db_lock = shared_state.lock().unwrap();
                println!("📦 Locked Apps:");
                for name in db_lock.keys() {
                    println!("  - {}", name);
                }
            }
            "detail" => {
                let db_lock = shared_state.lock().unwrap();
                if let Some(instance) = db_lock.get(&arg) {
                    println!("🔎 Detail for '{}':", arg);
                    println!("  Password Set: {}", instance.config.password.is_some());
                    println!("  Time Limit: {} mins", instance.config.time_limit_mins);
                    println!("  Current State: {:?}", instance.state);
                } else {
                    println!("❌ App '{}' not found.", arg);
                }
            }
            "lock" => {
                if !arg.is_empty() {
                    let mut db_lock = shared_state.lock().unwrap();
                    db_lock.entry(arg.clone()).or_insert(AppInstance::new());
                    db_lock.get_mut(&arg).unwrap().state = AppState::Locked;
                    save_database(&db_lock);
                    println!("🔒 Locked '{}' successfully.", arg);
                }
            }
            "remove" => {
                if !arg.is_empty() {
                    let mut db_lock = shared_state.lock().unwrap();
                    if db_lock.remove(&arg).is_some() {
                        save_database(&db_lock);
                        println!("🗑️ Removed '{}' from locker.", arg);
                    } else {
                        println!("❌ App '{}' not found.", arg);
                    }
                }
            }
            "setPassword" => {
                let pass = get_input("Enter new password: "); 
                let mut db_lock = shared_state.lock().unwrap();
                if let Some(instance) = db_lock.get_mut(&arg) {
                    instance.config.password = Some(pass);
                    save_database(&db_lock);
                    println!("🔑 Password updated for '{}'.", arg);
                } else {
                    println!("❌ App '{}' not found. Use lock({}) first.", arg, arg);
                }
            }
            "setTime" => {
                let time_str = get_input("Enter time in minutes (e.g. 30): ");
                if let Ok(mins) = time_str.parse::<u32>() {
                    let mut db_lock = shared_state.lock().unwrap();
                    if let Some(instance) = db_lock.get_mut(&arg) {
                        instance.config.time_limit_mins = mins;
                        save_database(&db_lock);
                        println!("⏳ Time limit set to {} mins for '{}'.", mins, arg);
                    } else {
                        println!("❌ App '{}' not found.", arg);
                    }
                } else {
                    println!("❌ Invalid number!");
                }
            }
            "open" => {
                let pass = get_input("Password: ");
                let mut db_lock = shared_state.lock().unwrap();
                if let Some(instance) = db_lock.get_mut(&arg) {
                    if Some(pass) == instance.config.password {
                        instance.state = AppState::Unlocked(Instant::now());
                        println!("✅ Unlocked '{}' for {} minutes. Have fun!", arg, instance.config.time_limit_mins);
                    } else {
                        println!("❌ Incorrect password!");
                    }
                } else {
                    println!("❌ App '{}' not found.", arg);
                }
            }
            "exit" => {
                println!("Bye!");
                break;
            }
            _ if !cmd.is_empty() => {
                println!("❌ Unknown command. Type 'help' to see available commands.");
            }
            _ => {}
        }
    }
}