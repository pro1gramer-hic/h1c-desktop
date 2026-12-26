mod ambiance;
mod cadre;
mod envol;
mod fiche;
mod pages;

use crate::cachees;
use crate::calque::{Calque, Mode, Suite};
use crate::ciel::Traduction;
use crate::ciel::{self, Ciel, Onglet};
use crate::dock::{self, Dessin, Dock, Envie, Geste};
use crate::ecoute;
use crate::etat::{self, Etat};
use crate::guet;
use crate::machine::{self, Noms};
use crate::musique::{self, Morceau, Ordre};
use crate::rendu::{Boite, Rendu, Surface, large, ptr, voile};
use crate::sources::{Facteur, Nouvelle};
use crate::systeme;
use crate::voix::{self, Voix};
use crate::vues::{self, Action, Chant, Fin, HAUTEUR, Horloge, PANNEAU, Quoi, Vue, Zone};
use ambiance::Ambiance;
use cadre::Monture;
use envol::Envol;
use fiche::Fiche;
use h1c_barre::couleurs::{Couleur, Palette, dominante, palette};
use h1c_barre::messages::empiler;
use h1c_barre::modes::{COMBAT, consigne};
use h1c_barre::parole::{self, Humeur, Parole};
use h1c_barre::plan::Cadre;
use h1c_barre::rangee::Entree;
use h1c_barre::regles::Regle;
use h1c_barre::spectre::{BANDES, lisser};
use h1c_barre::temps::Mois;
use h1c_barre::touches::Ordre as Ordonne;
use pages::{Direct, Presence};
use std::cell::RefCell;
use std::collections::HashMap;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::Graphics::Gdi::{CreateRectRgn, CreateRoundRectRgn, SetWindowRgn};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Threading::{GetCurrentProcess, TerminateProcess};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, Result, w};

pub const QUITTER: u32 = WM_APP + 1;
pub const RELIRE: u32 = WM_APP + 2;
const BUREAU: u32 = WM_APP + 3;
const ETAT: u32 = WM_APP + 4;
const RAPPEL: u32 = WM_APP + 5;
const MORCEAU: u32 = WM_APP + 6;
const NOUVELLE: u32 = WM_APP + 7;
const DESSIN: u32 = WM_APP + 8;
const ALLER: u32 = WM_APP + 1;
pub const ORDRE_ECRIT: usize = 0x6831;
const HORLOGE: usize = 1;
const MUSIQUE: usize = 2;
const FUSION: usize = 3;
const VEILLE: usize = 4;
const ENTREE: usize = 5;
const DEPART: u32 = 3;
const IMAGE: u32 = 33;
const PASSAGE: f32 = 0.3;
const SANS_FENETRE: u32 = 0x0800_0000;

struct Application {
    r: Rendu,
    barre: HWND,
    panneau: HWND,
    fenetre_dock: HWND,
    seuil: HWND,
    entree: Entree,
    verre: HWND,
    s_dock: Surface,
    dock: Dock,
    place_dock: RECT,
    loin: u32,
    plein: bool,
    image_dock: Instant,
    fenetre_ciel: HWND,
    s_ciel: Surface,
    z_ciel: Vec<Zone>,
    ciel: Ciel,
    fenetre_calque: HWND,
    verre_calque: HWND,
    s_calque: Surface,
    calque: Calque,
    facteur: Facteur,
    lu: Instant,
    amb: Ambiance,
    fenetre_rideau: HWND,
    s_rideau: Surface,
    fenetre_bandeaux: HWND,
    s_bandeaux: Surface,
    fenetre_carte: HWND,
    fenetre_fiche: HWND,
    s_fiche: Surface,
    fiche: Fiche,
    direct: Direct,
    presence: Presence,
    cadre: Monture,
    envol: Envol,
    spectre: [f32; BANDES],
    mesure: Instant,
    s_carte: Surface,
    parole: Parole,
    voix: Voix,
    image: Instant,
    s_barre: Surface,
    s_panneau: Surface,
    z_barre: Vec<Zone>,
    z_panneau: Vec<Zone>,
    palette: Palette,
    etat: Etat,
    heure: Horloge,
    survol: Option<Action>,
    ouvert: Option<Quoi>,
    prise: Option<Action>,
    bureau: i32,
    active: isize,
    appli: String,
    titre: String,
    noms: Noms,
    mois: Mois,
    eveil: bool,
    arme: Option<Fin>,
    zone: RECT,
    relance: u32,
    fusion: Option<Couleur>,
    regie: Sender<Ordre>,
    musique: Option<Morceau>,
    chant: Chant,
    passage: Instant,
    depart: Instant,
}

thread_local! {
    static APP: RefCell<Option<Application>> = const { RefCell::new(None) };
}

fn reglage() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").unwrap_or_default();
    PathBuf::from(base).join("h1c").join("palette")
}

pub fn garder_palette(nom: &str) -> std::io::Result<()> {
    let f = reglage();
    if let Some(d) = f.parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(f, nom)
}

fn maintenant() -> Horloge {
    let t = unsafe { GetLocalTime() };
    Horloge {
        heure: t.wHour,
        minute: t.wMinute,
        seconde: t.wSecond,
        jour: t.wDay,
        semaine: t.wDayOfWeek,
        mois: t.wMonth,
        annee: t.wYear,
    }
}

fn echelle(h: HWND) -> f32 {
    unsafe { GetDpiForWindow(h) }.max(96) as f32 / 96.0
}

fn mouvement() -> bool {
    let mut b = windows::core::BOOL(1);
    let _ = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&raw mut b).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    b.as_bool()
}

fn lancer_systeme(arguments: &[&str]) {
    let _ = systeme::seul("shutdown.exe")
        .args(arguments)
        .creation_flags(SANS_FENETRE)
        .spawn();
}

fn ouvrir_reglage(adresse: PCWSTR) {
    unsafe { ShellExecuteW(None, w!("open"), adresse, None, None, SW_SHOWNORMAL) };
}

fn bureaux() -> Option<HWND> {
    unsafe { FindWindowW(w!("h1c-bureaux"), None) }.ok()
}

fn bureau_actuel() -> i32 {
    bureaux().map_or(5, |h| {
        let n = unsafe { GetPropW(h, w!("case")) }.0 as i32;
        if (1..=9).contains(&n) { n } else { 5 }
    })
}

