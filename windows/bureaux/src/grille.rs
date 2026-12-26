pub const COTE: i32 = 3;
pub const MARGE: i32 = 40;
const SEUIL: f64 = 0.16;
const ELAN: f64 = 700.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Case {
    pub col: i32,
    pub lig: i32,
}

impl Case {
    pub const CENTRE: Case = Case { col: 1, lig: 1 };

    pub fn numero(self) -> i32 {
        self.lig * COTE + self.col + 1
    }

    pub fn depuis_numero(n: i32) -> Option<Case> {
        (1..=COTE * COTE).contains(&n).then(|| Case {
            col: (n - 1) % COTE,
            lig: (n - 1) / COTE,
        })
    }

    pub fn voisine(self, dc: i32, dl: i32) -> Case {
        Case {
            col: (self.col + dc.signum()).clamp(0, COTE - 1),
            lig: (self.lig + dl.signum()).clamp(0, COTE - 1),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Grille {
    pub x: i32,
    pub y: i32,
    pub largeur: i32,
    pub hauteur: i32,
}

impl Grille {
    pub fn pas(&self) -> (f64, f64) {
        (
            f64::from(self.largeur + MARGE),
            f64::from(self.hauteur + MARGE),
        )
    }

    pub fn camera(&self, case: Case) -> Point {
        let (px, py) = self.pas();
        Point {
            x: f64::from(case.col) * px,
            y: f64::from(case.lig) * py,
        }
    }

    pub fn case_de(&self, x: i32, y: i32, camera: Point) -> Option<Case> {
        let (px, py) = self.pas();
        let demi = f64::from(MARGE) / 2.0;
        let col = ((f64::from(x - self.x) + camera.x + demi) / px).floor() as i32;
        let lig = ((f64::from(y - self.y) + camera.y + demi) / py).floor() as i32;
        ((0..COTE).contains(&col) && (0..COTE).contains(&lig)).then_some(Case { col, lig })
    }

    pub fn glisser(&self, depart: Case, dx: f64, dy: f64) -> Point {
        let (px, py) = self.pas();
        let base = self.camera(depart);
        Point {
            x: borner(base.x - dx.clamp(-px, px), px),
            y: borner(base.y - dy.clamp(-py, py), py),
        }
    }

    pub fn arrivee(&self, depart: Case, d: Point, vitesse: Point) -> Case {
        let (px, py) = self.pas();
        depart.voisine(sens(-d.x, -vitesse.x, px), sens(-d.y, -vitesse.y, py))
    }

    pub fn ramener(&self, x: i32, y: i32) -> (i32, i32) {
        let (px, py) = (self.largeur + MARGE, self.hauteur + MARGE);
        let demi = MARGE / 2;
        (
            (x - self.x + demi).div_euclid(px) * px,
            (y - self.y + demi).div_euclid(py) * py,
        )
    }
}

fn sens(d: f64, v: f64, pas: f64) -> i32 {
    if d.abs() > pas * SEUIL || (v.abs() > ELAN && d * v > 0.0 && d.abs() > 24.0) {
        d.signum() as i32
    } else {
        0
    }
}

fn borner(v: f64, pas: f64) -> f64 {
    let fin = pas * f64::from(COTE - 1);
    if v < 0.0 {
        -elastique(-v, pas)
    } else if v > fin {
        fin + elastique(v - fin, pas)
    } else {
        v
    }
}

fn elastique(d: f64, pas: f64) -> f64 {
    let max = pas * 0.12;
    max * (1.0 - 1.0 / (d / max * 0.55 + 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    const G: Grille = Grille {
        x: 0,
        y: 0,
        largeur: 1366,
        hauteur: 768,
    };
    const NUL: Point = Point { x: 0.0, y: 0.0 };

    fn d(x: f64, y: f64) -> Point {
        Point { x, y }
    }

    #[test]
    fn les_huit_directions_menent_aux_voisines() {
        for (dx, dy) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ] {
            let tire = d(f64::from(-dx) * 400.0, f64::from(-dy) * 300.0);
            assert_eq!(
                G.arrivee(Case::CENTRE, tire, NUL),
                Case {
                    col: 1 + dx,
                    lig: 1 + dy
                }
            );
        }
    }

    #[test]
    fn un_petit_geste_revient_a_sa_place() {
        assert_eq!(G.arrivee(Case::CENTRE, d(-90.0, 60.0), NUL), Case::CENTRE);
    }

    #[test]
    fn un_geste_court_mais_vif_suffit() {
        assert_eq!(
            G.arrivee(Case::CENTRE, d(-60.0, 0.0), d(-1500.0, 0.0)),
            Case { col: 2, lig: 1 }
        );
        assert_eq!(
            G.arrivee(Case::CENTRE, d(-60.0, 0.0), d(1500.0, 0.0)),
            Case::CENTRE
        );
    }

    #[test]
    fn on_reste_dans_la_grille() {
        let coin = Case { col: 0, lig: 0 };
        assert_eq!(G.arrivee(coin, d(900.0, 700.0), NUL), coin);
        let c = G.glisser(coin, 5000.0, 5000.0);
        assert!(c.x < 0.0 && c.x > -200.0 && c.y < 0.0 && c.y > -120.0);
    }

    #[test]
    fn la_camera_suit_la_main() {
        let base = G.camera(Case::CENTRE);
        assert_eq!(
            G.glisser(Case::CENTRE, 100.0, -50.0),
            d(base.x - 100.0, base.y + 50.0)
        );
    }

    #[test]
    fn une_fenetre_connait_sa_case() {
        let cam = G.camera(Case::CENTRE);
        assert_eq!(G.case_de(600, 300, cam), Some(Case::CENTRE));
        assert_eq!(
            G.case_de(600 + 1406, 300 - 808, cam),
            Some(Case { col: 2, lig: 0 })
        );
        assert_eq!(G.case_de(9000, 300, cam), None);
    }

    #[test]
    fn ramener_remet_une_fenetre_a_l_ecran() {
        for (x, y) in [
            (600, 300),
            (600 - 1406, 300),
            (600 + 2812, 300 - 808),
            (5, 760),
        ] {
            let (rx, ry) = G.ramener(x, y);
            assert!((-20..1386).contains(&(x - rx)) && (-20..788).contains(&(y - ry)));
        }
    }

    #[test]
    fn les_numeros_vont_de_un_a_neuf() {
        for n in 1..=9 {
            assert_eq!(Case::depuis_numero(n).unwrap().numero(), n);
        }
        assert_eq!(Case::depuis_numero(0), None);
        assert_eq!(Case::depuis_numero(10), None);
    }
}
