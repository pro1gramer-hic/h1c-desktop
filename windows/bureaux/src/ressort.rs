use crate::grille::Point;

const RAIDEUR: f64 = 15.0;
const SUIVI: f64 = 65.0;

#[derive(Clone, Copy)]
pub struct Ressort {
    ecart: Point,
    vitesse: Point,
    fin: Point,
}

impl Ressort {
    pub fn new(depart: Point, fin: Point, vitesse: Point) -> Self {
        let ecart = Point {
            x: depart.x - fin.x,
            y: depart.y - fin.y,
        };
        Ressort {
            ecart,
            vitesse: Point {
                x: retenue(ecart.x, vitesse.x),
                y: retenue(ecart.y, vitesse.y),
            },
            fin,
        }
    }

    pub fn a(&self, t: f64) -> Point {
        let axe = |d: f64, v: f64| (d + (v + RAIDEUR * d) * t) * (-RAIDEUR * t).exp();
        Point {
            x: self.fin.x + axe(self.ecart.x, self.vitesse.x),
            y: self.fin.y + axe(self.ecart.y, self.vitesse.y),
        }
    }

    pub fn arrive(&self, t: f64) -> bool {
        let p = self.a(t);
        (p.x - self.fin.x).hypot(p.y - self.fin.y) < 0.6
    }
}

fn retenue(ecart: f64, vitesse: f64) -> f64 {
    let max = RAIDEUR * ecart.abs();
    vitesse.clamp(-max, max)
}

pub fn suivre(ici: Point, la: Point, dt: f64) -> Point {
    let k = 1.0 - (-SUIVI * dt).exp();
    Point {
        x: ici.x + (la.x - ici.x) * k,
        y: ici.y + (la.y - ici.y) * k,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f64, y: f64) -> Point {
        Point { x, y }
    }

    #[test]
    fn part_de_la_main_et_finit_sur_le_bureau() {
        let r = Ressort::new(p(500.0, -40.0), p(1406.0, 0.0), p(900.0, 0.0));
        assert_eq!(r.a(0.0), p(500.0, -40.0));
        assert!(!r.arrive(0.1) && r.arrive(0.8));
    }

    #[test]
    fn garde_l_elan() {
        let r = Ressort::new(p(0.0, 0.0), p(1000.0, 0.0), p(2000.0, 0.0));
        assert!((r.a(0.0001).x / 0.0001 - 2000.0).abs() < 50.0);
    }

    #[test]
    fn ne_depasse_jamais_le_bureau() {
        for v in [-9000.0, 0.0, 9000.0] {
            let r = Ressort::new(p(0.0, 0.0), p(1000.0, 0.0), p(v, 0.0));
            assert!((0..200).all(|i| r.a(f64::from(i) * 0.005).x <= 1000.001));
        }
    }

    #[test]
    fn suivre_rattrape_la_main_sans_la_depasser() {
        let mut ici = p(0.0, 0.0);
        for _ in 0..6 {
            ici = suivre(ici, p(100.0, 100.0), 1.0 / 60.0);
        }
        assert!(ici.x > 99.0 && ici.x <= 100.0);
    }
}