impl Application {
    fn vue<'a>(&'a self, survol: Option<Action>) -> Vue<'a> {
        Vue {
            fusion: false,
            flou: None,
            parole: &self.parole,
            ondes: &self.amb.ondes,
            souci: &self.amb.souci,
            saisie: self.amb.saisie.as_ref(),
            regles: self.amb.regles,
            demarrage: self.amb.demarrage,
            teinte: &self.amb.nom,
            mode: self.amb.garde.mode,
            combat: self.amb.reste(),
            spectre: self.amb.regles.a(Regle::Spectre).then_some(self.spectre),
            p: self.palette,
            etat: &self.etat,
            heure: self.heure,
            survol,
            ouvert: self.ouvert,
            bureau: self.bureau,
            appli: &self.appli,
            titre: &self.titre,
            mois: self.mois,
            eveil: self.eveil,
            arme: self.arme,
            musique: self.musique.as_ref(),
            chant: &self.chant,
            fiche: self.fiche_voulue(),
            tour: self.depart.elapsed().as_secs_f32() * 0.7,
        }
    }

    fn peindre_barre(&mut self) {
        let largeur = (self.zone.right - self.zone.left) as f32 / echelle(self.barre);
        let mut z = Vec::new();
        let r = self.s_barre.dessiner(&self.r, true, |t| {
            let mut v = self.vue(self.survol);
            v.flou = self.amb.flou.as_ref();
            if let Some(c) = self.fusion.filter(|_| v.flou.is_none()) {
                v.p = v.p.sur(c);
                v.fusion = true;
            }
            z = vues::barre(t, &v, largeur);
        });
        if r.is_err() {
            renaitre();
        }
        self.z_barre = z;
    }

    fn peindre_panneau(&mut self) {
        let Some(q) = self.ouvert else { return };
        let e = echelle(self.barre);
        let mut h = 0.0;
        let mesure = self.s_panneau.dessiner(&self.r, false, |t| {
            h = vues::panneau(t, &self.vue(None), q, 0.0).1;
        });
        let taille = ((PANNEAU * e).round() as u32, (h * e).round() as u32);
        let mut z = Vec::new();
        let r = mesure
            .and_then(|()| self.s_panneau.redimensionner(taille, e))
            .and_then(|()| {
                self.s_panneau.dessiner(&self.r, true, |t| {
                    z = vues::panneau(t, &self.vue(self.survol), q, h).0;
                })
            });
        if r.is_err() {
            renaitre();
        }
        self.z_panneau = z;
        let _ = unsafe {
            SetWindowPos(
                self.panneau,
                None,
                0,
                0,
                taille.0 as i32,
                taille.1 as i32,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            )
        };
    }

    fn peindre_ciel(&mut self) {
        if self.ciel.cache() {
            return;
        }
        let mut z = Vec::new();
        let r = self.s_ciel.dessiner(&self.r, true, |t| {
            z = ciel::dessiner(t, &self.vue(self.survol), &self.ciel);
        });
        if r.is_err() {
            renaitre();
        }
        self.z_ciel = z;
    }

    fn peindre(&mut self) {
        self.peindre_barre();
        self.peindre_panneau();
        self.peindre_ciel();
        self.peindre_dock();
    }

    fn peindre_dock(&mut self) {
        if self.dock.cache() {
            return;
        }
        let (dock, p, active) = (&mut self.dock, &self.palette, self.active);
        let r = self
            .s_dock
            .dessiner(&self.r, true, |t| dock.dessiner(t, p, active));
        if r.is_err() {
            renaitre();
        }
        let e = echelle(self.barre);
        let b = self.dock.region();
        unsafe {
            let g = CreateRectRgn(
                (b.x * e) as i32,
                (b.y * e) as i32,
                ((b.x + b.l) * e) as i32,
                ((b.y + b.h) * e) as i32,
            );
            SetWindowRgn(self.fenetre_dock, Some(g), false);
            let v = self.dock.verre;
            let (l, h) = ((v.l * e).round() as i32, (v.h * e).round() as i32);
            let d = (dock::RAYON * 2.0 * e) as i32;
            let g = CreateRoundRectRgn(0, 0, l + 1, h + 1, d, d);
            SetWindowRgn(self.verre, Some(g), false);
            let _ = SetWindowPos(
                self.verre,
                Some(self.fenetre_dock),
                self.place_dock.left + (v.x * e).round() as i32,
                self.place_dock.top + (v.y * e).round() as i32,
                l,
                h,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
    }

    fn placer_dock(&mut self) {
        let e = echelle(self.barre);
        let taille = (
            (self.dock.largeur * e).round() as u32,
            (dock::HAUTEUR * e).round() as u32,
        );
        let bas = unsafe { GetSystemMetrics(SM_CYSCREEN) };
        let milieu = (self.zone.left + self.zone.right) / 2;
        let x = milieu - taille.0 as i32 / 2;
        let place = RECT {
            left: x,
            top: bas - taille.1 as i32,
            right: x + taille.0 as i32,
            bottom: bas,
        };
        if place == self.place_dock {
            return;
        }
        self.place_dock = place;
        if self.s_dock.redimensionner(taille, e).is_err() {
            renaitre();
        }
        let large = (self.dock.seuil() * e) as i32;
        let options = SWP_NOACTIVATE | SWP_NOZORDER;
        unsafe {
            let (l, h) = (taille.0 as i32, taille.1 as i32);
            let _ = SetWindowPos(self.fenetre_dock, None, x, place.top, l, h, options);
            let (x, y) = (milieu - large / 2, bas - 2);
            let _ = SetWindowPos(self.seuil, None, x, y, large, 2, options | SWP_SHOWWINDOW);
        }
        self.peindre_dock();
    }

    fn corps_dock(&self) -> RECT {
        let (e, b) = (echelle(self.barre), self.dock.emprise());
        RECT {
            left: self.place_dock.left + (b.x * e) as i32,
            right: self.place_dock.left + ((b.x + b.l) * e) as i32,
            top: self.place_dock.top + (b.y * e) as i32,
            bottom: self.place_dock.bottom,
        }
    }

    fn relever(&mut self) {
        let barre = self.barre.0 as isize;
        if self.dock.relever(&mut self.noms, barre, DESSIN) {
            self.placer_dock();
            self.peindre_dock();
        }
    }

    fn montrer_dock(&mut self) {
        if self.dock.visible || self.plein {
            return;
        }
        self.dock.montrer();
        self.loin = 0;
        self.peindre_dock();
        let options = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW;
        let _ = unsafe { SetWindowPos(self.fenetre_dock, Some(HWND_TOPMOST), 0, 0, 0, 0, options) };
    }

    fn cacher_dock(&mut self) {
        if self.dock.visible {
            self.dock.cacher();
        }
    }

    fn veiller(&mut self) {
        let mut p = POINT::default();
        let _ = unsafe { GetCursorPos(&mut p) };
        let e = echelle(self.barre);
        let ici = (
            (p.x - self.place_dock.left) as f32 / e,
            (p.y - self.place_dock.top) as f32 / e,
        );
        let dessus = self.dock.visible && self.dock.region().contient(ici.0, ici.1);
        if self.plein {
            self.cacher_dock();
        } else if dessus {
            self.loin = 0;
        } else if !self.dock.couvert(&self.corps_dock()) {
            self.montrer_dock();
            self.quitter_dock();
        } else {
            self.loin += 1;
            if self.loin >= DEPART {
                self.cacher_dock();
            }
        }
    }

    fn quitter_dock(&mut self) {
        if self.dock.souris.is_some() || self.dock.menu.is_some() {
            self.dock.menu = None;
            self.dock.survoler(None);
            self.peindre_dock();
        }
    }

    fn souris_dock(&mut self, m: u32, l: LPARAM) {
        let e = echelle(self.barre);
        let x = f32::from(l.0 as i16) / e;
        let y = f32::from((l.0 >> 16) as i16) / e;
        let geste = self.dock.sous(x, y);
        match (m, geste) {
            (WM_LBUTTONUP, Some(g)) => {
                match self.dock.agir(g) {
                    Some(Envie::Reduire(h)) if !self.reduire(h) => {
                        let _ = unsafe { ShowWindow(h, SW_MINIMIZE) };
                    }
                    Some(Envie::Ressortir(h)) if !self.ressortir(h) => activer(h),
                    _ => {}
                }
                self.relever();
            }
            (WM_MBUTTONUP, Some(Geste::Aller(i))) => {
                self.dock.agir(Geste::Nouvelle(i));
            }
            (WM_RBUTTONUP, Some(Geste::Aller(i))) => self.dock.menu = Some(i),
            (WM_LBUTTONUP | WM_RBUTTONUP, None) => self.dock.menu = None,
            _ => {}
        }
        self.dock.survoler(Some((x, y)));
        self.peindre_dock();
    }

    fn animer(&mut self) -> u32 {
        self.animer_teinte()
            .max(self.animer_ciel())
            .max(self.animer_dock())
            .max(self.animer_bandeaux())
            .max(self.animer_rideau())
            .max(self.animer_carte())
            .max(self.animer_fiche())
            .max(self.animer_envol())
    }

    fn animer_dock(&mut self) -> u32 {
        if self.dock.cache() || self.dock.calme() {
            return 0;
        }
        let dt = self.image_dock.elapsed().as_secs_f32().min(0.03);
        self.image_dock = Instant::now();
        self.dock.avancer(dt, mouvement());
        self.peindre_dock();
        if self.dock.cache() {
            for h in [self.fenetre_dock, self.verre] {
                let _ = unsafe { ShowWindow(h, SW_HIDE) };
            }
        }
        1
    }

    fn animer_ciel(&mut self) -> u32 {
        if self.ciel.cache() {
            return 0;
        }
        let anime = mouvement();
        let bouge = !self.ciel.calme();
        if !bouge && !(anime && self.ciel.onglet.is_none()) {
            return 0;
        }
        let dt = self.image.elapsed().as_secs_f32().min(0.05);
        self.image = Instant::now();
        self.ciel.avancer(dt, anime);
        self.peindre_ciel();
        if self.ciel.cache() {
            let _ = unsafe { ShowWindow(self.fenetre_ciel, SW_HIDE) };
            return 0;
        }
        if bouge { 1 } else { 2 }
    }

    fn fermer_ciel(&mut self) {
        if self.ciel.ouvert {
            self.ciel.fermer();
            (self.survol, self.image) = (None, Instant::now());
            self.z_ciel.clear();
            self.peindre_barre();
        }
    }

    fn ouvrir_ciel(&mut self) {
        if self.ciel.ouvert {
            self.fermer_ciel();
            return;
        }
        self.fermer();
        let e = echelle(self.barre);
        let taille = (
            (ciel::LARGEUR * e).round() as u32,
            (ciel::HAUTEUR * e).round() as u32,
        );
        let joue = self.musique.as_ref().is_some_and(|m| m.joue);
        self.ciel.ouvrir(joue.then_some(Onglet::Musique));
        self.facteur.infos();
        self.image = Instant::now();
        if self.s_ciel.redimensionner(taille, e).is_err() {
            renaitre();
        }
        self.peindre();
        let x = (self.zone.left + self.zone.right - taille.0 as i32) / 2;
        unsafe {
            let _ = SetWindowPos(
                self.fenetre_ciel,
                Some(HWND_TOPMOST),
                x,
                self.zone.bottom,
                taille.0 as i32,
                taille.1 as i32,
                SWP_SHOWWINDOW,
            );
            let _ = SetForegroundWindow(self.fenetre_ciel);
        }
    }

    fn choisir(&mut self, o: Option<Onglet>) {
        match o {
            Some(Onglet::Copies) => self.facteur.copies(),
            Some(Onglet::Services) => self.facteur.services(),
            Some(Onglet::Musique) => self.facteur.sources(),
            Some(Onglet::Messages) => {
                self.lu = Instant::now();
                self.ciel.neufs = 0;
                self.facteur.avis();
            }
            _ => {}
        }
        self.ciel.choisir(o);
        self.charger_page();
        self.image = Instant::now();
    }

    fn apprendre(&mut self, n: Nouvelle) {
        match n {
            Nouvelle::Infos(i) => {
                self.repondre_infos(&i);
                if i == self.ciel.infos {
                    return;
                }
                self.ciel.infos = i;
            }
            Nouvelle::Copies(l) => {
                self.calque.recevoir_copies(l.clone());
                self.ciel.copies = l;
                self.rafraichir_calque();
            }
            Nouvelle::Applis(l) => {
                self.calque.recevoir_applis(l);
                return self.rafraichir_calque();
            }
            Nouvelle::Avis(l) => {
                self.arrivees(&l);
                let vus = self.lu.elapsed().as_secs();
                self.ciel.neufs = l.iter().filter(|a| a.age < vus).count();
                self.ciel.piles = empiler(l);
            }
            Nouvelle::Services(l) => {
                self.repondre_services(&l);
                self.ciel.services = l;
            }
            Nouvelle::Meteo(m) => return self.repondre("Météo", m),
            Nouvelle::Consigne(c) => return self.obeir(c),
            Nouvelle::Muettes(l) => return self.taire(l),
            Nouvelle::Ranges(l) => return self.ranges(&l),
            Nouvelle::Ondes(wifi, o) => return self.recevoir_ondes(wifi, o),
            Nouvelle::Souci(m) => return self.inquieter(m),
            Nouvelle::Traduit(r) => {
                self.ciel.traduction = r.map_or_else(Traduction::Ratee, Traduction::Faite);
            }
            Nouvelle::Posee(m) => {
                self.calque.posee = m;
                return self.rafraichir_calque();
            }
            Nouvelle::Fichiers(l) => {
                self.calque.recevoir_fichiers(l);
                return self.rafraichir_calque();
            }
            Nouvelle::Recopiee(id) => self.ciel.recopiee = id,
            Nouvelle::Page(nom, f) => self.recevoir_page(nom, f),
            Nouvelle::Colle(t) => return self.coller_ciel(&t),
            Nouvelle::Sources(l) if self.prise.is_none() => self.ciel.sources = l,
            Nouvelle::Sources(_) => return,
            Nouvelle::SousTitre(l) => return self.sous_titrer(&l),
            Nouvelle::SousTitresFinis => return self.finir_direct(),
            Nouvelle::Presence(parti) => return self.noter_presence(parti),
            Nouvelle::Explique => return self.expliquer(),
            Nouvelle::Parole(l) => return self.entendre(&l),
            Nouvelle::Muette => {
                let solide = self.voix.finie();
                self.parole.eteindre();
                if solide && voix::voulue() && self.amb.garde.mode.ecoute() {
                    self.parler("ecouter");
                }
                self.peindre_barre();
            }
        }
        if self.ciel.ouvert {
            self.image = Instant::now();
            self.ciel.ajuster();
            self.peindre_ciel();
        }
    }

    fn reserver(&mut self, nouvelle: bool) {
        let mut d = APPBARDATA {
            cbSize: size_of::<APPBARDATA>() as u32,
            hWnd: self.barre,
            uCallbackMessage: RAPPEL,
            uEdge: ABE_TOP,
            ..Default::default()
        };
        let h = (HAUTEUR * echelle(self.barre)).round() as i32;
        unsafe {
            if nouvelle {
                SHAppBarMessage(ABM_NEW, &mut d);
            }
            d.rc = RECT {
                left: 0,
                top: 0,
                right: GetSystemMetrics(SM_CXSCREEN),
                bottom: h,
            };
            SHAppBarMessage(ABM_QUERYPOS, &mut d);
            d.rc.bottom = d.rc.top + h;
            if d.rc == self.zone && !nouvelle {
                return;
            }
            SHAppBarMessage(ABM_SETPOS, &mut d);
        }
        self.zone = d.rc;
        let l = d.rc.right - d.rc.left;
        let taille = (l as u32, h as u32);
        if self
            .s_barre
            .redimensionner(taille, echelle(self.barre))
            .is_err()
        {
            renaitre();
        }
        self.peindre_barre();
        let _ = unsafe {
            SetWindowPos(
                self.barre,
                Some(HWND_TOPMOST),
                d.rc.left,
                d.rc.top,
                l,
                h,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            )
        };
    }

    fn fermer(&mut self) {
        if self.ouvert.take().is_none() {
            return;
        }
        etat::DETAILS.store(false, Relaxed);
        (self.arme, self.prise, self.survol) = (None, None, None);
        self.amb.saisie = None;
        self.amb.souci.clear();
        let _ = unsafe { ShowWindow(self.panneau, SW_HIDE) };
        self.peindre_barre();
    }

    fn ouvrir(&mut self, q: Quoi) {
        self.fermer_ciel();
        if self.ouvert == Some(q) {
            self.fermer();
            return;
        }
        self.ouvert = Some(q);
        self.arme = None;
        self.mois = Mois {
            annee: i32::from(self.heure.annee),
            mois: u32::from(self.heure.mois),
        };
        self.completer(q);
        etat::DETAILS.store(true, Relaxed);
        self.peindre();
        let e = echelle(self.barre);
        let largeur = (self.zone.right - self.zone.left) as f32 / e;
        let milieu = self
            .z_barre
            .iter()
            .find(|z| z.action == Action::Panneau(q))
            .map_or(largeur, |z| z.b.x + z.b.l / 2.0);
        let x = (milieu - PANNEAU / 2.0).clamp(8.0, largeur - PANNEAU - 8.0);
        let duree = if mouvement() { 0.16 } else { 0.0 };
        let _ = self.s_panneau.apparaitre(&self.r, duree);
        unsafe {
            let _ = SetWindowPos(
                self.panneau,
                Some(HWND_TOPMOST),
                self.zone.left + (x * e) as i32,
                self.zone.bottom + (8.0 * e) as i32,
                0,
                0,
                SWP_NOSIZE | SWP_SHOWWINDOW,
            );
            let _ = SetForegroundWindow(self.panneau);
        }
    }

    fn completer(&mut self, q: Quoi) {
        match q {
            Quoi::Son => self.etat.sorties = machine::sorties(),
            Quoi::Batterie => {
                self.etat.luminosite = machine::lire_luminosite();
                self.etat.energie = machine::lire_energie();
            }
            Quoi::Systeme => {
                self.etat.memoire = machine::memoire();
                self.etat.disques = machine::disques();
                self.etat.gourmands = machine::gourmands(&mut self.noms, 4);
            }
            Quoi::Wifi => {
                self.facteur.ondes(true);
                self.facteur.sonder();
            }
            Quoi::Bluetooth => self.facteur.ondes(false),
            Quoi::Reglages => self.amb.demarrage = systeme::au_demarrage(),
            Quoi::Calendrier | Quoi::Arret => {}
        }
    }

    fn agir(&mut self, a: Action) {
        let arme = self.arme.take();
        match a {
            Action::Demarrer if self.calque.mode.is_none() => return self.ouvrir_lanceur(true),
            Action::Demarrer => return self.cacher_calque(),
            Action::Ciel => return self.ouvrir_ciel(),
            Action::Accueil => self.choisir(None),
            Action::Onglet(o) => {
                self.choisir((self.ciel.onglet != Some(o)).then_some(o));
            }
            Action::Message(i) => self.ouvrir_message(i),
            Action::OuvrirMessage => {
                if let Some(m) = &self.ciel.message {
                    ouvrir_avis(&m.cible);
                }
                return self.fermer_ciel();
            }
            Action::Retour => self.revenir(),
            Action::Mail => self.ecrire_mail(),
            Action::Feuille(i) => self.agir_page(i),
            Action::Filtre(f) => {
                self.ciel.filtre = f;
                self.ciel.defiler(0.0);
                self.ciel.ajuster();
                self.image = Instant::now();
            }
            Action::Service(i) => {
                if let Some(s) = self.ciel.services.get(i)
                    && s.adresse.starts_with("https://")
                {
                    ouvrir_chemin(&s.adresse);
                }
                return self.fermer_ciel();
            }
            Action::Traduire(langue) => {
                if !matches!(self.ciel.traduction, Traduction::Attente) {
                    self.ciel.traduction = Traduction::Attente;
                    self.facteur.traduire(langue);
                }
            }
            Action::CopierTraduction => {
                if let Traduction::Faite(t) = &self.ciel.traduction {
                    self.facteur.copier(t.clone());
                }
            }
            Action::SousTitres => self.basculer_direct(),
            Action::Copie(i) => {
                if let Some(c) = self.ciel.copies.as_ref().and_then(|l| l.get(i)) {
                    self.facteur.recopier(c.id.clone());
                }
            }
            Action::Parler if self.parole.active() => self.voix.dire("stop"),
            Action::Parler => self.parler("parler"),
            Action::Ecouter => {
                let oui = !self.parole.micro();
                voix::vouloir(oui);
                if oui {
                    self.parler("ecouter");
                } else {
                    self.voix.dire("couper");
                }
            }
            Action::Timbre if self.parole.yandere => self.parler("voix normale"),
            Action::Timbre => self.parler("voix yandere"),
            Action::Accord(oui) => self.voix.dire(if oui { "oui" } else { "non" }),
            Action::Pause => self.commander(Ordre::Pause),
            Action::Precedent => self.commander(Ordre::Precedent),
            Action::Suivant => self.commander(Ordre::Suivant),
            Action::Bureau(n) => {
                if let Some(h) = bureaux() {
                    let _ = unsafe { PostMessageW(Some(h), ALLER, WPARAM(n as usize), LPARAM(0)) };
                }
            }
            Action::Panneau(q) => return self.ouvrir(q),
            Action::Cachees => {
                let z = self.z_barre.iter().find(|z| z.action == a);
                let e = echelle(self.barre);
                let x = z.map_or(0.0, |z| (z.b.x + z.b.l / 2.0) * e) as i32;
                cachees::basculer(self.zone.left + x, self.zone.bottom + (8.0 * e) as i32);
            }
            Action::Radio(wifi) => {
                let o = &self.amb.ondes;
                let oui = if wifi { o.wifi } else { o.bluetooth } == Some(true);
                self.facteur.radio(wifi, !oui);
            }
            Action::Reseau(i) => self.joindre(i),
            Action::Appareil(i) => self.relier(i),
            Action::Vpn => {
                let oui = self.amb.ondes.vpn == Some(true);
                self.facteur.vpn(!oui);
            }
            Action::Windows(Quoi::Wifi) if self.amb.ondes.cache => {
                ouvrir_reglage(w!("ms-settings:privacy-location"));
            }
            Action::Windows(Quoi::Wifi) => ouvrir_reglage(w!("ms-settings:network-wifi")),
            Action::Windows(_) => ouvrir_reglage(w!("ms-settings:bluetooth")),
            Action::Claude => {
                self.facteur.aller("Claude".into());
                montrer_terminal();
            }
            Action::Cible => {
                if let Some((adresse, _)) = &self.etat.cible {
                    self.facteur.copier(adresse.clone());
                }
            }
            Action::Temoin(camera) => ouvrir_reglage(if camera {
                w!("ms-settings:privacy-webcam")
            } else {
                w!("ms-settings:privacy-microphone")
            }),
            Action::Regle(r) => self.regler_regle(r),
            Action::Demarrage => {
                systeme::demarrer_avec_windows(!self.amb.demarrage);
                self.amb.demarrage = systeme::au_demarrage();
            }
            Action::Teinte(nom) => {
                let _ = garder_palette(nom);
                self.relire();
            }
            Action::Mode(m) => return self.passer(m, ""),
            Action::Combat if self.amb.combat.is_some() => self.arreter_combat(false),
            Action::Combat => self.combattre(COMBAT),
            Action::Volume | Action::Luminosite | Action::Source(_) => {}
            Action::Couper => {
                if let Some((n, muet)) = self.etat.volume {
                    machine::couper(!muet);
                    self.etat.volume = Some((n, !muet));
                }
            }
            Action::Sortie(i) => {
                if let Some(s) = self.etat.sorties.get(i) {
                    machine::choisir_sortie(&s.id);
                }
                self.etat.sorties = machine::sorties();
            }
            Action::Energie(n) => {
                machine::regler_energie(n);
                self.etat.energie = machine::lire_energie();
            }
            Action::Eveil => {
                self.eveil = !self.eveil;
                machine::eveil(self.eveil || self.amb.garde.mode.eveil());
            }
            Action::Mois(n) => self.mois = self.mois.decaler(n),
            Action::Verrouiller => return self.verrouiller(),
            Action::Dormir => return self.endormir(),
            Action::Finir(f) if arme == Some(f) => return self.partir(f),
            Action::Finir(f) => self.arme = Some(f),
        }
        self.peindre();
    }

    fn parler(&mut self, ordre: &str) {
        let dort = self.parole.humeur == Humeur::Eteinte;
        if self.voix.reveiller(self.facteur) {
            self.voix.dire(ordre);
            if dort {
                self.parole.humeur = Humeur::Reveil;
            }
        }
    }

    fn entendre(&mut self, ligne: &str) {
        let avant = self.parole.clone();
        match self.parole.lire(ligne) {
            Some(parole::Ordre::Volume { valeur, relatif }) => {
                let base = self.etat.volume.map_or(0.0, |v| v.0);
                let n = if relatif { base + valeur } else { valeur }.clamp(0.0, 1.0);
                machine::regler_volume(n);
                self.etat.volume = Some((n, false));
                self.peindre_barre();
            }
            Some(parole::Ordre::Mode(m)) => {
                if let Some(c) = consigne(&format!("mode {m}")) {
                    self.obeir(c);
                }
            }
            Some(parole::Ordre::Musique(q)) => {
                let joue = self.musique.as_ref().is_some_and(|m| m.joue);
                match q.as_str() {
                    "suivante" => self.commander(Ordre::Suivant),
                    "precedente" => self.commander(Ordre::Precedent),
                    "pause" if joue => self.commander(Ordre::Pause),
                    "lecture" if !joue => self.commander(Ordre::Pause),
                    _ => {}
                }
            }
            None if avant != self.parole => {
                self.peindre_barre();
                if self.ciel.onglet == Some(Onglet::Parler) {
                    self.peindre_ciel();
                }
            }
            None => {}
        }
    }

    fn ordonner(&mut self, o: Ordonne) {
        let mode = self.calque.mode;
        match o {
            Ordonne::Lanceur if mode == Some(Mode::Lanceur) => self.cacher_calque(),
            Ordonne::Neuf if mode == Some(Mode::Neuf) => self.cacher_calque(),
            Ordonne::Lanceur => self.ouvrir_lanceur(false),
            Ordonne::Neuf => {
                self.relever();
                let z = machine::place();
                let zone = Cadre {
                    x: z.left as f32,
                    y: z.top as f32,
                    l: (z.right - z.left) as f32,
                    h: (z.bottom - z.top) as f32,
                };
                let ici = bureau_actuel();
                self.calque.ouvrir_neuf(self.dock.vitres(), ici, zone);
                self.montrer_calque();
            }
            Ordonne::Suivante | Ordonne::Precedente => {
                let recule = o == Ordonne::Precedente;
                if mode == Some(Mode::Fenetres) {
                    self.calque.avancer(if recule { -1 } else { 1 });
                    self.peindre_calque();
                } else {
                    self.relever();
                    self.calque.ouvrir_fenetres(self.dock.vitres(), recule);
                    self.montrer_calque();
                }
            }
            Ordonne::Valider if mode == Some(Mode::Fenetres) => self.valider_calque(),
            Ordonne::Annuler => self.cacher_calque(),
            Ordonne::Raccourcis => self.montrer_raccourcis(),
            Ordonne::Verrou => self.verrouiller(),
            Ordonne::Fiche => self.regler_regle(Regle::Fiche),
            Ordonne::Valider => {}
        }
    }

    fn ouvrir_lanceur(&mut self, coin: bool) {
        self.calque.ouvrir_lanceur(coin);
        self.facteur.copies();
        self.facteur.applis();
        self.montrer_calque();
    }

    fn ecran(&self) -> (f32, f32) {
        let e = echelle(self.barre);
        let h = unsafe { GetSystemMetrics(SM_CYSCREEN) } - self.zone.bottom;
        ((self.zone.right - self.zone.left) as f32 / e, h as f32 / e)
    }

    fn montrer_calque(&mut self) {
        self.fermer();
        self.fermer_ciel();
        self.placer_calque();
        let (e, ecran) = (echelle(self.barre), self.ecran());
        self.calque.refleter(self.fenetre_calque, ecran, e);
        self.peindre_calque();
        let duree = if mouvement() { 0.12 } else { 0.0 };
        let _ = self.s_calque.apparaitre(&self.r, duree);
        let assis = self.calque.mode == Some(Mode::Fenetres);
        unsafe {
            let _ = ShowWindow(self.verre_calque, SW_SHOWNOACTIVATE);
            let _ = ShowWindow(
                self.fenetre_calque,
                if assis { SW_SHOWNOACTIVATE } else { SW_SHOW },
            );
            if !assis {
                guet::neutre();
                let _ = SetForegroundWindow(self.fenetre_calque);
            }
        }
    }

    fn placer_calque(&mut self) {
        let (e, ecran) = (echelle(self.barre), self.ecran());
        let b = self.calque.taille(ecran);
        let taille = ((b.l * e).round() as u32, (b.h * e).round() as u32);
        if self.s_calque.redimensionner(taille, e).is_err() {
            renaitre();
        }
        let rond = match self.calque.mode {
            Some(Mode::Neuf) => 0,
            _ => (40.0 * e) as i32,
        };
        let (l, h) = (taille.0 as i32, taille.1 as i32);
        unsafe {
            let g = CreateRoundRectRgn(0, 0, l + 1, h + 1, rond, rond);
            SetWindowRgn(self.verre_calque, Some(g), true);
            let (x, y) = (
                self.zone.left + (b.x * e).round() as i32,
                self.zone.bottom + (b.y * e).round() as i32,
            );
            for (h_fenetre, dessus) in [
                (self.fenetre_calque, HWND_TOPMOST),
                (self.verre_calque, self.fenetre_calque),
            ] {
                let _ = SetWindowPos(h_fenetre, Some(dessus), x, y, l, h, SWP_NOACTIVATE);
            }
        }
        let voulues = self.calque.images();
        self.dock.vouloir(voulues, self.barre.0 as isize, DESSIN);
        self.peindre_calque();
    }

    fn rafraichir_calque(&mut self) {
        if self.calque.mode == Some(Mode::Lanceur) {
            self.placer_calque();
        }
    }

    fn peindre_calque(&mut self) {
        if self.calque.mode.is_none() {
            return;
        }
        let ecran = self.ecran();
        let (calque, dock, p) = (&mut self.calque, &self.dock, &self.palette);
        let r = self.s_calque.dessiner(&self.r, true, |t| {
            calque.dessiner(t, p, dock, ecran);
        });
        if r.is_err() {
            renaitre();
        }
    }

    fn cacher_calque(&mut self) {
        if self.calque.mode.is_some() {
            self.calque.fermer();
            for h in [self.fenetre_calque, self.verre_calque] {
                let _ = unsafe { ShowWindow(h, SW_HIDE) };
            }
        }
    }

    fn rouler_calque(&mut self, pas: i32) {
        if self.calque.en_menu() {
            self.calque.rouler(pas);
            self.placer_calque();
        }
    }

    fn poser(&mut self) {
        if let Some(Suite::Poser(a)) = self.calque.poser() {
            self.facteur.poser(a);
        }
    }

    fn valider_calque(&mut self) {
        let Some(s) = self.calque.valider() else {
            return;
        };
        self.cacher_calque();
        match s {
            Suite::Appli(c) => dock::lancer(&c),
            Suite::Ouvrir(c) => ouvrir_chemin(&c),
            Suite::Copier(t) => self.facteur.copier(t),
            Suite::Recopier(id) => self.facteur.recopier(id),
            Suite::Commande(c) => {
                let c = c.replace(';', "\\;");
                systeme::terminal(&[
                    "-w",
                    "0",
                    "new-tab",
                    "powershell.exe",
                    "-NoExit",
                    "-Command",
                    &c,
                ]);
            }
            Suite::Arret => self.ouvrir(Quoi::Arret),
            Suite::Poser(a) => self.facteur.poser(a),
            Suite::Fenetre(h) => activer(HWND(h as *mut _)),
            Suite::Bureau(n) => self.agir(Action::Bureau(n)),
        }
    }

    fn taper(&mut self, c: char) {
        match self.calque.mode {
            Some(Mode::Lanceur) => {
                self.calque.ecrire(c);
                if self.calque.veut_des_fichiers() {
                    self.facteur.fichiers();
                }
                self.placer_calque();
            }
            Some(Mode::Neuf) => {
                if let Some(n @ 1..=9) = c.to_digit(10) {
                    self.cacher_calque();
                    self.agir(Action::Bureau(n as i32));
                }
            }
            _ => {}
        }
    }

    fn touche_calque(&mut self, t: VIRTUAL_KEY) {
        match t {
            VK_ESCAPE => return self.cacher_calque(),
            VK_RETURN => return self.valider_calque(),
            VK_UP => self.calque.fleche(0, -1),
            VK_DOWN => self.calque.fleche(0, 1),
            VK_LEFT => self.calque.fleche(-1, 0),
            VK_RIGHT => self.calque.fleche(1, 0),
            VK_TAB => {
                let maj = unsafe { GetKeyState(VK_SHIFT.0.into()) } < 0;
                let pas = if maj { -1 } else { 1 };
                if self.calque.en_menu() {
                    self.calque.tourner(pas);
                } else {
                    self.calque.avancer(pas);
                }
            }
            VK_NEXT => return self.rouler_calque(4),
            VK_PRIOR => return self.rouler_calque(-4),
            VK_DELETE => return self.taper('\u{7f}'),
            _ => return,
        }
        self.placer_calque();
    }

    fn souris_calque(&mut self, m: u32, l: LPARAM) {
        let e = echelle(self.barre);
        let x = f32::from(l.0 as i16) / e;
        let y = f32::from((l.0 >> 16) as i16) / e;
        let change = self.calque.viser(x, y);
        if m == WM_RBUTTONUP {
            self.poser();
        } else if m == WM_LBUTTONUP {
            if self.calque.toucher_rayon(x, y) {
                self.placer_calque();
            } else if self.calque.dessus(x, y) {
                self.valider_calque();
            } else {
                self.cacher_calque();
            }
        } else if change {
            self.peindre_calque();
        }
    }

    fn commander(&self, o: Ordre) {
        let _ = self.regie.send(o);
    }

    fn jouer(&mut self, mut m: Option<Morceau>) {
        if let Some(m) = &mut m {
            self.fiche.caler(m);
        }
        let joue = m.as_ref().is_some_and(|m| m.joue);
        self.musique = m;
        self.changer_jaquette();
        if joue {
            unsafe { SetTimer(Some(self.barre), MUSIQUE, IMAGE, None) };
        } else {
            let _ = unsafe { KillTimer(Some(self.barre), MUSIQUE) };
            ecoute::ecouter(false);
        }
        self.chanter();
        self.peindre();
        self.peindre_fiche();
    }

    fn chanter(&mut self) {
        let Some(m) = &self.musique else { return };
        if m.joue {
            ecoute::ecouter(self.amb.regles.a(Regle::Spectre) && !self.plein);
            let dt = self.mesure.elapsed().as_secs_f32().min(0.2);
            self.mesure = Instant::now();
            lisser(&mut self.spectre, &ecoute::niveaux(), dt);
        }
        let ligne = vues::chantee(m);
        let nouvelle = ligne != self.chant.ligne;
        if nouvelle {
            self.chant.avant = std::mem::replace(&mut self.chant.ligne, ligne);
            self.passage = Instant::now();
        }
        let t = if mouvement() {
            (self.passage.elapsed().as_secs_f32() / PASSAGE).min(1.0)
        } else {
            1.0
        };
        self.chant.passage = 1.0 - (1.0 - t).powi(3);
        self.peindre_barre();
        if nouvelle && self.ciel.onglet == Some(Onglet::Musique) {
            self.peindre_ciel();
        }
    }

    fn regler(&mut self, a: Action, part: f32) {
        let part = (part.clamp(0.0, 1.0) * 100.0).round() / 100.0;
        match a {
            Action::Volume if self.etat.volume != Some((part, false)) => {
                machine::regler_volume(part);
                self.etat.volume = Some((part, false));
            }
            Action::Luminosite => {
                let n = (part * 100.0).max(1.0) as u8;
                etat::LUMINOSITE.store(i32::from(n), Relaxed);
                self.etat.luminosite = Some(n);
            }
            Action::Source(i) => {
                let Some(s) = self.ciel.sources.get_mut(i).filter(|s| s.volume != part) else {
                    return;
                };
                s.volume = part;
                machine::regler_source(s);
            }
            _ => return,
        }
        self.peindre();
    }

    fn valeur(&self, a: Action) -> Option<f32> {
        match a {
            Action::Volume | Action::Panneau(Quoi::Son) => self.etat.volume.map(|v| v.0),
            Action::Luminosite => self.etat.luminosite.map(|n| f32::from(n) / 100.0),
            Action::Source(i) => self.ciel.sources.get(i).map(|s| s.volume),
            _ => None,
        }
    }

    fn pas(&mut self, a: Action, sens: f32) {
        let cible = if a == Action::Panneau(Quoi::Son) {
            Action::Volume
        } else {
            a
        };
        if let Some(v) = self.valeur(a) {
            self.regler(cible, v + 0.05 * sens);
        }
    }

    fn zones(&self, h: HWND) -> &[Zone] {
        if h == self.barre {
            &self.z_barre
        } else if h == self.fenetre_ciel {
            &self.z_ciel
        } else {
            &self.z_panneau
        }
    }

    fn sous(&self, h: HWND, x: f32, y: f32) -> Option<(Action, Boite)> {
        self.zones(h)
            .iter()
            .find(|z| z.b.contient(x, y))
            .map(|z| (z.action, z.b))
    }

    fn souris(&mut self, h: HWND, m: u32, l: LPARAM) {
        let e = echelle(self.barre);
        let x = f32::from(l.0 as i16) / e;
        let y = f32::from((l.0 >> 16) as i16) / e;
        let trouve = self.sous(h, x, y);
        let tirer = |a: &Self| {
            a.zones(h)
                .iter()
                .find(|z| Some(z.action) == a.prise)
                .map(|z| (z.action, (x - z.b.x - 8.0) / (z.b.l - 16.0)))
        };
        match m {
            WM_LBUTTONDOWN => {
                cachees::retenir();
                if let Some((a @ (Action::Volume | Action::Luminosite | Action::Source(_)), _)) =
                    trouve
                {
                    self.prise = Some(a);
                    unsafe { SetCapture(h) };
                    if let Some((a, v)) = tirer(self) {
                        self.regler(a, v);
                    }
                }
            }
            WM_MOUSEMOVE if self.prise.is_some() => {
                if let Some((a, v)) = tirer(self) {
                    self.regler(a, v);
                }
            }
            WM_MOUSEMOVE => {
                let mut suivi = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: h,
                    dwHoverTime: 0,
                };
                let _ = unsafe { TrackMouseEvent(&mut suivi) };
                self.survoler(trouve.map(|t| t.0));
            }
            WM_LBUTTONUP => {
                if self.prise.take().is_some() {
                    let _ = unsafe { ReleaseCapture() };
                } else if let Some((a, _)) = trouve {
                    self.agir(a);
                } else if h == self.fenetre_ciel && y > self.ciel.bas() {
                    self.fermer_ciel();
                }
            }
            WM_RBUTTONUP if trouve.is_some_and(|t| t.0 == Action::Ciel) => {
                self.ouvrir(Quoi::Reglages);
            }
            WM_MBUTTONUP if trouve.is_some_and(|t| t.0 == Action::Panneau(Quoi::Son)) => {
                self.agir(Action::Couper);
            }
            _ => {}
        }
    }

    fn fusionner(&mut self) {
        if !self.ciel.cache() {
            return;
        }
        let y = self.zone.bottom + 3;
        let agrandie = [1, 2, 3].iter().any(|i| {
            let x = self.zone.left + (self.zone.right - self.zone.left) * i / 4;
            unsafe { IsZoomed(GetAncestor(WindowFromPoint(POINT { x, y }), GA_ROOT)) }.as_bool()
        });
        let c = agrandie
            .then(|| machine::bande(self.zone.left, y, self.zone.right))
            .and_then(|l| dominante(&l));
        if c != self.fusion {
            self.fusion = c;
            self.peindre_barre();
        }
    }

    fn survoler(&mut self, a: Option<Action>) {
        if a != self.survol {
            self.survol = a;
            self.peindre();
        }
    }

    fn clavier(&mut self, t: VIRTUAL_KEY) {
        if self.amb.saisie.is_some() {
            if t == VK_ESCAPE {
                self.amb.saisie = None;
                self.peindre_panneau();
            }
            return;
        }
        let ecrit = self.ciel.ouvert && self.ciel.invite().is_some();
        match t {
            VK_SPACE if ecrit => {}
            VK_RETURN if ecrit && !self.ciel.champ.is_empty() => {}
            VK_ESCAPE if ecrit && !self.ciel.champ.is_empty() => {
                self.ciel.champ.clear();
                self.peindre_ciel();
            }
            VK_ESCAPE if self.ciel.ouvert && self.ciel.onglet.is_some() => self.choisir(None),
            VK_ESCAPE => {
                self.fermer();
                self.fermer_ciel();
            }
            VK_TAB | VK_DOWN | VK_UP => {
                let liste = if self.ciel.ouvert {
                    &self.z_ciel
                } else {
                    &self.z_panneau
                };
                let n = liste.len();
                if n == 0 {
                    return;
                }
                let maj = unsafe { GetKeyState(VK_SHIFT.0.into()) } < 0;
                let ici = liste.iter().position(|z| Some(z.action) == self.survol);
                let suivant = match (ici, t == VK_UP || maj) {
                    (None, false) => 0,
                    (None, true) => n - 1,
                    (Some(i), false) => (i + 1) % n,
                    (Some(i), true) => (i + n - 1) % n,
                };
                self.survoler(Some(liste[suivant].action));
            }
            VK_LEFT | VK_RIGHT => {
                if let Some(a) = self.survol {
                    self.pas(a, if t == VK_RIGHT { 1.0 } else { -1.0 });
                }
            }
            VK_RETURN | VK_SPACE => {
                if let Some(a) = self.survol {
                    self.agir(a);
                }
            }
            _ => {}
        }
    }

    fn recevoir(&mut self, mut e: Etat) {
        if self.prise.is_some() {
            e.volume = self.etat.volume;
            e.luminosite = self.etat.luminosite;
        }
        if e.disques.is_empty() {
            e.disques = std::mem::take(&mut self.etat.disques);
            e.gourmands = std::mem::take(&mut self.etat.gourmands);
            e.sorties = std::mem::take(&mut self.etat.sorties);
            (e.memoire, e.luminosite, e.energie) =
                (self.etat.memoire, self.etat.luminosite, self.etat.energie);
        }
        self.courant(&e);
        self.etat = e;
        self.peindre();
    }

    fn suivre(&mut self, h: HWND, changement: bool) {
        if [
            self.barre,
            self.panneau,
            self.fenetre_ciel,
            self.fenetre_dock,
            self.verre,
            self.fenetre_calque,
            self.verre_calque,
            self.fenetre_rideau,
            self.fenetre_bandeaux,
            self.fenetre_carte,
            self.fenetre_fiche,
        ]
        .contains(&h)
            || self.cadre.a_moi(h)
            || self.envol.est(h)
            || (!changement && h.0 as isize != self.active)
        {
            return;
        }
        if cachees::est_volet(h) {
            return;
        }
        let (chemin, mut titre) = machine::fenetre(h);
        self.active = h.0 as isize;
        if changement {
            self.relever();
            self.peindre_dock();
            self.contourer();
            self.encadrer();
        }
        let bureau = titre.is_empty() || titre == "Program Manager";
        let appli = if bureau && chemin.to_lowercase().ends_with("explorer.exe") {
            titre.clear();
            "Bureau".to_string()
        } else {
            self.noms.de(&chemin)
        };
        if (&appli, &titre) != (&self.appli, &self.titre) {
            (self.appli, self.titre) = (appli, titre);
            self.peindre_barre();
        }
    }
}

