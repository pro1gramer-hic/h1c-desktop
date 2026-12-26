use crate::calque::Vitre;
use crate::machine::Noms;
use crate::rendu::{Boite, Cote, Fonte, Image, Style, Toile, boite, large, ptr, style};
use h1c_barre::couleurs::Palette;
use h1c_barre::rangee::{self, Appli, COTE, Case, Fenetre};
use h1c_barre::ressort::Ressort;
use h1c_barre::tuile::{self, TUILE};
use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::path::PathBuf;
use std::time::Instant;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, Result, w};

pub const HAUTEUR: f32 = 205.0;
const EPAISSEUR: f32 = 54.0;
const BAS: f32 = 6.0;
const MARGE: f32 = 90.0;
pub const RAYON: f32 = 17.0;
const LIGNE: f32 = 32.0;
const MENU: f32 = 200.0;
const BOND: f32 = 0.9;
const PIXELS: i32 = 256;
const PETITS: i32 = 48;
const APPLIS: &str = "shell:AppsFolder\\";

const MOT: Style = style(Fonte::Texte, 12.5, 550);
const CHOIX: Style = style(Fonte::Texte, 13.0, 450);

const COQUILLE: [&str; 9] = [
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
    "Windows.UI.Core.CoreWindow",
    "XamlExplorerHostIslandWindow",
    "ForegroundStaging",
    "MultitaskingViewFrame",
    "h1c-toile",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Geste {
    Aller(usize),
    Nouvelle(usize),
    Epingler(usize),
    Fermer(usize),
}

pub enum Envie {
    Reduire(HWND),
    Ressortir(HWND),
}

pub struct Dessin {
    pub cible: String,
    pub pixels: Vec<u32>,
    pub cote: (u32, u32),
}

pub struct Dock {
    epingles: Vec<Appli>,
    pub cases: Vec<Case>,
    connues: HashMap<isize, Option<Appli>>,
    demandes: HashSet<String>,
    images: HashMap<String, Image>,
    pub visible: bool,
    pub souris: Option<(f32, f32)>,
    pub menu: Option<usize>,
    pub largeur: f32,
    centre: f32,
    sortie: Ressort,
    loupe: Ressort,
    bond: Option<(String, Instant)>,
    zones: Vec<(Boite, Geste)>,
    corps: Boite,
    pub verre: Boite,
}

fn fichier() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").unwrap_or_default();
    PathBuf::from(base).join("h1c").join("epingles")
}

fn classe(h: HWND) -> String {
    let mut t = [0u16; 128];
    let n = unsafe { GetClassNameW(h, &mut t) };
    String::from_utf16_lossy(&t[..n.max(0) as usize])
}

fn identifiant(h: HWND) -> Result<String> {
    unsafe {
        let p: IPropertyStore = SHGetPropertyStoreForWindow(h)?;
        Ok(p.GetValue(&PKEY_AppUserModel_ID)?.to_string())
    }
}

fn presente(h: HWND) -> bool {
    let mut masque = 0u32;
    unsafe {
        let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, (&raw mut masque).cast(), 4);
        let genre = GetWindowLongW(h, GWL_EXSTYLE) as u32;
        let possedee = GetWindow(h, GW_OWNER).is_ok_and(|o| !o.is_invalid());
        masque == 0
            && IsWindowVisible(h).as_bool()
            && GetWindowTextLengthW(h) > 0
            && genre & WS_EX_TOOLWINDOW.0 == 0
            && (!possedee || genre & WS_EX_APPWINDOW.0 != 0)
    }
}

pub fn toutes() -> Vec<HWND> {
    unsafe extern "system" fn noter(h: HWND, l: LPARAM) -> BOOL {
        unsafe { &mut *(l.0 as *mut Vec<HWND>) }.push(h);
        true.into()
    }
    let mut l: Vec<HWND> = Vec::new();
    let _ = unsafe { EnumWindows(Some(noter), LPARAM(&raw mut l as isize)) };
    l.retain(|&h| presente(h));
    l
}

