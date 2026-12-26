use crate::machine::Source;
use crate::rendu::{Boite, Cote, Fonte, Style, Toile, boite, style};
use crate::sources::{Copie, Filtre};
use crate::vues::{AVANCER, Action, JOUER, PAUSE, RECULER, Vue, Zone};
use h1c_barre::couleurs::Couleur;
use h1c_barre::feuille::{Barre, Element, Feuille, Signe, TEXTE};
use h1c_barre::format::mention;
use h1c_barre::infos::{Infos, Sante, Service, Travail};
use h1c_barre::messages::{Avis, Pile, depuis};
use h1c_barre::modes::{MODES, Mode};
use h1c_barre::parole::Humeur;
use h1c_barre::ressort::Ressort;

pub const LARGEUR: f32 = 600.0;
pub const HAUTEUR: f32 = 330.0;
const ILE: f32 = 560.0;
const TETE: f32 = 34.0;
const ACCUEIL: f32 = 122.0;
const MAXIMUM: f32 = HAUTEUR - TETE - 12.0;
const CHAMP: f32 = 44.0;
const ECART: f32 = 24.0;
const DEBUT: f32 = 144.0;
const PLACE: f32 = 316.0;

const ENCRE: Couleur = Couleur::hex(0xf5f6f8);
const SOURD: Couleur = Couleur::hex(0x9398a1);
const CARTE: Couleur = Couleur::hex(0x141518);
const NOIR: Couleur = Couleur::hex(0x000000);
const SOMBRE: Couleur = Couleur::hex(0x0b0c0e);

const TITRE: Style = style(Fonte::Texte, 15.0, 650);
const NORMAL: Style = style(Fonte::Texte, 13.0, 450);
const FORT: Style = style(Fonte::Texte, 13.0, 600);
const PETIT: Style = style(Fonte::Texte, 12.0, 450);
const MINI: Style = style(Fonte::Texte, 10.5, 500);
const COMPTE: Style = style(Fonte::Mono, 10.0, 700);
const VOISINE: Style = style(Fonte::Musique, 13.5, 400);
const CHANTEE: Style = style(Fonte::Musique, 20.0, 400);

const VERT: Couleur = Couleur::hex(0x34d399);
const ORANGE: Couleur = Couleur::hex(0xfbbf24);
const ROUGE: Couleur = Couleur::hex(0xf87171);
const COCHE: &str = "m5 12.5 4.5 4.5L19 7.5";
const MAISON: &str = "M4 11l8-7 8 7v9h-5.5v-6h-5v6H4z";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Onglet {
    Parler,
    Agents,
    Messages,
    Musique,
    Journee,
    Carnet,
    Modes,
    Copies,
    Traduire,
    Code,
    Bilan,
    Services,
}

impl Onglet {
    fn page(self) -> Option<&'static str> {
        Some(match self {
            Onglet::Agents => "agents",
            Onglet::Journee => "journee",
            Onglet::Carnet => "carnet",
            Onglet::Code => "code",
            Onglet::Bilan => "bilan",
            _ => return None,
        })
    }
}

struct Carre {
    onglet: Onglet,
    nom: &'static str,
    couleur: Couleur,
    icone: &'static str,
}

const fn carre(onglet: Onglet, nom: &'static str, couleur: u32, icone: &'static str) -> Carre {
    Carre {
        onglet,
        nom,
        couleur: Couleur::hex(couleur),
        icone,
    }
}

const PETITES: [Onglet; 4] = [Onglet::Journee, Onglet::Modes, Onglet::Code, Onglet::Bilan];

const CARRES: [Carre; 12] = [
    carre(
        Onglet::Parler,
        "Parler",
        0x5ec8f2,
        "M4 5h16v11H10l-5 4v-4H4z",
    ),
    carre(
        Onglet::Agents,
        "Agents",
        0xff9f45,
        "M8 8.5a3.5 3.5 0 1 1 7 0a3.5 3.5 0 1 1-7 0M5 20a7 7 0 0 1 14 0",
    ),
    carre(
        Onglet::Messages,
        "Messages",
        0x34d399,
        "M4 6h16v12H4zM4 7l8 6 8-6",
    ),
    carre(
        Onglet::Musique,
        "Musique",
        0xf472b6,
        "M9 18V5.5L20 3.5V16M4 18a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0-5 0M15 16a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0-5 0",
    ),
    carre(
        Onglet::Journee,
        "Ma journée",
        0xffc46b,
        "M8 12a4 4 0 1 0 8 0a4 4 0 1 0-8 0M12 3v2.5M12 18.5V21M3 12h2.5M18.5 12H21M5.6 5.6l1.8 1.8M16.6 16.6l1.8 1.8M18.4 5.6l-1.8 1.8M7.4 16.6l-1.8 1.8",
    ),
    carre(
        Onglet::Carnet,
        "Carnet",
        0xfbcf4a,
        "M6 3.5h12v17H6zM9.5 8.5h5M9.5 12h5M9.5 15.5h3",
    ),
    carre(
        Onglet::Modes,
        "h1c",
        0xff6b5b,
        "M13 3 5 13.5h6L10 21l8.5-11H12.5z",
    ),
    carre(
        Onglet::Copies,
        "Copies",
        0xa78bfa,
        "M9 9h11v11H9zM5 15H4V4h11v1",
    ),
    carre(
        Onglet::Traduire,
        "Traduire",
        0xfb7185,
        "M4 6h9M8.5 4v2M11.5 6c-.8 4-3.5 7-7 8.5M6 9.5c1.2 2.3 3 4 5.5 5M12.5 20l4-9.5 4 9.5M14 16.7h5",
    ),
    carre(
        Onglet::Code,
        "Code",
        0x2dd4bf,
        "m8.5 7-5 5 5 5M15.5 7l5 5-5 5M13.5 5l-3 14",
    ),
    carre(
        Onglet::Bilan,
        "Bilan",
        0xc4e05c,
        "M4 20.5h16M6.5 17v-5M12 17V5M17.5 17V9",
    ),
    carre(
        Onglet::Services,
        "Services",
        0x6b8cff,
        "M4 4h6.5v6.5H4zM13.5 4H20v6.5h-6.5zM4 13.5h6.5V20H4zM13.5 13.5H20V20h-6.5z",
    ),
];

