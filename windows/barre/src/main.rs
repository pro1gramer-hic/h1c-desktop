#![windows_subsystem = "windows"]

mod annonces;
mod application;
mod cachees;
mod calque;
mod camera;
mod carte;
mod ciel;
mod code;
mod dock;
mod ecoute;
mod editeur;
mod etat;
mod guet;
mod machine;
mod musique;
mod parolier;
mod pilote;
mod radios;
mod rendu;
mod rideau;
mod sources;
mod sous_titres;
mod systeme;
mod voix;
mod vues;

use h1c_barre::garde;
use h1c_barre::touches::Ordre;
use std::process::ExitCode;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, PostMessageW, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_COPYDATA,
};
use windows::core::w;

fn ordre(message: u32) -> bool {
    envoyer(message, 0)
}

fn envoyer(message: u32, valeur: usize) -> bool {
    unsafe {
        FindWindowW(w!("h1c-barre"), None)
            .and_then(|h| PostMessageW(Some(h), message, WPARAM(valeur), LPARAM(0)))
            .is_ok()
    }
}

fn commander(o: Ordre) -> bool {
    guet::ORDRES
        .iter()
        .position(|&x| x == o)
        .is_some_and(|n| envoyer(guet::TOUCHE, n))
}

fn ecrire(t: &str) -> bool {
    let d = COPYDATASTRUCT {
        dwData: application::ORDRE_ECRIT,
        cbData: t.len() as u32,
        lpData: t.as_ptr().cast_mut().cast(),
    };
    let mut fait = 0;
    unsafe {
        FindWindowW(w!("h1c-barre"), None).is_ok_and(|h| {
            SendMessageTimeoutW(
                h,
                WM_COPYDATA,
                WPARAM(0),
                LPARAM(&raw const d as isize),
                SMTO_ABORTIFHUNG,
                8000,
                Some(&mut fait),
            )
            .0 != 0
        }) && fait == 1
    }
}

fn garder() -> bool {
    let d = systeme::dossier();
    let marche = systeme::marche();
    for (nom, classe) in [("barre", w!("h1c-barre")), ("bureaux", w!("h1c-bureaux"))] {
        let vivant = unsafe { FindWindowW(classe, None) }.is_ok();
        let arret = d.join(format!("arret-{nom}")).exists();
        if garde::a_relancer(arret, vivant, marche) {
            let _ = systeme::seul(d.join(format!("h1c-{nom}.exe"))).spawn();
        }
    }
    true
}

fn main() -> ExitCode {
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let mots: Vec<String> = std::env::args().skip(1).collect();
    let mots: Vec<&str> = mots.iter().map(String::as_str).collect();
    if let ["pilote", ref suite @ ..] = mots[..] {
        return match pilote::piloter(suite) {
            Ok(t) => {
                println!("{}", t.trim_end());
                ExitCode::SUCCESS
            }
            Err(t) if t == pilote::CLE_VOULUE => ExitCode::from(3),
            Err(t) => {
                eprintln!("{t}");
                ExitCode::FAILURE
            }
        };
    }
    let fait = match mots[..] {
        [] => ordre(application::RELIRE) || application::lancer(false).is_ok(),
        ["demarrage"] => ordre(application::RELIRE) || application::lancer(true).is_ok(),
        [
            "mode" | "verrou" | "accueil" | "veille" | "briefing" | "reglages" | "wifi"
            | "raccourcis" | "bluetooth" | "ciel" | "reglage",
            ..,
        ] => ecrire(&mots.join(" ")),
        ["lanceur"] => commander(Ordre::Lanceur),
        ["neuf"] => commander(Ordre::Neuf),
        ["quitter"] => ordre(application::QUITTER),
        ["garde"] => garder(),
        ["palette", nom @ ("fond" | "arcade" | "modele")] => {
            application::garder_palette(nom).is_ok() && {
                ordre(application::RELIRE);
                true
            }
        }
        _ => false,
    };
    if fait {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