pub fn reconnaitre(h: HWND, noms: &mut Noms) -> Option<Appli> {
    if COQUILLE.contains(&classe(h).as_str()) {
        return None;
    }
    let (chemin, titre) = crate::machine::fenetre(h);
    let bas = chemin.to_lowercase();
    let programme = bas.rsplit('\\').next()?.trim_end_matches(".exe");
    match programme {
        "" | "ilot" => None,
        "applicationframehost" => {
            let id = identifiant(h).ok().filter(|i| !i.is_empty())?;
            Some(Appli::new(&titre, &id, &id))
        }
        "msedge" | "chrome" => match identifiant(h).ok().filter(|i| rangee::appli_web(i)) {
            Some(id) => Some(Appli::new(&titre, &id, &id)),
            None => Some(Appli::new(&noms.de(&chemin), &chemin, programme)),
        },
        _ => Some(Appli::new(&noms.de(&chemin), &chemin, programme)),
    }
}

pub fn adresse(cible: &str) -> String {
    if cible.get(1..3) == Some(":\\") {
        cible.into()
    } else {
        format!("{APPLIS}{cible}")
    }
}

fn dessin(cible: &str) -> Result<Dessin> {
    let (mut pixels, mut l, mut h) = photo(cible, PIXELS)?;
    if tuile::creuse(&pixels)
        && let Ok(petite) = photo(cible, PETITS)
    {
        (pixels, l, h) = petite;
    }
    let cote = TUILE as u32;
    tuile::tailler(&pixels, l, h)
        .map(|pixels| Dessin {
            cible: cible.into(),
            pixels,
            cote: (cote, cote),
        })
        .ok_or_else(|| E_FAIL.into())
}

fn photo(cible: &str, cote: i32) -> Result<(Vec<u32>, usize, usize)> {
    unsafe {
        let nom = large(&adresse(cible));
        let f: IShellItemImageFactory = SHCreateItemFromParsingName(ptr(&nom), None)?;
        let taille = SIZE { cx: cote, cy: cote };
        let b = f.GetImage(taille, SIIGBF_ICONONLY | SIIGBF_RESIZETOFIT)?;
        let mut m = BITMAP::default();
        GetObjectW(
            b.into(),
            size_of::<BITMAP>() as i32,
            Some((&raw mut m).cast::<c_void>()),
        );
        let (l, h) = (m.bmWidth, m.bmHeight.abs());
        let mut infos = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: l,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut pixels = vec![0u32; (l * h) as usize];
        let ecran = GetDC(None);
        GetDIBits(
            ecran,
            b,
            0,
            h as u32,
            Some(pixels.as_mut_ptr().cast()),
            &mut infos,
            DIB_RGB_COLORS,
        );
        ReleaseDC(None, ecran);
        let _ = DeleteObject(b.into());
        Ok((pixels, l as usize, h as usize))
    }
}

fn demander(cibles: Vec<String>, barre: isize, message: u32) {
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        for c in cibles {
            let Ok(d) = dessin(&c) else { continue };
            let p = Box::into_raw(Box::new(d));
            let h = HWND(barre as *mut _);
            if unsafe { PostMessageW(Some(h), message, WPARAM(0), LPARAM(p as isize)) }.is_err() {
                drop(unsafe { Box::from_raw(p) });
            }
        }
    });
}

pub fn lancer(cible: &str) {
    let nom = adresse(cible);
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let nom = large(&nom);
        unsafe { ShellExecuteW(None, w!("open"), ptr(&nom), None, None, SW_SHOWNORMAL) };
    });
}

fn fenetre(h: isize) -> HWND {
    HWND(h as *mut _)
}

impl Dock {
    pub fn new() -> Dock {
        let texte = std::fs::read_to_string(fichier()).unwrap_or_else(|_| rangee::DEPART.into());
        Dock {
            epingles: rangee::lire(&texte),
            cases: Vec::new(),
            connues: HashMap::new(),
            demandes: HashSet::new(),
            images: HashMap::new(),
            visible: false,
            souris: None,
            menu: None,
            largeur: 0.0,
            centre: 0.0,
            sortie: Ressort::new(0.0),
            loupe: Ressort::new(0.0),
            bond: None,
            zones: Vec::new(),
            corps: Boite::default(),
            verre: Boite::default(),
        }
    }