fn montrer_terminal() {
    unsafe {
        if let Ok(h) = FindWindowW(w!("CASCADIA_HOSTING_WINDOW_CLASS"), None) {
            if IsIconic(h).as_bool() {
                let _ = ShowWindow(h, SW_RESTORE);
            }
            let _ = SetForegroundWindow(h);
        }
    }
}

fn activer(h: HWND) {
    unsafe {
        guet::neutre();
        if IsIconic(h).as_bool() {
            let _ = ShowWindow(h, SW_RESTORE);
        }
        let _ = SetForegroundWindow(h);
    }
}

fn ouvrir_avis(cible: &str) {
    if cible.contains(":\\") {
        ouvrir_chemin(cible);
    } else if !cible.is_empty() {
        dock::lancer(cible.trim_start_matches("FirefoxToast-"));
    }
}

fn ouvrir_chemin(c: &str) {
    let c = large(c);
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        unsafe { ShellExecuteW(None, w!("open"), ptr(&c), None, None, SW_SHOWNORMAL) };
    });
}

fn finir(code: u32) {
    let _ = unsafe { TerminateProcess(GetCurrentProcess(), code) };
}

fn renaitre() {
    if let Ok(moi) = std::env::current_exe() {
        liberer();
        std::thread::sleep(Duration::from_secs(2));
        let _ = Command::new(moi).spawn();
    }
    finir(1);
}

