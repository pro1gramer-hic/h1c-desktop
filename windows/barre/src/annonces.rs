use crate::carte::equerres;
use crate::dock::Dock;
use crate::rendu::{Cote, Fonte, Style, Toile, boite, style};
use h1c_barre::bandeaux::{Bandeaux, SORTIE};
use h1c_barre::couleurs::Palette;
use h1c_barre::messages::couper;

pub const LARGEUR: f32 = 372.0;
pub const PAS: f32 = 90.0;
const CARTE: f32 = 80.0;
const APPLI: Style = style(Fonte::Mono, 11.5, 600);
const TITRE: Style = style(Fonte::Texte, 14.5, 650);
const TEXTE: Style = style(Fonte::Texte, 13.5, 400);
const LETTRE: Style = style(Fonte::Texte, 18.0, 650);

pub fn hauteur(n: usize) -> f32 {
    n as f32 * PAS
}

pub fn sous(y: f32, n: usize) -> Option<usize> {
    let i = (y / PAS) as usize;
    (i < n && y - i as f32 * PAS < CARTE).then_some(i)
}

pub fn adresse(cible: &str) -> &str {
    cible.trim_start_matches("FirefoxToast-")
}

pub fn dessiner(t: &Toile, p: &Palette, dock: &Dock, l: &Bandeaux) {
    for b in l.l.iter().rev() {
        let entree = 1.0 - (1.0 - b.arrive).powi(4);
        let sortie = (b.reste / SORTIE).clamp(0.0, 1.0);
        let sortie = sortie * sortie * (3.0 - 2.0 * sortie);
        let x = (1.0 - sortie) * 24.0;
        let y = b.place * PAS;
        let carte = boite(x, y, LARGEUR - x, CARTE);
        let vise = b.vise * b.vise * (3.0 - 2.0 * b.vise);
        t.calque(carte, 0.0, (b.arrive * 4.0).min(sortie), || {
            t.aplat(carte, 0.0, p.encre.vers(p.creme, 0.03 + 0.05 * vise));
            let retrait = 1.0 + 9.0 * (1.0 - entree);
            let cadre = boite(
                x + retrait,
                y + retrait,
                LARGEUR - 2.0 * retrait,
                CARTE - 2.0 * retrait,
            );
            let bras = 14.0 + 16.0 * vise + 90.0 * (1.0 - entree);
            equerres(t, cadre, bras.min(CARTE / 2.0), p.accent);
            let paru = ((b.arrive - 0.35) / 0.65).clamp(0.0, 1.0);
            let icone = boite(x + 20.0, y + 21.0, 38.0, 38.0);
            t.calque(carte, 0.0, paru, || {
                if let Some(image) = dock.image(adresse(&b.avis.cible)) {
                    t.image(image, icone);
                } else {
                    t.aplat(icone, 0.0, p.accent.a(0.18));
                    let lettre: String = b.avis.appli.chars().take(1).collect();
                    let lettre = lettre.to_uppercase();
                    t.texte(&lettre, icone, LETTRE, Cote::Centre, p.accent);
                }
                let (titre, suite) = couper(&b.avis.texte);
                let ligne = |haut: f32, h: f32| boite(x + 74.0, y + haut, LARGEUR - 94.0, h);
                let seul = titre.is_empty();
                let decale = if seul { 10.0 } else { 0.0 };
                let place = ligne(11.0 + decale, 17.0);
                t.texte(&b.avis.appli, place, APPLI, Cote::Gauche, p.accent);
                if !seul {
                    t.texte(titre, ligne(28.0, 21.0), TITRE, Cote::Gauche, p.creme);
                }
                let place = ligne(50.0 - decale, 20.0);
                t.texte(suite, place, TEXTE, Cote::Gauche, p.creme.a(0.82));
            });
        });
    }
}
