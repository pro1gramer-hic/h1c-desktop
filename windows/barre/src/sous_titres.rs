use crate::ecoute::{Boucle, ouvrir, vider};
use crate::sources::{Facteur, Nouvelle};
use crate::voix::{dossier, python};
use h1c_barre::reduction::Reduction;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::Duration;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};

const TOUR: u64 = 40;
const VIDE: usize = 16 * TOUR as usize * 4;

pub struct SousTitres {
    enfant: Child,
    actif: Arc<AtomicBool>,
}

fn suivre(b: &Boucle, vers: &mut ChildStdin, actif: &AtomicBool) -> Option<()> {
    let mut r = Reduction::depuis(b.hz);
    let mut calme = 0;
    while actif.load(Relaxed) {
        std::thread::sleep(Duration::from_millis(TOUR));
        let mut son = Vec::new();
        vider(b, |onde| r.suivre(onde, &mut son)).ok()?;
        if son.is_empty() {
            calme += 1;
            if calme > 2 {
                son.resize(VIDE, 0);
            }
        } else {
            calme = 0;
        }
        vers.write_all(&son).ok()?;
        if b.changee() {
            break;
        }
    }
    Some(())
}

impl SousTitres {
    pub fn lancer(facteur: Facteur) -> Option<SousTitres> {
        let mut enfant = python(&dossier().join("voix").join("soustitres.py"))?;
        let (mut vers, depuis) = (enfant.stdin.take()?, enfant.stdout.take()?);
        let actif = Arc::new(AtomicBool::new(true));
        let garde = actif.clone();
        std::thread::spawn(move || {
            let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            while garde.load(Relaxed) {
                if let Ok(b) = ouvrir() {
                    let _ = suivre(&b, &mut vers, &garde);
                }
                std::thread::sleep(Duration::from_millis(300));
            }
        });
        std::thread::spawn(move || {
            for l in BufReader::new(depuis).lines().map_while(Result::ok) {
                facteur.poster(Nouvelle::SousTitre(l));
            }
            facteur.poster(Nouvelle::SousTitresFinis);
        });
        Some(SousTitres { enfant, actif })
    }

    pub fn arreter(mut self) {
        self.actif.store(false, Relaxed);
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(2));
            let _ = self.enfant.kill();
            let _ = self.enfant.wait();
        });
    }
}
