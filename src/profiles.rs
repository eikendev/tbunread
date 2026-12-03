#![cfg_attr(test, allow(dead_code))]

use anyhow::{Result, bail};
use ini::Ini;
use log::{debug, error};
use std::path::PathBuf;

/// Candidate Thunderbird home directories, in order of preference: the
/// XDG location used by newer builds, then the legacy `~/.thunderbird`.
fn thunderbird_home_candidates() -> Vec<PathBuf> {
    let xdg = dirs::config_dir().map(|d| d.join("thunderbird"));
    let legacy = dirs::home_dir().map(|d| d.join(".thunderbird"));
    xdg.into_iter().chain(legacy).collect()
}

pub fn get_thunderbird_home() -> Result<PathBuf> {
    let candidates = thunderbird_home_candidates();
    if candidates.is_empty() {
        bail!("Unable to get user home directory");
    }

    if let Some(home) = candidates.iter().find(|d| d.join("profiles.ini").is_file()) {
        return Ok(home.clone());
    }

    let tried: Vec<String> = candidates.iter().map(|d| d.display().to_string()).collect();
    bail!("Unable to find profiles.ini in any of: {}", tried.join(", "));
}

fn process_sections(file: Ini) -> Result<PathBuf> {
    for (sec, prop) in file.iter() {
        if let Some(s) = sec {
            if !s.starts_with("Install") {
                continue;
            }

            let name = prop.iter().filter(|x| x.0 == "Default").map(|x| x.1).next_back();

            if let Some(n) = name {
                return Ok(get_thunderbird_home()?.join(n).join("ImapMail").join("tbunread"));
            }
        }
    }
    bail!("Unable to find default section");
}

pub fn _get_watch_dir() -> Result<PathBuf> {
    let path = get_thunderbird_home()?.join("profiles.ini");
    debug!("Reading {}", path.display());

    if let Ok(file) = Ini::load_from_file(path) {
        let watch_dir = process_sections(file)?;
        return Ok(watch_dir);
    }
    bail!("Unable to read profiles.ini");
}

pub fn get_watch_dir() -> PathBuf {
    let path = _get_watch_dir();
    if let Err(e) = path {
        error!("{}", e);
        std::process::exit(1);
    }

    path.unwrap()
}
