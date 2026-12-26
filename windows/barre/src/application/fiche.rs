use super::*;
use crate::parolier::{self, Geste, HAUTEUR, LARGEUR, Pose};
use h1c_barre::regles::Regle;

const PLACE: &str = "paroles-place";
const DECALAGES: &str = "decalages";
const ENTREE: f32 = 0.32;
const DEFILE: f32 = 0.45;
const PAS: f64 = 0.2;

pub struct Fiche {
    entree: f32,
    vise: f32,
    dedans: bool,
    survol: Option<Geste>,
    ligne: Option<usize>,
    depuis: Instant,
    image: Instant,
    decalages: HashMap<String, f64>,
}

fn cle(m: &Morceau) -> String {
    m.cle().replace(['\n', '\t'], " | ")
}

impl Fiche {
    pub fn lire() -> Fiche {
        let decalages = systeme::lire(DECALAGES)
            .lines()
            .filter_map(|l| l.split_once('\t'))
            .filter_map(|(c, v)| Some((c.to_string(), v.parse().ok()?)))
            .collect();
        Fiche {
            entree: 0.0,
            vise: 0.0,
            dedans: false,
            survol: None,
            ligne: None,
            depuis: Instant::now(),
            image: Instant::now(),
            decalages,
        }
    }

    pub fn caler(&self, m: &mut Morceau) {
        m.decalage = self.decalages.get(&cle(m)).copied().unwrap_or_default();
    }
}

