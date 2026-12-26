use super::*;
use crate::sous_titres::SousTitres;
use h1c_barre::feuille::Feuille;
use h1c_barre::format::mention;
use h1c_barre::modes::Mode as Usage;
use h1c_barre::presence::faut_il_regarder;
use h1c_barre::regles::Regle;
use h1c_barre::sons::Son;

const SONNES: &str = "rappels-sonnes";
const SURSIS: f32 = 4.0;

#[derive(Default)]
pub struct Presence {
    vue: Option<Instant>,
    cherche: bool,
    alerte: Option<Instant>,
}

#[derive(Default)]
pub struct Direct {
    machine: Option<SousTitres>,
    pub entendu: String,
    pub traduit: String,
}

impl Direct {
    pub fn actif(&self) -> bool {
        self.machine.is_some()
    }
}

impl Application {
    pub fn ouvrir_page(&mut self, o: Onglet) {
        if !self.ciel.ouvert {
            self.ouvrir_ciel();
        }
        self.choisir(Some(o));
    }

    pub fn charger_page(&mut self) {
        let Some(nom) = self.ciel.page() else { return };
        self.facteur.page(nom);
        if self.ciel.onglet == Some(Onglet::Code) {
            self.facteur.faire(nom, "ouvre", "");
        }
    }

    pub fn recevoir_page(&mut self, nom: &str, f: Option<Feuille>) {
        if self.ciel.page() == Some(nom) {
            self.ciel.recevoir(f);
        }
    }

    pub fn agir_page(&mut self, i: usize) {
        let ordre = self.ciel.feuille.as_ref().and_then(|f| f.ordres.get(i));
        let (Some(nom), Some(ordre)) = (self.ciel.page(), ordre.cloned()) else {
            return;
        };
        if ordre == "messages" {
            return self.revenir();
        }
        if ordre.starts_with("va:") {
            montrer_terminal();
        }
        self.facteur.faire(nom, &ordre, "");
    }

    pub fn revenir(&mut self) {
        self.ciel.vider();
        (self.ciel.message, self.ciel.mail) = (None, false);
        self.ciel.ajuster();
        self.image = Instant::now();
    }

    pub fn ecrire_mail(&mut self) {
        self.revenir();
        self.ciel.mail = true;
        self.charger_page();
    }

    pub fn ouvrir_message(&mut self, i: usize) {
        let Some(p) = self.ciel.piles.get(i) else {
            return;
        };
        let m = p.dernier.clone();
        self.revenir();
        self.ciel.message = Some(m);
        self.ciel.ajuster();
    }

    pub fn ecrire_ciel(&mut self, c: char) {
        const LONGUEUR: usize = 600;
        match c {
            _ if self.ciel.attente => return,
            '\r' => return self.envoyer_ciel(),
            '\u{8}' => {
                self.ciel.champ.pop();
            }
            '\u{7f}' => self.ciel.champ.clear(),
            '\u{16}' => return self.facteur.coller(),
            c if !c.is_control() && self.ciel.champ.chars().count() < LONGUEUR => {
                self.ciel.champ.push(c);
            }
            _ => return,
        }
        self.chercher_ciel();
    }

    pub fn coller_ciel(&mut self, t: &str) {
        if self.ciel.ouvert && self.ciel.invite().is_some() {
            let t: String = t.split_whitespace().collect::<Vec<_>>().join(" ");
            self.ciel.champ.extend(t.chars().take(400));
            self.chercher_ciel();
        }
    }

    fn chercher_ciel(&mut self) {
        if self.ciel.onglet == Some(Onglet::Copies) {
            self.ciel.defiler(0.0);
            self.ciel.ajuster();
            self.image = Instant::now();
        }
        self.peindre_ciel();
    }

    fn envoyer_ciel(&mut self) {
        let t = self.ciel.champ.trim().to_string();
        if t.is_empty() || self.ciel.onglet == Some(Onglet::Copies) {
            return;
        }
        self.ciel.champ.clear();
        if self.ciel.onglet == Some(Onglet::Parler) {
            self.parler(&format!("texte {t}"));
        } else if let Some(m) = self.ciel.message.clone() {
            self.facteur.copier(t);
            ouvrir_avis(&m.cible);
            let mot = "Colle-la dans la conversation avec Ctrl+V.";
            self.dire_ici("Ta réponse est copiée", mot, &m.cible);
            return self.fermer_ciel();
        } else if let Some(nom) = self.ciel.page() {
            let champ = self.ciel.feuille.as_ref().and_then(|f| f.champ.clone());
            let Some(champ) = champ else { return };
            self.ciel.attente = true;
            self.facteur.faire(nom, &champ.ordre, &t);
        }
        self.peindre_ciel();
    }