#[derive(Default)]
pub enum Traduction {
    #[default]
    Rien,
    Attente,
    Faite(String),
    Ratee(&'static str),
}

pub struct Ciel {
    pub ouvert: bool,
    pub onglet: Option<Onglet>,
    montre: Onglet,
    pub infos: Infos,
    pub copies: Option<Vec<Copie>>,
    pub recopiee: String,
    pub piles: Vec<Pile>,
    pub neufs: usize,
    pub services: Vec<Service>,
    pub traduction: Traduction,
    pub feuille: Option<Feuille>,
    pub champ: String,
    pub attente: bool,
    pub message: Option<Avis>,
    pub mail: bool,
    pub filtre: Filtre,
    pub sources: Vec<Source>,
    pub demandes: usize,
    pub sous_titres: bool,
    defile: f32,
    ouverture: Ressort,
    choix: Ressort,
    hauteur: Ressort,
}

impl Default for Ciel {
    fn default() -> Ciel {
        Ciel {
            ouvert: false,
            onglet: None,
            montre: Onglet::Musique,
            infos: Infos::default(),
            copies: Some(Vec::new()),
            recopiee: String::new(),
            piles: Vec::new(),
            neufs: 0,
            services: Vec::new(),
            traduction: Traduction::default(),
            feuille: None,
            champ: String::new(),
            attente: false,
            message: None,
            mail: false,
            filtre: Filtre::default(),
            sources: Vec::new(),
            demandes: 0,
            sous_titres: false,
            defile: 0.0,
            ouverture: Ressort::new(0.0),
            choix: Ressort::new(0.0),
            hauteur: Ressort::new(ACCUEIL),
        }
    }
}

fn melange(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn part(v: f32, a: f32, b: f32) -> f32 {
    ((v - a) / (b - a)).clamp(0.0, 1.0)
}

impl Ciel {
    pub fn ouvrir(&mut self, onglet: Option<Onglet>) {
        self.ouvert = true;
        self.recopiee.clear();
        self.choisir(onglet);
        self.choix.poser();
        self.hauteur.poser();
        self.ouverture.viser(1.0, 0.5, 0.72);
    }

    pub fn fermer(&mut self) {
        self.ouvert = false;
        self.ouverture.viser(0.0, 0.28, 1.0);
    }

    pub fn page(&self) -> Option<&'static str> {
        match self.onglet? {
            Onglet::Messages if self.mail => Some("brouillon"),
            o => o.page(),
        }
    }

    pub fn invite(&self) -> Option<String> {
        match self.onglet? {
            Onglet::Parler => Some("Écris à Ciel".into()),
            Onglet::Copies => Some("Chercher dans tes copies".into()),
            Onglet::Messages if !self.mail => {
                let m = self.message.as_ref()?;
                Some(format!("Répondre sur {}", m.appli))
            }
            _ => Some(self.feuille.as_ref()?.champ.as_ref()?.invite.clone()),
        }
    }

    pub fn vider(&mut self) {
        self.feuille = None;
        self.champ.clear();
        self.attente = false;
        self.defile = 0.0;
    }

    pub fn recevoir(&mut self, f: Option<Feuille>) {
        self.attente = false;
        self.feuille = Some(f.unwrap_or_else(|| {
            Feuille::lire("texte\tJe n’arrive pas à ouvrir cette page. Réessaie dans un instant.")
        }));
        self.defiler(0.0);
        self.ajuster();
    }

    pub fn visibles(&self) -> impl Iterator<Item = (usize, &Copie)> {
        let l = self.copies.iter().flatten().enumerate();
        l.filter(|(_, c)| c.garde(self.filtre, &self.champ))
    }

    fn naturelle(&self) -> f32 {
        let corps = match self.onglet {
            None => return ACCUEIL,
            Some(Onglet::Messages) if !self.mail => match &self.message {
                Some(m) => 26.0 + lignes(&m.texte) as f32 * TEXTE + 44.0,
                None => 40.0 * self.piles.len().max(2) as f32 + 38.0,
            },
            Some(Onglet::Musique) => 136.0 + 40.0 * self.sources.len() as f32,
            Some(Onglet::Parler | Onglet::Traduire) => 140.0,
            Some(Onglet::Modes) => 126.0,
            Some(Onglet::Services) => 40.0 * self.services.len() as f32,
            Some(Onglet::Copies) => 36.0 + 32.0 * self.visibles().count().max(2) as f32,
            _ => self.feuille.as_ref().map_or(0.0, Feuille::hauteur),
        };
        ECART + corps + self.pied()
    }

    fn pied(&self) -> f32 {
        if self.invite().is_some() { CHAMP } else { 0.0 }
    }

    pub fn defiler(&mut self, pas: f32) {
        let trop = (self.naturelle() - self.naturelle().clamp(ACCUEIL, MAXIMUM)).max(0.0);
        self.defile = (self.defile + pas).clamp(0.0, trop);
    }

    pub fn bas(&self) -> f32 {
        TETE + self.hauteur.valeur + 10.0
    }

    pub fn choisir(&mut self, onglet: Option<Onglet>) {
        self.vider();
        (self.message, self.mail) = (None, false);
        self.onglet = onglet;
        if let Some(o) = onglet {
            self.montre = o;
        }
        let c = if onglet.is_some() { 1.0 } else { 0.0 };
        self.choix.viser(c, 0.5, 0.78);
        self.ajuster();
    }

    pub fn ajuster(&mut self) {
        let h = self.naturelle().clamp(ACCUEIL, MAXIMUM);
        self.hauteur.viser(h, 0.5, 0.78);
    }

    pub fn calme(&self) -> bool {
        self.ouverture.calme() && self.choix.calme() && self.hauteur.calme()
    }

    pub fn cache(&self) -> bool {
        !self.ouvert && self.ouverture.calme()
    }

    pub fn avancer(&mut self, dt: f32, anime: bool) {
        if anime {
            self.ouverture.avancer(dt, 0.002);
            self.choix.avancer(dt, 0.002);
            self.hauteur.avancer(dt, 0.2);
        } else {
            self.ouverture.poser();
            self.choix.poser();
            self.hauteur.poser();
        }
    }

    fn pannes(&self) -> usize {
        let l = self.services.iter();
        l.filter(|s| s.sante == Sante::Panne).count()
    }

    fn compte(&self, o: Onglet) -> usize {
        match o {
            Onglet::Agents => self.demandes.max(self.infos.combien(Travail::Attend)),
            Onglet::Messages => self.neufs,
            Onglet::Services => self.pannes(),
            _ => 0,
        }
    }

    fn resume(&self, c: &Carre, v: &Vue) -> String {
        match c.onglet {
            Onglet::Agents => self.infos.resume(),
            Onglet::Musique => v.musique.map_or("Rien ne joue".into(), |m| m.titre.clone()),
            Onglet::Journee => "Ton emploi du temps Space".into(),
            Onglet::Modes if v.combat.is_some() => "Combat en cours".into(),
            Onglet::Modes => format!("Mode {}", v.mode.nom()),
            Onglet::Code => "Explique mon code".into(),
            Onglet::Bilan => "Ta semaine de travail".into(),
            Onglet::Carnet => self
                .infos
                .dates
                .first()
                .map_or("Rappels et notes".into(), |(d, q)| format!("{d} : {q}")),
            Onglet::Parler => v.parole.phrase().into(),
            Onglet::Messages => match self.neufs {
                0 => "Rien de nouveau".into(),
                1 => "1 nouveau message".into(),
                n => format!("{n} nouveaux messages"),
            },
            Onglet::Traduire => "Ton dernier texte copié".into(),
            Onglet::Services => match self.pannes() {
                _ if self.services.is_empty() => "Tes sites et projets".into(),
                0 => "Tout va bien".into(),
                1 => "1 souci à regarder".into(),
                n => format!("{n} soucis à regarder"),
            },
            Onglet::Copies => "Ce que tu as copié".into(),
        }
    }
}

pub fn orbe(t: &Toile, v: &Vue, x: f32, y: f32, rayon: f32, n: u32) {
    let p = &v.p;
    let (a, b) = (v.tour * 0.5, (v.tour * 0.44).sin() * 0.5);
    let r = rayon * (1.0 + (v.tour * 2.4).sin() * 0.025);
    t.halo((x, y), r * 0.85, p.accent.a(0.55));
    for i in 0..n {
        let f = i as f32;
        let hasard = ((i * 7919) % 997) as f32 / 997.0;
        let y0 = 1.0 - 2.0 * (f + 0.5) / n as f32;
        let k = (1.0 - y0 * y0).sqrt() * (0.82 + 0.3 * hasard * hasard);
        let tourne = f * 2.399_963 + a;
        let z0 = tourne.sin() * k;
        let y1 = y0 * (0.82 + 0.3 * hasard * hasard);
        let (ys, z) = (y1 * b.cos() - z0 * b.sin(), y1 * b.sin() + z0 * b.cos());
        let pres = (z + 1.6) / 2.6;
        let scintille = 0.45
            + 0.55
                * (v.tour * 1.4 * (1.0 + hasard * 2.0) + hasard * 60.0)
                    .sin()
                    .abs();
        let taille = ((0.55 + hasard * hasard) * pres).max(0.4);
        let c = if hasard > 0.8 { p.second } else { p.accent };
        t.point(
            x + tourne.cos() * k * r,
            y + ys * r,
            taille,
            c.a((pres * scintille).min(1.0)),
        );
    }
}

fn lignes(t: &str) -> usize {
    h1c_barre::feuille::lignes(t).min(5)
}

struct Page<'a, 'b> {
    t: &'a Toile<'b>,
    v: &'a Vue<'a>,
    c: &'a Ciel,
    x: f32,
    y: f32,
    couleur: Couleur,
    zones: Vec<Zone>,
}

impl Page<'_, '_> {
    fn rangee(&mut self, h: f32, action: Option<Action>) -> Boite {
        let b = boite(self.x - 10.0, self.y, PLACE + 20.0, h);
        if let Some(action) = action {
            if self.v.survol == Some(action) {
                self.t.aplat(b, 10.0, ENCRE.a(0.09));
            }
            self.zones.push(Zone { b, action });
        }
        self.y += h;
        b
    }