fn doux(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

impl Application {
    pub fn fiche_voulue(&self) -> bool {
        self.direct.actif() && !self.amb.a_un_rideau()
            || self.amb.regles.a(Regle::Fiche)
                && self.amb.garde.mode.paroles()
                && !self.plein
                && !self.amb.a_un_rideau()
                && self
                    .musique
                    .as_ref()
                    .is_some_and(|m| m.joue || self.fiche.dedans)
    }

    pub fn animer_fiche(&mut self) -> u32 {
        let voulue = self.fiche_voulue();
        if !voulue && self.fiche.entree == 0.0 {
            return 0;
        }
        let ligne = self.musique.as_ref().and_then(Morceau::ligne);
        let f = &mut self.fiche;
        let dt = f.image.elapsed().as_secs_f32().min(0.05);
        f.image = Instant::now();
        let vers = |v: f32, oui: bool, duree: f32| {
            (v + if oui { dt / duree } else { -dt / duree }).clamp(0.0, 1.0)
        };
        let avant = (f.entree, f.vise);
        f.entree = vers(f.entree, voulue, ENTREE);
        f.vise = vers(f.vise, f.dedans, 0.22);
        if ligne != f.ligne {
            (f.ligne, f.depuis) = (ligne, Instant::now());
        }
        let bouge = avant != (f.entree, f.vise) || f.depuis.elapsed().as_secs_f32() < DEFILE + 0.1;
        if avant.0 == 0.0 {
            self.placer_fiche();
            self.peindre_barre();
        } else if self.fiche.entree == 0.0 {
            let _ = unsafe { ShowWindow(self.fenetre_fiche, SW_HIDE) };
            return 0;
        }
        if bouge {
            self.peindre_fiche();
        }
        u32::from(bouge)
    }

    fn placer_fiche(&mut self) {
        let e = echelle(self.barre);
        let (l, h) = ((LARGEUR * e) as i32, (HAUTEUR * e) as i32);
        if self
            .s_fiche
            .redimensionner((l as u32, h as u32), e)
            .is_err()
        {
            renaitre();
        }
        let bas = unsafe { GetSystemMetrics(SM_CYSCREEN) };
        let (droite, haut) = (self.zone.right - l, self.zone.bottom);
        let garde = systeme::lire(PLACE);
        let mut mots = garde.split_whitespace().map(str::parse::<i32>);
        let (x, y) = match (mots.next(), mots.next()) {
            (Some(Ok(x)), Some(Ok(y))) => (x, y),
            _ => (droite - (24.0 * e) as i32, bas - h - (96.0 * e) as i32),
        };
        let x = x.clamp(0, droite.max(0));
        let y = y.clamp(haut, (bas - h).max(haut));
        self.peindre_fiche();
        let options = SWP_NOACTIVATE | SWP_SHOWWINDOW;
        let _ =
            unsafe { SetWindowPos(self.fenetre_fiche, Some(HWND_TOPMOST), x, y, l, h, options) };
    }

    pub fn peindre_fiche(&self) {
        let f = &self.fiche;
        if f.entree == 0.0 {
            return;
        }
        let pose = Pose {
            entree: doux(f.entree),
            passage: if mouvement() {
                doux(f.depuis.elapsed().as_secs_f32() / DEFILE)
            } else {
                1.0
            },
            vise: doux(f.vise),
            survol: f.survol,
        };
        let r = self.s_fiche.dessiner(&self.r, true, |t| {
            let flou = self.amb.flou.as_ref();
            if self.direct.actif() {
                let mots = (self.direct.entendu.as_str(), self.direct.traduit.as_str());
                parolier::traduire(t, &self.palette, mots, &pose);
            } else if let Some(m) = &self.musique {
                parolier::dessiner(t, &self.palette, m, flou, &pose);
            }
        });
        if r.is_err() {
            renaitre();
        }
    }

    fn viser_fiche(&mut self, dedans: bool, survol: Option<Geste>) {
        self.fiche.dedans = dedans;
        if self.fiche.survol != survol {
            self.fiche.survol = survol;
            self.peindre_fiche();
        }
    }

    fn agir_fiche(&mut self, g: Geste) {
        let sens = match g {
            Geste::Fermer if self.direct.actif() => return self.basculer_direct(),
            Geste::Fermer => return self.regler_regle(Regle::Fiche),
            _ if self.direct.actif() => return,
            Geste::Avant => return self.agir(Action::Precedent),
            Geste::Pause => return self.agir(Action::Pause),
            Geste::Apres => return self.agir(Action::Suivant),
            Geste::Tard => -PAS,
            Geste::Tot => PAS,
        };
        let Some(m) = &mut self.musique else { return };
        m.decalage = ((m.decalage + sens) * 10.0).round() / 10.0;
        self.fiche.decalages.insert(cle(m), m.decalage);
        let texte: String = self
            .fiche
            .decalages
            .iter()
            .filter(|d| *d.1 != 0.0)
            .map(|(c, v)| format!("{c}\t{v:.1}\n"))
            .collect();
        systeme::ecrire(DECALAGES, &texte);
        self.peindre_fiche();
    }
}

pub unsafe extern "system" fn procede(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let ici = |a: &Application| {
        let e = echelle(a.barre);
        parolier::sous(f32::from(l.0 as i16) / e, f32::from((l.0 >> 16) as i16) / e)
    };
    match m {
        WM_MOUSEMOVE => {
            let mut suivi = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: h,
                dwHoverTime: 0,
            };
            let _ = unsafe { TrackMouseEvent(&mut suivi) };
            avec(|a| a.viser_fiche(true, ici(a)));
        }
        WM_MOUSELEAVE => {
            avec(|a| a.viser_fiche(false, None));
        }
        WM_LBUTTONDOWN => {
            let mut geste = None;
            avec(|a| geste = ici(a));
            if let Some(g) = geste {
                avec(|a| a.agir_fiche(g));
            } else {
                unsafe {
                    let _ = ReleaseCapture();
                    let tenue = Some(WPARAM(HTCAPTION as usize));
                    SendMessageW(h, WM_NCLBUTTONDOWN, tenue, None);
                }
            }
        }
        WM_EXITSIZEMOVE => {
            let mut r = RECT::default();
            if unsafe { GetWindowRect(h, &mut r) }.is_ok() {
                systeme::ecrire(PLACE, &format!("{} {}", r.left, r.top));
            }
        }
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        _ => return unsafe { DefWindowProcW(h, m, w, l) },
    }
    LRESULT(0)
}