fn liberer() {
    systeme::rendre_bannieres();
    systeme::chaleur(false);
    cachees::effacer_windows(false);
    if let Ok(h) = unsafe { FindWindowW(w!("h1c-barre"), None) } {
        let mut d = APPBARDATA {
            cbSize: size_of::<APPBARDATA>() as u32,
            hWnd: h,
            ..Default::default()
        };
        unsafe {
            SHAppBarMessage(ABM_REMOVE, &mut d);
            let _ = DestroyWindow(h);
        }
    }
}

fn avec(f: impl FnOnce(&mut Application)) -> bool {
    APP.with(|a| {
        a.try_borrow_mut()
            .is_ok_and(|mut a| a.as_mut().map(f).is_some())
    })
}

unsafe extern "system" fn evenement(
    _: HWINEVENTHOOK,
    e: u32,
    h: HWND,
    objet: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    if objet == 0 {
        avec(|a| a.suivre(h, e == EVENT_SYSTEM_FOREGROUND));
    }
}

unsafe extern "system" fn fenetre_dock(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_MOUSEMOVE | WM_LBUTTONUP | WM_MBUTTONUP | WM_RBUTTONUP => {
            avec(|a| a.souris_dock(m, l));
            LRESULT(0)
        }
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        _ => unsafe { DefWindowProcW(h, m, w, l) },
    }
}

