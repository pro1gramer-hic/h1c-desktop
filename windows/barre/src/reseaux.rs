#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reseau {
    pub nom: String,
    pub signal: u32,
    pub protege: bool,
    pub connu: bool,
    pub actif: bool,
    pub moderne: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Appareil {
    pub id: String,
    pub nom: String,
    pub connecte: bool,
    pub batterie: Option<u8>,
}

pub fn ranger(l: Vec<Reseau>) -> Vec<Reseau> {
    let mut m: Vec<Reseau> = Vec::new();
    for r in l.into_iter().filter(|r| !r.nom.trim().is_empty()) {
        match m.iter_mut().find(|x| x.nom == r.nom) {
            Some(x) => {
                x.signal = x.signal.max(r.signal);
                x.connu |= r.connu;
                x.actif |= r.actif;
            }
            None => m.push(r),
        }
    }
    m.sort_by_key(|r| (!r.actif, std::cmp::Reverse(r.signal)));
    m.truncate(7);
    m
}

pub fn ranger_appareils(l: Vec<Appareil>) -> Vec<Appareil> {
    let mut m: Vec<Appareil> = Vec::new();
    for a in l.into_iter().filter(|a| !a.nom.trim().is_empty()) {
        match m.iter_mut().find(|x| x.nom == a.nom) {
            Some(x) => {
                x.connecte |= a.connecte;
                x.batterie = x.batterie.or(a.batterie);
            }
            None => m.push(a),
        }
    }
    for a in &mut m {
        if !a.connecte {
            a.batterie = None;
        }
    }
    m.sort_by_key(|a| (!a.connecte, a.nom.to_lowercase()));
    m.truncate(8);
    m
}

pub fn barres(signal: u32) -> usize {
    match signal {
        0..=24 => 1,
        25..=49 => 2,
        50..=74 => 3,
        _ => 4,
    }
}

fn sur(t: &str) -> String {
    t.chars()
        .map(|c| match c {
            '&' => "&amp;".into(),
            '<' => "&lt;".into(),
            '>' => "&gt;".into(),
            '"' => "&quot;".into(),
            '\'' => "&apos;".into(),
            c => c.to_string(),
        })
        .collect()
}

pub fn cle_valable(cle: &str) -> bool {
    (8..=63).contains(&cle.len()) && !cle.chars().any(char::is_control)
}

pub fn profil(nom: &str, cle: Option<&str>, moderne: bool) -> String {
    let hexa: String = nom.bytes().map(|o| format!("{o:02X}")).collect();
    let securite = match cle {
        None => "<authEncryption><authentication>open</authentication><encryption>none</encryption><useOneX>false</useOneX></authEncryption>".into(),
        Some(c) => format!(
            "<authEncryption><authentication>{}</authentication><encryption>AES</encryption><useOneX>false</useOneX></authEncryption><sharedKey><keyType>passPhrase</keyType><protected>false</protected><keyMaterial>{}</keyMaterial></sharedKey>",
            if moderne { "WPA3SAE" } else { "WPA2PSK" },
            sur(c)
        ),
    };
    format!(
        "<?xml version=\"1.0\"?><WLANProfile xmlns=\"http://www.microsoft.com/networking/WLAN/profile/v1\"><name>{}</name><SSIDConfig><SSID><hex>{hexa}</hex></SSID></SSIDConfig><connectionType>ESS</connectionType><connectionMode>auto</connectionMode><MSM><security>{securite}</security></MSM></WLANProfile>",
        sur(nom)
    )
}

#[cfg(test)]
mod essais {
    use super::*;

    fn r(nom: &str, signal: u32, actif: bool) -> Reseau {
        Reseau {
            nom: nom.into(),
            signal,
            actif,
            ..Default::default()
        }
    }

    #[test]
    fn l_actif_devant_puis_le_plus_fort_sans_doublon() {
        let l = ranger(vec![
            r("a", 40, false),
            r("b", 90, false),
            r("a", 60, true),
            r("", 99, false),
        ]);
        let noms: Vec<_> = l.iter().map(|x| (x.nom.as_str(), x.signal)).collect();
        assert_eq!(noms, [("a", 60), ("b", 90)]);
    }

    #[test]
    fn quatre_barres_au_plus() {
        assert_eq!([0, 30, 60, 100].map(barres), [1, 2, 3, 4]);
    }

    #[test]
    fn le_profil_echappe_le_nom_et_la_cle() {
        let p = profil("Chez <Léa>", Some("a&b\"cdef"), false);
        assert!(p.contains("<name>Chez &lt;Léa&gt;</name>"));
        assert!(p.contains("<keyMaterial>a&amp;b&quot;cdef</keyMaterial>"));
        assert!(p.contains("<hex>4368657A203C4CC3A9613E</hex>"));
        assert!(profil("x", None, false).contains("<authentication>open<"));
    }

    #[test]
    fn longueur_de_la_cle() {
        assert!(!cle_valable("court"));
        assert!(cle_valable("assezlong"));
    }

    #[test]
    fn un_appareil_eteint_n_a_pas_de_batterie() {
        let a = |nom: &str, connecte, batterie| Appareil {
            id: String::new(),
            nom: nom.into(),
            connecte,
            batterie,
        };
        let l = ranger_appareils(vec![
            a("Manette", false, Some(50)),
            a("Casque", false, None),
            a("Casque", true, Some(72)),
        ]);
        assert_eq!((l[0].nom.as_str(), l[0].batterie), ("Casque", Some(72)));
        assert_eq!(l[1].batterie, None);
    }
}
