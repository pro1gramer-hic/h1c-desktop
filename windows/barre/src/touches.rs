#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ordre {
    Lanceur,
    Neuf,
    Suivante,
    Precedente,
    Valider,
    Annuler,
    Raccourcis,
    Fiche,
    Verrou,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Verdict {
    pub avaler: bool,
    pub masquer: bool,
    pub ordre: Option<Ordre>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Tenues {
    pub alt: bool,
    pub win: bool,
    pub maj: bool,
    pub ctrl: bool,
}

#[derive(Debug, Default)]
pub struct Touches {
    seule: bool,
    choix: bool,
    prise: Option<u32>,
}

pub const NEUTRE: u32 = 0xe8;
const TAB: u32 = 0x09;
const ECHAP: u32 = 0x1b;
const GAUCHE: u32 = 0x25;
const DROITE: u32 = 0x27;
const H: u32 = 0x48;
const P: u32 = 0x50;
const WIN: [u32; 2] = [0x5b, 0x5c];
const ALT: [u32; 2] = [0x12, 0xa4];

impl Touches {
    pub fn touche(&mut self, vk: u32, bas: bool, t: Tenues) -> Verdict {
        if WIN.contains(&vk) {
            if bas {
                self.seule |= !t.win;
                return Verdict::default();
            }
            let seule = std::mem::take(&mut self.seule);
            return Verdict {
                avaler: seule,
                masquer: seule,
                ordre: seule.then_some(Ordre::Neuf),
            };
        }
        if vk == NEUTRE {
            return Verdict::default();
        }
        self.seule = false;
        if ALT.contains(&vk) && !bas && std::mem::take(&mut self.choix) {
            return Verdict {
                ordre: Some(Ordre::Valider),
                ..Verdict::default()
            };
        }
        if !bas {
            let avaler = self.prise == Some(vk);
            if avaler {
                self.prise = None;
            }
            return Verdict {
                avaler,
                ..Verdict::default()
            };
        }
        let encore = self.prise == Some(vk);
        let ordre = match vk {
            TAB if t.win && !t.alt && !t.ctrl => Ordre::Lanceur,
            TAB if t.alt && !t.win && !t.ctrl && t.maj => Ordre::Precedente,
            TAB if t.alt && !t.win && !t.ctrl => Ordre::Suivante,
            ECHAP if self.choix && t.alt => Ordre::Annuler,
            GAUCHE if self.choix && t.alt => Ordre::Precedente,
            DROITE if self.choix && t.alt => Ordre::Suivante,
            ECHAP if t.win && !t.alt && !t.ctrl && !t.maj => Ordre::Verrou,
            H if t.win && !t.alt && !t.ctrl && !t.maj => Ordre::Raccourcis,
            P if t.win && t.maj && !t.alt && !t.ctrl => Ordre::Fiche,
            _ => return Verdict::default(),
        };
        let unique = matches!(
            ordre,
            Ordre::Lanceur | Ordre::Raccourcis | Ordre::Fiche | Ordre::Verrou
        );
        let masquer = !self.choix && !encore;
        self.choix = !unique && ordre != Ordre::Annuler;
        self.prise = Some(vk);
        Verdict {
            avaler: true,
            masquer,
            ordre: (!unique || !encore).then_some(ordre),
        }
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    const RIEN: Tenues = Tenues {
        alt: false,
        win: false,
        maj: false,
        ctrl: false,
    };
    const AVEC_ALT: Tenues = Tenues { alt: true, ..RIEN };
    const AVEC_WIN: Tenues = Tenues { win: true, ..RIEN };

    #[test]
    fn win_seule_montre_les_bureaux() {
        let mut t = Touches::default();
        for _ in 0..3 {
            assert_eq!(t.touche(0x5b, true, RIEN), Verdict::default());
            t.touche(0x5b, true, AVEC_WIN);
            assert_eq!(t.touche(NEUTRE, true, AVEC_WIN), Verdict::default());
            let v = t.touche(0x5b, false, AVEC_WIN);
            assert_eq!((v.ordre, v.avaler), (Some(Ordre::Neuf), true));
        }
        assert_eq!(t.touche(0x5b, false, RIEN), Verdict::default());
    }

    #[test]
    fn win_avec_une_lettre_reste_a_windows() {
        let mut t = Touches::default();
        t.touche(0x5b, true, RIEN);
        assert_eq!(t.touche(0x45, true, AVEC_WIN), Verdict::default());
        assert_eq!(t.touche(0x5b, false, AVEC_WIN), Verdict::default());
    }

    #[test]
    fn win_tab_ouvre_le_lanceur_une_fois() {
        let mut t = Touches::default();
        t.touche(0x5b, true, RIEN);
        assert_eq!(t.touche(0x09, true, AVEC_WIN).ordre, Some(Ordre::Lanceur));
        let v = t.touche(0x09, true, AVEC_WIN);
        assert_eq!((v.ordre, v.avaler), (None, true));
        assert!(t.touche(0x09, false, AVEC_WIN).avaler);
        assert_eq!(t.touche(0x5b, false, AVEC_WIN), Verdict::default());
    }

    #[test]
    fn win_h_et_win_maj_p_sont_a_nous() {
        let mut t = Touches::default();
        t.touche(0x5b, true, RIEN);
        let v = t.touche(0x48, true, AVEC_WIN);
        assert_eq!((v.ordre, v.avaler), (Some(Ordre::Raccourcis), true));
        assert_eq!(t.touche(0x48, true, AVEC_WIN).ordre, None);
        assert!(t.touche(0x48, false, AVEC_WIN).avaler);
        assert_eq!(t.touche(0x50, true, AVEC_WIN), Verdict::default());
        let maj = Tenues {
            maj: true,
            ..AVEC_WIN
        };
        assert_eq!(t.touche(0x50, true, maj).ordre, Some(Ordre::Fiche));
        assert_eq!(t.touche(0x5b, false, maj).ordre, None);
        assert_eq!(t.touche(0x48, true, RIEN), Verdict::default());
    }

    #[test]
    fn win_echap_verrouille() {
        let mut t = Touches::default();
        t.touche(0x5b, true, RIEN);
        let v = t.touche(0x1b, true, AVEC_WIN);
        assert_eq!((v.ordre, v.avaler), (Some(Ordre::Verrou), true));
        assert_eq!(t.touche(0x1b, true, AVEC_WIN).ordre, None);
        assert_eq!(t.touche(0x5b, false, AVEC_WIN).ordre, None);
        assert_eq!(t.touche(0x1b, true, RIEN), Verdict::default());
    }

    #[test]
    fn alt_tab_du_debut_a_la_fin() {
        let mut t = Touches::default();
        t.touche(0xa4, true, RIEN);
        let v = t.touche(0x09, true, AVEC_ALT);
        assert_eq!((v.ordre, v.masquer), (Some(Ordre::Suivante), true));
        assert!(t.touche(0x09, false, AVEC_ALT).avaler);
        let v = t.touche(
            0x09,
            true,
            Tenues {
                maj: true,
                ..AVEC_ALT
            },
        );
        assert_eq!((v.ordre, v.masquer), (Some(Ordre::Precedente), false));
        let v = t.touche(0xa4, false, AVEC_ALT);
        assert_eq!((v.ordre, v.avaler), (Some(Ordre::Valider), false));
        assert_eq!(t.touche(0xa4, false, AVEC_ALT), Verdict::default());
    }

    #[test]
    fn echap_annule() {
        let mut t = Touches::default();
        t.touche(0x09, true, AVEC_ALT);
        let v = t.touche(0x1b, true, AVEC_ALT);
        assert_eq!((v.ordre, v.avaler), (Some(Ordre::Annuler), true));
        assert_eq!(t.touche(0xa4, false, AVEC_ALT).ordre, None);
        assert_eq!(t.touche(0x1b, true, RIEN), Verdict::default());
    }

    #[test]
    fn tab_normal_passe() {
        let mut t = Touches::default();
        assert_eq!(t.touche(0x09, true, RIEN), Verdict::default());
        assert_eq!(t.touche(0x09, false, RIEN), Verdict::default());
    }
}