unsafe extern "system" fn fenetre_calque(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_CHAR => {
            if let Some(c) = char::from_u32(w.0 as u32) {
                avec(|a| a.taper(c));
            }
        }
        WM_KEYDOWN => {
            avec(|a| a.touche_calque(VIRTUAL_KEY(w.0 as u16)));
        }
        WM_MOUSEWHEEL => {
            let pas = if (w.0 >> 16) as i16 > 0 { -1 } else { 1 };
            avec(|a| a.rouler_calque(pas));
        }
        WM_MOUSEMOVE | WM_LBUTTONUP | WM_RBUTTONUP => {
            avec(|a| a.souris_calque(m, l));
        }
        WM_ACTIVATE if w.0 & 0xffff == 0 => {
            avec(Application::cacher_calque);
        }
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        _ => return unsafe { DefWindowProcW(h, m, w, l) },
    }
    LRESULT(0)
}

unsafe extern "system" fn fenetre_rideau(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_KEYDOWN if guet::VERROU.load(Relaxed) => {
            avec(|a| a.taper_code(w.0 as u32));
            LRESULT(0)
        }
        WM_KEYDOWN if matches!(VIRTUAL_KEY(w.0 as u16), VK_LWIN | VK_RWIN) => LRESULT(0),
        WM_LBUTTONUP | WM_RBUTTONUP | WM_KEYDOWN => {
            avec(Application::baisser_rideau);
            LRESULT(0)
        }
        WM_SETCURSOR => {
            unsafe { SetCursor(None) };
            LRESULT(1)
        }
        _ => unsafe { DefWindowProcW(h, m, w, l) },
    }
}

