#![cfg_attr(all(windows, not(debug_assertions), not(test)), windows_subsystem = "windows")]

mod app;
mod audio;
#[cfg(not(target_arch = "wasm32"))]
mod capture;
mod controls;
mod game;
#[cfg(not(target_arch = "wasm32"))]
mod icon;
mod math;
mod render;
mod save;
mod ui;
mod world;

#[cfg(not(target_arch = "wasm32"))]
use std::{env, path::PathBuf, process::ExitCode};

#[cfg(not(target_arch = "wasm32"))]
const HELP: &str = "Darkpole  /  The Hollow King
    darkpole [--size 1440x810] [--scale 50..100] [--windowed] [--mute]
    darkpole --capture DIR [--scene title,fortress,town]
    darkpole --benchmark [--scene fortress] [--size 1600x900]

Open the field guide with F1. Esc pauses and saves the campaign.
Set DARKPOLE_SAVE_DIR to choose a different save directory.";
#[cfg(not(target_arch = "wasm32"))]
fn start() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let mut size = None;
    let mut scale = None;
    let mut mute = false;
    let mut windowed = false;
    let mut capture = None;
    let mut scenes = None;
    let mut benchmark = 0;
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--help" | "-h" => {
                println!("{HELP}");
                return Ok(());
            }
            "--mute" => mute = true,
            "--windowed" => windowed = true,
            "--capture" => capture = Some(PathBuf::from(args.next().ok_or("Missing capture folder")?)),
            "--benchmark" => benchmark = 153,
            "--scene" => scenes = Some(args.next().ok_or("Missing scene name")?),
            "--scale" => {
                let percent = args
                    .next()
                    .ok_or("Missing render scale")?
                    .parse::<u32>()
                    .map_err(|_| "Invalid render scale")?;
                if !(50..=100).contains(&percent) {
                    return Err("Use a render scale between 50 and 100".into());
                }
                scale = Some(percent);
            }
            "--size" => {
                let spec = args.next().ok_or("Missing size")?;
                let (w, h) = spec.split_once('x').ok_or("Use WIDTHxHEIGHT")?;
                let (w, h) = (
                    w.parse::<u32>().map_err(|_| "Invalid width")?,
                    h.parse::<u32>().map_err(|_| "Invalid height")?,
                );
                if !(800..=7680).contains(&w) || !(450..=4320).contains(&h) {
                    return Err("Use a size between 800x450 and 7680x4320".into());
                }
                size = Some((w, h));
            }
            _ => return Err(format!("Unknown option {flag}\n{HELP}")),
        }
    }
    if capture.is_some() || benchmark != 0 {
        let path = capture.unwrap_or_else(|| PathBuf::from("captures"));
        let (w, h) = size.unwrap_or((1600, 900));
        capture::capture(&path, w, h, scenes.as_deref(), benchmark, scale.unwrap_or(100))
    } else {
        app::run(size, mute, windowed, scale)
    }
}
#[cfg(not(target_arch = "wasm32"))]
fn main() -> ExitCode {
    match start() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Darkpole could not start. {e}");
            #[cfg(windows)]
            if env::args_os().len() == 1 {
                use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
                let message: Vec<_> = e.encode_utf16().chain([0]).collect();
                let title: Vec<_> = "Darkpole could not start".encode_utf16().chain([0]).collect();
                // SAFETY: A modal box accepts a null owner. Both UTF-16
                // strings have terminators and outlive this synchronous call.
                unsafe {
                    MessageBoxW(std::ptr::null_mut(), message.as_ptr(), title.as_ptr(), MB_OK | MB_ICONERROR);
                }
            }
            ExitCode::FAILURE
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "../tools/reel.rs"]
mod reel;
