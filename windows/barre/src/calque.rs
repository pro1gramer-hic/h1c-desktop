use crate::dock::Dock;
use crate::rendu::{Boite, Cote, Fonte, Style, Toile, boite, style};
use crate::sources::{Copie, Fichier};
use h1c_barre::calcul;
use h1c_barre::chercher::{self, Appli, Genre};
use h1c_barre::couleurs::Palette;
use h1c_barre::plan::{self, Cadre};
use h1c_barre::rayons;
use std::collections::HashMap;
use std::path::PathBuf;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{
    DWM_THUMBNAIL_PROPERTIES, DWM_TNP_OPACITY, DWM_TNP_RECTDESTINATION, DWM_TNP_VISIBLE,
    DwmRegisterThumbnail, DwmUnregisterThumbnail, DwmUpdateThumbnailProperties,
};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetWindowRect, IsIconic};
use windows::core::w;

const CHAMP: Style = style(Fonte::Texte, 20.0, 500);
const NOM: Style = style(Fonte::Texte, 14.0, 560);
const NOTE: Style = style(Fonte::Texte, 12.0, 450);
const TITRE: Style = style(Fonte::Texte, 13.0, 500);
const CLE: Style = style(Fonte::Mono, 11.5, 650);

const LOUPE: &str = "M4.5 10.5a6 6 0 1 0 12 0a6 6 0 1 0-12 0M15 15l5 5";
const FEUILLE: &str = "M6 3.5h8l4 4v13H6zM14 3.5v4h4";
const COPIE: &str = "M9 9h11v11H9zM5 15H4V4h11v1";
const GLOBE: &str = "M3.5 12a8.5 8.5 0 1 0 17 0a8.5 8.5 0 1 0-17 0M3.5 12h17M12 3.5c5 5 5 12 0 17M12 3.5c-5 5-5 12 0 17";
const INVITE: &str = "m5 7 5 5-5 5M12.5 17H19";
const EGAL: &str = "M5 9h14M5 15h14";
const MARCHE: &str = "M12 3.5v8M7 6.5a7.5 7.5 0 1 0 10 0";

const LARGE: f32 = 640.0;
const LIGNE: f32 = 44.0;
const TETE: f32 = 62.0;
const PIED: f32 = 42.0;
const LIGNES: usize = 8;
const TUILE: (f32, f32) = (212.0, 156.0);
const APERCU: f32 = 112.0;
const CORPS: f32 = 352.0;
const RAYON: f32 = 148.0;
const CASE: (f32, f32) = (118.0, 88.0);
const COLONNES: usize = 4;
const RANGS: usize = 4;
const COTE_RAYON: usize = 1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Lanceur,
    Fenetres,
    Neuf,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Suite {
    Appli(String),
    Ouvrir(String),
    Copier(String),
    Recopier(String),
    Commande(String),
    Arret,
    Fenetre(isize),
    Bureau(i32),
    Poser(Appli),
}

struct Ligne {
    icone: &'static str,
    image: Option<String>,
    nom: String,
    note: &'static str,
    suite: Option<Suite>,
}

pub struct Vitre {
    pub h: isize,
    pub titre: String,
    pub nom: String,
    pub cible: String,
}

struct Reflet(isize);

impl Reflet {
    fn new(calque: HWND, source: HWND) -> Option<Reflet> {
        unsafe { DwmRegisterThumbnail(calque, source) }
            .ok()
            .map(Reflet)
    }

    fn placer(&self, c: Cadre, e: f32, opacity: u8) {
        let p = DWM_THUMBNAIL_PROPERTIES {
            dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_VISIBLE | DWM_TNP_OPACITY,
            rcDestination: RECT {
                left: (c.x * e).round() as i32,
                top: (c.y * e).round() as i32,
                right: ((c.x + c.l) * e).round() as i32,
                bottom: ((c.y + c.h) * e).round() as i32,
            },
            opacity,
            fVisible: true.into(),
            ..Default::default()
        };
        let _ = unsafe { DwmUpdateThumbnailProperties(self.0, &p) };
    }
}

