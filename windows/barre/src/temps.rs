const JOURS: [&str; 7] = ["dim.", "lun.", "mar.", "mer.", "jeu.", "ven.", "sam."];
const MOIS: [&str; 12] = [
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];
const COURTS: [&str; 12] = [
    "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.",
    "déc.",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mois {
    pub annee: i32,
    pub mois: u32,
}

impl Mois {
    pub fn decaler(self, n: i32) -> Mois {
        let total = self.annee * 12 + self.mois as i32 - 1 + n;
        Mois {
            annee: total.div_euclid(12),
            mois: total.rem_euclid(12) as u32 + 1,
        }
    }

    pub fn titre(self) -> String {
        let nom = MOIS[self.mois as usize - 1];
        let mut c = nom.chars();
        let grand: String = c
            .next()
            .map(|p| p.to_uppercase().chain(c).collect())
            .unwrap_or_default();
        format!("{grand} {}", self.annee)
    }

    pub fn jours(self) -> u32 {
        match self.mois {
            2 if self.annee % 4 == 0 && (self.annee % 100 != 0 || self.annee % 400 == 0) => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        }
    }

    fn premier(self) -> u32 {
        let (a, m) = if self.mois < 3 {
            (self.annee - 1, self.mois as i32 + 12)
        } else {
            (self.annee, self.mois as i32)
        };
        let j = 1 + 13 * (m + 1) / 5 + a + a / 4 - a / 100 + a / 400;
        ((j + 5).rem_euclid(7)) as u32
    }

    pub fn cases(self) -> Vec<(u32, bool)> {
        let avant = self.premier();
        let precedent = self.decaler(-1).jours();
        let total = (avant + self.jours()).div_ceil(7) * 7;
        (0..total)
            .map(|i| {
                if i < avant {
                    (precedent - avant + i + 1, false)
                } else if i - avant < self.jours() {
                    (i - avant + 1, true)
                } else {
                    (i - avant - self.jours() + 1, false)
                }
            })
            .collect()
    }
}

pub fn date_courte(jour_semaine: u16, jour: u16, mois: u16) -> String {
    format!(
        "{} {jour} {}",
        JOURS[jour_semaine as usize % 7],
        COURTS[(mois as usize + 11) % 12]
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const DECEMBRE: Mois = Mois {
        annee: 2026,
        mois: 12,
    };

    #[test]
    fn decembre_2026_commence_un_mardi() {
        let c = DECEMBRE.cases();
        assert_eq!(c.len(), 35);
        assert_eq!(&c[..3], &[(30, false), (1, true), (2, true)]);
        assert_eq!(c[24], (24, true));
        assert_eq!(c[34], (3, false));
    }

    #[test]
    fn fevrier_2027_tient_en_quatre_semaines() {
        let m = Mois {
            annee: 2027,
            mois: 2,
        };
        assert_eq!(m.cases().len(), 28);
        assert_eq!(m.cases()[0], (1, true));
    }

    #[test]
    fn annees_bissextiles() {
        let f = |annee| Mois { annee, mois: 2 }.jours();
        assert_eq!([f(2024), f(2026), f(2000), f(2100)], [29, 28, 29, 28]);
    }

    #[test]
    fn changer_de_mois() {
        assert_eq!(DECEMBRE.decaler(1).titre(), "Janvier 2027");
        assert_eq!(DECEMBRE.decaler(-12).titre(), "Décembre 2025");
        assert_eq!(DECEMBRE.decaler(-4).titre(), "Août 2026");
    }

    #[test]
    fn date() {
        assert_eq!(date_courte(4, 24, 12), "jeu. 24 déc.");
    }
}
