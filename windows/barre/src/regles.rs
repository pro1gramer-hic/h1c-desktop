#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Regle {
    Musique,
    Paroles,
    Sons,
    Calme,
    Veille,
    Briefing,
    Fiche,
    Spectre,
    Fenetres,
    Presence,
}

pub const REGLES: [Regle; 10] = [
    Regle::Musique,
    Regle::Paroles,
    Regle::Sons,
    Regle::Calme,
    Regle::Veille,
    Regle::Briefing,
    Regle::Fiche,
    Regle::Spectre,
    Regle::Fenetres,
    Regle::Presence,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Regles([bool; 10]);

impl Default for Regles {
    fn default() -> Self {
        Regles([true, true, true, false, true, true, true, true, true, true])
    }
}

impl Regle {
    pub fn cle(self) -> &'static str {
        match self {
            Regle::Musique => "musique",
            Regle::Paroles => "paroles",
            Regle::Sons => "sons",
            Regle::Calme => "calme",
            Regle::Veille => "veille",
            Regle::Briefing => "briefing",
            Regle::Fiche => "fiche",
            Regle::Spectre => "spectre",
            Regle::Fenetres => "fenetres",
            Regle::Presence => "presence",
        }
    }

    pub fn nom(self) -> &'static str {
        match self {
            Regle::Musique => "Couleur de la musique",
            Regle::Paroles => "Paroles dans la barre",
            Regle::Sons => "Sons",
            Regle::Calme => "Ne pas déranger",
            Regle::Veille => "Écran de veille après 5 min",
            Regle::Briefing => "Briefing au démarrage",
            Regle::Fiche => "Boîte à paroles",
            Regle::Spectre => "Barres du son",
            Regle::Fenetres => "Fenêtres à la macOS",
            Regle::Presence => "Verrouiller si je pars",
        }
    }
}

impl Regles {
    pub fn a(&self, r: Regle) -> bool {
        self.0[r as usize]
    }

    pub fn changer(&mut self, r: Regle) {
        self.0[r as usize] ^= true;
    }

    pub fn lire(t: &str) -> Regles {
        let mut l = Regles::default();
        for (c, v) in t.lines().filter_map(|x| x.split_once('=')) {
            if let Some(r) = REGLES.iter().find(|r| r.cle() == c.trim()) {
                l.0[*r as usize] = v.trim() == "oui";
            }
        }
        l
    }

    pub fn ecrire(&self) -> String {
        REGLES
            .iter()
            .map(|&r| format!("{}={}\n", r.cle(), if self.a(r) { "oui" } else { "non" }))
            .collect()
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn garde_chaque_choix() {
        let mut r = Regles::default();
        for x in REGLES {
            r.changer(x);
            assert_eq!(Regles::lire(&r.ecrire()), r);
        }
        assert_eq!(Regles::lire("n'importe quoi"), Regles::default());
    }
}
