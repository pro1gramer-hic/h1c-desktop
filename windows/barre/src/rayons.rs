use crate::chercher::{Appli, plat};

pub const RAYONS: [&str; 8] = [
    "Favoris",
    "Toutes",
    "Internet",
    "Bureautique",
    "Code",
    "Jeux",
    "Son et image",
    "Système",
];
pub const FAVORIS: usize = 0;
pub const TOUTES: usize = 1;

const MOTS: [(usize, &[&str]); 5] = [
    (
        5,
        &[
            "steam",
            "epic games",
            "battle.net",
            "battlenet:",
            "game",
            "xbox",
            "geforce",
            "overwatch",
            "stumble",
            "belle-mere",
            "zenless",
            "solitaire",
            "dualsense",
            "hidhide",
        ],
    ),
    (
        4,
        &[
            "visual studio",
            "vs 2022",
            "arduino",
            "cursor",
            "code",
            "python",
            "idle (",
            "pydoc",
            "node.js",
            "git",
            "emacs",
            "mingw",
            "msys2",
            "ubuntu",
            "wsl",
            "powershell",
            "terminal",
            "invite de commandes",
            "virtualbox",
            "burp",
            "hopper",
            "ngrok",
            "claude",
            "chatgpt",
            "ibm bob",
            "windows kits",
            "verifier",
            "autohotkey",
            "debuggable",
            "dev home",
            "unreal",
            "blender",
            "docker",
        ],
    ),
    (
        6,
        &[
            "music",
            "itunes",
            "spotify",
            "vlc",
            "mpv",
            "media player",
            "photos",
            "paint",
            "camera",
            "webcam",
            "capcut",
            "clipchamp",
            "equalizer",
            "sound",
            "airplayer",
            "crunchyroll",
            "moviebox",
            "youtube",
            "snipping",
            "gimp",
            "obs studio",
        ],
    ),
    (
        3,
        &[
            "microsoft.office",
            "outlook",
            "word",
            "adobe reader",
            "notepad",
            "notion",
            "onenote",
            "goodnotes",
            "sticky",
            "to do",
            "quillbot",
            "calculator",
            "clock",
            "pomofocus",
            "intra",
        ],
    ),
    (
        2,
        &[
            "firefox",
            "chrome",
            "edge",
            "nightly",
            "discord",
            "whatsapp",
            "teams",
            "linkedin",
            "snapchat",
            "pinterest",
            "vpn",
            "proton",
            "mega",
            "onedrive",
            "tailscale",
            "rustdesk",
            "gemini",
            "perplexity",
            "prompti",
            "deepl",
            "httrack",
            "news",
            "weather",
            "phone link",
        ],
    ),
];

pub fn rayon(a: &Appli) -> usize {
    let t = plat(&format!("{} {}", a.nom, a.cible));
    MOTS.iter()
        .find(|(_, mots)| mots.iter().any(|m| t.contains(m)))
        .map_or(RAYONS.len() - 1, |(n, _)| *n)
}

pub fn utile(a: &Appli) -> bool {
    let (nom, cible) = (plat(&a.nom), a.cible.to_lowercase());
    let fichier = [".txt", ".pdf", ".chm", ".hlp", ".url", ".html", ".htm"]
        .iter()
        .any(|f| cible.ends_with(f) || nom.ends_with(f));
    let retrait = ["uninstall", "desinstall", "modify or remove"]
        .iter()
        .any(|m| nom.contains(m));
    let lecture = nom.starts_with("documentation") || nom.ends_with(" website");
    !(fichier || retrait || lecture || cible.starts_with("http"))
}

pub fn ranger(applis: &[Appli], n: usize) -> Vec<Appli> {
    let mut l: Vec<Appli> = applis
        .iter()
        .filter(|a| n == TOUTES || rayon(a) == n)
        .cloned()
        .collect();
    l.sort_by_cached_key(|a| plat(&a.nom));
    l.dedup_by(|a, b| plat(&a.nom) == plat(&b.nom));
    l
}

#[cfg(test)]
mod essais {
    use super::*;

    fn a(nom: &str, cible: &str) -> Appli {
        Appli {
            nom: nom.into(),
            cible: cible.into(),
        }
    }

    #[test]
    fn chaque_appli_a_son_rayon() {
        for (nom, cible, r) in [
            ("Overwatch®", "steam://rungameid/2357570", "Jeux"),
            ("Call of Duty", "battlenet://game/auks", "Jeux"),
            ("Visual Studio Code", "Microsoft.VisualStudioCode", "Code"),
            ("Spotify", "SpotifyAB.SpotifyMusic", "Son et image"),
            ("Word", "Microsoft.Office.WINWORD.EXE.15", "Bureautique"),
            ("Firefox", "E7CF176E110C211B", "Internet"),
            ("Paramètres", "windows.immersivecontrolpanel", "Système"),
        ] {
            assert_eq!(RAYONS[rayon(&a(nom, cible))], r, "{nom}");
        }
    }

    #[test]
    fn ecarte_ce_qui_n_est_pas_une_appli() {
        for (nom, cible) in [
            ("license.txt", "x"),
            ("Aide", "c:\\a.chm"),
            ("Uninstall", "c:\\a.exe"),
            ("Node.js website", "https://nodejs.org/"),
        ] {
            assert!(!utile(&a(nom, cible)), "{nom}");
        }
        assert!(utile(&a("WinHTTrack Website Copier", "c:\\w.exe")));
    }

    #[test]
    fn range_par_nom_sans_doublon() {
        let l = [a("YouTube", "1"), a("Édge", "2"), a("YouTube", "3")];
        let noms: Vec<_> = ranger(&l, TOUTES).into_iter().map(|a| a.nom).collect();
        assert_eq!(noms, ["Édge", "YouTube"]);
    }
}