impl Drop for Reflet {
    fn drop(&mut self) {
        let _ = unsafe { DwmUnregisterThumbnail(self.0) };
    }
}

#[derive(Default)]
pub struct Calque {
    pub mode: Option<Mode>,
    saisie: String,
    lignes: Vec<Ligne>,
    choix: usize,
    applis: Vec<Appli>,
    usages: HashMap<String, u32>,
    fichiers: Option<Vec<Fichier>>,
    copies: Option<Vec<Copie>>,
    vitres: Vec<Vitre>,
    reflets: Vec<Reflet>,
    zones: Vec<(Boite, usize)>,
    ici: i32,
    zone: Cadre,
    noms: [Vec<String>; 9],
    souris: Option<(f32, f32)>,
    favoris: Vec<String>,
    rayon: usize,
    haut: usize,
    etal: Vec<Appli>,
    coin: bool,
    pub posee: String,
}

fn memoire() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").unwrap_or_default();
    PathBuf::from(base).join("h1c").join("usages")
}

fn hwnd(h: isize) -> HWND {
    HWND(h as *mut _)
}

fn cadre(h: HWND) -> Cadre {
    let mut r = RECT::default();
    let _ = unsafe { GetWindowRect(h, &mut r) };
    Cadre {
        x: r.left as f32,
        y: r.top as f32,
        l: (r.right - r.left) as f32,
        h: (r.bottom - r.top) as f32,
    }
}

fn bords(b: Boite) -> Cadre {
    Cadre {
        x: b.x,
        y: b.y,
        l: b.l,
        h: b.h,
    }
}

impl Calque {
    pub fn new() -> Calque {
        let t = std::fs::read_to_string(memoire()).unwrap_or_default();
        Calque {
            usages: chercher::lire_usages(&t),
            ..Calque::default()
        }
    }

