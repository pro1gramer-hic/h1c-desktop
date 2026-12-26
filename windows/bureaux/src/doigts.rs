const DOIGTS: usize = 3;
const COURSE_X: f64 = 0.45;
const COURSE_Y: f64 = 0.60;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    pub id: u32,
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Geste {
    Debut,
    Bouge(f64, f64),
    Fin,
}

#[derive(Default)]
pub struct Trame {
    attendus: usize,
    lus: usize,
    poses: Vec<Contact>,
}

impl Trame {
    pub fn rapport(&mut self, annonces: usize, lus: &[(Contact, bool)]) -> Option<Vec<Contact>> {
        if annonces > 0 {
            *self = Trame {
                attendus: annonces,
                ..Trame::default()
            };
        }
        if self.attendus == 0 {
            return None;
        }
        let reste = self.attendus - self.lus;
        for (c, pose) in lus.iter().take(reste) {
            self.lus += 1;
            if *pose {
                self.poses.push(*c);
            }
        }
        if self.lus < self.attendus {
            return None;
        }
        self.attendus = 0;
        self.lus = 0;
        Some(std::mem::take(&mut self.poses))
    }
}

#[derive(Default)]
pub struct Suivi {
    avant: Vec<Contact>,
    total: Option<(f64, f64)>,
}

impl Suivi {
    pub fn trame(&mut self, poses: Vec<Contact>) -> Option<Geste> {
        if poses.len() != DOIGTS {
            self.avant.clear();
            return self.total.take().map(|_| Geste::Fin);
        }
        let avant = std::mem::replace(&mut self.avant, poses);
        let Some((x, y)) = self.total else {
            self.total = Some((0.0, 0.0));
            return Some(Geste::Debut);
        };
        let ecarts: Vec<(f64, f64)> = self
            .avant
            .iter()
            .filter_map(|c| {
                avant
                    .iter()
                    .find(|a| a.id == c.id)
                    .map(|a| (c.x - a.x, c.y - a.y))
            })
            .collect();
        let n = ecarts.len().max(1) as f64;
        let dx = ecarts.iter().map(|e| e.0).sum::<f64>() / n / COURSE_X;
        let dy = ecarts.iter().map(|e| e.1).sum::<f64>() / n / COURSE_Y;
        self.total = Some((x + dx, y + dy));
        Some(Geste::Bouge(x + dx, y + dy))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn main_en(x: f64, y: f64, n: u32) -> Vec<Contact> {
        (0..n)
            .map(|id| Contact {
                id,
                x: x + f64::from(id) * 0.1,
                y,
            })
            .collect()
    }

    #[test]
    fn trois_doigts_suivent_la_main_en_diagonale() {
        let mut s = Suivi::default();
        assert_eq!(s.trame(main_en(0.5, 0.5, 3)), Some(Geste::Debut));
        let Some(Geste::Bouge(x, y)) = s.trame(main_en(0.5 - 0.45, 0.5 - 0.30, 3)) else {
            panic!()
        };
        assert!((x + 1.0).abs() < 1e-9 && (y + 0.5).abs() < 1e-9);
        assert_eq!(s.trame(main_en(0.05, 0.2, 2)), Some(Geste::Fin));
        assert_eq!(s.trame(main_en(0.05, 0.2, 1)), None);
    }

    #[test]
    fn un_deux_ou_quatre_doigts_ne_font_rien() {
        for n in [0, 1, 2, 4, 5] {
            let mut s = Suivi::default();
            assert_eq!(s.trame(main_en(0.2, 0.2, n)), None);
            assert_eq!(s.trame(main_en(0.8, 0.8, n)), None);
        }
    }

    #[test]
    fn une_trame_peut_arriver_en_plusieurs_rapports() {
        let mut t = Trame::default();
        let c = main_en(0.1, 0.1, 3);
        assert_eq!(t.rapport(3, &[(c[0], true)]), None);
        assert_eq!(t.rapport(0, &[(c[1], true)]), None);
        assert_eq!(t.rapport(0, &[(c[2], true)]), Some(c));
        assert_eq!(t.rapport(0, &[]), None);
    }

    #[test]
    fn un_doigt_leve_ne_compte_pas() {
        let mut t = Trame::default();
        let c = main_en(0.1, 0.1, 3);
        let lus = [(c[0], true), (c[1], true), (c[2], false), (c[0], true)];
        assert_eq!(t.rapport(3, &lus), Some(c[..2].to_vec()));
    }
}