unsafe extern "system" fn fenetre_bandeaux(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_MOUSEMOVE | WM_LBUTTONUP | WM_RBUTTONUP => {
            avec(|a| a.souris_bandeaux(m, l));
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            avec(|a| a.viser_bandeau(None));
            LRESULT(0)
        }
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        _ => unsafe { DefWindowProcW(h, m, w, l) },
    }
}

fn recevoir_ordre(l: LPARAM) -> bool {
    let d = unsafe { &*(l.0 as *const COPYDATASTRUCT) };
    if d.dwData != ORDRE_ECRIT || d.lpData.is_null() || d.cbData > 2000 {
        return false;
    }
    let octets = unsafe { std::slice::from_raw_parts(d.lpData.cast::<u8>(), d.cbData as usize) };
    let Some(c) = consigne(&String::from_utf8_lossy(octets)) else {
        return false;
    };
    avec(|a| a.facteur.poster(Nouvelle::Consigne(c)))
}

unsafe extern "system" fn seuil(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_MOUSEMOVE => {
            let mut neuve = false;
            avec(|a| neuve = a.entree.bouge());
            if neuve {
                unsafe { SetTimer(Some(h), ENTREE, 80, None) };
            }
            LRESULT(0)
        }
        WM_TIMER => {
            let mut p = POINT::default();
            avec(|a| a.entree.sonne());
            unsafe {
                let _ = KillTimer(Some(h), ENTREE);
                let _ = GetCursorPos(&mut p);
                if WindowFromPoint(p) == h && GetAsyncKeyState(VK_LBUTTON.0.into()) >= 0 {
                    avec(Application::montrer_dock);
                }
            }
            LRESULT(0)
        }
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        _ => unsafe { DefWindowProcW(h, m, w, l) },
    }
}