    pub fn relever(&mut self, noms: &mut Noms, barre: isize, message: u32) -> bool {
        let l = toutes();
        self.connues.retain(|h, _| l.contains(&fenetre(*h)));
        let ouvertes: Vec<Fenetre> = l
            .into_iter()
            .filter_map(|h| {
                let n = h.0 as isize;
                let a = self
                    .connues
                    .entry(n)
                    .or_insert_with(|| reconnaitre(h, noms));
                a.clone().map(|appli| Fenetre { h: n, appli })
            })
            .collect();
        let cases = rangee::composer(&self.epingles, &ouvertes, &self.cases);
        let cibles = cases.iter().map(|c| c.appli.cible.clone()).collect();
        self.vouloir(cibles, barre, message);
        let change = cases != self.cases;
        if cases.len() != self.cases.len() {
            self.menu = None;
        }
        self.cases = cases;
        self.largeur = rangee::ranger(&self.cases, 0.0, 0.0).largeur + 2.0 * MARGE;
        change
    }

    pub fn image(&self, cible: &str) -> Option<&Image> {
        self.images.get(cible)
    }

    pub fn vouloir(&mut self, cibles: Vec<String>, barre: isize, message: u32) {
        let l: Vec<String> = cibles
            .into_iter()
            .filter(|c| self.demandes.insert(c.clone()))
            .collect();
        if !l.is_empty() {
            demander(l, barre, message);
        }
    }

    pub fn epingles(&self) -> impl Iterator<Item = &str> {
        self.epingles.iter().map(|a| a.cible.as_str())
    }

    pub fn vitres(&self) -> Vec<Vitre> {
        toutes()
            .into_iter()
            .filter_map(|h| {
                let n = h.0 as isize;
                let c = self.cases.iter().find(|c| c.fenetres.contains(&n))?;
                Some(Vitre {
                    h: n,
                    titre: crate::machine::fenetre(h).1,
                    nom: c.appli.nom.clone(),
                    cible: c.appli.cible.clone(),
                })
            })
            .collect()
    }

    pub fn recevoir(&mut self, cible: String, i: Image) {
        self.images.insert(cible, i);
    }

    pub fn couvert(&self, r: &RECT) -> bool {
        self.connues.iter().any(|(&n, a)| {
            let h = fenetre(n);
            let mut f = RECT::default();
            let mut commun = RECT::default();
            a.is_some()
                && unsafe {
                    !IsIconic(h).as_bool()
                        && GetWindowRect(h, &mut f).is_ok()
                        && IntersectRect(&mut commun, &f, r).as_bool()
                }
        })
    }

    pub fn montrer(&mut self) {
        self.visible = true;
        self.sortie.viser(1.0, 0.42, 0.8);
    }

    pub fn cacher(&mut self) {
        self.visible = false;
        (self.menu, self.souris) = (None, None);
        self.sortie.viser(0.0, 0.3, 1.0);
        self.loupe.viser(0.0, 0.3, 1.0);
    }

    pub fn cache(&self) -> bool {
        !self.visible && self.sortie.calme()
    }

    pub fn calme(&self) -> bool {
        self.sortie.calme() && self.loupe.calme() && self.bond.is_none()
    }

    pub fn avancer(&mut self, dt: f32, anime: bool) {
        if self
            .bond
            .as_ref()
            .is_some_and(|b| !anime || b.1.elapsed().as_secs_f32() > BOND)
        {
            self.bond = None;
        }
        for r in [&mut self.sortie, &mut self.loupe] {
            if anime {
                r.avancer(dt, 0.002);
            } else {
                r.poser();
            }
        }
    }

    pub fn survoler(&mut self, p: Option<(f32, f32)>) {
        let dedans = p.filter(|p| self.menu.is_some() || p.1 > HAUTEUR - EPAISSEUR - BAS - 22.0);
        if self.menu.is_none() {
            let vise = if dedans.is_some() { 1.0 } else { 0.0 };
            if self.loupe.cible != vise {
                self.loupe.viser(vise, 0.28, 0.9);
            }
            if let Some((x, _)) = dedans {
                self.centre = x - self.largeur / 2.0;
            }
        }
        self.souris = dedans;
    }

