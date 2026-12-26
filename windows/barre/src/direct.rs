use crate::infos::Travail;

const FRAIS: u64 = 60;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Signal {
    Attend(String),
    Fini(String),
    Travaille(usize),
    Calme,
}

struct Poste<'a> {
    nom: &'a str,
    travail: Travail,
    depuis: u64,
}

fn poste(ligne: &str) -> Option<Poste<'_>> {
    let [nom, etat, depuis] = ligne.split('\t').collect::<Vec<_>>()[..] else {
        return None;
    };
    Some(Poste {
        nom,
        depuis: depuis.parse().ok()?,
        travail: match etat {
            "attend" => Travail::Attend,
            "travaille" => Travail::Travaille,
            "pret" => Travail::Pret,
            _ => return None,
        },
    })
}

pub fn signal(texte: &str, maintenant: u64) -> Option<Signal> {
    let l: Vec<Poste> = texte.lines().filter_map(poste).collect();
    if l.is_empty() {
        return None;
    }
    if let Some(p) = l.iter().find(|p| p.travail == Travail::Attend) {
        return Some(Signal::Attend(p.nom.into()));
    }
    let fini = |p: &&Poste| p.travail == Travail::Pret && maintenant < p.depuis + FRAIS;
    if let Some(p) = l.iter().filter(fini).max_by_key(|p| p.depuis) {
        return Some(Signal::Fini(p.nom.into()));
    }
    Some(
        match l.iter().filter(|p| p.travail == Travail::Travaille).count() {
            0 => Signal::Calme,
            n => Signal::Travaille(n),
        },
    )
}

impl Signal {
    pub fn mot(&self) -> String {
        match self {
            Signal::Attend(nom) => format!("{nom} t’attend"),
            Signal::Fini(nom) => format!("{nom} a fini"),
            Signal::Travaille(n) if *n > 1 => n.to_string(),
            Signal::Travaille(_) | Signal::Calme => String::new(),
        }
    }
}

pub fn cible(texte: &str) -> Option<(String, String)> {
    let (adresse, nom) = texte.lines().next()?.split_once('\t')?;
    (!adresse.is_empty()).then(|| (adresse.into(), nom.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_question_passe_avant_tout() {
        let t = "a\ttravaille\t90\nlabo\tattend\t10\nb\tpret\t99\n";
        let s = signal(t, 100).unwrap();
        assert_eq!(s, Signal::Attend("labo".into()));
        assert_eq!(s.mot(), "labo t’attend");
    }

    #[test]
    fn la_fin_se_montre_une_minute() {
        let t = "a\tpret\t100\nlabo\ttravaille\t50\n";
        assert_eq!(signal(t, 159), Some(Signal::Fini("a".into())));
        assert_eq!(signal(t, 160), Some(Signal::Travaille(1)));
    }

    #[test]
    fn compte_ceux_qui_travaillent() {
        let t = "a\ttravaille\t1\nb\ttravaille\t2\n";
        assert_eq!(signal(t, 500).unwrap().mot(), "2");
        assert_eq!(signal("a\tpret\t1\n", 500), Some(Signal::Calme));
        assert_eq!(signal("bruit\n", 500), None);
    }

    #[test]
    fn lit_la_cible() {
        let c = Some(("10.10.11.5".into(), "essai deux".into()));
        assert_eq!(cible("10.10.11.5\tessai deux\n"), c);
        assert_eq!(cible(""), None);
        assert_eq!(cible("\tsans adresse\n"), None);
    }
}
