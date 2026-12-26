use super::*;
use crate::rendu::{Image, boite};
use h1c_barre::genie::{Cadre, aspirer, doux, melange, retrait, sortie};
use h1c_barre::regles::Regle;
use windows::Win32::Graphics::Dwm::{
    DWMWA_EXTENDED_FRAME_BOUNDS, DWMWA_TRANSITIONS_FORCEDISABLED, DwmGetWindowAttribute,
    DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows::core::BOOL;

const PAS: f32 = 1.0;
const GARDEES: usize = 6;
const PATIENCE: f32 = 0.4;
const POSE: f32 = 0.06;
const FONDU: f32 = 0.12;

#[derive(Clone, Copy, PartialEq)]
enum Genre {
    Aspirer,
    Sortir,
    Agrandir,
    Retrecir,
    Fermer,
}

impl Genre {
    fn duree(self) -> f32 {
        match self {
            Genre::Aspirer | Genre::Sortir => 0.5,
            Genre::Agrandir | Genre::Retrecir => 0.3,
            Genre::Fermer => 0.17,
        }
    }

    fn dabord(self) -> bool {
        matches!(self, Genre::Aspirer | Genre::Retrecir | Genre::Fermer)
    }
}

struct Vol {
    genre: Genre,
    h: HWND,
    image: Image,
    de: Cadre,
    vers: Cadre,
    demande: Instant,
    parti: Option<Instant>,
    arrive: Option<Instant>,
}

pub struct Envol {
    fenetre: HWND,
    s: Surface,
    vol: Option<Vol>,
    gardees: Vec<(isize, Image, Cadre)>,
}

fn cadre(r: RECT) -> Cadre {
    Cadre {
        x: r.left as f32,
        y: r.top as f32,
        l: (r.right - r.left) as f32,
        h: (r.bottom - r.top) as f32,
    }
}

fn lieu(h: HWND) -> Cadre {
    let mut r = RECT::default();
    let taille = size_of::<RECT>() as u32;
    let _ = unsafe {
        DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, (&raw mut r).cast(), taille)
    };
    cadre(r)
}

fn plein_cadre(h: HWND) -> Cadre {
    let mut m = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let _ = unsafe { GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut m) };
    cadre(m.rcWork)
}

fn figer(h: HWND, oui: bool) {
    let v = BOOL::from(oui);
    let _ = unsafe {
        DwmSetWindowAttribute(
            h,
            DWMWA_TRANSITIONS_FORCEDISABLED,
            (&raw const v).cast(),
            size_of::<BOOL>() as u32,
        )
    };
}

fn ordonner(h: HWND, ordre: u32) -> bool {
    unsafe { PostMessageW(Some(h), WM_SYSCOMMAND, WPARAM(ordre as usize), LPARAM(0)) }.is_ok()
}

impl Vol {
    fn obei(&self) -> bool {
        unsafe {
            match self.genre {
                Genre::Aspirer => IsIconic(self.h).as_bool(),
                Genre::Sortir => !IsIconic(self.h).as_bool(),
                Genre::Agrandir => IsZoomed(self.h).as_bool(),
                Genre::Retrecir => !IsZoomed(self.h).as_bool(),
                Genre::Fermer => !IsWindowVisible(self.h).as_bool(),
            }
        }
    }

    fn commander(&self) {
        match self.genre {
            Genre::Aspirer => ordonner(self.h, SC_MINIMIZE),
            Genre::Agrandir => ordonner(self.h, SC_MAXIMIZE),
            Genre::Retrecir => ordonner(self.h, SC_RESTORE),
            Genre::Fermer => ordonner(self.h, SC_CLOSE),
            Genre::Sortir => {
                activer(self.h);
                true
            }
        };
    }
}

impl Envol {
    pub fn new(fenetre: HWND, s: Surface) -> Envol {
        Envol {
            fenetre,
            s,
            vol: None,
            gardees: Vec::new(),
        }
    }

    pub fn est(&self, h: HWND) -> bool {
        h == self.fenetre
    }

    pub fn actif(&self) -> bool {
        self.vol.is_some()
    }

    pub fn finir(&mut self) {
        if let Some(v) = self.vol.take() {
            figer(v.h, false);
            let _ = unsafe { ShowWindow(self.fenetre, SW_HIDE) };
        }
    }

    fn peindre(&self, r: &Rendu, t: f32, opacite: f32) {
        let Some(v) = &self.vol else { return };
        let (i, large) = (&v.image, v.de.l);
        let entiere = boite(0.0, 0.0, v.de.l, v.de.h);
        let place = |c: Cadre| boite(c.x, c.y, c.l, c.h);
        let fait = self.s.dessiner(r, true, |toile| match v.genre {
            Genre::Aspirer | Genre::Sortir => {
                let t = if v.genre == Genre::Sortir { 1.0 - t } else { t };
                for b in aspirer(v.de, v.vers, t, PAS) {
                    let source = boite(0.0, b.source.0, large, b.source.1 - b.source.0);
                    let (haut, bas) = (b.y.round(), (b.y + b.h).round());
                    if bas > haut {
                        toile.tranche(i, source, boite(b.x, haut, b.l, bas - haut), opacite);
                    }
                }
            }
            Genre::Agrandir | Genre::Retrecir => {
                let c = melange(v.de, v.vers, sortie(t));
                toile.tranche(i, entiere, place(c), opacite);
            }
            Genre::Fermer => {
                let c = retrait(v.de, 1.0 - 0.07 * doux(t));
                toile.tranche(i, entiere, place(c), 1.0 - doux(t));
            }
        });
        if fait.is_err() {
            renaitre();
        }
    }
}