    pub fn sous(&self, x: f32, y: f32) -> Option<Geste> {
        self.zones
            .iter()
            .find(|(b, _)| b.contient(x, y))
            .map(|(_, g)| *g)
    }

    pub fn region(&self) -> Boite {
        let haut = match self.menu {
            Some(_) => HAUTEUR,
            None if self.souris.is_some() => EPAISSEUR + BAS + 60.0,
            None => EPAISSEUR + BAS + 2.0,
        };
        let c = self.corps;
        let marge = if self.menu.is_some() { MARGE } else { 0.0 };
        boite(c.x - marge, HAUTEUR - haut, c.l + 2.0 * marge, haut)
    }

    pub fn agir(&mut self, g: Geste) -> Option<Envie> {
        self.menu = None;
        match g {
            Geste::Aller(i) => return self.aller(i),
            Geste::Nouvelle(i) => {
                if let Some(c) = self.cases.get(i) {
                    self.bond = Some((c.appli.cible.clone(), Instant::now()));
                    lancer(&c.appli.cible);
                }
            }
            Geste::Epingler(i) => {
                let c = self.cases.get_mut(i)?;
                c.epinglee = !c.epinglee;
                if c.epinglee {
                    self.epingles.push(c.appli.clone());
                } else {
                    let a = c.appli.clone();
                    self.epingles.retain(|e| *e != a);
                }
                let _ = std::fs::write(fichier(), rangee::ecrire(&self.epingles));
            }
            Geste::Fermer(i) => {
                for &h in self.cases.get(i).map_or(&[][..], |c| &c.fenetres) {
                    let h = Some(fenetre(h));
                    let _ = unsafe { PostMessageW(h, WM_CLOSE, WPARAM(0), LPARAM(0)) };
                }
            }
        }
        None
    }

    pub fn place_de(&self, h: isize) -> Option<Boite> {
        let i = self.cases.iter().position(|c| c.fenetres.contains(&h))?;
        let z = self.zones.iter().find(|z| z.1 == Geste::Aller(i))?;
        Some(z.0)
    }

    fn aller(&mut self, i: usize) -> Option<Envie> {
        let c = self.cases.get(i)?;
        let devant = unsafe { GetForegroundWindow() }.0 as isize;
        let l = &c.fenetres;
        let cible = match l.iter().position(|&h| h == devant) {
            Some(_) if l.len() == 1 => return Some(Envie::Reduire(fenetre(devant))),
            Some(_) => l.last(),
            None => l.first(),
        };
        let Some(&h) = cible else {
            return self.agir(Geste::Nouvelle(i));
        };
        let h = fenetre(h);
        if unsafe { IsIconic(h) }.as_bool() {
            return Some(Envie::Ressortir(h));
        }
        let _ = unsafe { SetForegroundWindow(h) };
        None
    }

