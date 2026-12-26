use crate::carte::fond_flou;
use crate::ciel::{Onglet, orbe};
use crate::etat::{Etat, MEMOIRE};
use crate::musique::Morceau;
use crate::radios::Ondes;
use crate::rendu::{Boite, Cote, Fonte, Image, Style, Toile, boite, style};
use crate::sources::Filtre;
use h1c_barre::couleurs::{Couleur, Palette};
use h1c_barre::direct::Signal;
use h1c_barre::format::{debit, etat_batterie, gigas};
use h1c_barre::modes::{MODES, Mode, compte};
use h1c_barre::parole::{Humeur, Parole};
use h1c_barre::regles::{REGLES, Regle, Regles};
use h1c_barre::reseaux::{Appareil, Reseau, barres};
use h1c_barre::spectre::BANDES;
use h1c_barre::temps::Mois;

pub const HAUTEUR: f32 = 22.0;
pub const PANNEAU: f32 = 320.0;
const CENTRE: f32 = 110.0;
const CHANT: f32 = 470.0;
const MARGE: f32 = 16.0;

const FIN: Style = style(Fonte::Texte, 12.0, 450);
const NOM: Style = style(Fonte::Texte, 12.0, 650);
const NOMBRE: Style = style(Fonte::Mono, 11.0, 500);
const PAROLE: Style = style(Fonte::Musique, 14.5, 400);
const HEURE: Style = style(Fonte::Mono, 12.0, 600);

const NORMAL: Style = style(Fonte::Texte, 13.0, 450);
const FORT: Style = style(Fonte::Texte, 13.0, 650);
const LISTE: Style = style(Fonte::Texte, 14.0, 450);
const TITRE: Style = style(Fonte::Texte, 16.0, 650);
const CHIFFRE: Style = style(Fonte::Mono, 12.0, 500);
const GRAND: Style = style(Fonte::Mono, 20.0, 600);

const LOGO: &str = "M3 8V5a2 2 0 0 1 2-2h3M16 3h3a2 2 0 0 1 2 2v3M21 16v3a2 2 0 0 1-2 2h-3M8 21H5a2 2 0 0 1-2-2v-3M8.5 12a3.5 3.5 0 1 1 7 0a3.5 3.5 0 1 1-7 0";
const CPU: &str = "M8.5 6h7a2.5 2.5 0 0 1 2.5 2.5v7a2.5 2.5 0 0 1-2.5 2.5h-7a2.5 2.5 0 0 1-2.5-2.5v-7a2.5 2.5 0 0 1 2.5-2.5zM9.5 2.5V6M14.5 2.5V6M9.5 18v3.5M14.5 18v3.5M2.5 9.5H6M2.5 14.5H6M18 9.5h3.5M18 14.5h3.5";
const BLUETOOTH: &str = "m6.5 7.5 11 9L12 21V3l5.5 4.5-11 9";
const WIFI: &str = "M2 9a15 15 0 0 1 20 0M5.5 12.8a10 10 0 0 1 13 0M9 16.4a5 5 0 0 1 6 0M12 20h.01";
const SON: &str = "M11 5 6 9H3v6h3l5 4zM15.5 9a4 4 0 0 1 0 6M18.5 6a8 8 0 0 1 0 12";
const MUET: &str = "M11 5 6 9H3v6h3l5 4zM16 9.5l5 5M21 9.5l-5 5";
const ARRET: &str = "M12 3v9M6.3 7a8 8 0 1 0 11.4 0";
const CADENAS: &str = "M7.5 10.5h9a2.5 2.5 0 0 1 2.5 2.5v5a2.5 2.5 0 0 1-2.5 2.5h-9a2.5 2.5 0 0 1-2.5-2.5v-5a2.5 2.5 0 0 1 2.5-2.5zM8 10.5V8a4 4 0 0 1 8 0v2.5";
const LUNE: &str = "M20 14.5a8.5 8.5 0 1 1-10.5-10.5a7 7 0 0 0 10.5 10.5z";
const SORTIR: &str = "M10 4H6a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h4M15 8l4 4-4 4M19 12H9";
const TOURNER: &str = "M20 12a8 8 0 1 1-2.5-5.8M20 3.5v4h-4";
pub const AVANCER: &str = "M6 5.5v13l10-6.5zM18.5 5.5v13";
pub const RECULER: &str = "M18 5.5v13l-10-6.5zM5.5 5.5v13";
pub const JOUER: &str = "M8 5v14l11-7z";
pub const PAUSE: &str = "M8.5 5.5v13M15.5 5.5v13";
const CIBLE: &str = "M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18M12 8a4 4 0 1 0 0 8a4 4 0 1 0 0-8M12 1v4M12 19v4M1 12h4M19 12h4";
const CLAUDE: &str = "M12 3v18M3 12h18M5.6 5.6l12.8 12.8M18.4 5.6L5.6 18.4";
const MICRO: &str =
    "M12 3a3 3 0 0 1 3 3v5a3 3 0 0 1-6 0V6a3 3 0 0 1 3-3zM6 11a6 6 0 0 0 12 0M12 17v4";
const CAMERA: &str =
    "M5 7h8a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2zM15 11l6-3.5v9L15 13";
