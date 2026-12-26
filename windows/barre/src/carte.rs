use crate::rendu::{Boite, Cote, Fonte, Image, Style, Toile, boite, style};
use h1c_barre::couleurs::{Couleur, Palette};
use h1c_barre::reperage::Pose;

pub const LARGEUR: f32 = 360.0;
pub const HAUTEUR: f32 = 112.0;
const ETAT: Style = style(Fonte::Mono, 11.5, 600);
const TITRE: Style = style(Fonte::Musique, 20.0, 400);
const ARTISTE: Style = style(Fonte::Texte, 13.0, 450);

pub struct Carte {
    pub titre: String,
    pub artiste: String,
    pub image: Option<Image>,
    pub flou: Option<Image>,
}

pub fn fond_flou(t: &Toile, i: &Image, b: Boite, encre: Couleur, voile: f32) {
    t.image(i, boite(b.x, b.y + (b.h - b.l) / 2.0, b.l, b.l));
    t.aplat(b, 0.0, encre.a(voile));
}

pub fn equerres(t: &Toile, b: Boite, bras: f32, c: Couleur) {
    let (x1, y1) = (b.x + b.l, b.y + b.h);
    for (x, y, dx, dy) in [
        (b.x, b.y, bras, bras),
        (x1, b.y, -bras, bras),
        (b.x, y1, bras, -bras),
        (x1, y1, -bras, -bras),
    ] {
        t.rayon((x - dx.signum() * 1.25, y), (x + dx, y), 2.5, c);
        t.rayon((x, y), (x, y + dy), 2.5, c);
    }
}

impl Carte {
    pub fn dessiner(&self, t: &Toile, p: &Palette, pose: Pose) {
        let haut = (pose.descente - 1.0) * (HAUTEUR + 4.0);
        let b = boite(0.0, haut, LARGEUR, HAUTEUR);
        t.calque(b, 0.0, 1.0, || {
            t.aplat(b, 0.0, p.encre);
            if let Some(i) = &self.flou {
                fond_flou(t, i, b, p.encre, 0.6);
            }
        });
        let c = boite(18.0, haut + 18.0, 76.0, 76.0);
        t.calque(c, 0.0, 1.0, || {
            t.aplat(c, 0.0, p.accent.a(0.25));
            if let Some(i) = &self.image {
                t.image(i, c);
            }
        });
        let s = pose.serrage;
        let entre = |a: f32, b: f32| a + (b - a) * s;
        let cible = boite(
            entre(8.0, c.x - 5.0),
            haut + entre(8.0, 13.0),
            entre(LARGEUR - 16.0, c.l + 10.0),
            entre(HAUTEUR - 16.0, c.h + 10.0),
        );
        equerres(t, cible, entre(26.0, 15.0), p.accent);
        let (x, l) = (c.x + c.l + 20.0, LARGEUR - c.x - c.l - 34.0);
        let etat = if pose.texte > 0.0 {
            "MORCEAU VERROUILLÉ"
        } else {
            "REPÉRAGE…"
        };
        let place = boite(x, haut + 20.0, l, 18.0);
        t.texte(etat, place, ETAT, Cote::Gauche, p.accent);
        let place = boite(x, haut + 41.0, l, 28.0);
        t.texte(
            &self.titre,
            place,
            TITRE,
            Cote::Gauche,
            p.creme.a(pose.texte),
        );
        let place = boite(x, haut + 71.0, l, 20.0);
        t.texte(
            &self.artiste,
            place,
            ARTISTE,
            Cote::Gauche,
            p.creme.a(0.75 * pose.texte),
        );
    }
}