    fn vide(&mut self, titre: &str, mot: &str) {
        for (m, s, c, y) in [(titre, FORT, ENCRE, 36.0), (mot, NORMAL, SOURD, 56.0)] {
            let b = boite(self.x, self.y + y - 14.0, PLACE, 20.0);
            self.t.texte(m, b, s, Cote::Gauche, c);
        }
    }

    fn feuille(&mut self) {
        let Some(f) = &self.c.feuille else {
            return self.vide("Un instant…", "");
        };
        for e in &f.elements {
            let suite = self.y + e.hauteur();
            match e {
                Element::Texte(m) => {
                    let b = boite(self.x, self.y, PLACE, e.hauteur());
                    self.t.paragraphe(m, b, PETIT, ENCRE);
                }
                Element::Ligne {
                    signe,
                    titre,
                    sous,
                    droite,
                    ordre,
                } => {
                    let b = self.rangee(e.hauteur(), ordre.map(Action::Feuille));
                    self.signe(*signe, self.x + 5.0, b.y + b.h / 2.0);
                    let fin = if droite.is_empty() {
                        0.0
                    } else {
                        self.t.largeur(droite, PETIT) + 10.0
                    };
                    let haut = if sous.is_empty() { 6.0 } else { 3.0 };
                    let c = match signe {
                        Signe::Fait | Signe::Ferme => SOURD,
                        _ => ENCRE,
                    };
                    let d = boite(self.x + 20.0, b.y + haut, PLACE - 20.0 - fin, 17.0);
                    self.t.texte(titre, d, FORT, Cote::Gauche, c);
                    let d = boite(self.x, b.y + haut, PLACE, 17.0);
                    self.t.texte(droite, d, PETIT, Cote::Droite, self.couleur);
                    let d = boite(self.x + 20.0, b.y + 20.0, PLACE - 20.0, 17.0);
                    self.t.texte(sous, d, PETIT, Cote::Gauche, SOURD);
                }
                Element::Boutons(l) => {
                    let mut x = self.x - 6.0;
                    for b in l {
                        let large = self.t.largeur(&b.mot, FORT) + 22.0;
                        self.bouton(x, large, &b.mot, b.vif, Action::Feuille(b.ordre));
                        x += large + 5.0;
                    }
                }
                Element::Barres(l) => self.barres(l),
            }
            self.y = suite;
        }
    }