unsafe extern "system" fn fenetre(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_COPYDATA => return LRESULT(recevoir_ordre(l).into()),
        WM_WTSSESSION_CHANGE if matches!(w.0 as u32, WTS_SESSION_LOCK | WTS_SESSION_UNLOCK) => {
            avec(|a| a.session(w.0 as u32 == WTS_SESSION_LOCK));
        }
        WM_CHAR => {
            if let Some(c) = char::from_u32(w.0 as u32) {
                avec(|a| a.saisir(c));
            }
        }
        WM_LBUTTONDOWN | WM_LBUTTONUP | WM_MBUTTONUP | WM_RBUTTONUP | WM_MOUSEMOVE => {
            avec(|a| a.souris(h, m, l));
        }
        WM_MOUSELEAVE => {
            avec(|a| a.survoler(None));
        }
        WM_MOUSEWHEEL => {
            let sens = f32::from((w.0 >> 16) as i16).signum();
            avec(|a| match a.survol {
                Some(s) if a.valeur(s).is_some() => a.pas(s, sens),
                _ if a.ciel.ouvert => {
                    a.ciel.defiler(-36.0 * sens);
                    a.peindre_ciel();
                }
                _ => {}
            });
        }
        WM_KEYDOWN => {
            avec(|a| a.clavier(VIRTUAL_KEY(w.0 as u16)));
        }
        WM_ACTIVATE if w.0 & 0xffff == 0 => {
            avec(|a| {
                if h == a.panneau {
                    a.fermer();
                } else if h == a.fenetre_ciel {
                    a.fermer_ciel();
                }
            });
        }
        WM_MOUSEACTIVATE => {
            let mut barre = false;
            avec(|a| barre = h == a.barre);
            if barre {
                return LRESULT(MA_NOACTIVATE as isize);
            }
            return unsafe { DefWindowProcW(h, m, w, l) };
        }
        WM_TIMER if w.0 == HORLOGE => {
            let reste = 1000 - u32::from(unsafe { GetLocalTime() }.wMilliseconds);
            unsafe { SetTimer(Some(h), HORLOGE, reste.max(20) + 5, None) };
            avec(|a| {
                let t = maintenant();
                if t != a.heure {
                    a.heure = t;
                    cachees::effacer_windows(true);
                    a.relever();
                    a.peindre_barre();
                    a.chaque_seconde();
                    a.suivre_pages();
                    a.garder_place();
                    if a.ciel.ouvert {
                        if t.seconde.is_multiple_of(4) {
                            a.facteur.infos();
                        }
                        if a.ciel.onglet == Some(Onglet::Musique) {
                            a.peindre_ciel();
                        }
                    }
                }
            });
        }
        WM_TIMER if w.0 == VEILLE => {
            avec(|a| {
                a.veiller();
                a.surveiller_repos();
            });
        }
        WM_TIMER if w.0 == FUSION => {
            avec(|a| {
                a.fusionner();
                a.tenir_cadre();
            });
        }
        WM_TIMER if w.0 == MUSIQUE => {
            avec(Application::chanter);
        }
        WM_DISPLAYCHANGE | WM_DPICHANGED | WM_SETTINGCHANGE => {
            avec(|a| {
                if h == a.barre {
                    a.fermer();
                    a.fermer_ciel();
                    a.reserver(false);
                    a.placer_dock();
                }
            });
        }
        RAPPEL if w.0 as u32 == ABN_POSCHANGED => {
            avec(|a| a.reserver(false));
        }
        RAPPEL if w.0 as u32 == ABN_FULLSCREENAPP => {
            let jeu = l.0 != 0;
            let mut rideau = false;
            avec(|a| {
                rideau = a.amb.a_un_rideau();
                a.plein = jeu && !rideau;
            });
            if rideau {
                return LRESULT(0);
            }
            guet::PLEIN.store(jeu, Relaxed);
            let place = if jeu { HWND_BOTTOM } else { HWND_TOPMOST };
            let options = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
            let _ = unsafe { SetWindowPos(h, Some(place), 0, 0, 0, 0, options) };
        }
        guet::CODE => {
            avec(|a| a.taper_code(w.0 as u32));
        }
        guet::TOUCHE => {
            if let Some(&o) = guet::ORDRES.get(w.0) {
                avec(|a| a.ordonner(o));
            }
        }
        BUREAU => {
            avec(|a| {
                a.bureau = w.0 as i32;
                a.peindre_barre();
            });
        }
        RELIRE => {
            avec(|a| {
                a.relire();
                a.peindre();
            });
        }
        MORCEAU => {
            let m = *unsafe { Box::from_raw(l.0 as *mut Option<Morceau>) };
            avec(|a| a.jouer(m));
        }
        NOUVELLE => {
            let n = *unsafe { Box::from_raw(l.0 as *mut Nouvelle) };
            avec(|a| a.apprendre(n));
        }
        DESSIN => {
            let d = *unsafe { Box::from_raw(l.0 as *mut Dessin) };
            avec(|a| {
                if let Ok(i) = a.s_dock.charger(&d.pixels, d.cote) {
                    a.dock.recevoir(d.cible, i);
                    a.peindre_dock();
                    a.peindre_calque();
                    a.peindre_bandeaux();
                }
            });
        }
        ETAT => {
            let e = *unsafe { Box::from_raw(l.0 as *mut Etat) };
            avec(|a| a.recevoir(e));
        }
        QUITTER | WM_ENDSESSION if m == QUITTER || w.0 != 0 => {
            avec(|a| {
                a.effacer_contour();
                a.envol.finir();
                a.cadre.rendre();
            });
            liberer();
            finir(0);
        }
        _ => {
            if m >= 0xc000 {
                avec(|a| {
                    if m == a.relance && h == a.barre {
                        a.reserver(true);
                    }
                });
            }
            return unsafe { DefWindowProcW(h, m, w, l) };
        }
    }
    LRESULT(0)
}