    pub fn preferer<'a>(&mut self, cibles: impl Iterator<Item = &'a str>) {
        for c in cibles {
            self.usages.entry(c.into()).or_insert(1);
            self.favoris.push(c.into());
        }
    }

    pub fn recevoir_applis(&mut self, l: Vec<Appli>) {
        self.applis = l;
        self.chercher();
    }

    pub fn recevoir_fichiers(&mut self, l: Vec<Fichier>) {
        self.fichiers = Some(l);
        self.chercher();
    }

    pub fn recevoir_copies(&mut self, l: Option<Vec<Copie>>) {
        self.copies = l;
        self.chercher();
    }

    pub fn veut_des_fichiers(&self) -> bool {
        matches!(chercher::genre(&self.saisie), Genre::Fichiers(_)) && self.fichiers.is_none()
    }

    pub fn ouvrir_lanceur(&mut self, coin: bool) {
        (self.coin, self.rayon) = (coin, rayons::FAVORIS);
        self.posee.clear();
        self.mode = Some(Mode::Lanceur);
        self.saisie.clear();
        self.fichiers = None;
        self.chercher();
    }

    pub fn ouvrir_fenetres(&mut self, vitres: Vec<Vitre>, recule: bool) {
        self.mode = Some(Mode::Fenetres);
        self.choix = match (vitres.len(), recule) {
            (0 | 1, _) => 0,
            (n, true) => n - 1,
            _ => 1,
        };
        self.vitres = vitres;
    }

    pub fn ouvrir_neuf(&mut self, vitres: Vec<Vitre>, ici: i32, zone: Cadre) {
        self.mode = Some(Mode::Neuf);
        (self.ici, self.zone) = (ici, zone);
        self.choix = (ici - 1).max(0) as usize;
        self.vitres = vitres;
    }

    pub fn fermer(&mut self) {
        self.mode = None;
        self.reflets.clear();
        self.zones.clear();
        self.vitres.clear();
        self.souris = None;
    }

    pub fn en_menu(&self) -> bool {
        self.mode == Some(Mode::Lanceur) && self.saisie.is_empty()
    }

    fn etaler(&mut self) {
        (self.choix, self.haut) = (0, 0);
        self.lignes.clear();
        self.etal = if self.rayon == rayons::FAVORIS {
            let l = chercher::classer(&self.applis, &self.usages, "", 40);
            let mut l: Vec<Appli> = l.into_iter().cloned().collect();
            l.sort_by_key(|a| !self.favoris.contains(&a.cible));
            l.truncate(16);
            l
        } else {
            rayons::ranger(&self.applis, self.rayon)
        };
    }

    pub fn tourner(&mut self, pas: i32) {
        let n = rayons::RAYONS.len() as i32;
        self.rayon = (self.rayon as i32 + pas).rem_euclid(n) as usize;
        self.etaler();
    }

    pub fn rouler(&mut self, pas: i32) {
        let fin = self.etal.len().div_ceil(COLONNES).saturating_sub(RANGS);
        self.haut = (self.haut as i32 + pas).clamp(0, fin as i32) as usize;
        let vues = self.haut * COLONNES..(self.haut + RANGS) * COLONNES;
        if !vues.contains(&self.choix) {
            self.choix = vues.start;
        }
    }

    fn suivre(&mut self) {
        let r = self.choix / COLONNES;
        self.haut = self.haut.clamp(r.saturating_sub(RANGS - 1), r);
    }

    pub fn toucher_rayon(&mut self, x: f32, y: f32) -> bool {
        let sous = self.zones.iter().find(|(b, _)| b.contient(x, y));
        let Some((_, i)) = sous.filter(|(_, i)| *i >= COTE_RAYON) else {
            return false;
        };
        self.rayon = i - COTE_RAYON;
        self.etaler();
        true
    }

    pub fn poser(&self) -> Option<Suite> {
        self.etal
            .get(self.choix)
            .filter(|_| self.en_menu())
            .cloned()
            .map(Suite::Poser)
    }

    fn chercher(&mut self) {
        if self.saisie.is_empty() {
            return self.etaler();
        }
        let ligne = |icone, nom: String, note, suite| Ligne {
            icone,
            image: None,
            nom,
            note,
            suite,
        };
        let conseil = |icone, nom: &str| vec![ligne(icone, nom.into(), "", None)];
        let web = |t: &str| {
            let u = Some(Suite::Ouvrir(chercher::adresse(t)));
            ligne(GLOBE, format!("Chercher « {t} »"), "Web", u)
        };
        self.choix = 0;
        self.lignes = match chercher::genre(&self.saisie) {
            Genre::Fichiers(t) if t.chars().count() < 2 => {
                conseil(FEUILLE, "Tape au moins deux lettres du nom du fichier.")
            }
            Genre::Fichiers(t) => match &self.fichiers {
                None => conseil(FEUILLE, "Je parcours tes dossiers…"),
                Some(l) => {
                    let mut l: Vec<_> = l
                        .iter()
                        .map(|f| (chercher::note(&f.nom, t), f))
                        .filter(|(n, _)| *n > 0)
                        .collect();
                    l.sort_by_key(|(n, f)| (std::cmp::Reverse(*n), f.nom.len()));
                    let l: Vec<Ligne> = l
                        .into_iter()
                        .take(LIGNES)
                        .map(|(_, f)| {
                            let s = Some(Suite::Ouvrir(f.chemin.clone()));
                            ligne(FEUILLE, f.nom.clone(), "Fichier", s)
                        })
                        .collect();
                    if l.is_empty() {
                        conseil(FEUILLE, "Aucun fichier trouvé.")
                    } else {
                        l
                    }
                }
            },
            Genre::Copies(t) => {
                let t = chercher::plat(t);
                let l: Vec<Ligne> = self
                    .copies
                    .iter()
                    .flatten()
                    .filter(|c| chercher::plat(&c.apercu).contains(&t))
                    .take(LIGNES)
                    .map(|c| {
                        let s = Some(Suite::Recopier(c.id.clone()));
                        ligne(COPIE, c.apercu.clone(), "Copier", s)
                    })
                    .collect();
                if l.is_empty() {
                    conseil(COPIE, "Rien dans le presse-papiers.")
                } else {
                    l
                }
            }
            Genre::Web("") => conseil(GLOBE, "Tape ta recherche."),
            Genre::Web(t) => vec![web(t)],
            Genre::Commande("") => conseil(INVITE, "Tape la commande à exécuter."),
            Genre::Commande(t) => {
                let s = Some(Suite::Commande(t.into()));
                vec![ligne(INVITE, t.into(), "Terminal", s)]
            }
            Genre::Applis(t) => {
                let mut l = Vec::new();
                if calcul::ressemble(t)
                    && let Some(r) = calcul::calculer(t)
                {
                    let s = Some(Suite::Copier(r.clone()));
                    l.push(ligne(EGAL, r, "Entrée pour copier", s));
                }
                if t.len() > 2 {
                    let mots = ["verrouiller", "éteindre", "redémarrer", "déconnecter"];
                    if mots.iter().any(|m| chercher::note(m, t) >= 300) {
                        let s = Some(Suite::Arret);
                        l.push(ligne(MARCHE, "Éteindre, redémarrer…".into(), "Système", s));
                    }
                }
                let reste = LIGNES - l.len() - usize::from(!t.is_empty());
                for a in chercher::classer(&self.applis, &self.usages, t, reste) {
                    l.push(Ligne {
                        image: Some(a.cible.clone()),
                        ..ligne("", a.nom.clone(), "", Some(Suite::Appli(a.cible.clone())))
                    });
                }
                if !t.is_empty() {
                    l.push(web(t));
                }
                l
            }
        };
    }

    pub fn images(&self) -> Vec<String> {
        if self.en_menu() {
            return self.vues().map(|(_, a)| a.cible.clone()).collect();
        }
        self.lignes.iter().filter_map(|l| l.image.clone()).collect()
    }

    fn vues(&self) -> impl Iterator<Item = (usize, &Appli)> {
        let debut = self.haut * COLONNES;
        self.etal
            .iter()
            .enumerate()
            .skip(debut)
            .take(COLONNES * RANGS)
    }

    pub fn ecrire(&mut self, c: char) {
        match c {
            '\u{8}' => {
                self.saisie.pop();
            }
            '\u{7f}' => self.saisie.clear(),
            c if c.is_control() || self.saisie.chars().count() >= 200 => return,
            c => self.saisie.push(c),
        }
        self.chercher();
    }

    fn combien(&self) -> usize {
        match self.mode {
            Some(Mode::Lanceur) if self.en_menu() => self.etal.len(),
            Some(Mode::Lanceur) => self.lignes.len(),
            Some(Mode::Fenetres) => self.vitres.len(),
            Some(Mode::Neuf) => 9,
            None => 0,
        }
    }

    pub fn avancer(&mut self, pas: i32) {
        let n = self.combien() as i32;
        if n > 0 {
            self.choix = (self.choix as i32 + pas).rem_euclid(n) as usize;
        }
    }

    pub fn fleche(&mut self, dx: i32, dy: i32) {
        match self.mode {
            Some(Mode::Neuf) => {
                let (c, l) = ((self.choix % 3) as i32, (self.choix / 3) as i32);
                let (c, l) = ((c + dx).clamp(0, 2), (l + dy).clamp(0, 2));
                self.choix = (l * 3 + c) as usize;
            }
            Some(Mode::Lanceur) if self.en_menu() => {
                let n = self.etal.len() as i32;
                let i = self.choix as i32 + dx + dy * COLONNES as i32;
                if (0..n).contains(&i) {
                    self.choix = i as usize;
                    self.suivre();
                }
            }
            Some(Mode::Lanceur) => self.avancer(dy),
            _ => self.avancer(dx + dy),
        }
    }

    pub fn viser(&mut self, x: f32, y: f32) -> bool {
        let avant = self.souris.replace((x, y));
        if avant.is_none_or(|a| a == (x, y)) {
            return false;
        }
        let sous = self.zones.iter().find(|(b, _)| b.contient(x, y));
        match sous.map(|(_, i)| *i) {
            Some(i) if i != self.choix && i < COTE_RAYON => {
                self.choix = i;
                true
            }
            _ => false,
        }
    }

    pub fn dessus(&self, x: f32, y: f32) -> bool {
        self.zones.iter().any(|(b, _)| b.contient(x, y))
    }

    pub fn valider(&mut self) -> Option<Suite> {
        let s = match self.mode? {
            Mode::Lanceur if self.en_menu() => {
                Some(Suite::Appli(self.etal.get(self.choix)?.cible.clone()))
            }
            Mode::Lanceur => self.lignes.get(self.choix)?.suite.clone(),
            Mode::Fenetres => self.vitres.get(self.choix).map(|v| Suite::Fenetre(v.h)),
            Mode::Neuf => Some(Suite::Bureau(self.choix as i32 + 1)),
        };
        if let Some(Suite::Appli(c)) = &s {
            *self.usages.entry(c.clone()).or_default() += 1;
            let _ = std::fs::write(memoire(), chercher::ecrire_usages(&self.usages));
        }
        s
    }

    pub fn taille(&self, ecran: (f32, f32)) -> Boite {
        let (l, h) = match self.mode {
            Some(Mode::Lanceur) => {
                let corps = if self.en_menu() {
                    CORPS
                } else {
                    LIGNE * self.lignes.len() as f32
                };
                let h = TETE + corps + PIED;
                if self.coin {
                    return boite(8.0, 8.0, LARGE, h);
                }
                return boite((ecran.0 - LARGE) / 2.0, ecran.1 * 0.18, LARGE, h);
            }
            Some(Mode::Fenetres) => {
                let c = self.colonnes(ecran);
                let r = self.vitres.len().div_ceil(c).clamp(1, 4);
                (
                    c as f32 * (TUILE.0 + 10.0) + 26.0,
                    r as f32 * (TUILE.1 + 6.0) + 30.0,
                )
            }
            _ => return boite(0.0, 0.0, ecran.0, ecran.1),
        };
        boite((ecran.0 - l) / 2.0, (ecran.1 - h) / 2.0, l, h)
    }

    fn colonnes(&self, ecran: (f32, f32)) -> usize {
        let large = ((ecran.0 * 0.94 - 26.0) / (TUILE.0 + 10.0)) as usize;
        plan::colonnes(self.vitres.len(), large.max(1), 3)
    }

    fn tuiles(&self, ecran: (f32, f32)) -> Vec<Boite> {
        let c = self.colonnes(ecran);
        (0..self.vitres.len().min(c * 4))
            .map(|i| {
                let (x, y) = ((i % c) as f32, (i / c) as f32);
                boite(
                    18.0 + x * (TUILE.0 + 10.0),
                    18.0 + y * (TUILE.1 + 6.0),
                    TUILE.0,
                    TUILE.1,
                )
            })
            .collect()
    }

    fn cases(&self, ecran: (f32, f32)) -> Vec<Boite> {
        let (x0, y0, gap) = (ecran.0 * 0.115, 58.0, 16.0);
        let l = (ecran.0 - 2.0 * x0 - 2.0 * gap) / 3.0;
        let h = (ecran.1 - y0 - 26.0 - 2.0 * (gap + 20.0)) / 3.0;
        (0..9)
            .map(|i| {
                let (c, r) = ((i % 3) as f32, (i / 3) as f32);
                boite(x0 + c * (l + gap), y0 + r * (h + gap + 20.0), l, h)
            })
            .collect()
    }

    pub fn refleter(&mut self, calque: HWND, ecran: (f32, f32), e: f32) {
        self.reflets.clear();
        self.noms = Default::default();
        match self.mode {
            Some(Mode::Fenetres) => {
                for (v, b) in self.vitres.iter().zip(self.tuiles(ecran)) {
                    let h = hwnd(v.h);
                    if unsafe { IsIconic(h) }.as_bool() {
                        continue;
                    }
                    let place = Cadre {
                        x: b.x + 9.0,
                        y: b.y + 9.0,
                        l: b.l - 18.0,
                        h: APERCU,
                    };
                    let r = cadre(h);
                    if let Some(x) = Reflet::new(calque, h) {
                        x.placer(plan::loger((r.l, r.h), place), e, 255);
                        self.reflets.push(x);
                    }
                }
            }
            Some(Mode::Neuf) => {
                let cases = self.cases(ecran);
                if let Ok(fond) = unsafe { FindWindowW(w!("Progman"), None) } {
                    for b in &cases {
                        if let Some(x) = Reflet::new(calque, fond) {
                            x.placer(bords(*b), e, 130);
                            self.reflets.push(x);
                        }
                    }
                }
                for v in self.vitres.iter().rev() {
                    let h = hwnd(v.h);
                    if unsafe { IsIconic(h) }.as_bool() {
                        continue;
                    }
                    let Some((n, d)) = plan::bureau(cadre(h), self.zone, self.ici, 40.0) else {
                        continue;
                    };
                    let b = cases[(n - 1) as usize];
                    let place = Cadre {
                        x: b.x + d.x * b.l,
                        y: b.y + d.y * b.h,
                        l: d.l * b.l,
                        h: d.h * b.h,
                    };
                    if let Some(x) = Reflet::new(calque, h) {
                        x.placer(place, e, 255);
                        let nom = &v.nom;
                        let l = &mut self.noms[(n - 1) as usize];
                        if !l.contains(nom) {
                            l.insert(0, nom.clone());
                        }
                        self.reflets.push(x);
                    }
                }
            }
            _ => {}
        }
    }

    pub fn dessiner(&mut self, t: &Toile, p: &Palette, dock: &Dock, ecran: (f32, f32)) {
        if matches!(self.mode, Some(Mode::Lanceur | Mode::Fenetres)) {
            let b = self.taille(ecran);
            t.contour(boite(0.0, 0.0, b.l, b.h), 20.0, p.creme.a(0.14));
        }
        self.zones = match self.mode {
            Some(Mode::Lanceur) if self.en_menu() => self.menu(t, p, dock),
            Some(Mode::Lanceur) => self.lanceur(t, p, dock),
            Some(Mode::Fenetres) => self.fenetres(t, p, dock, ecran),
            Some(Mode::Neuf) => self.neuf(t, p, ecran),
            None => Vec::new(),
        };
    }

    fn menu(&self, t: &Toile, p: &Palette, dock: &Dock) -> Vec<(Boite, usize)> {
        self.champ(t, p);
        let mut zones = Vec::new();
        for (i, nom) in rayons::RAYONS.iter().enumerate() {
            let b = boite(8.0, TETE + i as f32 * LIGNE, RAYON - 8.0, LIGNE - 4.0);
            let ici = i == self.rayon;
            if ici {
                t.aplat(b, 10.0, p.accent.a(0.2));
            }
            let d = boite(b.x + 14.0, b.y, b.l - 18.0, b.h);
            let c = if ici { p.creme } else { p.sourd };
            t.texte(nom, d, NOM, Cote::Gauche, c);
            zones.push((b, COTE_RAYON + i));
        }
        let x0 = RAYON + 10.0;
        for (i, a) in self.vues() {
            let r = i / COLONNES - self.haut;
            let b = boite(
                x0 + (i % COLONNES) as f32 * CASE.0,
                TETE + r as f32 * CASE.1,
                CASE.0 - 4.0,
                CASE.1 - 4.0,
            );
            if i == self.choix {
                t.aplat(b, 12.0, p.accent.a(0.18));
            }
            let d = boite(b.x + (b.l - 44.0) / 2.0, b.y + 9.0, 44.0, 44.0);
            match dock.image(&a.cible) {
                Some(image) => t.image(image, d),
                None => t.aplat(d, 11.0, p.creme.a(0.07)),
            }
            let l = t.largeur(&a.nom, NOTE);
            let d = boite(b.x + 5.0, b.y + 59.0, b.l - 10.0, 18.0);
            let cote = if l > d.l { Cote::Gauche } else { Cote::Centre };
            t.texte(&a.nom, d, NOTE, cote, p.creme);
            zones.push((b, i));
        }
        let rangs = self.etal.len().div_ceil(COLONNES);
        if rangs > RANGS {
            let h = CORPS * RANGS as f32 / rangs as f32;
            let y = TETE + CORPS * self.haut as f32 / rangs as f32;
            t.aplat(boite(LARGE - 9.0, y, 3.0, h), 1.5, p.creme.a(0.28));
        }
        let mot = if self.posee.is_empty() {
            "Écris pour chercher. Clic droit sur une appli : la poser sur le bureau."
        } else {
            &self.posee
        };
        let b = boite(22.0, TETE + CORPS + 12.0, LARGE - 44.0, 19.0);
        t.texte(mot, b, NOTE, Cote::Gauche, p.sourd);
        zones
    }

    fn champ(&self, t: &Toile, p: &Palette) {
        t.icone(LOUPE, 24.0, 21.0, 21.0, p.accent);
        let champ = boite(58.0, 19.0, LARGE - 82.0, 28.0);
        let vide = self.saisie.is_empty();
        let l = if vide {
            let mot = "Application, fichier, calcul";
            let b = boite(champ.x + 5.0, champ.y, champ.l, champ.h);
            t.texte(mot, b, CHAMP, Cote::Gauche, p.sourd);
            0.0
        } else {
            let l = t.largeur(&self.saisie, CHAMP);
            let recul = (l - champ.l + 4.0).max(0.0);
            t.calque(champ, 0.0, 1.0, || {
                let b = boite(champ.x - recul, champ.y, l + 4.0, champ.h);
                t.texte(&self.saisie, b, CHAMP, Cote::Gauche, p.creme);
            });
            l.min(champ.l - 4.0)
        };
        t.aplat(boite(58.0 + l + 1.0, 20.0, 2.0, 24.0), 1.0, p.accent);
    }

    fn lanceur(&self, t: &Toile, p: &Palette, dock: &Dock) -> Vec<(Boite, usize)> {
        self.champ(t, p);
        let mut zones = Vec::new();
        for (i, r) in self.lignes.iter().enumerate() {
            let b = boite(8.0, TETE + i as f32 * LIGNE, LARGE - 16.0, LIGNE);
            let actif = r.suite.is_some();
            if i == self.choix && actif {
                t.aplat(b, 12.0, p.accent.a(0.18));
            }
            let image = r.image.as_deref().and_then(|c| dock.image(c));
            let y = b.y + (LIGNE - 28.0) / 2.0;
            if let Some(image) = image {
                t.image(image, boite(b.x + 14.0, y, 28.0, 28.0));
            } else if !r.icone.is_empty() {
                t.icone(r.icone, b.x + 18.0, y + 4.0, 20.0, p.accent);
            }
            let fin = if r.note.is_empty() {
                0.0
            } else {
                t.largeur(r.note, NOTE) + 16.0
            };
            let c = if actif { p.creme } else { p.sourd };
            let d = boite(b.x + 56.0, b.y + 12.0, b.l - 72.0 - fin, 22.0);
            t.texte(&r.nom, d, NOM, Cote::Gauche, c);
            let d = boite(b.x + 56.0, b.y + 13.0, b.l - 72.0, 20.0);
            t.texte(r.note, d, NOTE, Cote::Droite, p.sourd);
            if actif {
                zones.push((b, i));
            }
        }
        let mut x = 22.0;
        let y = TETE + self.lignes.len() as f32 * LIGNE + 12.0;
        for (cle, mot) in [
            ("f", "fichiers"),
            ("p", "presse-papiers"),
            ("w", "web"),
            (">", "commande"),
            ("=", "calcul"),
        ] {
            let b = boite(x, y, 20.0, 19.0);
            t.aplat(b, 5.0, p.creme.a(0.13));
            t.texte(cle, b, CLE, Cote::Centre, p.creme);
            let l = t.largeur(mot, NOTE);
            let d = boite(x + 26.0, y, l + 2.0, 19.0);
            t.texte(mot, d, NOTE, Cote::Gauche, p.sourd);
            x += l + 44.0;
        }
        zones
    }

    fn fenetres(
        &self,
        t: &Toile,
        p: &Palette,
        dock: &Dock,
        ecran: (f32, f32),
    ) -> Vec<(Boite, usize)> {
        let mut zones = Vec::new();
        if self.vitres.is_empty() {
            let b = boite(18.0, 78.0, TUILE.0, 20.0);
            t.texte("Aucune fenêtre", b, TITRE, Cote::Centre, p.sourd);
        }
        for (i, (v, b)) in self.vitres.iter().zip(self.tuiles(ecran)).enumerate() {
            let choisie = i == self.choix;
            if choisie {
                for (d, a) in [(0.0, 1.0), (1.0, 1.0)] {
                    let b = boite(b.x + d, b.y + d, b.l - 2.0 * d, b.h - 2.0 * d);
                    t.contour(b, 14.0 - d, p.accent.a(a));
                }
                let bas = boite(b.x + 4.0, b.y + 124.0, b.l - 8.0, b.h - 128.0);
                t.aplat(bas, 9.0, p.accent.a(0.2));
            }
            let image = dock.image(&v.cible);
            if unsafe { IsIconic(hwnd(v.h)) }.as_bool() {
                let d = boite(b.x + 9.0, b.y + 9.0, b.l - 18.0, APERCU);
                t.aplat(d, 9.0, p.creme.a(0.06));
                if let Some(image) = image {
                    let m = boite(d.x + d.l / 2.0 - 24.0, d.y + 32.0, 48.0, 48.0);
                    t.image(image, m);
                }
            }
            if let Some(image) = image {
                t.image(image, boite(b.x + 12.0, b.y + 129.0, 18.0, 18.0));
            }
            let c = if choisie { p.creme } else { p.sourd };
            let d = boite(b.x + 36.0, b.y + 129.0, b.l - 48.0, 19.0);
            t.texte(&v.titre, d, TITRE, Cote::Gauche, c);
            zones.push((b, i));
        }
        zones
    }

    fn neuf(&self, t: &Toile, p: &Palette, ecran: (f32, f32)) -> Vec<(Boite, usize)> {
        let cases = self.cases(ecran);
        for (i, b) in cases.iter().enumerate() {
            let ici = i as i32 + 1 == self.ici;
            let marge = |d: f32| boite(b.x - d, b.y - d, b.l + 2.0 * d, b.h + 2.0 * d);
            if i == self.choix {
                for d in [2.0, 3.0] {
                    t.contour(marge(d), 3.0 + d, p.accent);
                }
            }
            let y = b.y - 23.0;
            let d = boite(b.x, y, 20.0, 18.0);
            t.aplat(d, 6.0, if ici { p.accent } else { p.creme.a(0.13) });
            let c = if ici { p.encre } else { p.creme };
            t.texte(&(i + 1).to_string(), d, CLE, Cote::Centre, c);
            let d = boite(b.x + 28.0, y, b.l - 28.0, 18.0);
            t.texte(&self.noms[i].join(", "), d, NOTE, Cote::Gauche, p.sourd);
        }
        let b = boite(0.0, 9.0, ecran.0, 20.0);
        let mot = "Clique sur un bureau, ou tape son numéro";
        t.texte(mot, b, TITRE, Cote::Centre, p.sourd);
        cases.into_iter().enumerate().map(|(i, b)| (b, i)).collect()
    }
}