    fn signe(&self, s: Signe, x: f32, y: f32) {
        let c = self.couleur;
        let b = boite(x - 6.0, y - 6.0, 12.0, 12.0);
        match s {
            Signe::Afaire => self.t.contour(b, 4.0, SOURD),
            Signe::Fait => {
                self.t.aplat(b, 4.0, c.a(0.5));
                self.t.icone(COCHE, b.x + 1.0, b.y + 1.0, 10.0, SOMBRE);
            }
            Signe::Heure => self.t.aplat(boite(x - 1.5, y - 9.0, 3.0, 18.0), 1.5, c),
            Signe::Point | Signe::Travaille => self.t.point(x, y, 3.5, c),
            Signe::Attend => self.t.point(x, y, 3.5, ENCRE),
            Signe::Pret => self.t.point(x, y, 3.5, c.a(0.55)),
            Signe::Ferme => self.t.point(x, y, 3.5, SOURD.a(0.5)),
        }
    }

    fn barres(&mut self, l: &[Barre]) {
        let haut = l.iter().map(|b| b.valeur).fold(1.0, f32::max);
        let pas = PLACE / l.len().max(1) as f32;
        for (i, b) in l.iter().enumerate() {
            let x = self.x + i as f32 * pas;
            let h = (54.0 * b.valeur / haut).max(2.0);
            let barre = boite(x + 7.0, self.y + 72.0 - h, pas - 14.0, h);
            let c = if b.valeur > 0.0 {
                self.couleur
            } else {
                ENCRE.a(0.14)
            };
            self.t.aplat(barre, 3.0, c);
            if b.valeur > 0.0 {
                let d = boite(x - 2.0, barre.y - 15.0, pas + 4.0, 13.0);
                self.t.texte(&b.mot, d, MINI, Cote::Centre, ENCRE);
            }
            let d = boite(x, self.y + 75.0, pas, 14.0);
            self.t.texte(&b.nom, d, MINI, Cote::Centre, SOURD);
        }
    }

    fn modes(&mut self) {
        let mut montre = self.v.mode.promesse();
        for (i, m) in MODES.into_iter().enumerate() {
            let x = self.x - 6.0 + (i % 4) as f32 * 82.0;
            let action = Action::Mode(m);
            if self.v.survol == Some(action) {
                montre = m.promesse();
            }
            self.bouton(x, 77.0, m.nom(), m == self.v.mode, action);
            if i == 3 {
                self.y += 34.0;
            }
        }
        let combat = self.v.combat.is_some();
        if self.v.survol == Some(Action::Combat) {
            montre = "25 minutes de concentration, tout passe au rouge. Je sonne à la fin.";
        }
        self.bouton(self.x + 240.0, 77.0, "Combat", combat, Action::Combat);
        self.y += 40.0;
        let titre = match self.v.combat {
            Some(s) => format!("Combat, encore {} min", s.div_ceil(60)),
            None if self.v.mode == Mode::Normal => "Aucun mode en cours".into(),
            None => format!("Mode {} en cours", self.v.mode.nom()),
        };
        let b = boite(self.x, self.y, PLACE, 18.0);
        self.t.texte(&titre, b, FORT, Cote::Gauche, self.couleur);
        let b = boite(self.x, self.y + 19.0, PLACE, 34.0);
        self.t.paragraphe(montre, b, PETIT, ENCRE);
    }

