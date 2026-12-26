use super::*;
use crate::annonces;
use crate::carte::{Carte, HAUTEUR, LARGEUR};
use crate::code;
use crate::musique::{COTE, Jaquette, Morceau, PETIT};
use crate::radios::Ondes;
use crate::rendu::Image;
use crate::rideau::{Ligne, Rideau, Scene};
use crate::systeme::{self, dernier_geste};
use crate::vues::Saisie;
use h1c_barre::bandeaux::{Bandeaux, Guetteur};
use h1c_barre::format::mention;
use h1c_barre::infos::{Infos, Sante, Service};
use h1c_barre::messages::Avis;
use h1c_barre::modes::{Consigne, Garde, Mode as Usage};
use h1c_barre::regles::{Regle, Regles};
use h1c_barre::reperage::{DESCENTE, Pose, Reperage, pose};
use h1c_barre::reseaux::cle_valable;
use h1c_barre::sons::Son;
use h1c_barre::verrou::{Effet, frappe};
use std::collections::HashSet;
use std::sync::Arc;

const FONDU: f32 = 0.7;
const INACTIF: u32 = 300;

const MARQUE: &str = "verrouille";

pub struct Ambiance {
    pub regles: Regles,
    pub garde: Garde,
    pub combat: Option<u64>,
    pub ondes: Ondes,
    pub souci: String,
    pub saisie: Option<Saisie>,
    pub demarrage: bool,
    pub nom: String,
    avant: Palette,
    but: Palette,
    depuis: Option<Instant>,
    rideau: Option<Rideau>,
    dit: bool,
    bandeaux: Bandeaux,
    guetteur: Guetteur,
    muettes: HashSet<String>,
    survol: Option<usize>,
    image: Instant,
    faible: bool,
    couche: Option<Instant>,
    reperage: Reperage,
    carte: Option<(Carte, Instant)>,
    acquis: bool,
    pub flou: Option<Image>,
    contour: isize,
}

impl Ambiance {
    pub fn lire() -> Ambiance {
        let nom = lire_teinte();
        let p = palette(&nom);
        Ambiance {
            regles: Regles::lire(&systeme::lire("regles")),
            garde: Garde::lire(&systeme::lire("mode")),
            combat: systeme::lire("combat")
                .trim()
                .parse()
                .ok()
                .filter(|&f: &u64| f > systeme::maintenant()),
            ondes: Ondes::default(),
            souci: String::new(),
            saisie: None,
            demarrage: false,
            nom,
            avant: p,
            but: p,
            depuis: None,
            rideau: None,
            dit: false,
            bandeaux: Bandeaux::default(),
            guetteur: Guetteur::default(),
            muettes: HashSet::new(),
            survol: None,
            image: Instant::now(),
            faible: false,
            couche: None,
            reperage: Reperage::default(),
            carte: None,
            acquis: false,
            flou: None,
            contour: 0,
        }
    }

    pub fn a_un_rideau(&self) -> bool {
        self.rideau.is_some()
    }

    pub fn reste(&self) -> Option<u64> {
        self.combat.map(|f| f.saturating_sub(systeme::maintenant()))
    }

    pub fn verrouille(&self) -> bool {
        self.rideau
            .as_ref()
            .is_some_and(|r| r.scene == Scene::Verrou)
    }

    fn calme(&self) -> bool {
        self.verrouille()
            || self.regles.a(Regle::Calme)
            || self.garde.mode.calme()
            || self.combat.is_some()
    }
}

fn lire_teinte() -> String {
    match systeme::lire("palette").trim() {
        n @ ("arcade" | "modele") => n.into(),
        _ => "fond".into(),
    }
}

fn atelier(dossier: &str) -> bool {
    let mut mots = vec!["-w", "new", "-p", "Atelier Claude"];
    if !dossier.is_empty() {
        mots.extend(["wsl.exe", "-d", "Ubuntu", "--cd", dossier, "--"]);
        mots.extend(["env", "ATELIER_TOUS=1", "zsh", "-ic", "atelier"]);
    }
    systeme::terminal(&mots)
}

impl Application {
    pub fn commencer(&mut self, session: bool) {
        systeme::chaleur(self.amb.garde.mode == Usage::Nuit);
        machine::eveil(self.eveil || self.amb.garde.mode.eveil());
        self.teindre();
        self.facteur.bannieres();
        self.facteur.avis();
        if !session && systeme::lire(MARQUE) == "oui" {
            systeme::verrouiller();
        }
        systeme::ecrire(MARQUE, "");
        if session {
            let briefing = self.amb.regles.a(Regle::Briefing);
            self.lever_rideau(if briefing {
                Scene::Briefing
            } else {
                Scene::Accueil
            });
        }
    }

