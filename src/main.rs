use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::env;
use std::process;

fn get_desktop_manager() -> String {
    if let Ok(dm) = env::var("DESKTOP_SESSION") {
        return dm;
    } else {
        panic!("could not acces the environment variable 'DESKTOP_SESSION'");
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct HyprlandClients {
    address: String,
    class: String,
    title: String,
}

fn get_hyprland_windows() {
    let proc = process::Command::new("hyprctl")
        .arg("-j")
        .arg("clients")
        .output()
        .expect("Failed to execute the Command");

    let output = String::from_utf8_lossy(&proc.stdout);

    let clients: Vec<HyprlandClients> = serde_json::from_str(&output).unwrap();
    for client in clients {
        println!(
            "Window ID {}: {} [{}]",
            client.address.trim(),
            client.title.trim(),
            client.class.trim()
        );
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct NiriWindows {
    id: u16,
    title: Option<String>,
    app_id: Option<String>,
    is_focused: bool,
}

fn get_niri_windows() {
    let proc = process::Command::new("niri")
        .arg("msg")
        .arg("--json")
        .arg("windows")
        .output()
        .expect("Failed to execute the Command");

    let output = String::from_utf8_lossy(&proc.stdout);

    let windows: Vec<NiriWindows> = serde_json::from_str(&output).unwrap();
    for window in windows {
        let focused = if window.is_focused { " (focused)" } else { "" };
        println!(
            "Window ID {}:{} {} [{}]",
            window.id,
            focused,
            window.title.unwrap_or(String::from("no title")).trim(),
            window.app_id.unwrap_or(String::from("no app-id")).trim()
        );
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct DriftWindows {
    id: u16,
    title: Option<String>,
    app_id: Option<String>,
    is_focused: bool,
}

fn get_driftwm_windows() {
    let proc = process::Command::new("driftwm")
        .arg("msg")
        .arg("--json")
        .arg("state")
        .output()
        .expect("Failed to execute the Command");

    let output = String::from_utf8_lossy(&proc.stdout);

    let j: Value = serde_json::from_str(&output).unwrap();

    let windows = j["Ok"]["State"]["windows"].clone();

    let windows: Vec<DriftWindows> = serde_json::from_value(windows).unwrap();
    for window in windows {
        let focused = if window.is_focused { " (focused)" } else { "" };
        println!(
            "Window ID {}:{} {} [{}]",
            window.id,
            focused,
            window.title.unwrap_or(String::from("no title")).trim(),
            window.app_id.unwrap_or(String::from("no app-id")).trim()
        );
    }
}

fn main() {
    let desktop_manager = get_desktop_manager();
    match desktop_manager.as_str() {
        "niri" => {
            get_niri_windows();
        }
        "hyprland-uwsm" | "hyprland" => {
            get_hyprland_windows();
        }
        "driftwm" => {
            get_driftwm_windows();
        }
        _ => {}
    }
}
