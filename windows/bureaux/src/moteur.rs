use crate::gestes::{self, ARRET, DEPLACEMENT, ETAT, Genre, LACHE, LIBRE, Message, TENU};
use crate::scene::{Scene, image_suivante};
use crate::systeme;
use h1c_bureaux::grille::{Case, Grille, Point};
use h1c_bureaux::ressort::{self, Ressort};
use std::collections::HashMap;
use std::sync::atomic::Ordering::SeqCst;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::thread::sleep;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::POINT;

const TREMBLEMENT: i32 = 6;
const ATTENTE_BORD: Duration = Duration::from_millis(600);
const VIGNETTE: Duration = Duration::from_millis(700);

const NUL: Point = Point { x: 0.0, y: 0.0 };

pub struct Moteur {
    canal: Receiver<Message>,
    toile: isize,
    vignette: isize,
    scene: Option<Scene>,
    grille: Grille,
    case: Case,
    camera: Point,
    positions: HashMap<isize, (i32, i32)>,
    precedente: isize,
}

impl Moteur {
    pub fn new(canal: Receiver<Message>, toile: isize, vignette: isize) -> Self {
        let grille = systeme::grille();
        Moteur {
            canal,
            toile,
            vignette,
            scene: None,
            grille,
            case: Case::CENTRE,
            camera: grille.camera(Case::CENTRE),
            positions: HashMap::new(),
            precedente: 0,
        }
    }

    pub fn tourner(&mut self) {
        systeme::annoncer(self.case.numero());
        self.retenir();
        let mut visible = false;
        loop {
            let recu = if visible {
                self.canal.recv_timeout(VIGNETTE)
            } else {
                self.canal
                    .recv()
                    .map_err(|_| RecvTimeoutError::Disconnected)
            };
            let m = match recu {
                Ok(m) => m,
                Err(RecvTimeoutError::Timeout) => {
                    systeme::cacher(self.vignette);
                    visible = false;
                    continue;
                }
                Err(RecvTimeoutError::Disconnected) => return,
            };
            if !matches!(m, Message::Appui(Genre::Doigts, _)) {
                self.terminer();
            }
            visible |= match m {
                Message::Appui(genre, p) => self.tirer(genre, p),
                Message::Bord(dc, dl) => self.franchir(dc, dl),
                Message::Avant(h) => self.suivre(h),
                Message::Tire(h) => self.pousser(h),
                Message::Ecran => self.ecran(),
                Message::Aller(n) => Case::depuis_numero(n).is_some_and(|c| self.aller(c)),
                Message::Quitter => {
                    systeme::tout_ramener();
                    return;
                }
            };
        }
    }

    fn scene(&self, tenue: isize) -> Scene {
        Scene::ouvrir(self.toile, self.vignette, self.grille, self.camera, tenue)
    }

    fn arriver(&mut self, s: Scene, case: Case, vitesse: Point) {
        self.case = case;
        systeme::annoncer(case.numero());
        let ressort = Ressort::new(self.camera, self.grille.camera(case), vitesse);
        let debut = Instant::now();
        loop {
            let t = debut.elapsed().as_secs_f64();
            if ressort.arrive(t) {
                break;
            }
            self.camera = ressort.a(t);
            s.montrer(self.camera);
            if ETAT.load(SeqCst) == TENU {
                self.scene = Some(s);
                return;
            }
            image_suivante();
        }
        self.poser(s);
    }

    fn poser(&mut self, s: Scene) {
        self.camera = self.grille.camera(self.case);
        s.montrer(self.camera);
        s.fermer(self.camera);
        self.retenir();
    }

    fn terminer(&mut self) {
        if let Some(s) = self.scene.take() {
            self.poser(s);
        }
    }

    fn aller(&mut self, case: Case) -> bool {
        if case == self.case {
            return false;
        }
        let s = self.scene(0);
        self.arriver(s, case, NUL);
        self.activer_ici();
        true
    }

    fn activer_ici(&mut self) {
        if self.scene.is_some() {
            return;
        }
        let ici = systeme::fenetres().into_iter().find(|(_, r)| {
            let (x, y) = systeme::milieu(r);
            self.grille.case_de(x, y, self.camera) == Some(self.case)
        });
        self.precedente = 0;
        systeme::activer(ici.map(|f| f.0));
    }

    fn retenir(&mut self) {
        self.positions = systeme::fenetres()
            .into_iter()
            .map(|(h, r)| {
                (
                    h,
                    (r.left + self.camera.x as i32, r.top + self.camera.y as i32),
                )
            })
            .collect();
    }

