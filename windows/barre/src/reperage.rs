pub const DESCENTE: f32 = 0.26;
pub const SERRAGE: f32 = 0.42;
const TEXTE: f32 = 0.3;
const PAUSE: f32 = 3.2;
const REMONTEE: f32 = 0.28;
const TENUE: f32 = 2.0;
const PATIENCE: f32 = 5.0;

#[derive(Default)]
pub struct Reperage {
    cle: String,
    depuis: f32,
    montre: bool,
}

impl Reperage {
    pub fn suivre(&mut self, cle: Option<&str>, t: f32, image: bool) -> bool {
        let Some(cle) = cle else {
            *self = Reperage::default();
            return false;
        };
        if cle != self.cle {
            *self = Reperage {
                cle: cle.into(),
                depuis: t,
                montre: false,
            };
        }
        let tenu = t - self.depuis;
        let pret = !self.montre && tenu >= if image { TENUE } else { PATIENCE };
        self.montre |= pret;
        pret
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub descente: f32,
    pub serrage: f32,
    pub texte: f32,
    pub bouge: bool,
}

pub fn pose(age: f32) -> Option<Pose> {
    let part = |debut: f32, duree: f32| ((age - debut) / duree).clamp(0.0, 1.0);
    let depart = DESCENTE + SERRAGE + TEXTE + PAUSE;
    if age >= depart + REMONTEE {
        return None;
    }
    let sortie = part(depart, REMONTEE).powi(3);
    let s = part(DESCENTE, SERRAGE) - 1.0;
    Some(Pose {
        descente: (1.0 - (1.0 - part(0.0, DESCENTE)).powi(3)) * (1.0 - sortie),
        serrage: 1.0 + 2.70158 * s.powi(3) + 1.70158 * s.powi(2),
        texte: part(DESCENTE + SERRAGE, TEXTE),
        bouge: age < depart - PAUSE || age >= depart,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_carte_par_morceau_tenu() {
        let mut r = Reperage::default();
        assert!(!r.suivre(Some("a"), 0.0, true));
        assert!(!r.suivre(Some("a"), 1.9, true));
        assert!(r.suivre(Some("a"), 2.1, true));
        assert!(!r.suivre(Some("a"), 9.0, true));
        assert!(!r.suivre(Some("b"), 10.0, false));
        assert!(!r.suivre(Some("b"), 12.5, false));
        assert!(r.suivre(Some("b"), 15.1, false));
    }

    #[test]
    fn revient_apres_une_pause() {
        let mut r = Reperage::default();
        r.suivre(Some("a"), 0.0, true);
        assert!(r.suivre(Some("a"), 2.0, true));
        assert!(!r.suivre(None, 3.0, true));
        assert!(!r.suivre(Some("a"), 4.0, true));
        assert!(r.suivre(Some("a"), 6.0, true));
    }

    #[test]
    fn la_cible_se_resserre_puis_la_carte_part() {
        let debut = pose(0.0).unwrap();
        assert_eq!((debut.descente, debut.texte), (0.0, 0.0));
        assert!(debut.serrage.abs() < 0.001);
        let milieu = pose(2.0).unwrap();
        assert_eq!(
            (milieu.descente, milieu.serrage, milieu.texte),
            (1.0, 1.0, 1.0)
        );
        assert!(!milieu.bouge);
        assert!(pose(4.3).unwrap().descente < 1.0);
        assert_eq!(pose(5.0), None);
    }
}
