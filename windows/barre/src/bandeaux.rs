use crate::messages::Avis;
use std::collections::HashSet;

pub const DUREE: f32 = 6.0;
pub const SORTIE: f32 = 0.35;
const VISEE: f32 = 0.22;
const PLACES: usize = 4;

#[derive(Default)]
pub struct Guetteur {
    vus: Option<HashSet<u32>>,
}

impl Guetteur {
    pub fn nouveaux(&mut self, l: &[Avis]) -> Vec<Avis> {
        let ids = l.iter().map(|a| a.id).collect();
        match self.vus.replace(ids) {
            None => Vec::new(),
            Some(avant) => l
                .iter()
                .filter(|a| !avant.contains(&a.id) && a.age < 60)
                .cloned()
                .collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bandeau {
    pub avis: Avis,
    pub reste: f32,
    pub arrive: f32,
    pub place: f32,
    pub vise: f32,
}

#[derive(Default)]
pub struct Bandeaux {
    pub l: Vec<Bandeau>,
}

impl Bandeaux {
    pub fn ajouter(&mut self, avis: Avis) {
        self.l.insert(
            0,
            Bandeau {
                avis,
                reste: DUREE,
                arrive: 0.0,
                place: 0.0,
                vise: 0.0,
            },
        );
        self.l.truncate(PLACES);
    }

    pub fn avancer(&mut self, dt: f32, survol: Option<usize>) -> bool {
        for (i, b) in self.l.iter_mut().enumerate() {
            b.arrive = (b.arrive + dt / 0.42).min(1.0);
            let ecart = i as f32 - b.place;
            b.place = if ecart.abs() < 0.004 {
                i as f32
            } else {
                b.place + ecart * (1.0 - (-dt * 14.0).exp())
            };
            let but = f32::from(u8::from(survol == Some(i)));
            b.vise += (but - b.vise).clamp(-dt / VISEE, dt / VISEE);
            b.reste = if survol == Some(i) {
                DUREE
            } else {
                b.reste - dt
            };
        }
        let n = self.l.len();
        self.l.retain(|b| b.reste > 0.0);
        self.l.len() != n
    }

    pub fn retirer(&mut self, i: usize) -> Option<Avis> {
        (i < self.l.len()).then(|| self.l.remove(i).avis)
    }

    pub fn bouge(&self) -> bool {
        self.l.iter().enumerate().any(|(i, b)| {
            b.arrive < 1.0 || b.reste < SORTIE || b.place != i as f32 || b.vise.fract() != 0.0
        })
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    fn a(id: u32) -> Avis {
        Avis {
            id,
            appli: "Discord".into(),
            cible: String::new(),
            texte: String::new(),
            age: 1,
        }
    }

    #[test]
    fn rien_au_premier_passage_puis_seulement_les_neufs() {
        let mut g = Guetteur::default();
        assert!(g.nouveaux(&[a(1)]).is_empty());
        assert_eq!(g.nouveaux(&[a(1), a(2)]), [a(2)]);
        assert!(g.nouveaux(&[a(1), a(2)]).is_empty());
        let vieux = Avis { age: 400, ..a(3) };
        assert!(g.nouveaux(&[vieux]).is_empty());
    }

    #[test]
    fn quatre_au_plus_le_dernier_devant() {
        let mut b = Bandeaux::default();
        (0..6).for_each(|i| b.ajouter(a(i)));
        let ids: Vec<_> = b.l.iter().map(|x| x.avis.id).collect();
        assert_eq!(ids, [5, 4, 3, 2]);
    }

    #[test]
    fn la_visee_monte_puis_redescend() {
        let mut b = Bandeaux::default();
        b.ajouter(a(1));
        b.avancer(0.11, Some(0));
        assert!((b.l[0].vise - 0.5).abs() < 0.01);
        b.avancer(0.5, Some(0));
        assert_eq!(b.l[0].vise, 1.0);
        assert!(!b.bouge());
        b.avancer(0.5, None);
        assert_eq!(b.l[0].vise, 0.0);
    }

    #[test]
    fn les_cartes_glissent_vers_leur_place() {
        let mut b = Bandeaux::default();
        b.ajouter(a(1));
        b.ajouter(a(2));
        b.avancer(0.016, None);
        assert!((0.01..0.9).contains(&b.l[1].place));
        (0..120).for_each(|_| {
            b.avancer(0.016, None);
        });
        assert_eq!(b.l[1].place, 1.0);
        assert!(!b.bouge());
    }

    #[test]
    fn la_souris_suspend_le_depart() {
        let mut b = Bandeaux::default();
        b.ajouter(a(1));
        b.ajouter(a(2));
        assert!(b.avancer(DUREE + 0.1, Some(0)));
        assert_eq!(b.l.len(), 1);
        assert_eq!(b.l[0].avis.id, 2);
        assert_eq!(b.retirer(0).map(|x| x.id), Some(2));
        assert_eq!(b.retirer(0), None);
    }
}
