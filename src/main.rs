use std::env;
use serde::{Serialize, Deserialize};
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
    address : String,
    class : String,
    title : String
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
        println!("Window ID {}: {} [{}]", client.address.trim(), client.title.trim(), client.class.trim());
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct NiriWindows {
    id: u16,
    title: Option<String>,
    app_id: Option<String>,
    is_focused: bool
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
        let focused = if window.is_focused {" (focused)"} else {""};
        println!(
            "Window ID {}:{} {} [{}]", 
            window.id, 
            focused, 
            window.title.unwrap_or(String::from("no title")).trim(), 
            window.app_id.unwrap_or(String::from("no app-id")).trim(
        ));
    }

}

fn main() {
    let desktop_manager = get_desktop_manager();
    if desktop_manager == "niri" {
        get_niri_windows();
    }else if (desktop_manager == "hyprland-uwsm") || (desktop_manager == "hyprland") {
        get_hyprland_windows();
    }
}