    fn message(&mut self, m: &Avis) {
        let b = boite(self.x, self.y, PLACE, 20.0);
        self.t.texte(&m.appli, b, FORT, Cote::Gauche, self.couleur);
        self.t.texte(&depuis(m.age), b, PETIT, Cote::Droite, SOURD);
        let h = lignes(&m.texte) as f32 * TEXTE;
        let b = boite(self.x, self.y + 22.0, PLACE, h + 2.0);
        self.t.paragraphe(&m.texte, b, PETIT, ENCRE);
        self.y += 32.0 + h;
        let x = self.x - 6.0;
        self.bouton(x, 74.0, "Retour", false, Action::Retour);
        self.bouton(x + 80.0, 74.0, "Ouvrir", true, Action::OuvrirMessage);
    }

    fn messages(&mut self) {
        if self.c.mail {
            return self.feuille();
        }
        if let Some(m) = &self.c.message {
            return self.message(m);
        }
        self.bouton(self.x - 6.0, 122.0, "Écrire un mail", false, Action::Mail);
        self.y += 38.0;
        if self.c.piles.is_empty() {
            return self.vide("Aucun message", "Tes notifications s’afficheront ici.");
        }
        for (i, p) in self.c.piles.iter().enumerate() {
            let b = self.rangee(40.0, Some(Action::Message(i)));
            let nom = if p.combien > 1 {
                format!("{} ({})", p.dernier.appli, p.combien)
            } else {
                p.dernier.appli.clone()
            };
            let d = boite(self.x, b.y + 3.0, PLACE - 80.0, 17.0);
            self.t.texte(&nom, d, FORT, Cote::Gauche, ENCRE);
            let d = boite(self.x, b.y + 3.0, PLACE, 17.0);
            let age = depuis(p.dernier.age);
            self.t.texte(&age, d, PETIT, Cote::Droite, self.couleur);
            let d = boite(self.x, b.y + 20.0, PLACE, 17.0);
            self.t
                .texte(&p.dernier.texte, d, PETIT, Cote::Gauche, SOURD);
        }
    }

    fn services(&mut self) {
        if self.c.services.is_empty() {
            return self.vide("Je vérifie…", "Tes sites et tes projets arrivent.");
        }
        for (i, s) in self.c.services.iter().enumerate() {
            let b = self.rangee(40.0, Some(Action::Service(i)));
            let c = match s.sante {
                Sante::Bon => VERT,
                Sante::Attente => ORANGE,
                Sante::Panne => ROUGE,
            };
            self.t.point(self.x + 4.0, b.y + 20.0, 3.5, c);
            let l = |y| boite(self.x + 18.0, b.y + y, PLACE - 18.0, 17.0);
            self.t.texte(&s.nom, l(3.0), FORT, Cote::Gauche, ENCRE);
            self.t.texte(&s.phrase, l(20.0), PETIT, Cote::Gauche, SOURD);
        }
    }

    fn traduire(&mut self) {
        let (titre, mot) = match &self.c.traduction {
            Traduction::Rien => (
                "Traduire ta dernière copie",
                "Copie un texte n’importe où, puis choisis la langue. « En direct » écrit en français ce que dit le PC. Les textes partent chez Claude.",
            ),
            Traduction::Attente => ("Je traduis…", ""),
            Traduction::Faite(t) => ("Traduction", t.as_str()),
            Traduction::Ratee(m) => ("Pas de traduction", *m),
        };
        let b = boite(self.x, self.y, PLACE, 20.0);
        self.t.texte(titre, b, FORT, Cote::Gauche, self.couleur);
        let b = boite(self.x, self.y + 22.0, PLACE, 80.0);
        self.t.paragraphe(mot, b, PETIT, ENCRE);
        self.y += 108.0;
        let x = self.x - 6.0;
        self.bouton(x, 78.0, "Français", true, Action::Traduire("fr"));
        self.bouton(x + 84.0, 70.0, "Anglais", true, Action::Traduire("en"));
        if matches!(self.c.traduction, Traduction::Faite(_)) {
            self.bouton(x + 160.0, 68.0, "Copier", false, Action::CopierTraduction);
        }
        let oui = self.c.sous_titres;
        let mot = if oui { "Arrêter" } else { "En direct" };
        self.bouton(x + 238.0, 90.0, mot, oui, Action::SousTitres);
    }