    fn tirer(&mut self, genre: Genre, depart: POINT) -> bool {
        if genre == Genre::Souris && systeme::sur_icone(depart) {
            systeme::bouton(true);
            if ETAT.compare_exchange(TENU, LIBRE, SeqCst, SeqCst).is_err() {
                systeme::bouton(false);
                ETAT.store(LIBRE, SeqCst);
            }
            return false;
        }
        let origine = self.case;
        let mut scene = self.scene.take();
        let base = self.grille.camera(origine);
        let retard = Point {
            x: base.x - self.camera.x,
            y: base.y - self.camera.y,
        };
        let mut prise = scene.is_some().then_some(depart);
        let (mut total, mut vitesse, mut quand) = (retard, NUL, Instant::now());
        loop {
            let lache = ETAT.load(SeqCst) == LACHE || ARRET.load(SeqCst);
            let p = gestes::position(genre);
            if prise.is_none() && (p.x - depart.x).abs().max((p.y - depart.y).abs()) > TREMBLEMENT {
                scene = Some(self.scene(0));
                prise = Some(p);
                quand = Instant::now();
            }
            if let (Some(s), Some(d)) = (&scene, prise) {
                total = Point {
                    x: retard.x + f64::from(p.x - d.x),
                    y: retard.y + f64::from(p.y - d.y),
                };
                let dt = quand.elapsed().as_secs_f64().clamp(0.001, 0.05);
                quand = Instant::now();
                let avant = self.camera;
                self.camera =
                    ressort::suivre(avant, self.grille.glisser(origine, total.x, total.y), dt);
                vitesse.x += ((self.camera.x - avant.x) / dt - vitesse.x) * 0.35;
                vitesse.y += ((self.camera.y - avant.y) / dt - vitesse.y) * 0.35;
                s.montrer(self.camera);
            }
            if lache {
                break;
            }
            image_suivante();
        }
        ETAT.store(LIBRE, SeqCst);
        let Some(s) = scene else {
            if genre == Genre::Souris {
                systeme::bouton(true);
                systeme::bouton(false);
            }
            return false;
        };
        let main = Point {
            x: -vitesse.x,
            y: -vitesse.y,
        };
        let but = self.grille.arrivee(origine, total, main);
        self.arriver(s, but, vitesse);
        if but != origine {
            self.activer_ici();
        }
        true
    }

    fn franchir(&mut self, dc: i32, dl: i32) -> bool {
        let but = self.case.voisine(dc, dl);
        let (sc, sl) = (but.col - self.case.col, but.lig - self.case.lig);
        if !self.aller(but) {
            return false;
        }
        let p = systeme::curseur();
        systeme::curseur_vers(
            p.x - sc * (self.grille.largeur - 120),
            p.y - sl * (self.grille.hauteur - 120),
        );
        true
    }

    fn suivre(&mut self, h: isize) -> bool {
        let f = systeme::hwnd(h);
        if !systeme::gerable(f) {
            return false;
        }
        let avant = std::mem::replace(&mut self.precedente, h);
        let Some(r) = systeme::rect(f) else {
            return false;
        };
        let (x, y) = systeme::milieu(&r);
        match self.grille.case_de(x, y, self.camera) {
            None => {
                let (dx, dy) = self.grille.ramener(x, y);
                systeme::placer(h, r.left - dx, r.top - dy);
                false
            }
            Some(c) if c == self.case => false,
            Some(c) if avant == 0 || systeme::presente(systeme::hwnd(avant)) => {
                let s = self.scene(0);
                self.arriver(s, c, NUL);
                true
            }
            Some(_) => {
                self.activer_ici();
                false
            }
        }
    }

    fn pousser(&mut self, h: isize) -> bool {
        let g = self.grille;
        let (droite, bas) = (g.x + g.largeur - 1, g.y + g.hauteur - 1);
        let mut depuis: Option<(i32, i32, Instant)> = None;
        let mut bouge = false;
        while DEPLACEMENT.load(SeqCst) && !ARRET.load(SeqCst) {
            sleep(Duration::from_millis(15));
            let p = systeme::curseur();
            let dc = i32::from(p.x >= droite - 1) - i32::from(p.x <= g.x + 1);
            let dl = i32::from(p.y >= bas - 1) - i32::from(p.y <= g.y + 1);
            let but = self.case.voisine(dc, dl);
            if but == self.case {
                depuis = None;
                continue;
            }
            match depuis {
                Some((c, l, t)) if (c, l) == (dc, dl) => {
                    if t.elapsed() >= ATTENTE_BORD {
                        let s = self.scene(h);
                        self.arriver(s, but, NUL);
                        systeme::curseur_vers(
                            p.x - dc * (g.largeur - 120),
                            p.y - dl * (g.hauteur - 120),
                        );
                        depuis = None;
                        bouge = true;
                    }
                }
                _ => depuis = Some((dc, dl, Instant::now())),
            }
        }
        self.retenir();
        bouge
    }

    fn ecran(&mut self) -> bool {
        sleep(Duration::from_millis(900));
        let nouvelle = systeme::grille();
        let ancienne = std::mem::replace(&mut self.grille, nouvelle);
        self.camera = nouvelle.camera(self.case);
        for (&h, &(x, y)) in &self.positions {
            let Some(c) = ancienne.case_de(x + 60, y + 60, Point { x: 0.0, y: 0.0 }) else {
                continue;
            };
            if c == self.case {
                continue;
            }
            let (a, n) = (ancienne.camera(c), nouvelle.camera(c));
            let vx = f64::from(x) - a.x + n.x - self.camera.x;
            let vy = f64::from(y) - a.y + n.y - self.camera.y;
            systeme::placer(h, vx as i32, vy as i32);
        }
        false
    }
}
