use std::f32::consts::FRAC_PI_2;

pub const COTE: f32 = 40.0;
pub const ECART: f32 = 3.0;
pub const BORD: f32 = 6.0;
const PLUS: f32 = 28.0;
const PORTEE: f32 = 105.0;

pub const DEPART: &str = "Fichiers\tMicrosoft.Windows.Explorer\texplorer
Firefox\tE7CF176E110C211B\tfirefox
Terminal\tMicrosoft.WindowsTerminal_8wekyb3d8bbwe!App\twindowsterminal
VS Code\tMicrosoft.VisualStudioCode\tcode
ChatGPT\tOpenAI.Codex_2p2nqsd0c76g0!App\tchatgpt|codex
Claude\tClaude_pzs8sxrjxfjjc!Claude\tclaude
Spotify\tSpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify\tspotify
Crunchyroll\t15EF7777.Crunchyroll_mgdgtskya6f22!App\t15ef7777.crunchyroll_mgdgtskya6f22!app
Discord\tcom.squirrel.Discord.Discord\tdiscord
Steam\t{7C5A40EF-A0FB-4BFC-874A-C0F2E0B9FA8E}\\Steam\\Steam.exe\tsteam|steamwebhelper
Word\tMicrosoft.Office.WINWORD.EXE.15\twinword
";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Appli {
    pub nom: String,
    pub cible: String,
    pub programmes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fenetre {
    pub h: isize,
    pub appli: Appli,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Case {
    pub appli: Appli,
    pub epinglee: bool,
    pub fenetres: Vec<isize>,
}

impl Appli {
    pub fn new(nom: &str, cible: &str, programmes: &str) -> Appli {
        Appli {
            nom: nom.into(),
            cible: cible.into(),
            programmes: programmes.split('|').map(str::to_lowercase).collect(),
        }
    }

    fn pareille(&self, a: &Appli) -> bool {
        self.programmes.iter().any(|p| a.programmes.contains(p))
    }
}

#[derive(Default)]
pub struct Entree {
    armee: bool,
}

impl Entree {
    pub fn bouge(&mut self) -> bool {
        !std::mem::replace(&mut self.armee, true)
    }

    pub fn sonne(&mut self) {
        self.armee = false;
    }
}

pub fn appli_web(id: &str) -> bool {
    id.contains('!') || id.contains("._crx_")
}

pub fn lire(texte: &str) -> Vec<Appli> {
    texte
        .lines()
        .filter_map(|l| match l.split('\t').collect::<Vec<_>>()[..] {
            [nom, cible, programmes] => Some(Appli::new(nom, cible, programmes)),
            _ => None,
        })
        .collect()
}

pub fn ecrire(applis: &[Appli]) -> String {
    applis
        .iter()
        .map(|a| format!("{}\t{}\t{}\n", a.nom, a.cible, a.programmes.join("|")))
        .collect()
}

pub fn composer(epingles: &[Appli], fenetres: &[Fenetre], avant: &[Case]) -> Vec<Case> {
    let mut cases: Vec<Case> = epingles
        .iter()
        .map(|a| (a.clone(), true))
        .chain(
            avant
                .iter()
                .filter(|c| !c.epinglee)
                .map(|c| (c.appli.clone(), false)),
        )
        .map(|(appli, epinglee)| Case {
            appli,
            epinglee,
            fenetres: Vec::new(),
        })
        .collect();
    for f in fenetres {
        if let Some(c) = cases.iter_mut().find(|c| c.appli.pareille(&f.appli)) {
            c.fenetres.push(f.h);
        } else {
            cases.push(Case {
                appli: f.appli.clone(),
                epinglee: false,
                fenetres: vec![f.h],
            });
        }
    }
    cases.retain(|c| c.epinglee || !c.fenetres.is_empty());
    cases
}

pub struct Rangee {
    pub places: Vec<(f32, f32)>,
    pub trait_x: Option<f32>,
    pub largeur: f32,
}

pub fn ranger(cases: &[Case], souris: f32, loupe: f32) -> Rangee {
    let coupure = cases.iter().position(|c| !c.epinglee).filter(|&i| i > 0);
    let suite = |tailles: &[f32]| {
        let mut x = BORD;
        let mut places = Vec::new();
        let mut trait_x = None;
        for (i, t) in tailles.iter().enumerate() {
            if coupure == Some(i) {
                trait_x = Some(x + 4.0);
                x += 12.0;
            }
            places.push((x, *t));
            x += t + ECART;
        }
        Rangee {
            places,
            trait_x,
            largeur: x - ECART + BORD,
        }
    };
    let repos = suite(&vec![COTE; cases.len()]);
    let milieu = repos.largeur / 2.0;
    let tailles: Vec<f32> = repos
        .places
        .iter()
        .map(|(x, t)| {
            let d = ((x + t / 2.0 - milieu - souris).abs() / PORTEE).min(1.0);
            COTE + PLUS * loupe * (d * FRAC_PI_2).cos().powi(2)
        })
        .collect();
    suite(&tailles)
}

#[cfg(test)]
mod essais {
    use super::*;

    fn appli(p: &str) -> Appli {
        Appli::new(p, p, p)
    }

    fn fenetre(h: isize, p: &str) -> Fenetre {
        Fenetre { h, appli: appli(p) }
    }

    #[test]
    fn une_souris_qui_bouge_ne_repousse_pas_la_sortie() {
        let mut e = Entree::default();
        assert!(e.bouge());
        assert!(!e.bouge());
        assert!(!e.bouge());
        e.sonne();
        assert!(e.bouge());
    }

    #[test]
    fn reconnait_une_appli_web() {
        assert!(appli_web("15EF7777.Crunchyroll_mgdgtskya6f22!App"));
        assert!(appli_web("MSEdge._crx_hjlhbeffadgkonmpnblkfmhckmocohah"));
        assert!(!appli_web("MSEdge"));
        assert!(!appli_web(""));
    }

    #[test]
    fn le_dock_de_depart_se_lit_en_entier() {
        let applis = lire(DEPART);
        assert_eq!(applis.len(), DEPART.lines().count());
        let c = applis.iter().find(|a| a.nom == "Crunchyroll").unwrap();
        assert_eq!(c.cible, "15EF7777.Crunchyroll_mgdgtskya6f22!App");
        assert_eq!(c.programmes, ["15ef7777.crunchyroll_mgdgtskya6f22!app"]);
        assert!(!DEPART.contains("Users"));
    }

    #[test]
    fn relit_ce_qui_est_ecrit() {
        let l = vec![
            Appli::new("Steam", "x\\y", "Steam|steamwebhelper"),
            appli("a"),
        ];
        assert_eq!(lire(&ecrire(&l)), l);
        assert_eq!(l[0].programmes, ["steam", "steamwebhelper"]);
        assert!(lire("abîmé\n\n").is_empty());
    }

    #[test]
    fn regroupe_et_garde_l_ordre() {
        let e = [appli("a"), appli("b")];
        let c = composer(
            &e,
            &[
                fenetre(1, "z"),
                fenetre(2, "b"),
                fenetre(3, "y"),
                fenetre(4, "b"),
            ],
            &[],
        );
        let noms: Vec<_> = c.iter().map(|c| c.appli.nom.as_str()).collect();
        assert_eq!(noms, ["a", "b", "z", "y"]);
        assert_eq!(c[1].fenetres, [2, 4]);
        let d = composer(&e, &[fenetre(3, "y"), fenetre(1, "z")], &c);
        let noms: Vec<_> = d.iter().map(|c| c.appli.nom.as_str()).collect();
        assert_eq!(noms, ["a", "b", "z", "y"]);
        assert_eq!(composer(&e, &[], &d).len(), 2);
    }

    #[test]
    fn la_loupe_grossit_sous_la_souris() {
        let c = composer(
            &[appli("a"), appli("b"), appli("c")],
            &[fenetre(1, "z")],
            &[],
        );
        let r = ranger(&c, 0.0, 0.0);
        assert!(r.places.iter().all(|p| p.1 == COTE));
        assert_eq!(r.largeur, 2.0 * BORD + 4.0 * COTE + 3.0 * ECART + 12.0);
        assert!(r.trait_x.is_some());
        let x = r.places[1].0 + COTE / 2.0 - r.largeur / 2.0;
        let g = ranger(&c, x, 1.0);
        assert!((g.places[1].1 - COTE - PLUS).abs() < 0.01);
        assert!(g.places[0].1 < COTE + PLUS && g.places[0].1 > COTE);
        assert!(g.largeur > r.largeur);
    }

    #[test]
    fn vide() {
        assert_eq!(ranger(&[], 0.0, 1.0).places.len(), 0);
    }
}
