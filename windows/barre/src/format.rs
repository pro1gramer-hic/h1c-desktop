pub fn decimal(v: f64) -> String {
    format!("{v:.1}").replace('.', ",")
}

pub fn gigas(octets: u64) -> String {
    let g = octets as f64 / 1_073_741_824.0;
    if g >= 100.0 {
        format!("{g:.0} Go")
    } else if g >= 1.0 {
        format!("{} Go", decimal(g))
    } else {
        format!("{:.0} Mo", octets as f64 / 1_048_576.0)
    }
}

pub fn debit(octets: u64) -> String {
    let k = octets as f64 / 1024.0;
    if k >= 1000.0 {
        format!("{} Mo/s", decimal(k / 1024.0))
    } else {
        format!("{k:.0} ko/s")
    }
}

pub fn duree(secondes: u32) -> String {
    let minutes = (secondes + 30) / 60;
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m:02}"),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Batterie {
    pub pour_cent: u8,
    pub secteur: bool,
    pub charge: bool,
    pub reste: Option<u32>,
}

pub fn etat_batterie(b: &Batterie) -> String {
    match (b.charge, b.secteur, b.reste) {
        (true, _, Some(s)) => format!("En charge, pleine dans {}", duree(s)),
        (true, _, None) => "En charge".into(),
        (_, true, _) if b.pour_cent >= 98 => "Branchée, pleine".into(),
        (_, true, _) => "Branchée".into(),
        (_, _, Some(s)) => format!("Sur batterie, reste {}", duree(s)),
        _ => "Sur batterie".into(),
    }
}

const SURNOMS: [(&str, &str); 7] = [
    ("windowsterminal", "Terminal"),
    ("explorer", "Explorateur"),
    ("code", "VS Code"),
    ("msedge", "Edge"),
    ("msedgewebview2", "Composants web"),
    ("winword", "Word"),
    ("devenv", "Visual Studio"),
];

pub fn application(description: &str, programme: &str) -> String {
    let court = programme.to_lowercase();
    if let Some((_, nom)) = SURNOMS.iter().find(|(p, _)| *p == court) {
        return (*nom).to_string();
    }
    let d = description.trim();
    if !d.is_empty() {
        return d.to_string();
    }
    let mut lettres = programme.chars();
    lettres
        .next()
        .map(|c| c.to_uppercase().chain(lettres).collect())
        .unwrap_or_default()
}

pub fn entre_guillemets(mots: &[&str]) -> String {
    let un = |m: &&str| {
        if !m.is_empty() && !m.contains([' ', '\t', '"']) {
            return m.to_string();
        }
        let (mut r, mut barres) = (String::from("\""), 0);
        for c in m.chars() {
            match c {
                '\\' => barres += 1,
                '"' => {
                    r.push_str(&"\\".repeat(barres + 1));
                    barres = 0;
                }
                _ => barres = 0,
            }
            r.push(c);
        }
        r + &"\\".repeat(barres) + "\""
    };
    mots.iter().map(un).collect::<Vec<_>>().join(" ")
}

pub fn mention(prenom: &str, avant: &str, apres: &str) -> String {
    if prenom.is_empty() {
        String::new()
    } else {
        format!("{avant}{prenom}{apres}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nomme_seulement_si_le_prenom_est_connu() {
        assert_eq!(mention("Zoé", " ", ""), " Zoé");
        assert_eq!(mention("Zoé", "", ", "), "Zoé, ");
        assert_eq!(mention("", ", ", ""), "");
    }

    #[test]
    fn debits_lisibles() {
        assert_eq!(debit(0), "0 ko/s");
        assert_eq!(debit(300 * 1024), "300 ko/s");
        assert_eq!(debit(2_621_440), "2,5 Mo/s");
    }

    #[test]
    fn tailles() {
        assert_eq!(gigas(9 * 1_073_741_824 + 107_374_182), "9,1 Go");
        assert_eq!(gigas(402_228_846_080), "375 Go");
        assert_eq!(gigas(300 * 1_048_576), "300 Mo");
    }

    #[test]
    fn durees() {
        assert_eq!(duree(24 * 60), "24 min");
        assert_eq!(duree(2 * 3600), "2 h");
        assert_eq!(duree(3600 + 5 * 60), "1 h 05");
    }

    #[test]
    fn batterie() {
        let b = Batterie {
            pour_cent: 88,
            secteur: true,
            charge: true,
            reste: Some(1440),
        };
        assert_eq!(etat_batterie(&b), "En charge, pleine dans 24 min");
        let pleine = Batterie {
            pour_cent: 100,
            charge: false,
            ..b
        };
        assert_eq!(etat_batterie(&pleine), "Branchée, pleine");
        let seule = Batterie {
            secteur: false,
            charge: false,
            reste: None,
            ..b
        };
        assert_eq!(etat_batterie(&seule), "Sur batterie");
    }

    #[test]
    fn noms() {
        assert_eq!(application("Firefox", "firefox"), "Firefox");
        assert_eq!(application(" ", "élan"), "Élan");
        assert_eq!(application("", ""), "");
        assert_eq!(
            application("Windows Terminal Host", "WindowsTerminal"),
            "Terminal"
        );
    }

    #[test]
    fn garde_chaque_mot_entier() {
        assert_eq!(
            entre_guillemets(&["-w", "a b", r"C:\x y\", "dit \"oui\""]),
            r#"-w "a b" "C:\x y\\" "dit \"oui\"""#
        );
    }
}
