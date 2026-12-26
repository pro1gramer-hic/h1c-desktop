use crate::carte::equerres;
use crate::ciel::orbe;
use crate::rendu::{Boite, Cote, Fonte, Image, Style, Toile, boite, style};
use crate::vues::Vue;
use h1c_barre::couleurs::Couleur;
use h1c_barre::temps::date_courte;
use h1c_barre::verrou::Saisie;
use std::f32::consts::TAU;
use std::time::Instant;

const GEANT: Style = style(Fonte::Texte, 190.0, 250);
const SECONDES: Style = style(Fonte::Mono, 40.0, 500);
const DATE: Style = style(Fonte::Texte, 20.0, 450);
const CHANT: Style = style(Fonte::Musique, 24.0, 400);
const PETIT: Style = style(Fonte::Texte, 14.0, 450);
const SALUT: Style = style(Fonte::Texte, 42.0, 650);
const NOM: Style = style(Fonte::Texte, 16.0, 450);
const VALEUR: Style = style(Fonte::Mono, 15.0, 600);
const LARGE: f32 = 680.0;
const PAS: f32 = 0.38;
const FRAPPE: f32 = 0.045;
const HEURE: Style = style(Fonte::Texte, 118.0, 250);
const FAUTE: f32 = 1.4;
const ACCUEIL: f32 = 3.4;
const DEPART: f32 = 2.6;
const ALARME: f32 = 4.0;
const COLONNE: f32 = 470.0;
const GROUPES: [(&str, &[(&str, &str)]); 4] = [
    (
        "Bureau",
        &[
            ("Windows", "Voir les 9 bureaux"),
            ("Windows + Tab", "Menu des applications"),
            ("Alt + Tab", "Changer de fenêtre"),
            ("Windows + Échap", "Verrouiller avec ton code"),
        ],
    ),
    (
        "h1c",
        &[
            ("Windows + H", "Cette page"),
            ("Windows + Maj + P", "Boîte à paroles"),
            ("« Ciel »", "Parler à Ciel"),
        ],
    ),
    (
        "Atelier",
        &[
            ("Ctrl + Maj + ← →", "Changer d’agent"),
            ("Ctrl + Maj + ↓", "Salon des amis"),
            ("Ctrl + Espace puis |", "Couper en deux colonnes"),
            ("Ctrl + Espace puis -", "Couper en deux lignes"),
            ("Ctrl + Espace puis C", "Nouvel onglet"),
            ("Ctrl + Espace puis Q", "Fermer le panneau"),
        ],
    ),
    (
        "Terminal",
        &[
            ("h1c", "Toutes les commandes"),
            ("h1c veille", "Écran de veille"),
            ("h1c verrouille", "Écran de verrouillage"),
            ("h1c mode jeu", "Changer de mode"),
            ("h1c cible", "Mission CTF"),
            ("h1c docteur", "Vérifier le PC"),
        ],
    ),
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Scene {
    Veille,
    Briefing,
    Accueil,
    Depart,
    Verrou,
    Raccourcis,
}

#[derive(Default)]
pub struct Serrure {
    pub saisie: Saisie,
    touches: u32,
    touche: Option<Instant>,
    faute: Option<Instant>,
    pub alarme: Option<Instant>,
}

fn depuis(i: Option<Instant>) -> f32 {
    i.map_or(f32::MAX, |i| i.elapsed().as_secs_f32())
}

impl Serrure {
    pub fn toucher(&mut self) {
        self.touches += 1;
        self.touche = Some(Instant::now());
    }

    pub fn rater(&mut self) -> bool {
        self.faute = Some(Instant::now());
        let fini = self.saisie.rater();
        if fini {
            self.alarme = Some(Instant::now());
        }
        fini
    }

    pub fn sonnee(&self) -> bool {
        self.alarme
            .is_some_and(|a| a.elapsed().as_secs_f32() > ALARME)
    }

    pub fn active(&self) -> bool {
        self.alarme.is_some() || depuis(self.touche) < 0.6 || depuis(self.faute) < FAUTE + 0.2
    }

    fn consigne(&self) -> &'static str {
        match self.saisie.restants() {
            0 => "Windows prend le relais",
            1 => "Code faux, encore 1 essai",
            2 => "Code faux, encore 2 essais",
            _ => "Tape ton code, puis Entrée",
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Ligne {
    pub nom: &'static str,
    pub valeur: Option<String>,
}

pub struct Rideau {
    pub scene: Scene,
    pub debut: Instant,
    pub geste: u32,
    pub salut: String,
    pub lignes: Vec<Ligne>,
    pub image: Option<Image>,
    pub serrure: Serrure,
    pub bouge: bool,
}

fn doux(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Rideau {
    pub fn nouveau(scene: Scene, geste: u32) -> Rideau {
        Rideau {
            scene,
            debut: Instant::now(),
            geste,
            salut: String::new(),
            lignes: Vec::new(),
            image: None,
            serrure: Serrure::default(),
            bouge: true,
        }
    }

    pub fn age(&self) -> f32 {
        self.debut.elapsed().as_secs_f32()
    }

    pub fn depart_lignes(&self) -> f32 {
        0.7 + self.salut.chars().count() as f32 * FRAPPE
    }

    pub fn fini(&self) -> bool {
        match self.scene {
            Scene::Veille | Scene::Verrou | Scene::Raccourcis => false,
            Scene::Briefing => self.age() > self.depart_lignes() + 14.0,
            Scene::Accueil => self.age() > ACCUEIL,
            Scene::Depart => self.age() > DEPART,
        }
    }

    pub fn repondre(&mut self, nom: &str, valeur: String) {
        if let Some(l) = self.lignes.iter_mut().find(|l| l.nom == nom) {
            l.valeur = Some(valeur);
        }
    }

    pub fn dessiner(&self, t: &Toile, v: &Vue, ecran: (f32, f32)) {
        let plein = boite(0.0, 0.0, ecran.0, ecran.1);
        let entree = match self.scene {
            Scene::Accueil => doux((ACCUEIL - self.age()) / 0.6),
            _ => doux(self.age() / 0.7),
        };
        t.calque(plein, 0.0, entree, || {
            t.aplat(plein, 0.0, v.p.encre);
            match self.scene {
                Scene::Veille => self.veille(t, v, ecran),
                Scene::Verrou => {
                    self.verrou(t, v, ecran);
                    self.intrusion(t, v, ecran);
                }
                Scene::Raccourcis => self.raccourcis(t, v, ecran),
                Scene::Briefing => self.briefing(t, v, ecran),
                Scene::Accueil => self.passage(t, v, ecran, ACCUEIL, "お帰りなさいませ"),
                Scene::Depart => self.passage(t, v, ecran, DEPART, "行ってらっしゃいませ"),
            }
        });
    }

    fn veille(&self, t: &Toile, v: &Vue, (l, h): (f32, f32)) {
        let p = &v.p;
        let (x, y) = (l / 2.0, h / 2.0);
        let r = h * 0.40;
        let age = if self.bouge { self.age() } else { 0.0 };
        let souffle = 0.5 + 0.5 * (age / 7.0 * TAU).sin();
        t.halo((x, y), r * 1.5, p.accent.a(0.07 + 0.05 * souffle));
        for i in 0..3 {
            let f = (age / 9.0 + i as f32 / 3.0).fract();
            let force = 0.20 * (f * 5.0).min(1.0) * (1.0 - f).powi(2);
            cercle(t, (x, y), r * (0.45 + 0.85 * f), p.accent.a(force));
        }
        cercle(t, (x, y), r, p.accent.a(0.12));
        let tete = (age / 14.0 - 0.25) * TAU;
        for i in 0..48 {
            let a = tete - i as f32 * 0.03;
            let force = 0.85 * (1.0 - i as f32 / 48.0).powi(2);
            arc(t, (x, y), r, (a - 0.03, a), 2.0, p.accent.a(force));
        }
        t.point(x + tete.cos() * r, y + tete.sin() * r, 3.0, p.accent);
        let hm = format!("{:02}:{:02}", v.heure.heure, v.heure.minute);
        let s = format!("{:02}", v.heure.seconde);
        let (lm, ls) = (t.largeur(&hm, GEANT), t.largeur(&s, SECONDES));
        let x0 = x - (lm + ls + 14.0) / 2.0;
        let place = boite(x0, y - 130.0, lm + 4.0, 230.0);
        t.texte(&hm, place, GEANT, Cote::Gauche, p.creme);
        let place = boite(x0 + lm + 14.0, y - 74.0, ls + 4.0, 50.0);
        t.texte(&s, place, SECONDES, Cote::Gauche, p.accent);
        let date = date_courte(v.heure.semaine, v.heure.jour, v.heure.mois);
        let place = boite(0.0, y + 96.0, l, 30.0);
        t.texte(&date, place, DATE, Cote::Centre, p.sourd);
        let Some(m) = v.musique.filter(|m| m.joue) else {
            let place = boite(0.0, h - 60.0, l, 24.0);
            t.texte(
                "Bouge la souris pour revenir",
                place,
                PETIT,
                Cote::Centre,
                p.sourd,
            );
            return;
        };
        let chantee = m.ligne().is_some_and(|i| !m.paroles[i].1.is_empty());
        let ligne = if chantee { &v.chant.ligne } else { &m.titre };
        let large = t.largeur(ligne, CHANT).min(l * 0.7);
        let cote = if self.image.is_some() { 64.0 } else { 0.0 };
        let x0 = x - (large.max(200.0) + cote + 18.0) / 2.0;
        if let Some(i) = &self.image {
            let b = boite(x0, h - 118.0, cote, cote);
            t.calque(b, 10.0, 1.0, || t.image(i, b));
        }
        let xt = x0 + cote + 18.0;
        let place = boite(xt, h - 116.0, large + 4.0, 34.0);
        t.texte(ligne, place, CHANT, Cote::Gauche, p.creme);
        let nom = if m.artiste.is_empty() || !chantee {
            m.artiste.clone()
        } else {
            format!("{}, {}", m.titre, m.artiste)
        };
        let place = boite(xt, h - 80.0, l * 0.7, 22.0);
        t.texte(&nom, place, PETIT, Cote::Gauche, p.sourd);
    }

    fn verrou(&self, t: &Toile, v: &Vue, (l, h): (f32, f32)) {
        let (p, s) = (&v.p, &self.serrure);
        let (touche, faute) = (depuis(s.touche), depuis(s.faute));
        let rouge = 1.0 - doux((faute - FAUTE + 0.6) / 0.6);
        let coup = 1.0 - doux(touche / 0.3);
        let teinte = p.accent.vers(p.rouge, rouge);
        let trait_ = p.second.vers(p.rouge, rouge);
        let secousse = if self.bouge && faute < 1.0 {
            (faute * 46.0).sin() * 16.0 * (-faute * 5.0).exp()
        } else {
            0.0
        };
        let (x, y) = (l / 2.0 + secousse, h / 2.0);
        let u = h * 0.43 / 340.0 * (1.0 + 0.018 * coup);
        let age = if self.bouge { self.age() } else { 0.0 };
        let pousse = (s.touches as f32 - coup) * 0.13;
        t.halo(
            (x, y),
            330.0 * u,
            teinte.a(0.10 + 0.12 * coup + 0.14 * rouge),
        );
        cercle(t, (x, y), 340.0 * u, trait_.a(0.3));
        for i in 0..120 {
            let a = (i as f32 / 120.0 + age / 90.0) * TAU;
            let (c, d) = (a.cos(), a.sin());
            let (r0, r1) = (305.0 * u, 319.0 * u);
            let bout = (x + c * r1, y + d * r1);
            t.rayon((x + c * r0, y + d * r0), bout, 1.5, trait_.a(0.55));
        }
        for i in 0..4 {
            let a = (i as f32 / 4.0 - age / 60.0) * TAU - pousse;
            arc(t, (x, y), 284.0 * u, (a, a + 0.81), 2.0, trait_.a(0.8));
            arc(
                t,
                (x, y),
                284.0 * u,
                (a + 1.05, a + 1.26),
                2.0,
                trait_.a(0.8),
            );
        }
        let a = (age / 9.0 - 0.25) * TAU + pousse;
        arc(t, (x, y), 330.0 * u, (a, a + 0.79), 3.0, teinte);

        let heure = format!("{:02}:{:02}", v.heure.heure, v.heure.minute);
        let ligne = |haut: f32, haute: f32| boite(x - l / 2.0, y + haut, l, haute);
        t.texte(&heure, ligne(-160.0, 142.0), HEURE, Cote::Centre, p.creme);
        t.texte(
            crate::systeme::prenom(),
            ligne(-14.0, 30.0),
            DATE,
            Cote::Centre,
            p.creme,
        );
        let champ = boite(x - 130.0, y + 36.0, 260.0, 46.0);
        t.aplat(champ, 14.0, p.encre.vers(teinte, 0.10 + 0.08 * coup));
        t.contour(champ, 14.0, teinte.a(0.25 + 0.5 * rouge.max(coup)));
        let n = s.saisie.longueur();
        let x0 = x - (n as f32 * 16.0 + 2.0) / 2.0;
        for i in 0..n {
            let gros = if i + 1 == n { 3.0 * coup } else { 0.0 };
            t.point(x0 + 5.0 + i as f32 * 16.0, y + 59.0, 4.5 + gros, teinte);
        }
        if ((self.age() / 0.52) as u32).is_multiple_of(2) {
            let place = boite(x0 + n as f32 * 16.0, y + 49.0, 2.0, 20.0);
            t.aplat(place, 1.0, teinte);
        }
        let mot = p.sourd.vers(p.rouge, rouge);
        t.texte(s.consigne(), ligne(96.0, 24.0), PETIT, Cote::Centre, mot);
    }

    fn intrusion(&self, t: &Toile, v: &Vue, (l, h): (f32, f32)) {
        let Some(age) = self.serrure.alarme.map(|a| a.elapsed().as_secs_f32()) else {
            return;
        };
        let rouge = v.p.rouge;
        let bat = 0.5 - 0.5 * (age * TAU / 0.7).cos();
        let entre = doux(age / 0.45);
        t.aplat(boite(0.0, 0.0, l, h), 0.0, v.p.encre.a(0.72 * entre));
        t.aplat(
            boite(0.0, 0.0, l, h),
            0.0,
            rouge.a(entre * (0.10 + 0.18 * bat)),
        );
        let (large, haut) = (l + (620.0 - l) * entre, h + (210.0 - h) * entre);
        let cadre = boite((l - large) / 2.0, (h - haut) / 2.0, large, haut);
        equerres(t, cadre, 40.0, rouge);
        let place = boite(0.0, h / 2.0 - 52.0, l, 60.0);
        t.texte(
            "Intrusion détectée",
            place,
            SALUT,
            Cote::Centre,
            v.p.creme.a(entre),
        );
        let place = boite(0.0, h / 2.0 + 20.0, l, 30.0);
        t.texte(
            "3 codes faux. Le PC se verrouille.",
            place,
            NOM,
            Cote::Centre,
            rouge.a(entre),
        );
    }

    fn raccourcis(&self, t: &Toile, v: &Vue, (l, h): (f32, f32)) {
        let p = &v.p;
        let x0 = l / 2.0 - COLONNE - 20.0;
        let y0 = (h - 554.0) / 2.0 - 10.0;
        let place = boite(x0, y0, l, 54.0);
        t.texte("Raccourcis", place, SALUT, Cote::Gauche, p.creme);
        for (i, (nom, lignes)) in GROUPES.iter().enumerate() {
            let f = doux((self.age() - 0.08 * i as f32) / 0.4);
            let x = x0 + (i % 2) as f32 * (COLONNE + 40.0);
            let y = y0 + 84.0 + (i / 2) as f32 * 214.0;
            let retrait = 14.0 * (1.0 - f);
            let haut = 54.0 + 34.0 * GROUPES[i - i % 2].1.len() as f32;
            let b = boite(x, y, COLONNE, haut);
            t.aplat(b, 0.0, p.creme.a(0.04 * f));
            let cadre = boite(
                x + retrait,
                y + retrait,
                COLONNE - 2.0 * retrait,
                haut - 2.0 * retrait,
            );
            equerres(t, cadre, 16.0, p.accent.a(f));
            let place = boite(x + 20.0, y + 12.0, COLONNE, 24.0);
            t.texte(nom, place, NOM, Cote::Gauche, p.accent.a(f));
            for (k, (touche, quoi)) in lignes.iter().enumerate() {
                let ligne = boite(x + 20.0, y + 44.0 + k as f32 * 34.0, COLONNE - 40.0, 26.0);
                t.texte(touche, ligne, VALEUR, Cote::Gauche, p.creme.a(f));
                t.texte(quoi, ligne, PETIT, Cote::Droite, p.sourd.a(f));
            }
        }
        let place = boite(0.0, h - 60.0, l, 24.0);
        t.texte(
            "Clique ou appuie sur Échap pour fermer",
            place,
            PETIT,
            Cote::Centre,
            p.sourd,
        );
    }

    fn passage(&self, t: &Toile, v: &Vue, (l, h): (f32, f32), duree: f32, japonais: &str) {
        let p = &v.p;
        let age = self.age();
        let ouvre = doux(age / 0.9);
        let force = if self.scene == Scene::Depart {
            1.0 - doux((age - duree + 0.7) / 0.6)
        } else {
            ouvre
        };
        let (x, y) = (l / 2.0, h * 0.40);
        for i in 0..3 {
            let f = ((age - i as f32 * 0.22) / 1.5).clamp(0.0, 1.0);
            let r = 60.0 + doux(f) * h * 0.55;
            cercle(t, (x, y), r, p.accent.a(0.35 * (1.0 - f)));
        }
        orbe(t, v, x, y, 12.0 + 78.0 * force, 420);
        let mot = doux((age - 0.35) / 0.5) * force;
        let place = boite(0.0, y + 116.0, l, 60.0);
        t.texte(&self.salut, place, SALUT, Cote::Centre, p.creme.a(mot));
        let place = boite(0.0, y + 180.0, l, 32.0);
        t.texte(japonais, place, DATE, Cote::Centre, p.accent.a(mot));
    }

    fn briefing(&self, t: &Toile, v: &Vue, (l, h): (f32, f32)) {
        let p = &v.p;
        let x = (l - LARGE) / 2.0;
        let haut = (h - 150.0 - self.lignes.len() as f32 * 42.0) / 2.0;
        let age = self.age();
        orbe(t, v, x + 26.0, haut + 6.0, 24.0, 160);
        let vues = ((age - 0.5).max(0.0) / FRAPPE) as usize;
        let salut: String = self.salut.chars().take(vues).collect();
        let place = boite(x, haut + 44.0, LARGE, 60.0);
        t.texte(&salut, place, SALUT, Cote::Gauche, p.creme);
        for (i, ligne) in self.lignes.iter().enumerate() {
            let f = doux((age - self.depart_lignes() - i as f32 * PAS) / 0.35);
            if f > 0.0 {
                let b = boite(x, haut + 124.0 + i as f32 * 42.0, LARGE, 40.0);
                rangee(t, b, ligne, p.creme.a(f), p.accent.a(f), age);
            }
        }
        let place = boite(0.0, h - 60.0, l, 24.0);
        t.texte("Clique pour commencer", place, PETIT, Cote::Centre, p.sourd);
    }
}

fn rangee(t: &Toile, b: Boite, ligne: &Ligne, creme: Couleur, accent: Couleur, age: f32) {
    t.texte(ligne.nom, b, NOM, Cote::Gauche, creme);
    let debut = b.x + t.largeur(ligne.nom, NOM) + 14.0;
    let mut fin = b.x + b.l;
    match &ligne.valeur {
        Some(m) => {
            let l = t.largeur(m, VALEUR).min(b.l * 0.72);
            fin -= l;
            t.texte(
                m,
                boite(fin, b.y, l + 1.0, b.h),
                VALEUR,
                Cote::Gauche,
                creme,
            );
        }
        None => {
            fin -= 9.0;
            if ((age / 0.42) as u32).is_multiple_of(2) {
                t.aplat(boite(fin, b.y + 13.0, 9.0, 15.0), 1.0, accent);
            }
        }
    }
    let mut x = debut;
    while x < fin - 14.0 {
        t.point(x, b.y + 25.0, 1.0, creme.a(creme.a * 0.3));
        x += 7.0;
    }
}

fn arc(t: &Toile, (x, y): (f32, f32), r: f32, (a, b): (f32, f32), large: f32, c: Couleur) {
    let n = ((b - a) / 0.045).ceil().max(1.0);
    let point = |i: f32| {
        let v = a + (b - a) * i / n;
        (x + v.cos() * r, y + v.sin() * r)
    };
    for i in 0..n as u32 {
        t.rayon(point(i as f32), point(i as f32 + 1.0), large, c);
    }
}

fn cercle(t: &Toile, (x, y): (f32, f32), r: f32, c: Couleur) {
    t.contour(boite(x - r, y - r, 2.0 * r, 2.0 * r), r, c);
}