    pub fn son(&self, s: Son) {
        if self.amb.regles.a(Regle::Sons) && self.amb.garde.mode != Usage::Nuit {
            systeme::sonner(s);
        }
    }

    pub fn annoncer(&self, s: Son, cle: &str) {
        if self.amb.regles.a(Regle::Sons) && self.amb.garde.mode != Usage::Nuit {
            systeme::annoncer(s, cle);
        }
    }

    fn couleur_du_moment(&self) -> Palette {
        let p = palette(&self.amb.nom);
        if self.amb.combat.is_some() {
            return p.combat();
        }
        if let Some(j) = self.pochette() {
            return p.chanson(j.couleur, j.fond);
        }
        self.amb.garde.mode.accent().map_or(p, |c| p.teintee(c))
    }

    fn pochette(&self) -> Option<Arc<Jaquette>> {
        self.musique
            .as_ref()
            .filter(|m| m.joue && self.amb.regles.a(Regle::Musique))
            .and_then(|m| m.jaquette.clone())
    }

    pub fn contourer(&mut self) {
        let teinte = (self.amb.but != palette(&self.amb.nom)).then_some(self.amb.but.accent);
        if self.amb.contour != self.active {
            self.effacer_contour();
        }
        self.amb.contour = self.active;
        systeme::contourer(self.active, teinte);
    }

    pub fn effacer_contour(&self) {
        systeme::contourer(self.amb.contour, None);
    }

    pub fn animer_carte(&mut self) -> u32 {
        let t = self.depart.elapsed().as_secs_f32();
        let cle = self.musique.as_ref().filter(|m| m.joue).map(Morceau::cle);
        let image = self.musique.as_ref().is_some_and(|m| m.jaquette.is_some());
        if self.amb.reperage.suivre(cle.as_deref(), t, image) {
            self.montrer_carte();
        }
        let Some(age) = self.amb.carte.as_ref().map(|c| c.1.elapsed().as_secs_f32()) else {
            return 0;
        };
        if age >= DESCENTE && !std::mem::replace(&mut self.amb.acquis, true) {
            self.son(Son::Acquis);
        }
        let Some(pose) = pose(if mouvement() { age } else { age.max(1.0) }) else {
            self.amb.carte = None;
            let _ = unsafe { ShowWindow(self.fenetre_carte, SW_HIDE) };
            return 0;
        };
        self.peindre_carte(pose);
        u32::from(pose.bouge)
    }

