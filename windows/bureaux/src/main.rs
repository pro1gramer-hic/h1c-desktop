#![windows_subsystem = "windows"]

mod gestes;
mod moteur;
mod pave;
mod scene;
mod systeme;

use gestes::{ORDRE, QUITTER};
use std::process::ExitCode;
use std::sync::mpsc::channel;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW};
use windows::core::w;

fn ordre(valeur: usize) -> bool {
    unsafe {
        FindWindowW(w!("h1c-bureaux"), None)
            .and_then(|h| PostMessageW(Some(h), ORDRE, WPARAM(valeur), LPARAM(0)))
            .is_ok()
    }
}

fn main() -> ExitCode {
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let mots: Vec<String> = std::env::args().skip(1).collect();
    let mots: Vec<&str> = mots.iter().map(String::as_str).collect();
    let fait = match mots[..] {
        [] => return lancer(),
        ["aller", n] => n
            .parse()
            .is_ok_and(|n: usize| (1..=9).contains(&n) && ordre(n)),
        ["quitter"] => ordre(QUITTER),
        ["ramener"] => {
            if !ordre(QUITTER) {
                systeme::tout_ramener();
            }
            true
        }
        _ => false,
    };
    if fait {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn lancer() -> ExitCode {
    if unsafe { FindWindowW(w!("h1c-bureaux"), None) }.is_ok() {
        return ExitCode::SUCCESS;
    }
    std::panic::set_hook(Box::new(|_| {
        systeme::tout_ramener();
        std::process::exit(1);
    }));
    systeme::tout_ramener();
    let (envoi, canal) = channel();
    let Ok((toile, vignette)) = gestes::creer(envoi) else {
        return ExitCode::FAILURE;
    };
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        moteur::Moteur::new(canal, toile, vignette).tourner();
        std::process::exit(0);
    });
    gestes::ecouter();
    ExitCode::SUCCESS
}
