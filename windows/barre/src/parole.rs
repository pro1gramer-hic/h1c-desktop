#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Humeur {
    #[default]
    Eteinte,
    Reveil,
    Coupee,
    Veille,
    Ecoute,
    Pense,
    Parle,
    Question,
    Agit,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Ordre {
    Volume { valeur: f32, relatif: bool },
    Musique(String),
    Mode(String),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Parole {
    pub humeur: Humeur,
    pub demande: String,
    pub reponse: String,
    pub question: String,
    pub yandere: bool,
    pub niveau: f32,
}

impl Parole {
    pub fn lire(&mut self, ligne: &str) -> Option<Ordre> {
        let mut m = ligne.trim_end().split('\t');
        let (quoi, v) = (m.next()?, m.next().unwrap_or_default());
        match quoi {
            "etat" => {
                self.humeur = match v {
                    "coupe" => Humeur::Coupee,
                    "veille" => Humeur::Veille,
                    "ecoute" => Humeur::Ecoute,
                    "pense" => Humeur::Pense,
                    "parle" => Humeur::Parle,
                    "question" => Humeur::Question,
                    "agit" => Humeur::Agit,
                    _ => return None,
                }
            }
            "mot" => (self.demande, self.reponse) = (v.into(), String::new()),
            "reponse" | "souci" => self.reponse = v.into(),
            "question" => self.question = v.into(),
            "voix" => self.yandere = v == "yandere",
            "niveau" => self.niveau = v.parse().unwrap_or(0.0),
            "faire" => return ordre(v, m.next()?),
            _ => {}
        }
        None
    }

    pub fn eteindre(&mut self) {
        (self.humeur, self.niveau) = (Humeur::Eteinte, 0.0);
        self.question.clear();
    }

    pub fn active(&self) -> bool {
        !matches!(
            self.humeur,
            Humeur::Eteinte | Humeur::Reveil | Humeur::Coupee | Humeur::Veille
        )
    }

    pub fn micro(&self) -> bool {
        self.humeur == Humeur::Veille || self.active()
    }

    pub fn phrase(&self) -> &str {
        match self.humeur {
            Humeur::Eteinte | Humeur::Coupee => "Je n’écoute pas",
            Humeur::Reveil => "Je me réveille…",
            Humeur::Veille => "Dis « Ciel » pour me parler",
            Humeur::Ecoute => "Je t’écoute",
            Humeur::Pense => "Je réfléchis…",
            Humeur::Agit => "Je m’en occupe…",
            Humeur::Parle => &self.reponse,
            Humeur::Question => &self.question,
        }
    }
}

fn ordre(quoi: &str, v: &str) -> Option<Ordre> {
    match quoi {
        "volume" => Some(Ordre::Volume {
            valeur: v.parse::<f32>().ok()? / 100.0,
            relatif: v.starts_with(['+', '-']),
        }),
        "musique" => Some(Ordre::Musique(v.into())),
        "mode" => Some(Ordre::Mode(v.into())),
        _ => None,
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn change_de_mode_a_la_voix() {
        let mut p = Parole::default();
        assert_eq!(
            p.lire("faire\tmode\tctf web 1"),
            Some(Ordre::Mode("ctf web 1".into()))
        );
    }

    #[test]
    fn suit_une_conversation() {
        let mut p = Parole::default();
        assert!(!p.micro());
        p.lire("etat\tveille");
        assert!(p.micro() && !p.active());
        p.lire("mot\tquelle heure est-il ?\r\n");
        p.lire("etat\tpense");
        assert_eq!((p.phrase(), p.active()), ("Je réfléchis…", true));
        p.lire("reponse\tIl est 21 heures.");
        p.lire("etat\tparle");
        assert_eq!(p.phrase(), "Il est 21 heures.");
        p.lire("mot\tet demain ?");
        assert_eq!(p.reponse, "");
        p.lire("question\tJe vais cliquer sur « Envoyer ».");
        p.lire("etat\tquestion");
        assert_eq!(p.phrase(), "Je vais cliquer sur « Envoyer ».");
        p.eteindre();
        assert!(!p.micro() && p.question.is_empty());
    }

    #[test]
    fn ordres_pour_la_barre() {
        let mut p = Parole::default();
        let volume = |valeur, relatif| Some(Ordre::Volume { valeur, relatif });
        assert_eq!(p.lire("faire\tvolume\t-10"), volume(-0.1, true));
        assert_eq!(p.lire("faire\tvolume\t30"), volume(0.3, false));
        assert_eq!(p.lire("faire\tvolume\tfort"), None);
        assert_eq!(
            p.lire("faire\tmusique\tpause"),
            Some(Ordre::Musique("pause".into()))
        );
        assert_eq!(p.lire("faire\tformater\tC"), None);
        assert_eq!(p.lire("etat\tinconnu"), None);
    }
}