pub fn lancer(session: bool) -> Result<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let module = GetModuleHandleW(None)?;
        let classes: [(PCWSTR, WNDPROC); 11] = [
            (w!("h1c-barre"), Some(fenetre)),
            (w!("h1c-panneau"), Some(fenetre)),
            (w!("h1c-ciel"), Some(fenetre)),
            (w!("h1c-dock"), Some(fenetre_dock)),
            (w!("h1c-seuil"), Some(seuil)),
            (w!("h1c-calque"), Some(fenetre_calque)),
            (w!("h1c-verre"), Some(seuil)),
            (w!("h1c-rideau"), Some(fenetre_rideau)),
            (w!("h1c-bandeaux"), Some(fenetre_bandeaux)),
            (w!("h1c-paroles"), Some(fiche::procede)),
            (w!("h1c-boutons"), Some(cadre::procede)),
        ];
        for (nom, procede) in classes {
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: procede,
                hInstance: module.into(),
                hCursor: LoadCursorW(None, IDC_ARROW)?,
                lpszClassName: nom,
                ..Default::default()
            });
        }
        let style = WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOREDIRECTIONBITMAP;
        let creer = |style, classe, nom| {
            CreateWindowExW(
                style,
                classe,
                nom,
                WS_POPUP,
                0,
                0,
                320,
                34,
                None,
                None,
                Some(module.into()),
                None,
            )
        };
        let barre = creer(
            style | WS_EX_NOACTIVATE,
            w!("h1c-barre"),
            w!("Barre du haut"),
        )?;
        let panneau = creer(style, w!("h1c-panneau"), w!("Panneau"))?;
        let fenetre_ciel = creer(style, w!("h1c-ciel"), w!("Ciel"))?;
        let fenetre_dock = creer(style | WS_EX_NOACTIVATE, w!("h1c-dock"), w!("Barre du bas"))?;
        let mince = WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_LAYERED;
        let bord = creer(mince, w!("h1c-seuil"), w!("Bord du bas"))?;
        let fond = WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT;
        let verre = creer(fond, w!("h1c-verre"), w!("Verre"))?;
        let calque = creer(style, w!("h1c-calque"), w!("Lanceur"))?;
        let verre_calque = creer(fond, w!("h1c-verre"), w!("Verre"))?;
        let rideau = creer(style, w!("h1c-rideau"), w!("Veille"))?;
        let bandeaux = creer(style | WS_EX_NOACTIVATE, w!("h1c-bandeaux"), w!("Messages"))?;
        let passant = style | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT | WS_EX_LAYERED;
        let carte = creer(passant, w!("h1c-verre"), w!("Morceau"))?;
        let fiche = creer(style | WS_EX_NOACTIVATE, w!("h1c-paroles"), w!("Paroles"))?;
        let sage = WS_EX_TOOLWINDOW | WS_EX_NOREDIRECTIONBITMAP | WS_EX_NOACTIVATE;
        let boutons = creer(sage, w!("h1c-boutons"), w!("Boutons"))?;
        let mut coins = Vec::new();
        for _ in 0..4 {
            let vide = sage | WS_EX_TRANSPARENT | WS_EX_LAYERED;
            let f = creer(vide, w!("h1c-verre"), w!("Coin"))?;
            SetLayeredWindowAttributes(f, COLORREF(0), 255, LWA_ALPHA)?;
            coins.push(f);
        }
        let envol = creer(passant, w!("h1c-verre"), w!("Envol"))?;
        SetLayeredWindowAttributes(envol, COLORREF(0), 255, LWA_ALPHA)?;
        SetLayeredWindowAttributes(carte, COLORREF(0), 255, LWA_ALPHA)?;
        SetLayeredWindowAttributes(bord, COLORREF(0), 1, LWA_ALPHA)?;
        let r = Rendu::new()?;
        let e = echelle(barre);
        let heure = maintenant();
        let amb = Ambiance::lire();
        let mut a = Application {
            lu: Instant::now(),
            fenetre_rideau: rideau,
            s_rideau: Surface::new(&r, rideau, (320, 34), e)?,
            fenetre_bandeaux: bandeaux,
            s_bandeaux: Surface::new(&r, bandeaux, (320, 34), e)?,
            fenetre_carte: carte,
            fenetre_fiche: fiche,
            s_fiche: Surface::new(&r, fiche, (320, 34), e)?,
            fiche: Fiche::lire(),
            direct: Direct::default(),
            presence: Presence::default(),
            envol: Envol::new(envol, Surface::new(&r, envol, (320, 34), 1.0)?),
            cadre: Monture::new(
                (boutons, Surface::new(&r, boutons, (86, 24), e)?),
                coins
                    .into_iter()
                    .map(|f| Ok((f, Surface::new(&r, f, (24, 24), e)?)))
                    .collect::<Result<_>>()?,
            ),
            spectre: [0.0; BANDES],
            mesure: Instant::now(),
            s_carte: Surface::new(&r, carte, (320, 34), e)?,
            s_barre: Surface::new(&r, barre, (320, 34), e)?,
            s_panneau: Surface::new(&r, panneau, (320, 34), e)?,
            s_dock: Surface::new(&r, fenetre_dock, (320, 34), e)?,
            fenetre_dock,
            seuil: bord,
            entree: Entree::default(),
            verre,
            dock: Dock::new(),
            place_dock: RECT::default(),
            loin: 0,
            plein: false,
            image_dock: Instant::now(),
            s_ciel: Surface::new(&r, fenetre_ciel, (320, 34), e)?,
            z_ciel: Vec::new(),
            fenetre_ciel,
            fenetre_calque: calque,
            verre_calque,
            s_calque: Surface::new(&r, calque, (320, 34), e)?,
            calque: Calque::new(),
            ciel: Ciel::default(),
            parole: Parole::default(),
            voix: Voix::default(),
            facteur: Facteur {
                barre: barre.0 as isize,
                message: NOUVELLE,
            },
            image: Instant::now(),
            r,
            barre,
            panneau,
            z_barre: Vec::new(),
            z_panneau: Vec::new(),
            palette: palette(&amb.nom),
            amb,
            etat: Etat {
                volume: machine::lire_volume(),
                batterie: machine::batterie(),
                ..Default::default()
            },
            mois: Mois {
                annee: i32::from(heure.annee),
                mois: u32::from(heure.mois),
            },
            heure,
            survol: None,
            ouvert: None,
            prise: None,
            bureau: bureau_actuel(),
            active: 0,
            appli: String::new(),
            titre: String::new(),
            noms: Noms::default(),
            eveil: false,
            arme: None,
            zone: RECT::default(),
            regie: musique::ecouter(barre.0 as isize, MORCEAU),
            fusion: None,
            musique: None,
            chant: Chant::default(),
            passage: Instant::now(),
            depart: Instant::now(),
            relance: RegisterWindowMessageW(w!("TaskbarCreated")),
        };
        a.voiler();
        a.reserver(true);
        a.relever();
        a.suivre(GetForegroundWindow(), true);
        a.calque.preferer(a.dock.epingles());
        a.facteur.applis();
        guet::guetter(barre.0 as isize);
        crate::editeur::ecouter(a.facteur);
        systeme::suivre_session(barre);
        if voix::voulue() && a.amb.garde.mode.ecoute() {
            a.parler("ecouter");
        }
        a.commencer(session);
        APP.with(|x| *x.borrow_mut() = Some(a));
        etat::surveiller(barre.0 as isize, ETAT);
        SetTimer(Some(barre), HORLOGE, 100, None);
        SetTimer(Some(barre), FUSION, 250, None);
        SetTimer(Some(barre), VEILLE, 140, None);
        for evt in [EVENT_SYSTEM_FOREGROUND, EVENT_OBJECT_NAMECHANGE] {
            let _ = SetWinEventHook(evt, evt, None, Some(evenement), 0, 0, WINEVENT_OUTOFCONTEXT);
        }
        let mut m = MSG::default();
        loop {
            let mut images = 0;
            avec(|a| images = a.animer());
            for _ in 0..images {
                let _ = DwmFlush();
            }
            if images == 0 {
                let _ = WaitMessage();
            }
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
    }
}
