#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Travail {
    Attend,
    Travaille,
    Pret,
    Ouvert,
    Ferme,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Agent {
    pub nom: String,
    pub travail: Travail,
    pub sujet: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Infos {
    pub agents: Vec<Agent>,
    pub dates: Vec<(String, String)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sante {
    Bon,
    Attente,
    Panne,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Service {
    pub nom: String,
    pub sante: Sante,
    pub phrase: String,
    pub adresse: String,
}

pub fn services(texte: &str) -> Vec<Service> {
    texte
        .lines()
        .filter_map(|l| match l.split('\t').collect::<Vec<_>>()[..] {
            ["service", nom, etat, phrase, adresse] => Some(Service {
                nom: nom.into(),
                phrase: phrase.into(),
                adresse: adresse.into(),
                sante: match etat {
                    "bon" => Sante::Bon,
                    "attente" => Sante::Attente,
                    _ => Sante::Panne,
                },
            }),
            _ => None,
        })
        .collect()
}

impl Agent {
    pub fn phrase(&self) -> String {
        let debut = match self.travail {
            Travail::Attend => "Attend ta réponse",
            Travail::Travaille => "Travaille",
            Travail::Pret => "A fini, à toi",
            Travail::Ouvert => "Ouvert dans l’atelier",
            Travail::Ferme => "Fermé, clique pour l’ouvrir",
        };
        if self.sujet.is_empty() {
            debut.into()
        } else {
            format!("{debut} : {}", self.sujet)
        }
    }
}

impl Infos {
    pub fn lire(texte: &str) -> Infos {
        let mut i = Infos::default();
        for ligne in texte.lines() {
            match ligne.split('\t').collect::<Vec<_>>()[..] {
                ["agent", nom, etat, sujet] => i.agents.push(Agent {
                    nom: nom.into(),
                    sujet: sujet.into(),
                    travail: match etat {
                        "attend" => Travail::Attend,
                        "travaille" => Travail::Travaille,
                        "pret" => Travail::Pret,
                        "ouvert" => Travail::Ouvert,
                        _ => Travail::Ferme,
                    },
                }),
                ["date", quand, quoi] => i.dates.push((quand.into(), quoi.into())),
                _ => {}
            }
        }
        i
    }

    pub fn combien(&self, t: Travail) -> usize {
        self.agents.iter().filter(|a| a.travail == t).count()
    }

    pub fn resume(&self) -> String {
        for (t, fin) in [
            (Travail::Attend, "attend ta réponse"),
            (Travail::Travaille, "travaille"),
        ] {
            if let Some(a) = self.agents.iter().find(|a| a.travail == t) {
                return format!("{} {fin}.", a.nom);
            }
        }
        "Aucun agent au travail.".into()
    }
}

pub fn apercu(texte: &str) -> String {
    let mots = texte.split_whitespace();
    let mut r = String::new();
    for m in mots {
        if !r.is_empty() {
            r.push(' ');
        }
        r.push_str(m);
        if r.chars().count() > 120 {
            return r.chars().take(120).collect();
        }
    }
    r
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn lit_agents_et_dates() {
        let i = Infos::lire(
            "agent\tClaude\tattend\tBarre\nagent\tCodex\tferme\t\nbruit\ndate\tDemain\tNoël\n",
        );
        assert_eq!(i.agents.len(), 2);
        assert_eq!(i.agents[0].phrase(), "Attend ta réponse : Barre");
        assert_eq!(i.agents[1].travail, Travail::Ferme);
        assert_eq!(i.dates, [("Demain".to_string(), "Noël".to_string())]);
        assert_eq!(i.combien(Travail::Attend), 1);
        assert_eq!(i.resume(), "Claude attend ta réponse.");
    }

    #[test]
    fn lit_les_services() {
        let l = services("service\tSpace\tbon\tEn ligne\thttps://a\nbruit\nservice\tX\t?\tNon\t\n");
        assert_eq!(l.len(), 2);
        assert_eq!((l[0].sante, l[1].sante), (Sante::Bon, Sante::Panne));
    }

    #[test]
    fn rien_a_dire() {
        assert_eq!(Infos::lire("").resume(), "Aucun agent au travail.");
    }

    #[test]
    fn apercu_sur_une_ligne() {
        assert_eq!(apercu("  a\n\tb  c "), "a b c");
        assert_eq!(apercu(&"é".repeat(500)).chars().count(), 120);
        assert_eq!(apercu(" \n"), "");
    }
}
