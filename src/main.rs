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

fn get_niri_windows() {
    let proc = process::Command::new("niri")
        .arg("msg")
        .arg("windows")
        .output()
        .expect("Failed to execute the Command");

    let output = String::from_utf8_lossy(&proc.stdout);
    let windows: Vec<String> = output.trim().split("\n\n").map(|x| x.to_string()).collect();

    let window_ids: Vec<String> = windows
        .iter()
        .map(|x| x.split("\n").nth(0).unwrap().to_string())
        .collect();

    let window_titles: Vec<String> = windows
        .iter()
        .map(|x| {
            x.split("\n")
                .nth(1)
                .unwrap()
                .to_string()
                .split(":")
                .nth(1)
                .unwrap()
                .trim()
                .replace("\"", "")
        })
        .collect();

    let app_names: Vec<String> = windows
        .iter()
        .map(|x| {
            x.split("\n")
                .nth(2)
                .unwrap()
                .to_string()
                .split(":")
                .nth(1)
                .unwrap()
                .trim()
                .replace("\"", "")
        })
        .collect();

    for i in 0..window_ids.len() {
        println!("{} {} [{}]", window_ids[i], window_titles[i], app_names[i]);
    }
}

fn main() {
    let dm = get_desktop_manager();
    if dm == "niri" {
        get_niri_windows();
    }else if dm == "hyprland-uwsm" {
        get_hyprland_windows();
    }
}
