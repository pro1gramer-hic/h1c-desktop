use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Appli {
    pub nom: String,
    pub cible: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Genre<'a> {
    Applis(&'a str),
    Fichiers(&'a str),
    Copies(&'a str),
    Web(&'a str),
    Commande(&'a str),
}

pub fn genre(t: &str) -> Genre<'_> {
    let apres = |c: &str| t.strip_prefix(c).map(str::trim);
    if let Some(r) = apres("f ") {
        Genre::Fichiers(r)
    } else if let Some(r) = apres("p ").or((t == "p").then_some("")) {
        Genre::Copies(r)
    } else if let Some(r) = apres("w ") {
        Genre::Web(r)
    } else if let Some(r) = apres(">") {
        Genre::Commande(r)
    } else {
        Genre::Applis(t.trim())
    }
}

pub fn plat(t: &str) -> String {
    t.to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            '’' => '\'',
            c => c,
        })
        .collect()
}

pub fn note(nom: &str, cherche: &str) -> u32 {
    let (n, c) = (plat(nom), plat(cherche));
    let mots = || n.split(|x: char| !x.is_alphanumeric());
    if n.starts_with(&c) {
        300
    } else if mots().any(|m| m.starts_with(&c)) {
        200
    } else if n.contains(&c) {
        100
    } else if c.len() > 1 && mots().filter_map(|m| m.chars().next()).collect::<String>() == c {
        90
    } else {
        0
    }
}

pub fn classer<'a>(
    applis: &'a [Appli],
    usages: &HashMap<String, u32>,
    cherche: &str,
    combien: usize,
) -> Vec<&'a Appli> {
    let usage = |a: &Appli| usages.get(&a.cible).copied().unwrap_or(0);
    let mut l: Vec<(u32, &Appli)> = applis
        .iter()
        .filter_map(|a| {
            let n = if cherche.is_empty() {
                usage(a)
            } else {
                match note(&a.nom, cherche) {
                    0 => 0,
                    n => n + usage(a).min(99),
                }
            };
            (n > 0 || cherche.is_empty()).then_some((n, a))
        })
        .collect();
    l.sort_by(|(n, a), (m, b)| (m, a.nom.len(), plat(&a.nom)).cmp(&(n, b.nom.len(), plat(&b.nom))));
    if cherche.is_empty() && l.iter().any(|(n, _)| *n > 0) {
        l.retain(|(n, _)| *n > 0);
    }
    l.into_iter().take(combien).map(|(_, a)| a).collect()
}

pub fn adresse(t: &str) -> String {
    let site = !t.contains(char::is_whitespace)
        && t.split('/').next().is_some_and(|d| {
            d.rsplit_once('.').is_some_and(|(a, b)| {
                !a.is_empty() && b.len() > 1 && b.chars().all(|c| c.is_ascii_alphabetic())
            })
        });
    if t.starts_with("https://") || t.starts_with("http://") {
        t.into()
    } else if site {
        format!("https://{t}")
    } else {
        let mut q = String::from("https://www.google.com/search?q=");
        for o in t.bytes() {
            match o {
                b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' => q.push(o.into()),
                b' ' => q.push('+'),
                o => q.push_str(&format!("%{o:02X}")),
            }
        }
        q
    }
}

pub fn lire_usages(t: &str) -> HashMap<String, u32> {
    t.lines()
        .filter_map(|l| l.split_once('\t'))
        .filter_map(|(n, c)| Some((c.to_string(), n.parse().ok()?)))
        .collect()
}

pub fn ecrire_usages(u: &HashMap<String, u32>) -> String {
    let mut l: Vec<String> = u.iter().map(|(c, n)| format!("{n}\t{c}\n")).collect();
    l.sort();
    l.concat()
}

#[cfg(test)]
mod essais {
    use super::*;

    fn a(nom: &str) -> Appli {
        Appli {
            nom: nom.into(),
            cible: nom.into(),
        }
    }

    #[test]
    fn les_modes() {
        assert_eq!(genre("fire"), Genre::Applis("fire"));
        assert_eq!(genre("f rapport"), Genre::Fichiers("rapport"));
        assert_eq!(genre("p"), Genre::Copies(""));
        assert_eq!(genre("paint"), Genre::Applis("paint"));
        assert_eq!(genre("w météo"), Genre::Web("météo"));
        assert_eq!(genre("> dir"), Genre::Commande("dir"));
    }

    #[test]
    fn classe_les_applis() {
        let l = [
            a("Notepad"),
            a("Firefox"),
            a("Visual Studio Code"),
            a("Paramètres"),
            a("Code Blocks"),
        ];
        let mut u = HashMap::new();
        let noms = |u: &HashMap<_, _>, c| -> Vec<String> {
            classer(&l, u, c, 8).iter().map(|a| a.nom.clone()).collect()
        };
        assert_eq!(noms(&u, "code"), ["Code Blocks", "Visual Studio Code"]);
        assert_eq!(noms(&u, "vsc"), ["Visual Studio Code"]);
        assert_eq!(noms(&u, "parametres"), ["Paramètres"]);
        assert_eq!(noms(&u, "zzz"), Vec::<String>::new());
        assert_eq!(noms(&u, "").len(), 5);
        u.insert("Firefox".into(), 3);
        assert_eq!(noms(&u, ""), ["Firefox"]);
        assert_eq!(lire_usages(&ecrire_usages(&u)), u);
    }

    #[test]
    fn adresses() {
        assert_eq!(adresse("github.com/a"), "https://github.com/a");
        assert_eq!(
            adresse("météo & pluie"),
            "https://www.google.com/search?q=m%C3%A9t%C3%A9o+%26+pluie"
        );
        assert!(adresse("3.5").contains("google"));
    }
}
