use crate::carte::{equerres, fond_flou};
use crate::musique::Morceau;
use crate::rendu::{Boite, Cote, Fonte, Image, Style, Toile, boite, style};
use crate::vues::{AVANCER, JOUER, PAUSE, RECULER};
use h1c_barre::couleurs::Palette;

pub const LARGEUR: f32 = 360.0;
pub const HAUTEUR: f32 = 92.0;
const PAS: f32 = 25.0;
const MILIEU: f32 = HAUTEUR / 2.0;
const VERS: Style = style(Fonte::Musique, 15.5, 400);
const PHRASE: Style = style(Fonte::Texte, 14.0, 500);
const TITRE: Style = style(Fonte::Mono, 10.5, 600);
const SIGNE: Style = style(Fonte::Texte, 14.0, 500);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Geste {
    Avant,
    Pause,
    Apres,
    Tard,
    Tot,
    Fermer,
}

const BOUTONS: [Geste; 6] = [
    Geste::Avant,
    Geste::Pause,
    Geste::Apres,
    Geste::Tard,
    Geste::Tot,
    Geste::Fermer,
];
const BANDE: f32 = 23.0 * BOUTONS.len() as f32 + 9.0;

fn bouton(i: usize) -> Boite {
    boite(LARGEUR - BANDE + i as f32 * 23.0, 7.0, 22.0, 20.0)
}

pub fn sous(x: f32, y: f32) -> Option<Geste> {
    (0..BOUTONS.len())
        .find(|&i| bouton(i).contient(x, y))
        .map(|i| BOUTONS[i])
}

pub struct Pose {
    pub entree: f32,
    pub passage: f32,
    pub vise: f32,
    pub survol: Option<Geste>,
}

pub fn dessiner(t: &Toile, p: &Palette, m: &Morceau, flou: Option<&Image>, pose: &Pose) {
    let b = boite(0.0, 0.0, LARGEUR, HAUTEUR);
    t.calque(b, 0.0, pose.entree, || {
        t.aplat(b, 0.0, p.encre);
        if let Some(i) = flou {
            fond_flou(t, i, b, p.encre, 0.66);
        }
        let retrait = 1.0 + 12.0 * (1.0 - pose.entree);
        let cadre = boite(
            retrait,
            retrait,
            LARGEUR - 2.0 * retrait,
            HAUTEUR - 2.0 * retrait,
        );
        equerres(t, cadre, 12.0 + 14.0 * pose.vise, p.accent);
        let zone = boite(0.0, 6.0, LARGEUR, HAUTEUR - 12.0);
        t.calque(zone, 0.0, 1.0, || {
            if m.paroles.is_empty() {
                let place = |y: f32| boite(20.0, y, LARGEUR - 40.0, 24.0);
                t.texte(&m.titre, place(MILIEU - 24.0), VERS, Cote::Centre, p.creme);
                t.texte(&m.artiste, place(MILIEU), TITRE, Cote::Centre, p.sourd);
            }
            let ici = m.ligne().map_or(-1.0, |i| i as f32) - 1.0 + pose.passage;
            let premier = (ici - 1.0).floor().max(0.0) as usize;
            for (i, (_, mot)) in m.paroles.iter().enumerate().skip(premier).take(4) {
                let loin = i as f32 - ici;
                let force = (1.0 - loin.abs() * 0.62).clamp(0.0, 1.0);
                let vers = boite(20.0, MILIEU - 12.0 + loin * PAS, LARGEUR - 40.0, 24.0);
                let mot = if mot.is_empty() { "♪" } else { mot };
                t.texte(mot, vers, VERS, Cote::Centre, p.creme.a(force));
            }
        });
        if pose.vise > 0.0 {
            t.aplat(
                boite(3.0, 3.0, LARGEUR - 6.0, 27.0),
                0.0,
                p.encre.a(0.92 * pose.vise),
            );
            let decale = (m.decalage * 10.0).round() / 10.0;
            let titre = if decale == 0.0 {
                m.titre.clone()
            } else {
                format!("{} ({decale:+.1} s)", m.titre).replace('.', ",")
            };
            let place = boite(16.0, 8.0, LARGEUR - BANDE - 26.0, 18.0);
            t.texte(&titre, place, TITRE, Cote::Gauche, p.accent.a(pose.vise));
            for (i, g) in BOUTONS.iter().enumerate() {
                let b = bouton(i);
                if pose.survol == Some(*g) {
                    t.aplat(b, 0.0, p.creme.a(0.16));
                }
                let c = p.creme.a(pose.vise);
                let dessin = |i| t.icone(i, b.x + 4.0, b.y + 3.0, 14.0, c);
                let signe = |m| t.texte(m, b, SIGNE, Cote::Centre, c);
                match g {
                    Geste::Avant => dessin(RECULER),
                    Geste::Pause => dessin(if m.joue { PAUSE } else { JOUER }),
                    Geste::Apres => dessin(AVANCER),
                    Geste::Tard => signe("−"),
                    Geste::Tot => signe("+"),
                    Geste::Fermer => signe("×"),
                }
            }
            if m.duree > 0.0 {
                let k = (m.position() / m.duree).clamp(0.0, 1.0) as f32;
                let l = (LARGEUR - 32.0) * k;
                t.aplat(
                    boite(16.0, HAUTEUR - 8.0, l, 2.0),
                    0.0,
                    p.accent.a(pose.vise),
                );
            }
        }
    });
}

pub fn traduire(t: &Toile, p: &Palette, (entendu, traduit): (&str, &str), pose: &Pose) {
    let b = boite(0.0, 0.0, LARGEUR, HAUTEUR);
    t.calque(b, 0.0, pose.entree, || {
        t.aplat(b, 0.0, p.encre.a(0.94));
        let cadre = boite(1.0, 1.0, LARGEUR - 2.0, HAUTEUR - 2.0);
        equerres(t, cadre, 12.0 + 14.0 * pose.vise, p.accent);
        let place = boite(16.0, 8.0, LARGEUR - 48.0, 14.0);
        t.texte(entendu, place, TITRE, Cote::Gauche, p.sourd);
        let place = boite(16.0, 27.0, LARGEUR - 32.0, 58.0);
        t.paragraphe(traduit, place, PHRASE, p.creme);
        let fermer = bouton(BOUTONS.len() - 1);
        if pose.survol == Some(Geste::Fermer) {
            t.aplat(fermer, 0.0, p.creme.a(0.16));
        }
        t.texte("×", fermer, SIGNE, Cote::Centre, p.creme.a(pose.vise));
    });
}