    fn montrer_carte(&mut self) {
        let permis = self.amb.regles.a(Regle::Musique) && !self.amb.calme();
        if !permis || self.plein || self.amb.a_un_rideau() {
            return;
        }
        let entier = |m: &&Morceau| m.jaquette.is_some() || !m.artiste.is_empty();
        let Some(m) = self.musique.as_ref().filter(entier) else {
            return;
        };
        let e = echelle(self.barre);
        let (l, h) = ((LARGEUR * e).round() as u32, (HAUTEUR * e).round() as u32);
        if self.s_carte.redimensionner((l, h), e).is_err() {
            renaitre();
        }
        let j = m.jaquette.as_ref();
        let carte = Carte {
            titre: m.titre.clone(),
            artiste: m.artiste.clone(),
            image: j.and_then(|j| self.s_carte.charger(&j.pixels, (COTE, COTE)).ok()),
            flou: j.and_then(|j| self.s_carte.charger(&j.flou, (PETIT, PETIT)).ok()),
        };
        self.amb.carte = Some((carte, Instant::now()));
        self.amb.acquis = false;
        let messages = !self.amb.bandeaux.l.is_empty();
        let ecart = ((if messages { 400.0 } else { 84.0 }) * e) as i32;
        if let Some(p) = pose(0.0) {
            self.peindre_carte(p);
        }
        unsafe {
            let _ = SetWindowPos(
                self.fenetre_carte,
                Some(HWND_TOPMOST),
                self.zone.right - l as i32 - ecart,
                self.zone.bottom + (6.0 * e) as i32,
                l as i32,
                h as i32,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
    }

    fn peindre_carte(&self, pose: Pose) {
        let Some((c, _)) = &self.amb.carte else {
            return;
        };
        let r = self
            .s_carte
            .dessiner(&self.r, true, |t| c.dessiner(t, &self.palette, pose));
        if r.is_err() {
            renaitre();
        }
    }

    pub fn teindre(&mut self) {
        let but = self.couleur_du_moment();
        if but == self.amb.but {
            return;
        }
        (self.amb.avant, self.amb.but) = (self.palette, but);
        self.amb.depuis = Some(Instant::now());
        self.contourer();
        let base = palette(&self.amb.nom);
        let voulue = (but != base).then(|| [but.accent, but.second, but.encre].map(Couleur::hexa));
        self.facteur.couleurs(voulue);
    }

    pub fn relire(&mut self) {
        self.amb.nom = lire_teinte();
        self.teindre();
    }

    pub fn animer_teinte(&mut self) -> u32 {
        let Some(d) = self.amb.depuis else { return 0 };
        let t = if mouvement() {
            (d.elapsed().as_secs_f32() / FONDU).min(1.0)
        } else {
            1.0
        };
        self.palette = self.amb.avant.vers(self.amb.but, t);
        if t >= 1.0 {
            self.amb.depuis = None;
            self.voiler();
        }
        self.peindre();
        self.peindre_calque();
        self.peindre_bandeaux();
        self.peindre_fiche();
        1
    }

    pub fn voiler(&self) {
        voile(self.barre, self.palette.encre.a(0.66));
        voile(self.verre, self.palette.encre.a(0.36));
        voile(self.verre_calque, self.palette.encre.a(0.8));
    }

    pub fn obeir(&mut self, c: Consigne) {
        if self.amb.verrouille() {
            return;
        }
        self.baisser_rideau();
        match c {
            Consigne::Passer(m, nom) => self.passer(m, &nom),
            Consigne::Combat(n) => self.combattre(n),
            Consigne::Dire(t) => self.parler(&t),
            Consigne::Regler(r, oui) => {
                if self.amb.regles.a(r) != oui {
                    self.regler_regle(r);
                }
            }
            Consigne::Montrer("verrou") => self.verrouiller(),
            Consigne::Montrer("accueil") => self.lever_rideau(Scene::Accueil),
            Consigne::Montrer("veille") => self.lever_rideau(Scene::Veille),
            Consigne::Montrer("raccourcis") => self.lever_rideau(Scene::Raccourcis),
            Consigne::Montrer("briefing") => self.lever_rideau(Scene::Briefing),
            Consigne::Montrer("wifi") => self.ouvrir(Quoi::Wifi),
            Consigne::Montrer("bluetooth") => self.ouvrir(Quoi::Bluetooth),
            Consigne::Montrer(_) => self.ouvrir(Quoi::Reglages),
        }
    }

    pub fn passer(&mut self, m: Usage, nom: &str) {
        let avant = std::mem::take(&mut self.amb.garde);
        if let Some(n) = avant.energie {
            machine::regler_energie(n);
        }
        if let Some(n) = avant.lumiere {
            etat::LUMINOSITE.store(i32::from(n), Relaxed);
        }
        if m == Usage::Normal && self.amb.combat.is_some() {
            self.arreter_combat(false);
        }
        let mut g = Garde {
            mode: m,
            debut: systeme::maintenant(),
            ..Default::default()
        };
        if m == Usage::Ctf {
            let h = self.heure;
            let jour = format!("epreuve-{}-{:02}-{:02}", h.annee, h.mois, h.jour);
            let nom = if nom.is_empty() { &jour } else { nom };
            if let Some(d) = systeme::dossier_ctf(nom) {
                g.dossier = d.to_string_lossy().into_owned();
            }
        }
        if let Some(n) = m.puissance() {
            g.energie = machine::lire_energie();
            machine::regler_energie(n);
        }
        if let Some(n) = m.lumiere() {
            g.lumiere = avant.lumiere.or_else(machine::lire_luminosite);
            etat::LUMINOSITE.store(i32::from(n), Relaxed);
        }
        systeme::ecrire("mode", &g.ecrire());
        self.amb.garde = g;
        systeme::chaleur(m == Usage::Nuit);
        machine::eveil(self.eveil || m.eveil());
        if !m.ecoute() {
            self.voix.dire("couper");
        } else if !avant.mode.ecoute() && voix::voulue() {
            self.parler("ecouter");
        }
        let dossier = self.amb.garde.dossier.clone();
        let mot = match m {
            Usage::Normal => "Tout est revenu comme avant.",
            Usage::Ctf => "Tes téléchargements vont dans le dossier de l’épreuve.",
            Usage::Ia => "Atelier ouvert, pleine puissance, le PC reste éveillé.",
            Usage::Code => "VS Code et l’atelier sont ouverts.",
            Usage::Jeu => "Pleine puissance. Ciel et les messages se taisent.",
            Usage::Focus => "Plus de messages ni de paroles.",
            Usage::Nuit => "Écran plus doux, plus de sons ni de messages.",
        };
        if m == Usage::Code {
            dock::lancer("Microsoft.VisualStudioCode");
        }
        let ouvert = match m {
            Usage::Ctf | Usage::Ia | Usage::Code => atelier(&dossier),
            _ => true,
        };
        self.son(Son::Mode);
        self.dire_ici(&format!("Mode {}", m.nom()), mot, &dossier);
        if !ouvert {
            self.dire_ici("Atelier", "Le terminal ne s’est pas ouvert.", "");
        }
        self.teindre();
        self.peindre();
    }

    pub fn combattre(&mut self, minutes: u64) {
        let fin = systeme::maintenant() + minutes * 60;
        self.amb.combat = Some(fin);
        systeme::ecrire("combat", &fin.to_string());
        self.annoncer(Son::Combat, "combat");
        self.teindre();
        self.peindre();
    }

    pub fn arreter_combat(&mut self, gagne: bool) {
        self.amb.combat = None;
        systeme::ecrire("combat", "");
        if gagne {
            self.annoncer(Son::FinCombat, "finCombat");
            self.dire_ici("Combat", "Mission accomplie. Respire un peu.", "");
        } else {
            self.son(Son::FinCombat);
        }
        self.teindre();
        self.peindre();
    }

    pub fn dire_ici(&mut self, appli: &str, texte: &str, cible: &str) {
        self.amb.bandeaux.ajouter(Avis {
            id: 0,
            appli: appli.into(),
            cible: cible.into(),
            texte: texte.into(),
            age: 0,
        });
        self.placer_bandeaux();
    }

    pub fn ranges(&mut self, noms: &[String]) {
        let d = self.amb.garde.dossier.clone();
        for n in noms {
            self.dire_ici("Rangé dans l’épreuve", n, &d);
        }
    }

    pub fn taire(&mut self, l: HashSet<String>) {
        self.amb.muettes = l;
    }

    pub fn arrivees(&mut self, l: &[Avis]) {
        let neufs = self.amb.guetteur.nouveaux(l);
        if self.amb.calme() || self.plein {
            return;
        }
        let mut sonne = false;
        for a in neufs {
            if !self.amb.muettes.contains(&a.cible) {
                self.amb.bandeaux.ajouter(a);
                sonne = true;
            }
        }
        if sonne {
            self.son(Son::Avis);
            self.placer_bandeaux();
        }
    }

    fn placer_bandeaux(&mut self) {
        let n = self.amb.bandeaux.l.len();
        if n == 0 {
            let _ = unsafe { ShowWindow(self.fenetre_bandeaux, SW_HIDE) };
            return;
        }
        let e = echelle(self.barre);
        let l = (annonces::LARGEUR * e).round() as u32;
        let h = (annonces::hauteur(n) * e).round() as u32;
        if self.s_bandeaux.redimensionner((l, h), e).is_err() {
            renaitre();
        }
        let cibles = self.amb.bandeaux.l.iter().map(|b| b.avis.cible.as_str());
        let icones = cibles
            .filter(|c| !c.is_empty())
            .map(|c| annonces::adresse(c).to_string())
            .collect();
        self.dock.vouloir(icones, self.barre.0 as isize, DESSIN);
        self.amb.image = Instant::now();
        self.peindre_bandeaux();
        let ecart = (12.0 * e) as i32;
        unsafe {
            let _ = SetWindowPos(
                self.fenetre_bandeaux,
                Some(HWND_TOPMOST),
                self.zone.right - l as i32 - ecart,
                self.zone.bottom + ecart,
                l as i32,
                h as i32,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
    }

    pub fn peindre_bandeaux(&mut self) {
        if self.amb.bandeaux.l.is_empty() {
            return;
        }
        let a = &self.amb;
        let r = self.s_bandeaux.dessiner(&self.r, true, |t| {
            annonces::dessiner(t, &self.palette, &self.dock, &a.bandeaux);
        });
        if r.is_err() {
            renaitre();
        }
    }

    pub fn animer_bandeaux(&mut self) -> u32 {
        if self.amb.bandeaux.l.is_empty() {
            return 0;
        }
        let dt = self.amb.image.elapsed().as_secs_f32().min(0.5);
        self.amb.image = Instant::now();
        if self.amb.bandeaux.avancer(dt, self.amb.survol) {
            self.amb.survol = None;
            self.placer_bandeaux();
        }
        if self.amb.bandeaux.bouge() {
            self.peindre_bandeaux();
            return 1;
        }
        0
    }

    pub fn souris_bandeaux(&mut self, m: u32, l: LPARAM) {
        let y = f32::from((l.0 >> 16) as i16) / echelle(self.barre);
        let ici = annonces::sous(y, self.amb.bandeaux.l.len());
        match (m, ici) {
            (WM_LBUTTONUP | WM_RBUTTONUP, Some(i)) => {
                let a = self.amb.bandeaux.retirer(i);
                self.amb.survol = None;
                self.placer_bandeaux();
                if let Some(a) = a.filter(|_| m == WM_LBUTTONUP) {
                    match a.cible.as_str() {
                        "h1c:agents" => self.ouvrir_page(Onglet::Agents),
                        "h1c:carnet" => self.ouvrir_page(Onglet::Carnet),
                        "h1c:code" => self.ouvrir_page(Onglet::Code),
                        cible => ouvrir_avis(cible),
                    }
                }
            }
            (WM_MOUSEMOVE, _) => {
                let mut suivi = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: self.fenetre_bandeaux,
                    dwHoverTime: 0,
                };
                let _ = unsafe { TrackMouseEvent(&mut suivi) };
                self.viser_bandeau(ici);
            }
            _ => {}
        }
    }

    pub fn viser_bandeau(&mut self, i: Option<usize>) {
        if self.amb.survol != i {
            self.amb.survol = i;
            self.amb.image = Instant::now();
        }
    }

    pub fn lever_rideau(&mut self, scene: Scene) {
        if self.amb.verrouille() {
            return;
        }
        self.fermer();
        self.fermer_ciel();
        self.cacher_calque();
        let (l, h) = unsafe {
            (
                GetSystemMetrics(SM_CXSCREEN) as u32,
                GetSystemMetrics(SM_CYSCREEN) as u32,
            )
        };
        let e = echelle(self.barre);
        if self.s_rideau.redimensionner((l, h), e).is_err() {
            renaitre();
        }
        let mut r = Rideau::nouveau(scene, dernier_geste());
        match scene {
            Scene::Briefing => self.preparer(&mut r),
            Scene::Accueil => r.salut = self.salut(),
            Scene::Depart => {
                r.salut = format!("À tout à l’heure{}.", mention(systeme::prenom(), ", ", ""));
            }
            Scene::Veille | Scene::Verrou | Scene::Raccourcis => {}
        }
        if matches!(scene, Scene::Briefing | Scene::Accueil) {
            self.annoncer(Son::Ouverture, "ouverture");
        }
        r.bouge = self.fluide();
        self.amb.rideau = Some(r);
        self.eclairer_jaquette();
        self.peindre_rideau();
        let options = SWP_SHOWWINDOW
            | if scene == Scene::Veille {
                SWP_NOACTIVATE
            } else {
                SET_WINDOW_POS_FLAGS(0)
            };
        unsafe {
            let f = self.fenetre_rideau;
            let _ = SetWindowPos(f, Some(HWND_TOPMOST), 0, 0, l as i32, h as i32, options);
            if matches!(
                scene,
                Scene::Briefing | Scene::Accueil | Scene::Verrou | Scene::Raccourcis
            ) {
                let _ = SetForegroundWindow(f);
            }
        }
    }

    fn salut(&self) -> String {
        let jour = (5..18).contains(&self.heure.heure);
        let bon = if jour { "Bonjour" } else { "Bonsoir" };
        format!("{bon}{}.", mention(systeme::prenom(), " ", ""))
    }

    pub fn verrouiller(&mut self) {
        if self.amb.verrouille() {
            return;
        }
        self.fermer();
        let seul = unsafe { GetSystemMetrics(SM_CMONITORS) } == 1;
        if code::existe() && seul && !systeme::jeu_exclusif() {
            self.voix.dire("couper");
            self.lever_rideau(Scene::Verrou);
            guet::VERROU.store(true, Relaxed);
            systeme::ecrire(MARQUE, "oui");
        } else {
            self.lever_rideau(Scene::Depart);
        }
        self.annoncer(Son::Fermeture, "verrou");
    }

    fn liberer_verrou(&mut self) {
        guet::VERROU.store(false, Relaxed);
        systeme::ecrire(MARQUE, "");
        self.amb.rideau = None;
        let _ = unsafe { ShowWindow(self.fenetre_rideau, SW_HIDE) };
        if voix::voulue() && self.amb.garde.mode.ecoute() {
            self.parler("ecouter");
        }
    }

    pub fn taper_code(&mut self, vk: u32) {
        let Some(r) = self
            .amb
            .rideau
            .as_mut()
            .filter(|r| r.scene == Scene::Verrou)
        else {
            return;
        };
        let s = &mut r.serrure;
        let Some(f) = frappe(vk).filter(|_| s.saisie.restants() > 0) else {
            return;
        };
        match s.saisie.taper(f) {
            Effet::Rien => return,
            Effet::Touche => s.toucher(),
            Effet::Verifier(c) if code::juste(&c) => {
                self.liberer_verrou();
                return self.lever_rideau(Scene::Accueil);
            }
            Effet::Verifier(_) => {
                let fini = s.rater();
                self.son(if fini { Son::Intrusion } else { Son::Batterie });
            }
        }
        self.peindre_rideau();
    }

    fn tenir_verrou(&self) {
        let options = SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW;
        unsafe {
            let f = self.fenetre_rideau;
            let _ = SetWindowPos(f, Some(HWND_TOPMOST), 0, 0, 0, 0, options);
            let _ = SetForegroundWindow(f);
        }
    }

    pub fn session(&mut self, verrouillee: bool) {
        let nuit = |d: Instant| d.elapsed().as_secs() < 12;
        if verrouillee {
            if self.amb.verrouille() {
                return self.liberer_verrou();
            }
            let part = self
                .amb
                .rideau
                .as_ref()
                .is_some_and(|r| r.scene == Scene::Depart);
            if !part && !self.amb.couche.take().is_some_and(nuit) {
                self.annoncer(Son::Fermeture, "verrou");
            }
            self.baisser_rideau();
        } else if self.plein {
            self.annoncer(Son::Ouverture, "ouverture");
        } else {
            self.lever_rideau(Scene::Accueil);
        }
    }

    fn preparer(&mut self, r: &mut Rideau) {
        self.amb.dit = false;
        r.salut = self.salut();
        let batterie = self.etat.batterie.as_ref().map(|b| {
            let suite = if b.secteur {
                "branché"
            } else {
                "sur batterie"
            };
            format!("{} %, {suite}", b.pour_cent)
        });
        let disque = machine::disques().into_iter().find(|d| d.0 == 'C');
        let libre = disque.map(|(_, a, b)| format!("{} libres", h1c_barre::format::gigas(b - a)));
        r.lignes = [
            ("Batterie", batterie),
            ("Disque C:", libre),
            ("Météo", None),
            ("À venir", None),
            ("Tes projets", None),
        ]
        .map(|(nom, valeur)| Ligne { nom, valeur })
        .to_vec();
        self.facteur.meteo();
        self.facteur.infos();
        self.facteur.services();
    }

    pub fn repondre(&mut self, nom: &str, valeur: String) {
        if let Some(r) = &mut self.amb.rideau {
            r.repondre(nom, valeur);
        }
    }

    pub fn repondre_infos(&mut self, i: &Infos) {
        let mot = i
            .dates
            .first()
            .map_or("Rien de prévu".into(), |d| format!("{}, {}", d.0, d.1));
        self.repondre("À venir", mot);
    }

    pub fn repondre_services(&mut self, l: &[Service]) {
        let mot = match l.iter().filter(|s| s.sante != Sante::Bon).count() {
            0 => "Tout est en ligne".into(),
            1 => "1 souci à regarder".into(),
            n => format!("{n} soucis à regarder"),
        };
        self.repondre("Tes projets", mot);
    }

    fn eclairer_jaquette(&mut self) {
        let image = self
            .musique
            .as_ref()
            .and_then(|m| m.jaquette.as_ref())
            .and_then(|j| {
                self.s_rideau
                    .charger(&j.pixels, (musique::COTE, musique::COTE))
                    .ok()
            });
        if let Some(r) = &mut self.amb.rideau {
            r.image = image;
        }
    }

    pub fn baisser_rideau(&mut self) {
        if self.amb.verrouille() {
            return;
        }
        if let Some(r) = self.amb.rideau.take() {
            if r.scene == Scene::Briefing {
                self.voix.dire("stop");
            }
            let _ = unsafe { ShowWindow(self.fenetre_rideau, SW_HIDE) };
        }
    }

    fn peindre_rideau(&mut self) {
        let Some(rideau) = &self.amb.rideau else {
            return;
        };
        let e = echelle(self.barre);
        let ecran = unsafe {
            (
                GetSystemMetrics(SM_CXSCREEN) as f32 / e,
                GetSystemMetrics(SM_CYSCREEN) as f32 / e,
            )
        };
        let r = self.s_rideau.dessiner(&self.r, true, |t| {
            rideau.dessiner(t, &self.vue(None), ecran);
        });
        if r.is_err() {
            renaitre();
        }
    }

    pub fn animer_rideau(&mut self) -> u32 {
        let Some(r) = &self.amb.rideau else { return 0 };
        if r.fini() {
            if r.scene == Scene::Depart {
                systeme::verrouiller();
            }
            self.baisser_rideau();
            return 0;
        }
        if r.serrure.sonnee() {
            systeme::verrouiller();
            if let Some(r) = &mut self.amb.rideau {
                r.serrure.alarme = Some(Instant::now());
            }
            return 1;
        }
        let court = matches!(r.scene, Scene::Accueil | Scene::Depart);
        let entre = r.age() < 1.0 || court || r.serrure.active();
        let bouge = self.fluide();
        if let Some(r) = &mut self.amb.rideau {
            r.bouge = bouge;
        }
        if entre || bouge {
            self.peindre_rideau();
        }
        u32::from(entre || bouge)
    }

    fn fluide(&self) -> bool {
        let batterie = self.etat.batterie.as_ref();
        mouvement() && batterie.is_none_or(|b| b.secteur || b.pour_cent > 20)
    }

    pub fn surveiller_repos(&mut self) {
        let Some(r) = &mut self.amb.rideau else {
            return;
        };
        if r.scene == Scene::Veille {
            let geste = dernier_geste();
            if r.age() < 0.8 {
                r.geste = geste;
            } else if geste != r.geste {
                self.baisser_rideau();
            }
        }
    }

    pub fn chaque_seconde(&mut self) {
        let s = self.heure.seconde;
        if self.amb.reste() == Some(0) {
            self.arreter_combat(true);
        }
        if s.is_multiple_of(2) {
            self.facteur.avis();
        }
        if s == 30 {
            self.facteur.bannieres();
        }
        if s.is_multiple_of(3) && self.amb.garde.mode == Usage::Ctf {
            let g = &self.amb.garde;
            self.facteur.ranger(g.dossier.clone(), g.debut);
        }
        if s.is_multiple_of(8)
            && let Some(q @ (Quoi::Wifi | Quoi::Bluetooth)) = self.ouvert
        {
            self.facteur.ondes(q == Quoi::Wifi);
        }
        self.finir_briefing();
        if self.amb.verrouille() {
            self.tenir_verrou();
        }
        if self.amb.rideau.is_some() {
            self.peindre_rideau();
        } else if systeme::repos() >= INACTIF
            && self.amb.regles.a(Regle::Veille)
            && !self.plein
            && !self.eveil
            && !self.amb.garde.mode.eveil()
            && !systeme::video()
        {
            self.lever_rideau(Scene::Veille);
        }
    }

    fn finir_briefing(&mut self) {
        let Some(r) = &mut self.amb.rideau else {
            return;
        };
        let pret = r.lignes.iter().all(|l| l.valeur.is_some());
        if r.scene != Scene::Briefing || self.amb.dit || !(pret && r.age() > 4.0 || r.age() > 10.0)
        {
            return;
        }
        for l in &mut r.lignes {
            l.valeur.get_or_insert_with(|| "Indisponible".into());
        }
        self.amb.dit = true;
        let mots: Vec<String> = r
            .lignes
            .iter()
            .filter(|l| l.nom != "Disque C:")
            .filter_map(|l| Some((l.nom, l.valeur.as_ref().filter(|v| *v != "Indisponible")?)))
            .map(|(nom, v)| format!("{nom} : {v}."))
            .collect();
        if self.amb.regles.a(Regle::Sons) {
            self.voix.dire(&format!("dis {}", mots.join(" ")));
        }
    }

    pub fn changer_jaquette(&mut self) {
        self.eclairer_jaquette();
        self.amb.flou = self
            .pochette()
            .and_then(|j| self.s_barre.charger(&j.flou, (PETIT, PETIT)).ok());
        self.teindre();
    }

    pub fn courant(&mut self, e: &Etat) {
        let (Some(a), Some(b)) = (&self.etat.batterie, &e.batterie) else {
            return;
        };
        if b.secteur && !a.secteur {
            self.son(Son::Branche);
        }
        if b.secteur || b.pour_cent > 20 {
            self.amb.faible = false;
        } else if b.pour_cent <= 15 && !self.amb.faible {
            self.amb.faible = true;
            let mot = format!("Il reste {} %. Branche le PC.", b.pour_cent);
            self.annoncer(Son::Batterie, "batterie");
            self.dire_ici("Batterie faible", &mot, "");
        }
    }

    pub fn recevoir_ondes(&mut self, wifi: bool, o: Ondes) {
        if wifi {
            let (bluetooth, appareils) =
                (self.amb.ondes.bluetooth, self.amb.ondes.appareils.clone());
            self.amb.ondes = Ondes {
                bluetooth,
                appareils,
                ..o
            };
        } else {
            self.amb.ondes.bluetooth = o.bluetooth;
            self.amb.ondes.appareils = o.appareils;
        }
        self.peindre_panneau();
    }

    pub fn inquieter(&mut self, m: &str) {
        self.amb.souci = m.into();
        self.peindre_panneau();
    }

    pub fn joindre(&mut self, i: usize) {
        let Some(r) = self.amb.ondes.reseaux.get(i).cloned() else {
            return;
        };
        self.amb.souci.clear();
        if r.protege && !r.connu {
            let cle = String::new();
            self.amb.saisie = Some(Saisie { reseau: r, cle });
            return;
        }
        self.amb.saisie = None;
        self.amb.souci = format!("Connexion à {}…", r.nom);
        self.facteur.joindre(r, None);
    }

    pub fn relier(&mut self, i: usize) {
        if let Some(a) = self.amb.ondes.appareils.get(i).cloned() {
            let mot = if a.connecte {
                "Déconnexion"
            } else {
                "Connexion"
            };
            self.amb.souci = format!("{mot} de {}…", a.nom);
            self.facteur.relier(a);
        }
    }

    pub fn saisir(&mut self, c: char) {
        if self.ciel.ouvert && self.ciel.invite().is_some() {
            return self.ecrire_ciel(c);
        }
        let Some(s) = &mut self.amb.saisie else {
            return;
        };
        match c {
            '\r' if cle_valable(&s.cle) => {
                if let Some(s) = self.amb.saisie.take() {
                    self.amb.souci = format!("Connexion à {}…", s.reseau.nom);
                    self.facteur.joindre(s.reseau, Some(s.cle));
                }
            }
            '\r' if s.cle.is_empty() => return,
            '\r' => self.amb.souci = "Il faut au moins 8 lettres.".into(),
            '\u{8}' => {
                s.cle.pop();
            }
            c if !c.is_control() && s.cle.len() < 63 => s.cle.push(c),
            _ => return,
        }
        self.peindre_panneau();
    }

    pub fn montrer_raccourcis(&mut self) {
        let ici = |r: &Rideau| r.scene == Scene::Raccourcis;
        if self.amb.rideau.as_ref().is_some_and(ici) {
            self.baisser_rideau();
        } else {
            self.lever_rideau(Scene::Raccourcis);
        }
    }

    pub fn regler_regle(&mut self, r: Regle) {
        self.amb.regles.changer(r);
        systeme::ecrire("regles", &self.amb.regles.ecrire());
        if r == Regle::Musique {
            self.teindre();
        }
        self.son(Son::Tic);
    }

    pub fn partir(&mut self, f: Fin) {
        self.annoncer(Son::Fermeture, "fermeture");
        self.fermer();
        let parle = self.amb.regles.a(Regle::Sons);
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(if parle { 3400 } else { 300 }));
            lancer_systeme(match f {
                Fin::Deconnecter => &["/l"],
                Fin::Redemarrer => &["/r", "/t", "0"],
                Fin::Eteindre => &["/s", "/t", "0"],
            });
        });
    }

    pub fn endormir(&mut self) {
        self.amb.couche = Some(Instant::now());
        self.annoncer(Son::Veille, "veille");
        self.fermer();
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_millis(2600));
            machine::dormir();
        });
    }
}
