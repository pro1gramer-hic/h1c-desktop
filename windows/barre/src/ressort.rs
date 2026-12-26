use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug)]
pub struct Ressort {
    pub valeur: f32,
    pub cible: f32,
    vitesse: f32,
    pulsation: f32,
    amorti: f32,
}

impl Ressort {
    pub fn new(valeur: f32) -> Ressort {
        Ressort {
            valeur,
            cible: valeur,
            vitesse: 0.0,
            pulsation: TAU / 0.5,
            amorti: 0.72,
        }
    }

    pub fn viser(&mut self, cible: f32, reponse: f32, amorti: f32) {
        self.cible = cible;
        self.pulsation = TAU / reponse;
        self.amorti = amorti;
    }

    pub fn poser(&mut self) {
        self.valeur = self.cible;
        self.vitesse = 0.0;
    }

    pub fn calme(&self) -> bool {
        self.valeur == self.cible && self.vitesse == 0.0
    }

    pub fn avancer(&mut self, dt: f32, pres: f32) {
        let n = (dt * 240.0).ceil().max(1.0);
        let h = dt / n;
        for _ in 0..n as u32 {
            let force = self.pulsation * self.pulsation * (self.cible - self.valeur)
                - 2.0 * self.amorti * self.pulsation * self.vitesse;
            self.vitesse += force * h;
            self.valeur += self.vitesse * h;
        }
        if (self.cible - self.valeur).abs() < pres && self.vitesse.abs() < pres * 5.0 {
            self.poser();
        }
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    fn jouer(dt: f32) -> (f32, f32) {
        let mut r = Ressort::new(0.0);
        r.viser(1.0, 0.5, 0.72);
        let (mut haut, mut temps) = (0.0f32, 0.0);
        while !r.calme() && temps < 5.0 {
            r.avancer(dt, 0.002);
            haut = haut.max(r.valeur);
            temps += dt;
        }
        (haut, temps)
    }

    #[test]
    fn rebondit_un_peu_puis_se_pose() {
        for dt in [0.004, 0.016, 0.05] {
            let (haut, temps) = jouer(dt);
            assert!(haut > 1.0 && haut < 1.08, "{haut}");
            assert!(temps < 1.2, "{temps}");
        }
    }

    #[test]
    fn se_pose_exactement() {
        let mut r = Ressort::new(3.0);
        assert!(r.calme());
        r.viser(7.0, 0.3, 1.0);
        assert!(!r.calme());
        r.poser();
        assert!(r.calme() && r.valeur == 7.0);
    }
}
