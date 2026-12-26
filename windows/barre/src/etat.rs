use crate::machine::{self, Noms, Processeur, Sortie};
use crate::systeme;
use h1c_barre::direct::{self, Signal};
use h1c_barre::format::Batterie;
use h1c_barre::temoins::Temoin;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering::Relaxed};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

pub static DETAILS: AtomicBool = AtomicBool::new(false);
pub static LUMINOSITE: AtomicI32 = AtomicI32::new(-1);

#[derive(Clone, Default, PartialEq)]
pub struct Etat {
    pub coeurs: Vec<f32>,
    pub memoire: (u64, u64),
    pub disques: Vec<(char, u64, u64)>,
    pub gourmands: Vec<(String, u64)>,
    pub volume: Option<(f32, bool)>,
    pub sorties: Vec<Sortie>,
    pub batterie: Option<Batterie>,
    pub luminosite: Option<u8>,
    pub energie: Option<usize>,
    pub histoire: Vec<f32>,
    pub debits: (u64, u64),
    pub temoins: Vec<Temoin>,
    pub claude: Option<Signal>,
    pub cible: Option<(String, String)>,
}

pub const MEMOIRE: usize = 60;

impl Etat {
    pub fn charge(&self) -> f32 {
        self.coeurs.iter().sum::<f32>() / self.coeurs.len().max(1) as f32
    }
}

pub fn surveiller(barre: isize, message: u32) {
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let (mut cpu, mut noms) = (Processeur::default(), Noms::default());
        let mut e = Etat::default();
        cpu.mesurer();
        let mut octets = (machine::octets_reseau(), Instant::now());
        let mut tour = 0u64;
        loop {
            std::thread::sleep(Duration::from_millis(250));
            let cible = LUMINOSITE.swap(-1, Relaxed);
            if let Ok(n) = u8::try_from(cible) {
                machine::regler_luminosite(n);
            }
            tour += 1;
            let avant = e.clone();
            let details = DETAILS.load(Relaxed);
            e.volume = machine::lire_volume();
            if tour.is_multiple_of(8) {
                e.coeurs = cpu.mesurer();
                e.histoire.push(e.charge());
                if e.histoire.len() > MEMOIRE {
                    e.histoire.remove(0);
                }
                e.temoins = systeme::temoins();
                e.claude =
                    direct::signal(&systeme::lire_frais("claude", 90), systeme::maintenant());
                e.cible = direct::cible(&systeme::lire("cible"));
                let (o, t) = (machine::octets_reseau(), octets.1.elapsed().as_secs_f64());
                let par = |a: u64, b: u64| (a.saturating_sub(b) as f64 / t.max(0.1)) as u64;
                e.debits = (par(o.0, octets.0.0), par(o.1, octets.0.1));
                octets = (o, Instant::now());
            }
            if tour.is_multiple_of(8) || details {
                e.batterie = machine::batterie();
            }
            if details && tour.is_multiple_of(4) {
                e.sorties = machine::sorties();
                e.luminosite = machine::lire_luminosite();
                e.energie = machine::lire_energie();
                e.memoire = machine::memoire();
                e.disques = machine::disques();
                e.gourmands = machine::gourmands(&mut noms, 4);
            }
            if e != avant {
                let p = Box::into_raw(Box::new(e.clone()));
                let h = HWND(barre as *mut _);
                if unsafe { PostMessageW(Some(h), message, WPARAM(0), LPARAM(p as isize)) }.is_err()
                {
                    drop(unsafe { Box::from_raw(p) });
                }
            }
        }
    });
}