    pub fn expliquer(&mut self) {
        if self.ciel.ouvert && self.ciel.onglet == Some(Onglet::Code) {
            self.facteur.page("code");
        } else {
            self.dire_ici("Code", "Ton code est expliqué dans Ciel.", "h1c:code");
        }
    }

    pub fn basculer_direct(&mut self) {
        if let Some(m) = std::mem::take(&mut self.direct).machine {
            m.arreter();
        } else if let Some(m) = SousTitres::lancer(self.facteur) {
            self.direct = Direct {
                machine: Some(m),
                entendu: "Lance une vidéo ou un son.".into(),
                traduit: "Je me prépare à écouter le PC…".into(),
            };
        } else {
            let mot = "Le moteur d’écoute ne démarre pas.";
            self.dire_ici("Sous-titres", mot, "");
        }
        self.ciel.sous_titres = self.direct.actif();
        self.peindre_fiche();
    }

    pub fn sous_titrer(&mut self, l: &str) {
        if !self.direct.actif() {
            return;
        }
        match l.split_once('\t') {
            Some(("vo", t)) => self.direct.entendu = t.into(),
            Some(("vf", t)) => self.direct.traduit = t.into(),
            _ => return,
        }
        self.peindre_fiche();
    }

    pub fn finir_direct(&mut self) {
        if self.direct.actif() {
            self.basculer_direct();
        }
    }

    pub fn suivre_pages(&mut self) {
        let s = self.heure.seconde;
        self.sonner_rappels();
        let n = systeme::lire("demandes").trim().parse().unwrap_or(0);
        if n > self.ciel.demandes {
            self.son(Son::Avis);
            let mot = "Un agent attend ton accord. Clique pour répondre.";
            self.dire_ici("Agents", mot, "h1c:agents");
        }
        let change = n != self.ciel.demandes;
        self.ciel.demandes = n;
        if !self.ciel.ouvert || self.ciel.attente {
            return;
        }
        match self.ciel.onglet {
            Some(Onglet::Agents) if change || s.is_multiple_of(4) => self.facteur.page("agents"),
            Some(Onglet::Musique) if s.is_multiple_of(4) && self.prise.is_none() => {
                self.facteur.sources();
            }
            _ => {}
        }
    }

    fn sonner_rappels(&mut self) {
        let t = systeme::lire("rappels");
        if t.is_empty() {
            return;
        }
        let vieux = systeme::lire(SONNES).trim().parse().unwrap_or(0u64);
        let maintenant = systeme::maintenant();
        let mut dernier = vieux;
        for (quand, quoi) in t.lines().filter_map(|l| l.split_once('\t')) {
            let Ok(quand) = quand.parse::<u64>() else {
                continue;
            };
            if quand > vieux && quand <= maintenant {
                dernier = dernier.max(quand);
                systeme::sonner(Son::FinCombat);
                self.dire_ici("Rappel", quoi, "h1c:carnet");
                let qui = mention(systeme::prenom(), "", ", ");
                self.parler(&format!("dis {qui}tu m’as demandé de te rappeler : {quoi}"));
            }
        }
        if dernier != vieux {
            systeme::ecrire(SONNES, &dernier.to_string());
        }
    }

    pub fn garder_place(&mut self) {
        let jeu = self.amb.garde.mode == Usage::Jeu || systeme::jeu_exclusif();
        if !self.amb.regles.a(Regle::Presence) || self.amb.verrouille() || jeu {
            self.presence.alerte = None;
            return;
        }
        if let Some(d) = self.presence.alerte {
            if systeme::repos() < SURSIS as u32 {
                self.presence.alerte = None;
            } else if d.elapsed().as_secs_f32() >= SURSIS {
                self.presence = Presence::default();
                self.verrouiller();
            }
            return;
        }
        let depuis = self.presence.vue.map(|v| v.elapsed().as_secs());
        if !self.presence.cherche && faut_il_regarder(systeme::repos(), depuis) {
            self.presence.cherche = true;
            self.facteur.presence();
        }
    }

    pub fn noter_presence(&mut self, parti: bool) {
        self.presence.cherche = false;
        self.presence.vue = Some(Instant::now());
        if parti && self.amb.regles.a(Regle::Presence) && !self.amb.verrouille() {
            self.presence.alerte = Some(Instant::now());
            self.son(Son::Batterie);
            let mot = "Je verrouille dans quelques secondes. Bouge la souris pour rester.";
            self.dire_ici("Je ne te vois plus", mot, "");
        }
    }
}
