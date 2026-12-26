const COLONNE: usize = 50;
pub const TEXTE: f32 = 16.0;
pub const BOUTONS: f32 = 36.0;
pub const BARRES: f32 = 96.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signe {
    Afaire,
    Fait,
    Heure,
    Point,
    Attend,
    Travaille,
    Pret,
    Ferme,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bouton {
    pub mot: String,
    pub vif: bool,
    pub ordre: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Barre {
    pub nom: String,
    pub valeur: f32,
    pub mot: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Element {
    Texte(String),
    Ligne {
        signe: Signe,
        titre: String,
        sous: String,
        droite: String,
        ordre: Option<usize>,
    },
    Boutons(Vec<Bouton>),
    Barres(Vec<Barre>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Champ {
    pub ordre: String,
    pub invite: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Feuille {
    pub elements: Vec<Element>,
    pub ordres: Vec<String>,
    pub champ: Option<Champ>,
}

pub fn lignes(t: &str) -> usize {
    let (mut n, mut large) = (1, 0);
    for m in t.split_whitespace() {
        let l = m.chars().count();
        if large > 0 && large + 1 + l > COLONNE {
            (n, large) = (n + 1, 0);
        }
        large += l + usize::from(large > 0);
        n += large / (COLONNE + 1);
        large %= COLONNE + 1;
    }
    n
}

impl Element {
    pub fn hauteur(&self) -> f32 {
        match self {
            Element::Texte(t) => lignes(t) as f32 * TEXTE + 6.0,
            Element::Ligne { sous, .. } if sous.is_empty() => 30.0,
            Element::Ligne { .. } => 40.0,
            Element::Boutons(_) => BOUTONS,
            Element::Barres(_) => BARRES,
        }
    }
}

impl Feuille {
    pub fn lire(t: &str) -> Feuille {
        let mut f = Feuille::default();
        for l in t.lines() {
            f.ajouter(l);
        }
        f
    }

    fn retenir(&mut self, ordre: &str) -> usize {
        self.ordres.push(ordre.into());
        self.ordres.len() - 1
    }

    fn ajouter(&mut self, l: &str) {
        let m: Vec<&str> = l.split('\t').collect();
        match m[..] {
            ["texte", t] if !t.is_empty() => self.elements.push(Element::Texte(t.into())),
            ["ligne", ordre, signe, titre, sous, droite] => {
                let signe = match signe {
                    "afaire" => Signe::Afaire,
                    "fait" => Signe::Fait,
                    "heure" => Signe::Heure,
                    "attend" => Signe::Attend,
                    "travaille" => Signe::Travaille,
                    "pret" => Signe::Pret,
                    "ferme" => Signe::Ferme,
                    _ => Signe::Point,
                };
                let ordre = (!ordre.is_empty()).then(|| self.retenir(ordre));
                self.elements.push(Element::Ligne {
                    signe,
                    titre: titre.into(),
                    sous: sous.into(),
                    droite: droite.into(),
                    ordre,
                });
            }
            ["boutons" | "choix", ref l @ ..] => {
                let mut b = Vec::new();
                for x in l {
                    if let [ordre, mot, vif] = x.split('|').collect::<Vec<_>>()[..] {
                        b.push(Bouton {
                            mot: mot.into(),
                            vif: vif == "1",
                            ordre: self.retenir(ordre),
                        });
                    }
                }
                self.elements.push(Element::Boutons(b));
            }
            ["barres", ref l @ ..] => {
                let lire = |x: &&str| match x.split('|').collect::<Vec<_>>()[..] {
                    [nom, v, mot] => Some(Barre {
                        nom: nom.into(),
                        valeur: v
                            .parse()
                            .ok()
                            .filter(|v: &f32| v.is_finite() && *v >= 0.0)?,
                        mot: mot.into(),
                    }),
                    _ => None,
                };
                let b = l.iter().filter_map(lire).collect();
                self.elements.push(Element::Barres(b));
            }
            ["champ", ordre, invite] => {
                self.champ = Some(Champ {
                    ordre: ordre.into(),
                    invite: invite.into(),
                });
            }
            _ => {}
        }
    }

    pub fn hauteur(&self) -> f32 {
        self.elements.iter().map(Element::hauteur).sum()
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn lit_une_page() {
        let f = Feuille::lire(
            "choix\tjour|Aujourd’hui|1\tdemain|Demain|0\ntexte\tVendredi\nligne\tagenda:a:1\tafaire\tC++\tRadar\tLundi\nligne\t\theure\tCours\t\t\nchamp\tajoute\tAjouter\n",
        );
        assert_eq!(f.ordres, ["jour", "demain", "agenda:a:1"]);
        assert_eq!(f.champ.as_ref().map(|c| c.ordre.as_str()), Some("ajoute"));
        let Element::Boutons(b) = &f.elements[0] else {
            panic!()
        };
        assert!(b[0].vif && !b[1].vif && b[1].ordre == 1);
        assert!(matches!(
            &f.elements[2],
            Element::Ligne {
                signe: Signe::Afaire,
                ordre: Some(2),
                ..
            }
        ));
        assert!(matches!(&f.elements[3], Element::Ligne { ordre: None, .. }));
        assert_eq!(f.hauteur(), 36.0 + 22.0 + 40.0 + 30.0);
    }

    #[test]
    fn ignore_ce_qui_est_abime() {
        let f = Feuille::lire(
            "texte\nligne\tx\nn’importe quoi\nboutons\tx|y\nbarres\tlun|-3|a\tmar|5|b",
        );
        assert_eq!(f.elements[0], Element::Boutons(Vec::new()));
        let Element::Barres(b) = &f.elements[1] else {
            panic!()
        };
        assert_eq!((b.len(), b[0].valeur), (1, 5.0));
        assert!(f.ordres.is_empty());
    }

    #[test]
    fn compte_les_lignes() {
        assert_eq!(lignes(""), 1);
        assert_eq!(lignes("un deux"), 1);
        assert_eq!(lignes(&"mot ".repeat(13)), 2);
        assert_eq!(lignes(&"x".repeat(120)), 3);
    }
}
