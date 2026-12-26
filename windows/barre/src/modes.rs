use crate::couleurs::Couleur;
use crate::regles::{REGLES, Regle};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Normal,
    Ctf,
    Ia,
    Code,
    Jeu,
    Focus,
    Nuit,
}

pub const MODES: [Mode; 7] = [
    Mode::Normal,
    Mode::Ctf,
    Mode::Ia,
    Mode::Code,
    Mode::Jeu,
    Mode::Focus,
    Mode::Nuit,
];

impl Mode {
    pub fn cle(self) -> &'static str {
        match self {
            Mode::Normal => "normal",
            Mode::Ctf => "ctf",
            Mode::Ia => "ia",
            Mode::Code => "code",
            Mode::Jeu => "jeu",
            Mode::Focus => "focus",
            Mode::Nuit => "nuit",
        }
    }

    pub fn nom(self) -> &'static str {
        match self {
            Mode::Normal => "Normal",
            Mode::Ctf => "CTF",
            Mode::Ia => "IA",
            Mode::Code => "Code",
            Mode::Jeu => "Jeu",
            Mode::Focus => "Focus",
            Mode::Nuit => "Nuit",
        }
    }

    pub fn promesse(self) -> &'static str {
        match self {
            Mode::Normal => "Le PC comme d’habitude.",
            Mode::Ctf => {
                "Un dossier pour l’épreuve, tes téléchargements rangés dedans, et l’atelier."
            }
            Mode::Ia => "L’atelier s’ouvre, pleine puissance, le PC ne s’endort pas.",
            Mode::Code => "VS Code et l’atelier s’ouvrent.",
            Mode::Jeu => "Pleine puissance. Ciel et les messages se taisent.",
            Mode::Focus => "Plus de messages ni de paroles.",
            Mode::Nuit => "Écran plus doux et plus sombre, plus de sons ni de messages.",
        }
    }

    pub fn lire(t: &str) -> Option<Mode> {
        MODES.into_iter().find(|m| m.cle() == t.trim())
    }

    pub fn accent(self) -> Option<Couleur> {
        Some(Couleur::hex(match self {
            Mode::Ctf => 0x7dffa0,
            Mode::Ia => 0xb69cff,
            Mode::Nuit => 0xffb074,
            _ => return None,
        }))
    }

    pub fn calme(self) -> bool {
        matches!(self, Mode::Jeu | Mode::Focus | Mode::Nuit)
    }

    pub fn paroles(self) -> bool {
        self != Mode::Focus
    }

    pub fn eveil(self) -> bool {
        matches!(self, Mode::Ctf | Mode::Ia | Mode::Jeu)
    }

    pub fn puissance(self) -> Option<usize> {
        match self {
            Mode::Ia | Mode::Jeu => Some(2),
            Mode::Nuit => Some(0),
            _ => None,
        }
    }

    pub fn lumiere(self) -> Option<u8> {
        (self == Mode::Nuit).then_some(30)
    }

    pub fn ecoute(self) -> bool {
        self != Mode::Jeu
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Garde {
    pub mode: Mode,
    pub dossier: String,
    pub debut: u64,
    pub energie: Option<usize>,
    pub lumiere: Option<u8>,
}

impl Garde {
    pub fn ecrire(&self) -> String {
        let mut t = format!(
            "mode={}\ndossier={}\ndebut={}\n",
            self.mode.cle(),
            self.dossier,
            self.debut
        );
        if let Some(n) = self.energie {
            t += &format!("energie={n}\n");
        }
        if let Some(n) = self.lumiere {
            t += &format!("lumiere={n}\n");
        }
        t
    }

    pub fn lire(t: &str) -> Garde {
        let mut g = Garde::default();
        for (c, v) in t.lines().filter_map(|l| l.split_once('=')) {
            match c {
                "mode" => g.mode = Mode::lire(v).unwrap_or_default(),
                "dossier" => g.dossier = v.into(),
                "debut" => g.debut = v.parse().unwrap_or(0),
                "energie" => g.energie = v.parse().ok(),
                "lumiere" => g.lumiere = v.parse().ok(),
                _ => {}
            }
        }
        g
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Consigne {
    Passer(Mode, String),
    Combat(u64),
    Montrer(&'static str),
    Dire(String),
    Regler(Regle, bool),
}

pub const COMBAT: u64 = 25;
const VUES: [&str; 8] = [
    "verrou",
    "accueil",
    "veille",
    "briefing",
    "reglages",
    "wifi",
    "bluetooth",
    "raccourcis",
];

pub fn consigne(t: &str) -> Option<Consigne> {
    let mots: Vec<&str> = t.split_whitespace().collect();
    match mots[..] {
        ["mode", "combat"] => Some(Consigne::Combat(COMBAT)),
        ["mode", "combat", n] => n
            .parse()
            .ok()
            .filter(|n| (1..=600).contains(n))
            .map(Consigne::Combat),
        ["mode", m, ref nom @ ..] => Some(Consigne::Passer(Mode::lire(m)?, nom.join(" "))),
        ["ciel", "stop"] => Some(Consigne::Dire("stop".into())),
        ["ciel", ref t @ ..] if !t.is_empty() => {
            Some(Consigne::Dire(format!("texte {}", t.join(" "))))
        }
        ["reglage", nom, v @ ("on" | "off")] => REGLES
            .into_iter()
            .find(|r| r.cle() == nom)
            .map(|r| Consigne::Regler(r, v == "on")),
        [vue] => VUES.into_iter().find(|v| *v == vue).map(Consigne::Montrer),
        _ => None,
    }
}

pub fn dossier_sur(nom: &str) -> Option<String> {
    let t: String = nom
        .chars()
        .map(|c| {
            if c.is_control() || "\\/:*?\"<>|".contains(c) {
                '-'
            } else {
                c
            }
        })
        .collect();
    let t = t.trim_matches(|c: char| c == '.' || c == ' ' || c == '-');
    (!t.is_empty()).then(|| t.chars().take(60).collect())
}

pub fn en_cours(nom: &str) -> bool {
    let n = nom.to_lowercase();
    n.starts_with(['~', '.'])
        || n == "desktop.ini"
        || [
            ".part",
            ".crdownload",
            ".tmp",
            ".download",
            ".partial",
            ".opdownload",
        ]
        .iter()
        .any(|f| n.ends_with(f))
}

pub fn compte(secondes: u64) -> String {
    if secondes >= 3600 {
        format!(
            "{}:{:02}:{:02}",
            secondes / 3600,
            secondes / 60 % 60,
            secondes % 60
        )
    } else {
        format!("{}:{:02}", secondes / 60, secondes % 60)
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn chaque_mode_se_retrouve_par_sa_cle() {
        for m in MODES {
            assert_eq!(Mode::lire(m.cle()), Some(m));
        }
        assert_eq!(Mode::lire("autre"), None);
    }

    #[test]
    fn la_garde_revient_entiere() {
        let g = Garde {
            mode: Mode::Ctf,
            dossier: r"C:\a b\CTF=1".into(),
            debut: 12,
            energie: Some(1),
            lumiere: Some(70),
        };
        assert_eq!(Garde::lire(&g.ecrire()), g);
        assert_eq!(Garde::lire(""), Garde::default());
    }

    #[test]
    fn un_nom_de_dossier_ne_sort_jamais() {
        assert_eq!(dossier_sur("../../x").as_deref(), Some("x"));
        assert_eq!(dossier_sur("web 1: xss").as_deref(), Some("web 1- xss"));
        assert_eq!(dossier_sur(".."), None);
        assert_eq!(dossier_sur("  "), None);
    }

    #[test]
    fn attend_la_fin_du_telechargement() {
        assert!(en_cours("chall.zip.part"));
        assert!(en_cours("Unconfirmed 1.crdownload"));
        assert!(!en_cours("chall.zip"));
    }

    #[test]
    fn comprend_les_consignes() {
        assert_eq!(
            consigne("mode ctf web  1"),
            Some(Consigne::Passer(Mode::Ctf, "web 1".into()))
        );
        assert_eq!(consigne("mode combat"), Some(Consigne::Combat(COMBAT)));
        assert_eq!(consigne("mode combat 10"), Some(Consigne::Combat(10)));
        assert_eq!(consigne("veille"), Some(Consigne::Montrer("veille")));
        assert_eq!(
            consigne("ciel ouvre  Spotify"),
            Some(Consigne::Dire("texte ouvre Spotify".into()))
        );
        assert_eq!(consigne("ciel stop"), Some(Consigne::Dire("stop".into())));
        assert_eq!(
            consigne("reglage sons off"),
            Some(Consigne::Regler(Regle::Sons, false))
        );
        assert_eq!(consigne("ciel"), None);
        assert_eq!(consigne("reglage sons"), None);
        assert_eq!(consigne("reglage truc on"), None);
        for t in [
            "mode",
            "mode combat 0",
            "mode combat x",
            "mode autre",
            "",
            "veille 2",
        ] {
            assert_eq!(consigne(t), None, "{t}");
        }
    }

    #[test]
    fn compte_a_rebours() {
        assert_eq!(compte(1499), "24:59");
        assert_eq!(compte(3661), "1:01:01");
    }
}