    fn copies(&mut self) {
        let Some(l) = &self.c.copies else {
            return self.vide(
                "Historique indisponible",
                "Appuie sur Windows + V pour l’activer.",
            );
        };
        if l.is_empty() {
            return self.vide("Rien de copié", "Ce que tu copies s’affichera ici.");
        }
        let choix = [
            ("Tout", 50.0, Filtre::Tout),
            ("Textes", 64.0, Filtre::Textes),
            ("Liens", 56.0, Filtre::Liens),
            ("Images", 66.0, Filtre::Images),
        ];
        let mut x = self.x - 6.0;
        for (mot, large, f) in choix {
            self.bouton(x, large, mot, self.c.filtre == f, Action::Filtre(f));
            x += large + 6.0;
        }
        self.y += 36.0;
        if self.c.visibles().next().is_none() {
            let b = boite(self.x, self.y + 6.0, PLACE, 20.0);
            let mot = "Aucune copie ne correspond.";
            return self.t.texte(mot, b, NORMAL, Cote::Gauche, SOURD);
        }
        for (i, c) in self.c.visibles() {
            let b = self.rangee(32.0, Some(Action::Copie(i)));
            let faite = c.id == self.c.recopiee;
            let fin = if faite { 60.0 } else { 0.0 };
            let d = boite(self.x, b.y, PLACE - fin, b.h);
            self.t.texte(&c.apercu, d, NORMAL, Cote::Gauche, ENCRE);
            if faite {
                let d = boite(self.x, b.y, PLACE, b.h);
                self.t.texte("Copié", d, FORT, Cote::Droite, self.couleur);
            }
        }
    }

    fn bouton(&mut self, x: f32, l: f32, mot: &str, vif: bool, action: Action) {
        let b = boite(x, self.y, l, 28.0);
        let survol = self.v.survol == Some(action);
        let (fond, encre) = match (vif, survol) {
            (true, false) => (self.couleur, SOMBRE),
            (true, true) => (self.couleur.a(0.85), SOMBRE),
            (false, false) => (ENCRE.a(0.09), ENCRE),
            (false, true) => (ENCRE.a(0.16), ENCRE),
        };
        self.t.aplat(b, 14.0, fond);
        self.t.texte(mot, b, FORT, Cote::Centre, encre);
        self.zones.push(Zone { b, action });
    }

    fn parler(&mut self) {
        let p = self.v.parole;
        let (haut, bas) = if p.humeur == Humeur::Question {
            ("J’ai besoin de ton accord", p.question.as_str())
        } else if p.reponse.is_empty() && !p.demande.is_empty() {
            (p.demande.as_str(), p.phrase())
        } else if p.reponse.is_empty() {
            (
                p.phrase(),
                "Demande l’heure, une chanson, une appli, ou ce que tu veux savoir.",
            )
        } else {
            (p.demande.as_str(), p.reponse.as_str())
        };
        let b = boite(self.x, self.y, PLACE, 20.0);
        self.t.texte(haut, b, FORT, Cote::Gauche, self.couleur);
        let b = boite(self.x, self.y + 22.0, PLACE, 72.0);
        let s = if bas.chars().count() > 150 {
            PETIT
        } else {
            NORMAL
        };
        self.t.paragraphe(bas, b, s, ENCRE);
        self.y += 108.0;
        let x = self.x - 6.0;
        if p.humeur == Humeur::Question {
            self.bouton(x, 90.0, "Oui", true, Action::Accord(true));
            self.bouton(x + 98.0, 90.0, "Non", false, Action::Accord(false));
            return;
        }
        let micro = if p.micro() {
            "Écoute : oui"
        } else {
            "Écoute : non"
        };
        let timbre = if p.yandere { "Yandere" } else { "Voix normale" };
        let parler = if p.active() { "Stop" } else { "Parler" };
        self.bouton(x, 84.0, parler, true, Action::Parler);
        self.bouton(x + 92.0, 110.0, micro, false, Action::Ecouter);
        self.bouton(x + 210.0, 112.0, timbre, false, Action::Timbre);
    }

    fn musique(&mut self) {
        let Some(m) = self.v.musique else {
            self.vide("Rien ne joue", "Lance une chanson, je mets les paroles.");
            self.y += 84.0;
            return self.sources();
        };
        let lire = |n: Option<usize>| {
            n.and_then(|n| m.paroles.get(n))
                .map_or("", |l| l.1.as_str())
        };
        let i = m.ligne();
        let lignes = if m.paroles.is_empty() {
            ["", m.titre.as_str(), m.artiste.as_str()]
        } else {
            [
                lire(i.and_then(|i| i.checked_sub(1))),
                lire(i),
                lire(Some(i.map_or(0, |i| i + 1))),
            ]
        };
        for (n, mot) in lignes.into_iter().enumerate() {
            let (s, h, c) = if n == 1 {
                (CHANTEE, 44.0, ENCRE)
            } else {
                (VOISINE, 20.0, SOURD)
            };
            let b = boite(self.x, self.y, PLACE, h);
            if n == 1 && self.t.largeur(mot, s) > PLACE {
                self.t.paragraphe(mot, b, Style { taille: 15.0, ..s }, c);
            } else {
                self.t.texte(mot, b, s, Cote::Gauche, c);
            }
            self.y += h;
        }
        for (n, (icone, action)) in [
            (RECULER, Action::Precedent),
            (if m.joue { PAUSE } else { JOUER }, Action::Pause),
            (AVANCER, Action::Suivant),
        ]
        .into_iter()
        .enumerate()
        {
            let b = boite(self.x - 9.0 + n as f32 * 42.0, self.y + 6.0, 36.0, 30.0);
            if self.v.survol == Some(action) {
                self.t.aplat(b, 15.0, ENCRE.a(0.1));
            }
            self.t.icone(icone, b.x + 9.0, b.y + 6.0, 18.0, ENCRE);
            self.zones.push(Zone { b, action });
        }
        if m.duree > 0.0 {
            let k = (m.position() / m.duree).clamp(0.0, 1.0) as f32;
            let y = self.y + 42.0;
            self.t
                .aplat(boite(self.x, y, PLACE, 3.0), 1.5, ENCRE.a(0.14));
            self.t
                .aplat(boite(self.x, y, PLACE * k, 3.0), 1.5, self.couleur);
        }
        self.y += 52.0;
        self.sources();
    }

