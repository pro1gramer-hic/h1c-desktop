use crate::grille::{COTE, Grille, Point};

pub const LARGEUR: i32 = 204;
pub const HAUTEUR: i32 = 126;
const BORD: f64 = 12.0;
const ECART: f64 = 6.0;
const ENCRE: [u8; 3] = [0x15, 0x12, 0x1b];
const CREME: [u8; 3] = [0xff, 0xf8, 0xef];
const ABRICOT: [u8; 3] = [0xf0, 0xb9, 0x8d];

#[derive(Clone, Copy)]
pub struct Zone {
    pub x: f64,
    pub y: f64,
    pub l: f64,
    pub h: f64,
}

pub struct Image {
    pub pixels: Vec<u8>,
}

impl Image {
    fn peindre(&mut self, z: Zone, rayon: f64, epaisseur: Option<f64>, c: [u8; 3], alpha: f64) {
        let (x0, x1) = (
            (z.x - 1.0).max(0.0) as i32,
            ((z.x + z.l + 1.0) as i32).min(LARGEUR - 1),
        );
        let (y0, y1) = (
            (z.y - 1.0).max(0.0) as i32,
            ((z.y + z.h + 1.0) as i32).min(HAUTEUR - 1),
        );
        for y in y0..=y1 {
            for x in x0..=x1 {
                let d = distance(f64::from(x) + 0.5, f64::from(y) + 0.5, z, rayon);
                let mut couvert = (0.5 - d).clamp(0.0, 1.0);
                if let Some(e) = epaisseur {
                    couvert = couvert.min((d + e + 0.5).clamp(0.0, 1.0));
                }
                let a = couvert * alpha;
                if a > 0.0 {
                    let i = ((y * LARGEUR + x) * 4) as usize;
                    for (k, v) in [c[2], c[1], c[0], 255].into_iter().enumerate() {
                        let fond = f64::from(self.pixels[i + k]);
                        self.pixels[i + k] = (f64::from(v) * a + fond * (1.0 - a)).round() as u8;
                    }
                }
            }
        }
    }
}

fn distance(x: f64, y: f64, z: Zone, r: f64) -> f64 {
    let qx = (x - z.x - z.l / 2.0).abs() - z.l / 2.0 + r;
    let qy = (y - z.y - z.h / 2.0).abs() - z.h / 2.0 + r;
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r
}

fn case(col: f64, lig: f64) -> Zone {
    let n = f64::from(COTE);
    let l = (f64::from(LARGEUR) - 2.0 * BORD - (n - 1.0) * ECART) / n;
    let h = (f64::from(HAUTEUR) - 2.0 * BORD - (n - 1.0) * ECART) / n;
    Zone {
        x: BORD + col * (l + ECART),
        y: BORD + lig * (h + ECART),
        l,
        h,
    }
}

pub fn dessiner(g: &Grille, camera: Point, fenetres: &[Zone]) -> Image {
    let mut image = Image {
        pixels: vec![0; (LARGEUR * HAUTEUR * 4) as usize],
    };
    let tout = Zone {
        x: 0.0,
        y: 0.0,
        l: f64::from(LARGEUR),
        h: f64::from(HAUTEUR),
    };
    image.peindre(tout, 16.0, None, ENCRE, 0.92);
    for lig in 0..COTE {
        for col in 0..COTE {
            image.peindre(case(f64::from(col), f64::from(lig)), 5.0, None, CREME, 0.10);
        }
    }
    let (px, py) = g.pas();
    for f in fenetres {
        let (col, lig) = (
            ((f.x + f.l / 2.0) / px).floor(),
            ((f.y + f.h / 2.0) / py).floor(),
        );
        if !(0.0..f64::from(COTE)).contains(&col) || !(0.0..f64::from(COTE)).contains(&lig) {
            continue;
        }
        let c = case(col, lig);
        let (kx, ky) = (c.l / f64::from(g.largeur), c.h / f64::from(g.hauteur));
        let x = (c.x + (f.x - col * px) * kx).clamp(c.x + 2.0, c.x + c.l - 8.0);
        let y = (c.y + (f.y - lig * py) * ky).clamp(c.y + 2.0, c.y + c.h - 6.0);
        let l = (f.l * kx).min(c.x + c.l - 2.0 - x).max(6.0);
        let h = (f.h * ky).min(c.y + c.h - 2.0 - y).max(4.0);
        image.peindre(Zone { x, y, l, h }, 2.5, None, CREME, 0.42);
    }
    let vue = case(camera.x / px, camera.y / py);
    image.peindre(vue, 5.0, Some(2.0), ABRICOT, 1.0);
    image
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grille::Case;

    const G: Grille = Grille {
        x: 0,
        y: 0,
        largeur: 1366,
        hauteur: 768,
    };

    fn pixel(i: &Image, x: f64, y: f64) -> [u8; 4] {
        let k = ((y as i32 * LARGEUR + x as i32) * 4) as usize;
        i.pixels[k..k + 4].try_into().unwrap()
    }

    #[test]
    fn le_cadre_marque_le_bureau_actuel() {
        for n in 1..=9 {
            let c = Case::depuis_numero(n).unwrap();
            let i = dessiner(&G, G.camera(c), &[]);
            let z = case(f64::from(c.col), f64::from(c.lig));
            assert_eq!(
                pixel(&i, z.x + z.l / 2.0, z.y + 0.5),
                [0x8d, 0xb9, 0xf0, 255]
            );
        }
    }

    #[test]
    fn une_fenetre_apparait_dans_sa_case() {
        let vide = dessiner(&G, G.camera(Case::CENTRE), &[]);
        let f = Zone {
            x: 0.0,
            y: 0.0,
            l: 1366.0,
            h: 768.0,
        };
        let pleine = dessiner(&G, G.camera(Case::CENTRE), &[f]);
        let (a, b) = (case(0.0, 0.0), case(2.0, 2.0));
        let milieu = |i: &Image, z: Zone| pixel(i, z.x + z.l / 2.0, z.y + z.h / 2.0);
        assert_ne!(milieu(&vide, a), milieu(&pleine, a));
        assert_eq!(milieu(&vide, b), milieu(&pleine, b));
    }

    #[test]
    fn les_coins_sont_transparents() {
        let i = dessiner(&G, G.camera(Case::CENTRE), &[]);
        assert_eq!(pixel(&i, 0.0, 0.0), [0; 4]);
    }
}
