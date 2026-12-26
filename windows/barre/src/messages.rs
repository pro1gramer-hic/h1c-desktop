#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Avis {
    pub id: u32,
    pub appli: String,
    pub cible: String,
    pub texte: String,
    pub age: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pile {
    pub dernier: Avis,
    pub combien: usize,
}

pub fn empiler(mut l: Vec<Avis>) -> Vec<Pile> {
    l.sort_by_key(|a| a.age);
    let mut piles: Vec<Pile> = Vec::new();
    for a in l {
        match piles.iter_mut().find(|p| p.dernier.appli == a.appli) {
            Some(p) => p.combien += 1,
            None => piles.push(Pile {
                dernier: a,
                combien: 1,
            }),
        }
    }
    piles
}

pub fn depuis(secondes: u64) -> String {
    match secondes {
        0..60 => "à l’instant".into(),
        60..3600 => format!("{} min", secondes / 60),
        3600..86_400 => format!("{} h", secondes / 3600),
        _ => format!("{} j", secondes / 86_400),
    }
}

pub fn couper(texte: &str) -> (&str, &str) {
    match texte.split_once(" : ") {
        Some((t, s)) if !s.is_empty() && t.chars().count() <= 60 => (t, s),
        _ => ("", texte),
    }
}

pub fn joindre(textes: &[String]) -> String {
    let l: Vec<String> = textes
        .iter()
        .map(|t| crate::infos::apercu(t))
        .filter(|t| !t.is_empty())
        .collect();
    match &l[..] {
        [] => "Nouvelle notification".into(),
        [titre] => titre.clone(),
        [titre, suite @ ..] => format!("{titre} : {}", suite.join(" ")),
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    fn a(appli: &str, age: u64) -> Avis {
        Avis {
            id: 0,
            appli: appli.into(),
            cible: String::new(),
            texte: format!("{age}"),
            age,
        }
    }

    #[test]
    fn une_pile_par_appli_la_plus_recente_devant() {
        let p = empiler(vec![a("Discord", 90), a("Outlook", 20), a("Discord", 5)]);
        assert_eq!(p.len(), 2);
        assert_eq!((p[0].dernier.appli.as_str(), p[0].combien), ("Discord", 2));
        assert_eq!(p[0].dernier.age, 5);
    }

    #[test]
    fn dit_l_age() {
        for (s, r) in [
            (3, "à l’instant"),
            (125, "2 min"),
            (7300, "2 h"),
            (200_000, "2 j"),
        ] {
            assert_eq!(depuis(s), r);
        }
    }

    #[test]
    fn separe_le_titre_du_message() {
        assert_eq!(couper("Lina : salut : ça va"), ("Lina", "salut : ça va"));
        assert_eq!(couper("C'est rangé"), ("", "C'est rangé"));
        let long = format!("{} : fin", "a".repeat(80));
        assert_eq!(couper(&long), ("", long.as_str()));
    }

    #[test]
    fn joint_titre_et_texte() {
        let l = |t: &[&str]| t.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(joindre(&l(&["Lina", "salut\nça va"])), "Lina : salut ça va");
        assert_eq!(joindre(&l(&["", "seul"])), "seul");
        assert_eq!(joindre(&[]), "Nouvelle notification");
    }
}