    fn sources(&mut self) {
        for (i, s) in self.c.sources.iter().enumerate() {
            let action = Action::Source(i);
            let b = boite(self.x, self.y, PLACE, 40.0);
            let haut = boite(self.x, self.y + 4.0, PLACE, 17.0);
            self.t.texte(&s.nom, haut, PETIT, Cote::Gauche, ENCRE);
            let mot = format!("{} %", (s.volume * 100.0).round());
            self.t.texte(&mot, haut, PETIT, Cote::Droite, SOURD);
            let y = self.y + 29.0;
            self.t
                .aplat(boite(self.x, y - 2.0, PLACE, 4.0), 2.0, ENCRE.a(0.14));
            let l = 8.0 + (PLACE - 16.0) * s.volume;
            self.t
                .aplat(boite(self.x, y - 2.0, l, 4.0), 2.0, self.couleur);
            let r = if self.v.survol == Some(action) {
                7.0
            } else {
                6.0
            };
            self.t.point(self.x + l, y, r, ENCRE);
            self.zones.push(Zone { b, action });
            self.y += 40.0;
        }
    }

    fn champ(&mut self, invite: &str, bas: f32) {
        let b = boite(self.x - 10.0, bas - 36.0, PLACE + 20.0, 28.0);
        self.t.aplat(b, 14.0, ENCRE.a(0.08));
        self.t.contour(b, 14.0, self.couleur.a(0.5));
        let d = boite(b.x + 13.0, b.y, b.l - 26.0, b.h);
        if self.c.attente {
            return self.t.texte("Un instant…", d, NORMAL, Cote::Gauche, SOURD);
        }
        let mut mot = self.c.champ.as_str();
        while self.t.largeur(mot, NORMAL) > d.l - 4.0 {
            let mut l = mot.chars();
            l.next();
            mot = l.as_str();
        }
        let x = d.x + self.t.largeur(mot, NORMAL) + 1.0;
        if mot.is_empty() {
            let d = boite(d.x + 5.0, d.y, d.l - 5.0, d.h);
            self.t.texte(invite, d, NORMAL, Cote::Gauche, SOURD);
        }
        self.t.texte(mot, d, NORMAL, Cote::Gauche, ENCRE);
        let curseur = boite(x, b.y + 7.0, 1.5, 14.0);
        self.t.aplat(curseur, 0.0, self.couleur);
    }
}

pub fn dessiner(t: &Toile, v: &Vue, c: &Ciel) -> Vec<Zone> {
    let k = c.ouverture.valeur.max(0.0);
    let hc = c.hauteur.valeur;
    let total = TETE + hc + 10.0;
    let (l, h) = (melange(170.0, ILE, k), total * k);
    let ile = boite((LARGEUR - l) / 2.0, -40.0, l, h + 40.0);
    t.aplat(ile, 28.0, NOIR);
    let visible = part(k, 0.35, 0.85);
    let mut zones = Vec::new();
    if visible > 0.0 {
        t.calque(ile, 28.0, visible, || zones = contenu(t, v, c, hc));
    }
    if c.ouvert { zones } else { Vec::new() }
}

fn contenu(t: &Toile, v: &Vue, c: &Ciel, hc: f32) -> Vec<Zone> {
    let mut zones = Vec::new();
    let x0 = (LARGEUR - ILE) / 2.0;
    let f = c.choix.valeur;
    let maison = boite(x0 + 14.0, 6.0, 30.0, 22.0);
    let survol = v.survol == Some(Action::Accueil);
    if c.onglet.is_none() || survol {
        t.aplat(maison, 11.0, ENCRE.a(if survol { 0.12 } else { 0.1 }));
    }
    let teinte = if c.onglet.is_none() { ENCRE } else { SOURD };
    t.icone(MAISON, maison.x + 8.0, 10.0, 14.0, teinte);
    zones.push(Zone {
        b: maison,
        action: Action::Accueil,
    });
    let petites = CARRES.iter().filter(|k| PETITES.contains(&k.onglet));
    let mut x = maison.x + 34.0;
    let mut vise = None;
    for k in petites {
        let b = boite(x, 6.0, 30.0, 22.0);
        let action = Action::Onglet(k.onglet);
        let (choisi, survol) = (c.onglet == Some(k.onglet), v.survol == Some(action));
        if survol {
            vise = Some(k);
        }
        if choisi || survol {
            t.aplat(b, 11.0, ENCRE.a(if survol { 0.12 } else { 0.1 }));
        }
        let teinte = if choisi || survol { k.couleur } else { SOURD };
        t.icone(k.icone, b.x + 8.0, 10.0, 14.0, teinte);
        zones.push(Zone { b, action });
        x += 34.0;
    }
    let morceau = v.musique.filter(|_| c.onglet == Some(Onglet::Musique));
    let droite = match morceau {
        _ if vise.is_some() => vise.map_or(String::new(), |k| k.nom.into()),
        Some(m) if m.artiste.is_empty() => m.titre.clone(),
        Some(m) => format!("{}, {}", m.titre, m.artiste),
        None => c.infos.resume(),
    };
    let b = boite(x + 12.0, 6.0, x0 + ILE - 18.0 - x - 12.0, 22.0);
    t.texte(&droite, b, PETIT, Cote::Droite, SOURD);

    let grande = boite(x0 + 10.0, TETE, melange(304.0, 466.0, f), hc);
    let petite = boite(
        x0 + melange(324.0, 486.0, f),
        TETE,
        melange(226.0, 64.0, f),
        hc,
    );
    for b in [grande, petite] {
        t.aplat(b, 20.0, CARTE);
    }
    let montre = CARRES.iter().find(|k| k.onglet == c.montre);
    let couleur = montre.map_or(ENCRE, |k| k.couleur);
    let (seuil, accueil) = (part(f, 0.3, 0.9), 1.0 - part(f, 0.0, 0.4));
    if seuil > 0.0 {
        t.calque(grande, 20.0, seuil, || {
            let milieu = (grande.x + grande.l / 2.0, grande.y + hc * 1.3);
            t.halo(milieu, 200.0, couleur.a(0.42));
            let mut p = Page {
                t,
                v,
                c,
                x: x0 + DEBUT,
                y: TETE + 12.0 - c.defile,
                couleur,
                zones: Vec::new(),
            };
            if let Some(k) = montre {
                t.icone(k.icone, x0 + 24.0, TETE + 14.0, 26.0, couleur);
                let b = boite(x0 + 26.0, TETE + 46.0, 100.0, 22.0);
                t.texte(k.nom, b, TITRE, Cote::Gauche, ENCRE);
            }
            let bas = TETE + hc;
            let vue = boite(
                x0 + DEBUT - 14.0,
                TETE + 6.0,
                PLACE + 28.0,
                hc - 10.0 - c.pied(),
            );
            t.calque(vue, 0.0, 1.0, || match c.montre {
                Onglet::Parler => p.parler(),
                Onglet::Musique => p.musique(),
                Onglet::Copies => p.copies(),
                Onglet::Messages => p.messages(),
                Onglet::Traduire => p.traduire(),
                Onglet::Services => p.services(),
                Onglet::Modes => p.modes(),
                Onglet::Agents
                | Onglet::Journee
                | Onglet::Carnet
                | Onglet::Code
                | Onglet::Bilan => p.feuille(),
            });
            p.zones
                .retain(|z| vue.contient(z.b.x + z.b.l / 2.0, z.b.y + z.b.h / 2.0));
            if let Some(i) = c.invite() {
                p.champ(&i, bas);
            }
            if c.onglet.is_some() {
                zones.append(&mut p.zones);
            }
        });
    }
    if accueil > 0.0 {
        t.calque(grande, 20.0, accueil, || {
            let r = 36.0 + (v.parole.niveau * 40.0).min(7.0);
            orbe(t, v, x0 + 66.0, TETE + hc / 2.0, r, 190);
            let dessous = CARRES
                .iter()
                .find(|k| v.survol == Some(Action::Onglet(k.onglet)));
            let soir = !(5..18).contains(&v.heure.heure);
            let bon = if soir { "Bonsoir" } else { "Bonjour" };
            let salut = format!("{bon}{}", mention(crate::systeme::prenom(), " ", ""));
            let (titre, mot, teinte) = match dessous {
                Some(k) => (k.nom, c.resume(k, v), k.couleur),
                None => (salut.as_str(), c.infos.resume(), ENCRE),
            };
            let x = x0 + 120.0;
            let y = TETE + hc / 2.0;
            t.texte(
                titre,
                boite(x, y - 21.0, 184.0, 22.0),
                TITRE,
                Cote::Gauche,
                teinte,
            );
            t.texte(
                &mot,
                boite(x, y + 1.0, 184.0, 19.0),
                NORMAL,
                Cote::Gauche,
                SOURD,
            );
        });
    }
    let carres = CARRES.iter().filter(|k| !PETITES.contains(&k.onglet));
    for (i, k) in carres.enumerate() {
        let (a, b) = ((i % 4) as f32 * 50.0, (i / 4) as f32 * 51.0);
        let (d, e) = ((i % 2) as f32 * 24.0, (i / 2) as f32 * 24.0);
        let cote = melange(44.0, 20.0, f);
        let b = boite(
            petite.x + melange(16.0 + a, 10.0 + d, f),
            TETE + melange((hc - 95.0) / 2.0 + b, (hc - 92.0) / 2.0 + e, f),
            cote,
            cote,
        );
        let action = Action::Onglet(k.onglet);
        let choisi = c.onglet == Some(k.onglet);
        let fond = match (choisi, v.survol == Some(action)) {
            (true, _) => 1.0,
            (_, true) => 0.34,
            _ => 0.2,
        };
        let dessin = if choisi { SOMBRE } else { k.couleur };
        t.aplat(b, cote * 0.32, k.couleur.a(fond));
        if !choisi {
            t.contour(b, cote * 0.32, k.couleur.a(fond * 1.2));
        }
        let m = cote * 0.48;
        t.icone(
            k.icone,
            b.x + (cote - m) / 2.0,
            b.y + (cote - m) / 2.0,
            m,
            dessin,
        );
        let n = c.compte(k.onglet);
        if n > 0 {
            let r = melange(8.5, 5.0, f);
            let (x, y) = (b.x + cote - r * 0.5, b.y + r * 0.5);
            t.point(x, y, r + 2.0, CARTE);
            t.point(x, y, r, ENCRE);
            let chiffre = boite(x - 10.0, y - 10.0, 20.0, 20.0);
            let voir = 1.0 - part(f, 0.0, 0.5);
            t.texte(
                &n.to_string(),
                chiffre,
                COMPTE,
                Cote::Centre,
                SOMBRE.a(voir),
            );
        }
        zones.push(Zone { b, action });
    }
    zones
}