const CACHEES: &str = "m6 9.5 6 6 6-6";
const GAUCHE: &str = "m14.5 5-7 7 7 7";
const DROITE: &str = "m9.5 5 7 7-7 7";
const REGLAGES: &str = "M4 7h9M17 7h3M4 17h3M11 17h9M13 7a2 2 0 1 0 4 0a2 2 0 1 0-4 0M7 17a2 2 0 1 0 4 0a2 2 0 1 0-4 0";
const OK: &str = "m5 12.5 4.5 4.5L19 7";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quoi {
    Systeme,
    Son,
    Batterie,
    Calendrier,
    Arret,
    Wifi,
    Bluetooth,
    Reglages,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fin {
    Deconnecter,
    Redemarrer,
    Eteindre,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Demarrer,
    Ciel,
    Accueil,
    Onglet(Onglet),
    Copie(usize),
    Message(usize),
    Service(usize),
    Traduire(&'static str),
    CopierTraduction,
    SousTitres,
    Feuille(usize),
    Filtre(Filtre),
    Source(usize),
    OuvrirMessage,
    Retour,
    Mail,
    Ecouter,
    Parler,
    Timbre,
    Accord(bool),
    Pause,
    Precedent,
    Suivant,
    Bureau(i32),
    Panneau(Quoi),
    Radio(bool),
    Reseau(usize),
    Appareil(usize),
    Vpn,
    Windows(Quoi),
    Regle(Regle),
    Demarrage,
    Teinte(&'static str),
    Mode(Mode),
    Combat,
    Cachees,
    Temoin(bool),
    Claude,
    Cible,
    Volume,
    Couper,
    Sortie(usize),
    Luminosite,
    Energie(usize),
    Eveil,
    Mois(i32),
    Verrouiller,
    Dormir,
    Finir(Fin),
}

#[derive(Clone, Copy)]
pub struct Zone {
    pub b: Boite,
    pub action: Action,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub struct Horloge {
    pub heure: u16,
    pub minute: u16,
    pub seconde: u16,
    pub jour: u16,
    pub semaine: u16,
    pub mois: u16,
    pub annee: u16,
}

pub struct Vue<'a> {
    pub p: Palette,
    pub etat: &'a Etat,
    pub heure: Horloge,
    pub survol: Option<Action>,
    pub ouvert: Option<Quoi>,
    pub bureau: i32,
    pub appli: &'a str,
    pub titre: &'a str,
    pub mois: Mois,
    pub eveil: bool,
    pub arme: Option<Fin>,
    pub musique: Option<&'a Morceau>,
    pub chant: &'a Chant,
    pub fiche: bool,
    pub tour: f32,
    pub fusion: bool,
    pub flou: Option<&'a Image>,
    pub parole: &'a Parole,
    pub ondes: &'a Ondes,
    pub souci: &'a str,
    pub saisie: Option<&'a Saisie>,
    pub regles: Regles,
    pub demarrage: bool,
    pub teinte: &'a str,
    pub mode: Mode,
    pub combat: Option<u64>,
    pub spectre: Option<[f32; BANDES]>,
}

pub struct Saisie {
    pub reseau: Reseau,
    pub cle: String,
}

#[derive(Default)]
pub struct Chant {
    pub ligne: String,
    pub avant: String,
    pub passage: f32,
}

pub fn chantee(m: &Morceau) -> String {
    m.ligne()
        .map(|i| m.paroles[i].1.clone())
        .filter(|l| !l.is_empty())
        .unwrap_or_else(|| {
            if m.artiste.is_empty() {
                m.titre.clone()
            } else {
                format!("{}, {}", m.titre, m.artiste)
            }
        })
}

fn alerte(p: &Palette, v: f32) -> Couleur {
    if v >= 0.9 {
        p.rouge
    } else if v >= 0.7 {
        p.second
    } else {
        p.creme
    }
}

struct Releve<'a> {
    icone: &'static str,
    texte: &'a str,
    couleur: Couleur,
    action: Action,
}

fn releve(t: &Toile, v: &Vue, droite: f32, r: Releve, zones: &mut Vec<Zone>) -> f32 {
    let s = if matches!(r.action, Action::Panneau(Quoi::Calendrier)) {
        FIN
    } else {
        NOMBRE
    };
    let mot = if r.texte.is_empty() {
        0.0
    } else {
        t.largeur(r.texte, s)
    };
    let dessin = if r.icone.is_empty() { 0.0 } else { 14.0 };
    let ecart = if mot > 0.0 && dessin > 0.0 { 5.0 } else { 0.0 };
    let l = 14.0 + dessin + ecart + mot;
    let b = boite(droite - l, 1.0, l, HAUTEUR - 2.0);
    let ouvert = matches!(r.action, Action::Panneau(q) if v.ouvert == Some(q));
    if ouvert || v.survol == Some(r.action) {
        t.aplat(b, 5.0, v.p.creme.a(if ouvert { 0.17 } else { 0.1 }));
    }
    if dessin > 0.0 {
        t.icone(r.icone, b.x + 7.0, b.y + 3.0, 14.0, r.couleur);
    }
    if mot > 0.0 {
        t.texte(
            r.texte,
            boite(b.x + 7.0 + dessin + ecart, b.y, mot + 1.0, b.h),
            s,
            Cote::Gauche,
            r.couleur,
        );
    }
    zones.push(Zone {
        b: boite(b.x, 0.0, b.l, HAUTEUR),
        action: r.action,
    });
    b.x - 2.0
}

fn parole(t: &Toile, v: &Vue, milieu: f32, centre: f32, zones: &mut Vec<Zone>) {
    let p = &v.p;
    let question = v.parole.humeur == Humeur::Question;
    let boutons = if question { 92.0 } else { 0.0 };
    let place = centre - 34.0 - boutons;
    let mot = v.parole.phrase();
    let l = t.largeur(mot, NOM).min(place);
    let x = milieu - (l + boutons - 20.0) / 2.0;
    let rayon = 7.5 + (v.parole.niveau * 14.0).min(2.6);
    orbe(t, v, x - 13.0, HAUTEUR / 2.0, rayon, 60);
    let b = boite(x, 0.0, l + 1.0, HAUTEUR);
    t.texte(mot, b, NOM, Cote::Gauche, p.creme);
    if question {
        for (i, (mot, oui)) in [("Oui", true), ("Non", false)].into_iter().enumerate() {
            let b = boite(x + l + 10.0 + i as f32 * 42.0, 2.0, 38.0, HAUTEUR - 4.0);
            let action = Action::Accord(oui);
            let vif = if v.survol == Some(action) { 0.34 } else { 0.18 };
            t.aplat(b, 6.0, p.creme.a(vif));
            t.texte(mot, b, NOM, Cote::Centre, p.creme);
            zones.insert(0, Zone { b, action });
        }
    }
}

fn spectre(t: &Toile, x: f32, l: &[f32; BANDES], c: Couleur) {
    for (i, v) in l.iter().enumerate() {
        let h = 2.0 + 13.0 * v;
        let b = boite(x + i as f32 * 3.0, (HAUTEUR - h) / 2.0, 2.0, h);
        t.aplat(b, 1.0, c.a(0.45 + 0.55 * v));
    }
}

fn courbe(t: &Toile, b: Boite, l: &[f32], c: Couleur) {
    let pas = b.l / (MEMOIRE - 1) as f32;
    let depart = b.x + b.l - (l.len().max(1) - 1) as f32 * pas;
    let point = |i: usize| (depart + i as f32 * pas, b.y + b.h - b.h * l[i]);
    for i in 1..l.len() {
        let ((x, y), suite) = (point(i - 1), point(i));
        t.aplat(boite(x, y, pas, b.y + b.h - y), 0.0, c.a(0.13));
        t.rayon((x, y), suite, 1.6, c);
    }
}

pub fn barre(t: &Toile, v: &Vue, largeur: f32) -> Vec<Zone> {
    let mut zones = Vec::new();
    let p = &v.p;
    let bande = boite(0.0, 0.0, largeur, HAUTEUR);
    if let Some(i) = v.flou {
        t.calque(bande, 0.0, 1.0, || fond_flou(t, i, bande, p.encre, 0.62));
    } else if v.fusion {
        t.aplat(bande, 0.0, p.encre);
    }
    if v.survol == Some(Action::Demarrer) {
        t.aplat(boite(8.0, 1.0, 66.0, 20.0), 5.0, p.creme.a(0.1));
    }
    t.icone(LOGO, 14.0, 4.0, 14.0, p.accent);
    let b = boite(34.0, 0.0, 42.0, HAUTEUR);
    t.texte("Menu", b, NOM, Cote::Gauche, p.creme);
    zones.push(Zone {
        b: boite(0.0, 0.0, 78.0, HAUTEUR),
        action: Action::Demarrer,
    });
    for n in 1..=9 {
        let (c, l) = ((n - 1) % 3, (n - 1) / 3);
        let a = Action::Bureau(n);
        let couleur = if n == v.bureau {
            p.accent
        } else if v.survol == Some(a) {
            p.creme.a(0.75)
        } else {
            p.creme.a(0.24)
        };
        let (x, y) = (84.0 + c as f32 * 9.0, 4.0 + l as f32 * 5.0);
        t.aplat(boite(x, y, 8.0, 4.0), 1.2, couleur);
        let haut = [0.0, 8.5, 13.5][l as usize];
        let bas = [8.5, 13.5, HAUTEUR][l as usize];
        zones.push(Zone {
            b: boite(x - 0.5, haut, 9.0, bas - haut),
            action: a,
        });
    }
    let joue = v.musique.filter(|m| {
        m.joue
            && !v.parole.active()
            && !v.fiche
            && v.combat.is_none()
            && v.regles.a(Regle::Paroles)
            && v.mode.paroles()
    });
    let active = v.parole.active();
    let centre = if joue.is_some() || active {
        CHANT
    } else if v.fiche && v.spectre.is_some() {
        CENTRE + 60.0
    } else {
        CENTRE
    };
    let place = (largeur - centre) / 2.0 - 140.0;
    let nom = t.largeur(v.appli, NOM).min(place);
    if place > 60.0 {
        t.texte(
            v.appli,
            boite(122.0, 0.0, nom, HAUTEUR),
            NOM,
            Cote::Gauche,
            p.creme,
        );
        let reste = place - nom - 12.0;
        if reste > 40.0 && v.titre != v.appli {
            t.texte(
                v.titre,
                boite(132.0 + nom, 0.0, reste, HAUTEUR),
                FIN,
                Cote::Gauche,
                p.sourd,
            );
        }
    }

    let h = &v.heure;
    let (hm, s) = (
        format!("{:02}:{:02}", h.heure, h.minute),
        format!(":{:02}", h.seconde),
    );
    let (l, ls) = (t.largeur(&hm, HEURE), t.largeur(&s, HEURE));
    let milieu = largeur / 2.0;
    let ciel = boite(milieu - centre / 2.0, 0.0, centre, HAUTEUR);
    if v.survol == Some(Action::Ciel) {
        t.aplat(
            boite(ciel.x, 1.0, ciel.l, HAUTEUR - 2.0),
            5.0,
            p.creme.a(0.1),
        );
    }
    zones.push(Zone {
        b: ciel,
        action: Action::Ciel,
    });
    if let Some(reste) = v.combat.filter(|_| !active) {
        let mot = format!("Combat {}", compte(reste));
        let l = t.largeur(&mot, HEURE);
        let x = milieu - (l - 20.0) / 2.0;
        orbe(t, v, x - 13.0, HAUTEUR / 2.0, 7.5, 60);
        let b = boite(x, 0.0, l + 1.0, HAUTEUR);
        t.texte(&mot, b, HEURE, Cote::Gauche, p.accent);
    } else if active {
        parole(t, v, milieu, centre, &mut zones);
    } else if joue.is_some() {
        let c = v.chant;
        let barres = if v.spectre.is_some() { 52.0 } else { 0.0 };
        let place = centre - 34.0 - barres;
        let l = t.largeur(&c.ligne, PAROLE).min(place);
        let x = milieu - (l + barres - 20.0) / 2.0;
        if let Some(s) = &v.spectre {
            spectre(t, x + l + 10.0, s, p.accent);
        }
        orbe(t, v, x - 13.0, HAUTEUR / 2.0, 7.5, 60);
        let f = c.passage;
        if f < 1.0 {
            let a = t.largeur(&c.avant, PAROLE).min(place);
            let b = boite(
                milieu - (a + barres - 20.0) / 2.0,
                -7.0 * f - 1.0,
                a + 1.0,
                HAUTEUR,
            );
            t.texte(
                &c.avant,
                b,
                PAROLE,
                Cote::Gauche,
                p.creme.a((1.0 - 2.0 * f).max(0.0)),
            );
        }
        let b = boite(x, 7.0 * (1.0 - f) - 1.0, l + 1.0, HAUTEUR);
        t.texte(&c.ligne, b, PAROLE, Cote::Gauche, p.creme.a(f));
    } else {
        let barres = v.spectre.as_ref().filter(|_| v.fiche);
        let x = milieu - (l + ls + barres.map_or(0.0, |_| 52.0) - 20.0) / 2.0;
        if let Some(s) = barres {
            spectre(t, x + l + ls + 10.0, s, p.accent);
        }
        orbe(t, v, x - 13.0, HAUTEUR / 2.0, 7.5, 60);
        t.texte(
            &hm,
            boite(x, 0.0, l + 1.0, HAUTEUR),
            HEURE,
            Cote::Gauche,
            p.creme,
        );
        t.texte(
            &s,
            boite(x + l, 0.0, ls + 1.0, HAUTEUR),
            HEURE,
            Cote::Gauche,
            p.accent,
        );
        if v.parole.micro() {
            t.point(
                x + l + ls + 7.0 + barres.map_or(0.0, |_| 52.0),
                HAUTEUR / 2.0,
                2.2,
                p.second,
            );
        }
    }
    let mut d = largeur - 8.0;
    let e = v.etat;
    let mut date = h1c_barre::temps::date_courte(h.semaine, h.jour, h.mois);
    if joue.is_some() || active || v.combat.is_some() {
        date = format!("{date}  {hm}");
    }
    d = releve(
        t,
        v,
        d,
        Releve {
            icone: ARRET,
            texte: "",
            couleur: p.creme,
            action: Action::Panneau(Quoi::Arret),
        },
        &mut zones,
    );
    d = releve(
        t,
        v,
        d,
        Releve {
            icone: "",
            texte: &date,
            couleur: p.creme,
            action: Action::Panneau(Quoi::Calendrier),
        },
        &mut zones,
    );
    if let Some(b) = &e.batterie {
        let couleur = if b.pour_cent <= 15 && !b.secteur {
            p.rouge
        } else {
            p.creme
        };
        let plein = 11.0 * f32::from(b.pour_cent) / 100.0;
        d = releve(
            t,
            v,
            d,
            Releve {
                icone: "M5 7h11a3 3 0 0 1 3 3v4a3 3 0 0 1-3 3H5a3 3 0 0 1-3-3v-4a3 3 0 0 1 3-3zM22 11v2",
                texte: &format!("{} %", b.pour_cent),
                couleur,
                action: Action::Panneau(Quoi::Batterie),
            },
            &mut zones,
        );
        let jauge = if b.secteur { p.accent } else { couleur };
        t.aplat(
            boite(d + 2.0 + 7.0 + 2.8, 9.7, plein * 0.69, 2.6),
            1.0,
            jauge,
        );
    }
    if let Some((n, muet)) = e.volume {
        let mot = if muet {
            "muet".into()
        } else {
            format!("{:.0}", n * 100.0)
        };
        d = releve(
            t,
            v,
            d,
            Releve {
                icone: if muet { MUET } else { SON },
                texte: &mot,
                couleur: if muet { p.sourd } else { p.creme },
                action: Action::Panneau(Quoi::Son),
            },
            &mut zones,
        );
    }
    for (icone, quoi) in [(WIFI, Quoi::Wifi), (BLUETOOTH, Quoi::Bluetooth)] {
        d = releve(
            t,
            v,
            d,
            Releve {
                icone,
                texte: "",
                couleur: p.creme,
                action: Action::Panneau(quoi),
            },
            &mut zones,
        );
    }
    for x in &e.temoins {
        d = releve(
            t,
            v,
            d,
            Releve {
                icone: if x.camera { CAMERA } else { MICRO },
                texte: &x.appli,
                couleur: p.rouge,
                action: Action::Temoin(x.camera),
            },
            &mut zones,
        );
    }
    if let Some((adresse, _)) = &e.cible {
        d = releve(
            t,
            v,
            d,
            Releve {
                icone: CIBLE,
                texte: adresse,
                couleur: p.accent,
                action: Action::Cible,
            },
            &mut zones,
        );
    }
    if let Some(s) = &e.claude {
        let couleur = match s {
            Signal::Attend(_) if h.seconde.is_multiple_of(2) => p.accent,
            Signal::Attend(_) => p.accent.a(0.35),
            Signal::Fini(_) => p.accent,
            Signal::Travaille(_) => p.creme,
            Signal::Calme => p.creme.a(0.45),
        };
        d = releve(
            t,
            v,
            d,
            Releve {
                icone: CLAUDE,
                texte: &s.mot(),
                couleur,
                action: Action::Claude,
            },
            &mut zones,
        );
    }
    let charge = e.charge();
    d = releve(
        t,
        v,
        d,
        Releve {
            icone: CPU,
            texte: &format!("{:.0} %", charge * 100.0),
            couleur: alerte(p, charge),
            action: Action::Panneau(Quoi::Systeme),
        },
        &mut zones,
    );
    releve(
        t,
        v,
        d,
        Releve {
            icone: CACHEES,
            texte: "",
            couleur: p.creme,
            action: Action::Cachees,
        },
        &mut zones,
    );
    zones
}

struct Pile<'a, 'b> {
    t: &'a Toile<'b>,
    v: &'a Vue<'a>,
    y: f32,
    zones: Vec<Zone>,
}

const LARGE: f32 = PANNEAU - 2.0 * MARGE;

impl Pile<'_, '_> {
    fn titre(&mut self, mot: &str, valeur: &str, s: Style) {
        let b = boite(MARGE, self.y, LARGE, 24.0);
        self.t.texte(mot, b, TITRE, Cote::Gauche, self.v.p.creme);
        if !valeur.is_empty() {
            self.t.texte(valeur, b, s, Cote::Droite, self.v.p.creme);
        }
        self.y += 35.0;
    }

    fn intertitre(&mut self, mot: &str) {
        self.t.texte(
            mot,
            boite(MARGE, self.y + 10.0, LARGE, 18.0),
            FORT,
            Cote::Gauche,
            self.v.p.sourd,
        );
        self.y += 33.0;
    }

    fn phrase(&mut self, mot: &str) {
        self.t.texte(
            mot,
            boite(MARGE, self.y - 6.0, LARGE, 20.0),
            NORMAL,
            Cote::Gauche,
            self.v.p.sourd,
        );
        self.y += 18.0;
    }

    fn glisse(&mut self, valeur: f32, action: Action) {
        let p = &self.v.p;
        let y = self.y + 14.0;
        let v = valeur.clamp(0.0, 1.0);
        self.t
            .aplat(boite(MARGE, y - 3.0, LARGE, 6.0), 3.0, p.creme.a(0.15));
        self.t
            .aplat(boite(MARGE, y - 3.0, LARGE * v, 6.0), 3.0, p.accent);
        let rayon = if self.v.survol == Some(action) {
            9.0
        } else {
            8.0
        };
        self.t
            .point(MARGE + 8.0 + (LARGE - 16.0) * v, y, rayon, p.creme);
        self.zones.push(Zone {
            b: boite(MARGE, y - 14.0, LARGE, 28.0),
            action,
        });
        self.y += 32.0;
    }

    fn ligne(
        &mut self,
        icone: &'static str,
        nom: &str,
        note: &str,
        action: Option<Action>,
        choisi: bool,
        couleur: Couleur,
    ) {
        let p = &self.v.p;
        let b = boite(8.0, self.y, PANNEAU - 16.0, 36.0);
        if action.is_some() && action == self.v.survol {
            self.t.aplat(b, 9.0, p.creme.a(0.09));
        }
        let mut x = MARGE;
        if !icone.is_empty() {
            self.t.icone(
                icone,
                x,
                b.y + 9.5,
                17.0,
                if choisi { p.accent } else { couleur },
            );
            x += 28.0;
        }
        let mut fin = PANNEAU - MARGE;
        if choisi {
            self.t.icone(OK, fin - 16.0, b.y + 10.0, 16.0, p.accent);
            fin -= 24.0;
        }
        if !note.is_empty() {
            let l = self.t.largeur(note, NORMAL);
            self.t.texte(
                note,
                boite(fin - l - 1.0, b.y, l + 1.0, b.h),
                NORMAL,
                Cote::Droite,
                p.sourd,
            );
            fin -= l + 12.0;
        }
        self.t.texte(
            nom,
            boite(x, b.y, fin - x, b.h),
            LISTE,
            Cote::Gauche,
            couleur,
        );
        if let Some(action) = action {
            self.zones.push(Zone { b, action });
        }
        self.y += 36.0;
    }

    fn bascule(&mut self, y: f32, actif: bool, action: Action) {
        let p = &self.v.p;
        let b = boite(PANNEAU - MARGE - 38.0, y, 38.0, 22.0);
        let fond = if actif { p.accent } else { p.creme.a(0.18) };
        self.t.aplat(b, 11.0, fond);
        let x = if actif { b.x + 27.0 } else { b.x + 11.0 };
        let c = if actif { p.encre } else { p.creme };
        self.t.point(x, b.y + 11.0, 8.0, c);
        if self.v.survol == Some(action) {
            self.t.contour(b, 11.0, p.creme.a(0.5));
        }
        self.zones.push(Zone { b, action });
    }

    fn note(&mut self, mot: &str) {
        let h = if self.t.largeur(mot, NORMAL) > LARGE {
            40.0
        } else {
            24.0
        };
        let b = boite(MARGE, self.y, LARGE, h);
        self.t.paragraphe(mot, b, NORMAL, self.v.p.sourd);
        self.y += h + 4.0;
    }

    fn signal(&mut self, x: f32, y: f32, n: usize, c: Couleur) {
        for i in 0..4 {
            let h = 4.0 + i as f32 * 3.0;
            let b = boite(x + i as f32 * 4.5, y + 13.0 - h, 3.0, h);
            let force = if i < n { 1.0 } else { 0.25 };
            self.t.aplat(b, 1.0, c.a(force));
        }
    }

    fn reseau(&mut self, i: usize, r: &Reseau) {
        let y = self.y;
        let action = (!r.actif).then_some(Action::Reseau(i));
        let c = self.v.p.creme;
        let note = if r.actif { "Connecté" } else { "" };
        self.ligne("", "", note, action, false, c);
        self.signal(MARGE, y + 11.0, barres(r.signal), c);
        let fin = if r.actif { 90.0 } else { 24.0 };
        let place = boite(MARGE + 28.0, y, LARGE - 28.0 - fin, 36.0);
        self.t.texte(&r.nom, place, LISTE, Cote::Gauche, c);
        if r.protege && !r.actif {
            let voile = if r.connu { 0.35 } else { 0.7 };
            let x = PANNEAU - MARGE - 15.0;
            self.t.icone(CADENAS, x, y + 10.5, 15.0, c.a(voile));
        }
    }

    fn champ(&mut self, s: &Saisie) {
        let p = &self.v.p;
        let b = boite(MARGE, self.y + 2.0, LARGE, 34.0);
        self.t.aplat(b, 9.0, p.creme.a(0.08));
        self.t.contour(b, 9.0, p.accent);
        let dedans = boite(b.x + 11.0, b.y, b.l - 22.0, b.h);
        if s.cle.is_empty() {
            let mot = "Mot de passe, puis Entrée";
            self.t.texte(mot, dedans, NORMAL, Cote::Gauche, p.sourd);
        }
        let n = s.cle.chars().count().min(30);
        for i in 0..n {
            let x = dedans.x + 4.0 + i as f32 * 8.5;
            self.t.point(x, b.y + 17.0, 2.6, p.creme);
        }
        let x = dedans.x + n as f32 * 8.5 - 1.0;
        self.t.aplat(boite(x, b.y + 9.0, 1.5, 16.0), 0.5, p.accent);
        self.y += 44.0;
    }

    fn appareil(&mut self, i: usize, a: &Appareil) {
        let note = match a.batterie {
            Some(n) => format!("{n} %"),
            None if a.connecte => "Connecté".into(),
            None => String::new(),
        };
        let action = Some(Action::Appareil(i));
        let c = if a.connecte {
            self.v.p.accent
        } else {
            self.v.p.creme
        };
        self.ligne(BLUETOOTH, &a.nom, &note, action, false, c);
    }

    fn souci(&mut self) {
        if !self.v.souci.is_empty() {
            self.y += 6.0;
            self.note(self.v.souci);
        }
    }

    fn choix(&mut self, l: &[(&str, Action, bool)], colonnes: usize) {
        let p = &self.v.p;
        let large = (LARGE - (colonnes as f32 - 1.0) * 6.0) / colonnes as f32;
        for (i, (nom, action, pris)) in l.iter().enumerate() {
            let x = MARGE + (i % colonnes) as f32 * (large + 6.0);
            let b = boite(x, self.y + (i / colonnes) as f32 * 36.0, large, 30.0);
            let vif = self.v.survol == Some(*action);
            let fond = match (pris, vif) {
                (true, _) => p.accent,
                (_, true) => p.creme.a(0.18),
                _ => p.creme.a(0.08),
            };
            self.t.aplat(b, 9.0, fond);
            let c = if *pris { p.encre } else { p.creme };
            self.t.texte(nom, b, FORT, Cote::Centre, c);
            self.zones.push(Zone { b, action: *action });
        }
        self.y += l.len().div_ceil(colonnes) as f32 * 36.0;
    }

    fn interrupteur(&mut self, nom: &str, actif: bool, action: Action) {
        let p = &self.v.p;
        let creme = p.creme;
        let y = self.y;
        self.ligne("", nom, "", Some(action), false, creme);
        let b = boite(PANNEAU - MARGE - 38.0, y + 7.0, 38.0, 22.0);
        self.t
            .aplat(b, 11.0, if actif { p.accent } else { creme.a(0.18) });
        let x = if actif { b.x + 27.0 } else { b.x + 11.0 };
        self.t
            .point(x, b.y + 11.0, 8.0, if actif { p.encre } else { creme });
    }

    fn jauge(&mut self, nom: &str, note: &str, part: f32) {
        let p = &self.v.p;
        let b = boite(MARGE, self.y, LARGE, 20.0);
        self.t.texte(nom, b, NORMAL, Cote::Gauche, p.creme);
        self.t.texte(note, b, CHIFFRE, Cote::Droite, p.sourd);
        let y = self.y + 24.0;
        self.t
            .aplat(boite(MARGE, y, LARGE, 7.0), 3.5, p.creme.a(0.13));
        let c = if part > 0.9 { p.rouge } else { p.accent };
        self.t
            .aplat(boite(MARGE, y, LARGE * part.clamp(0.03, 1.0), 7.0), 3.5, c);
        self.y += 42.0;
    }
}

pub fn panneau(t: &Toile, v: &Vue, quoi: Quoi, hauteur: f32) -> (Vec<Zone>, f32) {
    let p = &v.p;
    let fond = boite(0.0, 0.0, PANNEAU, hauteur);
    t.aplat(fond, 16.0, p.encre.a(0.965));
    t.contour(fond, 16.0, p.creme.a(0.1));
    let mut s = Pile {
        t,
        v,
        y: 14.0,
        zones: Vec::new(),
    };
    let e = v.etat;
    match quoi {
        Quoi::Son => {
            let (n, muet) = e.volume.unwrap_or_default();
            let mot = if muet {
                "Coupé".into()
            } else {
                format!("{:.0} %", n * 100.0)
            };
            s.titre("Son", &mot, GRAND);
            s.glisse(if muet { 0.0 } else { n }, Action::Volume);
            s.interrupteur("Couper le son", muet, Action::Couper);
            s.intertitre("Sortie");
            for (i, x) in e.sorties.iter().enumerate() {
                s.ligne(SON, &x.nom, "", Some(Action::Sortie(i)), x.active, p.creme);
            }
        }
        Quoi::Batterie => {
            let b = e.batterie.unwrap_or_default();
            s.titre("Batterie", &format!("{} %", b.pour_cent), GRAND);
            s.phrase(&etat_batterie(&b));
            if let Some(n) = e.luminosite {
                s.intertitre("Luminosité");
                s.glisse(f32::from(n) / 100.0, Action::Luminosite);
            }
            if let Some(n) = e.energie {
                s.intertitre("Énergie");
                for (i, nom) in ["Économie", "Équilibré", "Performance"].iter().enumerate() {
                    s.ligne("", nom, "", Some(Action::Energie(i)), i == n, p.creme);
                }
            }
            s.intertitre("Confort");
            s.interrupteur("Garder le PC éveillé", v.eveil, Action::Eveil);
        }
        Quoi::Systeme => {
            s.titre("État du PC", &format!("{:.0} %", e.charge() * 100.0), GRAND);
            let n = e.coeurs.len().max(1) as f32;
            let l = (LARGE - (n - 1.0) * 5.0) / n;
            for (i, c) in e.coeurs.iter().enumerate() {
                let x = MARGE + i as f32 * (l + 5.0);
                t.aplat(boite(x, s.y, l, 44.0), 3.0, p.creme.a(0.1));
                let h = (44.0 * c).max(3.0);
                let couleur = if *c >= 0.9 { p.rouge } else { p.accent };
                t.aplat(boite(x, s.y + 44.0 - h, l, h), 3.0, couleur);
            }
            s.y += 56.0;
            let b = boite(MARGE, s.y, LARGE, 52.0);
            t.aplat(b, 0.0, p.creme.a(0.05));
            courbe(t, b, &e.histoire, p.accent);
            s.y += 58.0;
            let place = boite(MARGE, s.y, LARGE, 20.0);
            t.texte("2 dernières minutes", place, NORMAL, Cote::Gauche, p.sourd);
            let mot = format!("↓ {}  ↑ {}", debit(e.debits.0), debit(e.debits.1));
            t.texte(&mot, place, CHIFFRE, Cote::Droite, p.creme);
            s.y += 18.0;
            s.intertitre("Mémoire et disques");
            let part = |a: u64, b: u64| a as f32 / b.max(1) as f32;
            let (a, b) = e.memoire;
            s.jauge(
                "Mémoire",
                &format!("{} sur {}", gigas(a), gigas(b)),
                part(a, b),
            );
            for (c, a, b) in &e.disques {
                s.jauge(
                    &format!("Disque {c}:"),
                    &format!("{} libres", gigas(b - a)),
                    part(*a, *b),
                );
            }
            s.y -= 8.0;
            s.intertitre("Programmes gourmands");
            for (nom, m) in &e.gourmands {
                s.ligne("", nom, &gigas(*m), None, false, p.creme);
            }
        }
        Quoi::Calendrier => {
            s.titre(&v.mois.titre(), "", GRAND);
            for (icone, x, n) in [(GAUCHE, 248.0, -1), (DROITE, 276.0, 1)] {
                let b = boite(x, 12.0, 28.0, 28.0);
                if v.survol == Some(Action::Mois(n)) {
                    t.aplat(b, 7.0, p.creme.a(0.1));
                }
                t.icone(icone, x + 6.0, 18.0, 16.0, p.creme);
                s.zones.push(Zone {
                    b,
                    action: Action::Mois(n),
                });
            }
            let l = LARGE / 7.0;
            for (i, j) in ["L", "M", "M", "J", "V", "S", "D"].iter().enumerate() {
                let b = boite(MARGE + i as f32 * l, s.y, l, 26.0);
                t.texte(j, b, NORMAL, Cote::Centre, p.sourd);
            }
            s.y += 30.0;
            let ici =
                (i32::from(v.heure.annee), u32::from(v.heure.mois)) == (v.mois.annee, v.mois.mois);
            let cases = v.mois.cases();
            for (i, (j, dedans)) in cases.iter().enumerate() {
                let b = boite(
                    MARGE + (i % 7) as f32 * l,
                    s.y + (i / 7) as f32 * 34.0,
                    l,
                    32.0,
                );
                let jour = ici && *dedans && *j == u32::from(v.heure.jour);
                if jour {
                    t.aplat(boite(b.x + 4.0, b.y, l - 8.0, 32.0), 9.0, p.accent);
                }
                let c = if jour {
                    p.encre
                } else if *dedans {
                    p.creme
                } else {
                    p.creme.a(0.42)
                };
                let st = style(Fonte::Mono, 13.0, if jour { 700 } else { 450 });
                t.texte(&j.to_string(), b, st, Cote::Centre, c);
            }
            s.y += (cases.len() / 7) as f32 * 34.0;
        }
        Quoi::Arret => {
            s.titre("Arrêt", "", GRAND);
            s.ligne(
                CADENAS,
                "Verrouiller",
                "",
                Some(Action::Verrouiller),
                false,
                p.creme,
            );
            s.ligne(
                LUNE,
                "Mettre en veille",
                "",
                Some(Action::Dormir),
                false,
                p.creme,
            );
            for (icone, nom, fin) in [
                (SORTIR, "Fermer la session", Fin::Deconnecter),
                (TOURNER, "Redémarrer", Fin::Redemarrer),
                (ARRET, "Éteindre", Fin::Eteindre),
            ] {
                let arme = v.arme == Some(fin);
                let (note, c) = if arme {
                    ("Clique encore", p.rouge)
                } else {
                    ("", p.creme)
                };
                s.ligne(icone, nom, note, Some(Action::Finir(fin)), false, c);
            }
            s.intertitre("Mon bureau");
            let a = Some(Action::Panneau(Quoi::Reglages));
            s.ligne(REGLAGES, "Réglages", "", a, false, p.creme);
        }
        Quoi::Wifi => {
            s.titre("Wi-Fi", "", GRAND);
            let o = v.ondes;
            if let Some(oui) = o.wifi {
                s.bascule(15.0, oui, Action::Radio(true));
            }
            for (i, r) in o.reseaux.iter().enumerate() {
                s.reseau(i, r);
                if let Some(x) = v.saisie.filter(|x| x.reseau.nom == r.nom) {
                    s.champ(x);
                }
            }
            if o.cache {
                s.note("Windows cache les réseaux tant que la localisation est coupée.");
            } else if o.wifi == Some(false) {
                s.note("Le Wi-Fi est éteint.");
            } else if o.reseaux.is_empty() {
                s.note("Recherche des réseaux…");
            }
            s.souci();
            if let Some(oui) = o.vpn {
                s.intertitre("VPN");
                s.interrupteur("Tailscale", oui, Action::Vpn);
            }
            let a = Some(Action::Windows(quoi));
            s.ligne("", "Autres réglages…", "", a, false, p.sourd);
        }
        Quoi::Bluetooth => {
            s.titre("Bluetooth", "", GRAND);
            let o = v.ondes;
            if let Some(oui) = o.bluetooth {
                s.bascule(15.0, oui, Action::Radio(false));
            }
            for (i, a) in o.appareils.iter().enumerate() {
                s.appareil(i, a);
            }
            match o.bluetooth {
                None => s.note("Recherche des appareils…"),
                Some(false) => s.note("Le Bluetooth est éteint."),
                Some(true) if o.appareils.is_empty() => s.note("Aucun appareil associé."),
                Some(true) => {}
            }
            s.souci();
            let a = Some(Action::Windows(quoi));
            s.ligne("", "Associer un appareil…", "", a, false, p.sourd);
        }
        Quoi::Reglages => {
            s.titre("Réglages", "", GRAND);
            let couleurs = [("Fond", "fond"), ("Arcade", "arcade"), ("Modèle", "modele")]
                .map(|(nom, c)| (nom, Action::Teinte(c), v.teinte == c));
            s.choix(&couleurs, 3);
            s.y += 4.0;
            for r in REGLES {
                s.interrupteur(r.nom(), v.regles.a(r), Action::Regle(r));
            }
            s.interrupteur("Ouvrir avec Windows", v.demarrage, Action::Demarrage);
            s.intertitre("Ciel");
            s.interrupteur(
                "Répond quand tu l’appelles",
                v.parole.micro(),
                Action::Ecouter,
            );
            s.interrupteur("Voix yandere", v.parole.yandere, Action::Timbre);
            s.intertitre("Mode");
            let mut l: Vec<_> = MODES
                .iter()
                .map(|&m| (m.nom(), Action::Mode(m), v.mode == m))
                .collect();
            l.push(("Combat", Action::Combat, v.combat.is_some()));
            s.choix(&l, 4);
        }
    }
    let y = s.y + 10.0;
    (s.zones, y)
}