    pub fn dessiner(&mut self, t: &Toile, p: &Palette, active: isize) {
        self.zones.clear();
        let r = rangee::ranger(&self.cases, self.centre, self.loupe.valeur.max(0.0));
        let cache = (1.0 - self.sortie.valeur) * (EPAISSEUR + BAS + 26.0);
        let corps = boite(
            (self.largeur - r.largeur) / 2.0,
            HAUTEUR - EPAISSEUR - BAS + cache,
            r.largeur,
            EPAISSEUR,
        );
        self.corps = boite(corps.x, HAUTEUR - EPAISSEUR - BAS, corps.l, EPAISSEUR);
        self.verre = corps;
        t.aplat(corps, RAYON, p.creme.a(0.13));
        t.contour(corps, RAYON, p.creme.a(0.3));
        let pied = corps.y + EPAISSEUR - 8.0;
        if let Some(x) = r.trait_x {
            t.aplat(
                boite(corps.x + x, corps.y + 10.0, 1.0, EPAISSEUR - 20.0),
                0.5,
                p.creme.a(0.35),
            );
        }
        let mut mot = None;
        for (i, (c, (x, cote))) in self.cases.iter().zip(&r.places).enumerate() {
            let saut = self
                .bond
                .as_ref()
                .filter(|b| b.0 == c.appli.cible)
                .map_or(0.0, |b| {
                    let k = (b.1.elapsed().as_secs_f32() / BOND).min(1.0);
                    (k * std::f32::consts::TAU).sin().abs() * 15.0 * (1.0 - k)
                });
            let b = boite(corps.x + x, pied - cote - saut, *cote, *cote);
            if let Some(image) = self.images.get(&c.appli.cible) {
                t.image(image, b);
            } else {
                t.aplat(b, cote * 0.24, p.creme.a(0.16));
                let lettre: String = c.appli.nom.chars().take(1).collect();
                let s = style(Fonte::Texte, cote * 0.45, 650);
                t.texte(&lettre, b, s, Cote::Centre, p.creme);
            }
            if !c.fenetres.is_empty() {
                let ici = c.fenetres.contains(&active);
                let teinte = if ici { p.accent } else { p.creme.a(0.85) };
                t.point(b.x + cote / 2.0, pied + 3.6, 1.9, teinte);
            }
            let zone = boite(
                b.x - rangee::ECART / 2.0,
                corps.y.min(b.y),
                cote + rangee::ECART,
                HAUTEUR,
            );
            self.zones.push((zone, Geste::Aller(i)));
            if self.souris.is_some_and(|(x, y)| zone.contient(x, y)) {
                mot = Some((c.appli.nom.as_str(), b));
            }
        }
        if let Some(i) = self.menu {
            self.carte(
                t,
                p,
                i,
                corps.x + r.places[i].0 + r.places[i].1 / 2.0,
                corps.y,
            );
        } else if let Some((m, b)) = mot.filter(|_| self.visible) {
            let l = t.largeur(m, MOT) + 18.0;
            let b = boite(b.x + (b.l - l) / 2.0, b.y - 33.0, l, 24.0);
            t.aplat(b, 7.0, p.encre.a(0.95));
            t.contour(b, 7.0, p.creme.a(0.12));
            t.texte(m, b, MOT, Cote::Centre, p.creme);
        }
    }

    fn carte(&mut self, t: &Toile, p: &Palette, i: usize, milieu: f32, pied: f32) {
        let c = &self.cases[i];
        let n = c.fenetres.len();
        let mut lignes = vec![
            (
                if n == 0 {
                    "Ouvrir"
                } else {
                    "Nouvelle fenêtre"
                }
                .to_string(),
                Geste::Nouvelle(i),
                p.creme,
            ),
            (
                if c.epinglee {
                    "Retirer de la barre"
                } else {
                    "Garder dans la barre"
                }
                .to_string(),
                Geste::Epingler(i),
                p.creme,
            ),
        ];
        if n > 0 {
            let mot = if n == 1 {
                "Fermer".into()
            } else {
                format!("Fermer les {n} fenêtres")
            };
            lignes.push((mot, Geste::Fermer(i), p.rouge));
        }
        let h = LIGNE * lignes.len() as f32 + 12.0;
        let x = (milieu - MENU / 2.0).clamp(2.0, self.largeur - MENU - 2.0);
        let b = boite(x, pied - h - 26.0, MENU, h);
        t.aplat(b, 13.0, p.encre.a(0.97));
        t.contour(b, 13.0, p.creme.a(0.14));
        self.zones.clear();
        for (k, (mot, geste, couleur)) in lignes.into_iter().enumerate() {
            let l = boite(b.x + 6.0, b.y + 6.0 + k as f32 * LIGNE, MENU - 12.0, LIGNE);
            if self.souris.is_some_and(|(x, y)| l.contient(x, y)) {
                t.aplat(l, 8.0, p.creme.a(0.1));
            }
            let place = boite(l.x + 10.0, l.y, l.l - 20.0, l.h);
            t.texte(&mot, place, CHOIX, Cote::Gauche, couleur);
            self.zones.push((l, geste));
        }
    }

    pub fn emprise(&self) -> Boite {
        let h = EPAISSEUR + BAS;
        boite(MARGE, HAUTEUR - h, self.largeur - 2.0 * MARGE, h)
    }

    pub fn seuil(&self) -> f32 {
        self.largeur - 2.0 * MARGE + 2.0 * COTE
    }
}
