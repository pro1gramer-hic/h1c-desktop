#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frappe {
    Chiffre(u8),
    Effacer,
    Vider,
    Entree,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effet {
    Rien,
    Touche,
    Verifier(String),
}

pub const ESSAIS: u8 = 3;
const LONG: usize = 12;

pub fn frappe(vk: u32) -> Option<Frappe> {
    match vk {
        0x30..=0x39 => Some(Frappe::Chiffre((vk - 0x30) as u8)),
        0x60..=0x69 => Some(Frappe::Chiffre((vk - 0x60) as u8)),
        0x08 => Some(Frappe::Effacer),
        0x1B => Some(Frappe::Vider),
        0x0D => Some(Frappe::Entree),
        _ => None,
    }
}

pub fn code_valable(t: &str) -> bool {
    (4..=LONG).contains(&t.len()) && t.bytes().all(|c| c.is_ascii_digit())
}

pub fn en_hexa(l: &[u8]) -> String {
    l.iter().map(|o| format!("{o:02x}")).collect()
}

pub fn de_hexa(t: &str) -> Option<Vec<u8>> {
    if !t.is_ascii() || !t.len().is_multiple_of(2) {
        return None;
    }
    (0..t.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&t[i..i + 2], 16).ok())
        .collect()
}

#[derive(Default)]
pub struct Saisie {
    code: String,
    rates: u8,
}

impl Saisie {
    pub fn longueur(&self) -> usize {
        self.code.len()
    }

    pub fn restants(&self) -> u8 {
        ESSAIS.saturating_sub(self.rates)
    }

    pub fn taper(&mut self, f: Frappe) -> Effet {
        match f {
            Frappe::Chiffre(n) if self.code.len() < LONG => self.code.push(char::from(b'0' + n)),
            Frappe::Effacer if !self.code.is_empty() => {
                self.code.pop();
            }
            Frappe::Vider if !self.code.is_empty() => self.code.clear(),
            Frappe::Entree if !self.code.is_empty() => {
                return Effet::Verifier(std::mem::take(&mut self.code));
            }
            _ => return Effet::Rien,
        }
        Effet::Touche
    }

    pub fn rater(&mut self) -> bool {
        self.rates = self.rates.saturating_add(1);
        self.restants() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn taper(s: &mut Saisie, l: &[u32]) -> Effet {
        l.iter()
            .fold(Effet::Rien, |_, &v| s.taper(frappe(v).unwrap()))
    }

    #[test]
    fn rend_le_code_et_l_oublie() {
        let mut s = Saisie::default();
        let e = taper(&mut s, &[0x31, 0x62, 0x33, 0x39, 0x08, 0x34, 0x0D]);
        assert_eq!(e, Effet::Verifier("1234".into()));
        assert_eq!(s.longueur(), 0);
        assert_eq!(taper(&mut s, &[0x0D]), Effet::Rien);
        assert_eq!(taper(&mut s, &[0x35, 0x1B]), Effet::Touche);
        assert_eq!(s.longueur(), 0);
    }

    #[test]
    fn hexa_aller_retour() {
        let l = [0, 15, 160, 255];
        assert_eq!(en_hexa(&l), "000fa0ff");
        assert_eq!(de_hexa("000fa0ff").unwrap(), l);
        for t in ["0", "zz", "é"] {
            assert_eq!(de_hexa(t), None, "{t}");
        }
    }

    #[test]
    fn borne_la_longueur() {
        let mut s = Saisie::default();
        taper(&mut s, &[0x31; 20]);
        assert_eq!(s.longueur(), LONG);
    }

    #[test]
    fn trois_erreurs_et_c_est_fini() {
        let mut s = Saisie::default();
        assert!(!s.rater());
        assert!(!s.rater());
        assert_eq!(s.restants(), 1);
        assert!(s.rater());
        assert!(s.rater());
    }

    #[test]
    fn refuse_les_mauvais_codes() {
        assert!(code_valable("1234"));
        for t in ["", "123", "12a4", "1234567890123", "١٢٣٤"] {
            assert!(!code_valable(t), "{t}");
        }
        assert_eq!(frappe(0x41), None);
    }
}
