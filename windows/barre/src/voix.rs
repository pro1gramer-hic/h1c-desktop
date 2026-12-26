use crate::sources::{Facteur, Nouvelle};
use std::io::{BufRead, BufReader, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const PYTHON: &str = r"G:\h1c\voix\env\Scripts\python.exe";
const SOLIDE: Duration = Duration::from_secs(60);
const SANS_FENETRE: u32 = 0x0800_0000;

pub fn dossier() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("h1c")
}

pub fn voulue() -> bool {
    std::fs::read_to_string(dossier().join("ecoute")).is_ok_and(|t| t.trim() == "oui")
}

pub fn vouloir(oui: bool) {
    let _ = std::fs::write(dossier().join("ecoute"), if oui { "oui" } else { "non" });
}

pub fn python(fichier: &Path) -> Option<Child> {
    Command::new(PYTHON)
        .args(["-X", "utf8", "-u"])
        .arg(fichier)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(SANS_FENETRE)
        .spawn()
        .ok()
}

#[derive(Default)]
pub struct Voix {
    enfant: Option<Child>,
    ne: Option<Instant>,
}

impl Voix {
    pub fn reveiller(&mut self, facteur: Facteur) -> bool {
        if self.enfant.is_some() {
            return true;
        }
        let Some(mut e) = python(&dossier().join("voix").join("ciel.py")) else {
            return false;
        };
        let Some(sortie) = e.stdout.take() else {
            return false;
        };
        std::thread::spawn(move || {
            for l in BufReader::new(sortie).lines().map_while(Result::ok) {
                facteur.poster(Nouvelle::Parole(l));
            }
            facteur.poster(Nouvelle::Muette);
        });
        self.enfant = Some(e);
        self.ne = Some(Instant::now());
        true
    }

    pub fn dire(&mut self, ordre: &str) {
        if let Some(s) = self.enfant.as_mut().and_then(|e| e.stdin.as_mut()) {
            let _ = writeln!(s, "{ordre}");
        }
    }

    pub fn finie(&mut self) -> bool {
        if let Some(mut e) = self.enfant.take() {
            drop(e.stdin.take());
            let _ = e.wait();
        }
        self.ne.take().is_some_and(|n| n.elapsed() > SOLIDE)
    }
}
