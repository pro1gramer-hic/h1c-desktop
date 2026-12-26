use crate::grille::Grille;

const FORCE: i32 = 260;
const DUREE: u32 = 170;
const OUBLI: u32 = 140;
const REPOS: u32 = 600;
const COIN: i32 = 90;

#[derive(Default)]
pub struct Bords {
    force: (i32, i32),
    debut: u32,
    dernier: u32,
    libre_a: u32,
}

impl Bords {
    pub fn pousser(&mut self, g: &Grille, x: i32, y: i32, temps: u32) -> Option<(i32, i32)> {
        let (droite, bas) = (g.x + g.largeur - 1, g.y + g.hauteur - 1);
        let dehors = (x - x.clamp(g.x, droite), y - y.clamp(g.y, bas));
        if temps < self.libre_a {
            return None;
        }
        if temps.wrapping_sub(self.dernier) > OUBLI {
            self.force = (0, 0);
        }
        if dehors == (0, 0) {
            return None;
        }
        if self.force == (0, 0) {
            self.debut = temps;
        }
        self.dernier = temps;
        self.force = (cumul(self.force.0, dehors.0), cumul(self.force.1, dehors.1));
        let (fx, fy) = self.force;
        if fx.abs().max(fy.abs()) < FORCE || temps.wrapping_sub(self.debut) < DUREE {
            return None;
        }
        self.force = (0, 0);
        self.libre_a = temps + REPOS;
        let pres =
            |v: i32, min: i32, max: i32| i32::from(v > max - COIN) - i32::from(v < min + COIN);
        Some(if fx.abs() >= fy.abs() {
            (fx.signum(), pres(y, g.y, bas))
        } else {
            (pres(x, g.x, droite), fy.signum())
        })
    }
}

fn cumul(avant: i32, ajout: i32) -> i32 {
    if avant * ajout < 0 {
        ajout
    } else {
        avant + ajout
    }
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

    fn pousser(b: &mut Bords, x: i32, y: i32, debut: u32, fois: u32) -> Option<(i32, i32)> {
        (0..fois).find_map(|i| b.pousser(&G, x, y, debut + i * 10))
    }

    #[test]
    fn les_quatre_bords_et_les_quatre_coins() {
        for (x, y, but) in [
            (1385, 400, (1, 0)),
            (-20, 400, (-1, 0)),
            (600, -20, (0, -1)),
            (600, 787, (0, 1)),
            (1385, 10, (1, -1)),
            (-20, 760, (-1, 1)),
            (5, -20, (-1, -1)),
            (1360, 787, (1, 1)),
        ] {
            assert_eq!(pousser(&mut Bords::default(), x, y, 1000, 40), Some(but));
        }
    }

    #[test]
    fn un_choc_bref_ne_change_rien() {
        assert_eq!(pousser(&mut Bords::default(), 1600, 400, 1000, 10), None);
    }

    #[test]
    fn effleurer_le_bord_ne_change_rien() {
        assert_eq!(pousser(&mut Bords::default(), 1367, 400, 1000, 60), None);
    }

    #[test]
    fn des_chocs_separes_ne_s_ajoutent_pas() {
        let mut b = Bords::default();
        for i in 0..10 {
            assert_eq!(pousser(&mut b, 1400, 400, 1000 + i * 1000, 5), None);
        }
    }

    #[test]
    fn un_seul_bureau_par_poussee() {
        let mut b = Bords::default();
        assert!(pousser(&mut b, 1385, 400, 1000, 40).is_some());
        assert_eq!(pousser(&mut b, 1385, 400, 1200, 30), None);
    }
}
