#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Temoin {
    pub camera: bool,
    pub appli: String,
}

const CIEL: &str = "#h1c#voix#";

pub fn nommer(cle: &str) -> Option<String> {
    if cle.to_lowercase().contains(CIEL) {
        return None;
    }
    if let Some((_, fichier)) = cle.rsplit_once('#') {
        let nom = fichier.strip_suffix(".exe").unwrap_or(fichier);
        let mut l = nom.chars();
        return l.next().map(|c| c.to_uppercase().chain(l).collect());
    }
    let nom = cle.split('_').next()?;
    let nom = nom.rsplit('.').next()?;
    Some(nom.trim_end_matches("Desktop").to_string())
}

pub fn en_cours(debut: u64, fin: u64, allumage: u64) -> bool {
    fin == 0 && debut > allumage
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn donne_un_nom_lisible() {
        for (cle, nom) in [
            (
                "C:#Program Files (x86)#Mozilla Firefox#firefox.exe",
                "Firefox",
            ),
            ("C:#Users#a#Discord#app-1.0#Discord.exe", "Discord"),
            ("5319275A.WhatsAppDesktop_cv1g1gvanyjgm", "WhatsApp"),
        ] {
            assert_eq!(nommer(cle).as_deref(), Some(nom));
        }
    }

    #[test]
    fn ciel_ne_se_signale_pas() {
        assert_eq!(nommer("G:#h1c#voix#env#Scripts#python.exe"), None);
    }

    #[test]
    fn un_vieux_plantage_ne_compte_pas() {
        assert!(en_cours(200, 0, 100));
        assert!(!en_cours(50, 0, 100));
        assert!(!en_cours(200, 300, 100));
    }
}