impl Application {
    fn photographier(&self, c: Cadre) -> Option<Image> {
        let (l, h) = (c.l as i32, c.h as i32);
        if l < 2 || h < 2 {
            return None;
        }
        let mut p = machine::pixels((c.x as i32, c.y as i32, l, h), (l, h));
        for v in &mut p {
            *v |= 0xff00_0000;
        }
        if p.is_empty() {
            return None;
        }
        self.envol.s.charger(&p, (l as u32, h as u32)).ok()
    }

    fn icone_de(&self, h: HWND) -> Cadre {
        let e = echelle(self.barre);
        let b = self.dock.place_de(h.0 as isize);
        let (milieu, large) = b.map_or((self.dock.largeur / 2.0, 40.0), |b| (b.x + b.l / 2.0, b.l));
        let haut = self.dock.emprise().y;
        Cadre {
            x: self.place_dock.left as f32 + (milieu - large * 0.3) * e,
            y: self.place_dock.top as f32 + (haut + 12.0) * e,
            l: large * 0.6 * e,
            h: large * 0.6 * e,
        }
    }

    fn envoler(&mut self, genre: Genre, h: HWND) -> bool {
        self.envol.finir();
        if !mouvement() || self.plein || !self.amb.regles.a(Regle::Fenetres) {
            return false;
        }
        let gardee = self.envol.gardees.iter().position(|g| g.0 == h.0 as isize);
        let (image, de) = if genre == Genre::Sortir {
            let Some(i) = gardee else { return false };
            let (_, image, de) = self.envol.gardees.remove(i);
            (image, de)
        } else {
            let de = lieu(h);
            let Some(image) = self.photographier(de) else {
                return false;
            };
            (image, de)
        };
        if genre == Genre::Aspirer {
            self.envol.gardees.retain(|g| g.0 != h.0 as isize);
            self.envol.gardees.push((h.0 as isize, image.clone(), de));
            if self.envol.gardees.len() > GARDEES {
                self.envol.gardees.remove(0);
            }
        }
        let vers = match genre {
            Genre::Aspirer | Genre::Sortir => {
                self.montrer_dock();
                self.icone_de(h)
            }
            Genre::Agrandir => plein_cadre(h),
            Genre::Retrecir | Genre::Fermer => de,
        };
        let (l, t) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
        if self
            .envol
            .s
            .redimensionner((l as u32, t as u32), 1.0)
            .is_err()
        {
            renaitre();
        }
        self.envol.vol = Some(Vol {
            genre,
            h,
            image,
            de,
            vers,
            demande: Instant::now(),
            parti: None,
            arrive: None,
        });
        self.envol.peindre(&self.r, 0.0, 1.0);
        let options = SWP_NOACTIVATE | SWP_SHOWWINDOW;
        unsafe {
            let dessus = self.fenetre_dock;
            let _ = SetWindowPos(self.envol.fenetre, Some(dessus), 0, 0, l, t, options);
            let _ = DwmFlush();
            let _ = DwmFlush();
        }
        self.cadre.cacher();
        figer(h, true);
        if let Some(v) = self.envol.vol.as_mut() {
            if genre.dabord() {
                v.commander();
            } else {
                v.parti = Some(Instant::now());
            }
            v.demande = Instant::now();
        }
        true
    }

    pub fn animer_envol(&mut self) -> u32 {
        let Some(v) = self.envol.vol.as_mut() else {
            return 0;
        };
        let Some(parti) = v.parti else {
            if v.obei() {
                if v.genre == Genre::Retrecir {
                    v.vers = lieu(v.h);
                }
                v.parti = Some(Instant::now());
            } else if v.demande.elapsed().as_secs_f32() > PATIENCE {
                self.envol.gardees.retain(|g| g.0 != v.h.0 as isize);
                self.envol.finir();
                self.encadrer();
            }
            return 1;
        };
        let t = (parti.elapsed().as_secs_f32() / v.genre.duree()).min(1.0);
        let mut opacite = 1.0;
        let fini = match v.genre {
            Genre::Aspirer | Genre::Fermer => t >= 1.0,
            _ if t < 1.0 => false,
            _ => {
                if v.arrive.is_none() {
                    if !v.genre.dabord() {
                        v.commander();
                    }
                    v.arrive = Some(Instant::now());
                }
                let age = v.arrive.map_or(0.0, |a| a.elapsed().as_secs_f32());
                if !v.obei() && age < PATIENCE {
                    return 1;
                }
                opacite = 1.0 - ((age - POSE) / FONDU).clamp(0.0, 1.0);
                opacite <= 0.0
            }
        };
        if fini {
            self.envol.finir();
            self.encadrer();
        } else {
            self.envol.peindre(&self.r, t, opacite);
        }
        1
    }

    pub fn reduire(&mut self, h: HWND) -> bool {
        self.envoler(Genre::Aspirer, h)
    }

    pub fn ressortir(&mut self, h: HWND) -> bool {
        self.envoler(Genre::Sortir, h)
    }

    pub fn basculer(&mut self, h: HWND) -> bool {
        let boite = unsafe { GetWindowLongW(h, GWL_STYLE) } as u32 & WS_MAXIMIZEBOX.0 != 0;
        let genre = if unsafe { IsZoomed(h) }.as_bool() {
            Genre::Retrecir
        } else {
            Genre::Agrandir
        };
        boite && self.envoler(genre, h)
    }

    pub fn refermer(&mut self, h: HWND) -> bool {
        self.envoler(Genre::Fermer, h)
    }
}
