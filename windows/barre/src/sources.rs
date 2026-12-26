use crate::camera;
use crate::dock::adresse;
use crate::machine::{self, Source};
use crate::radios::{self, Ondes};
use crate::rendu::{large, ptr};
use crate::systeme;
use h1c_barre::chercher::Appli;
use h1c_barre::feuille::Feuille;
use h1c_barre::infos::{Infos, Service, apercu, services};
use h1c_barre::messages::{Avis, joindre};
use h1c_barre::modes::Consigne;
use h1c_barre::presence::{Vue, parti};
use h1c_barre::rayons::utile;
use h1c_barre::reseaux::{Appareil, Reseau};
use std::collections::{HashMap, HashSet, VecDeque};
use std::io::Write;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use windows::ApplicationModel::DataTransfer::{
    Clipboard, ClipboardHistoryItem, DataPackage, SetHistoryItemAsContentStatus,
    StandardDataFormats,
};
use windows::Foundation::Uri;
use windows::UI::Notifications::Management::UserNotificationListener;
use windows::UI::Notifications::{NotificationKinds, UserNotification};
use windows::Web::Http::HttpClient;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoTaskMemFree, IPersistFile,
};
use windows::Win32::UI::Shell::{
    BHID_EnumItems, FOLDERID_Desktop, IEnumShellItems, IPersistIDList, IShellItem, IShellLinkW,
    KF_FLAG_DEFAULT, SHCreateItemFromParsingName, SHGetKnownFolderPath, SHParseDisplayName,
    SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING, ShellLink,
};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
use windows::core::{HSTRING, Interface, Result, w};

const DE_1601_A_1970: i64 = 11_644_473_600;
const SANS_FENETRE: u32 = 0x0800_0000;
const AIDE: [&str; 4] = ["--cd", "~", "-e", ".local/bin/h1c-ciel"];
const PAGES: [&str; 4] = ["--cd", "~", "-e", ".local/bin/h1c-pages"];

#[derive(Clone)]
pub struct Copie {
    pub id: String,
    pub apercu: String,
    pub image: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Filtre {
    #[default]
    Tout,
    Textes,
    Liens,
    Images,
}

impl Copie {
    fn lien(&self) -> bool {
        self.apercu.starts_with("http://") || self.apercu.starts_with("https://")
    }

    pub fn garde(&self, f: Filtre, mot: &str) -> bool {
        let genre = match f {
            Filtre::Tout => true,
            Filtre::Images => self.image,
            Filtre::Liens => self.lien(),
            Filtre::Textes => !self.image && !self.lien(),
        };
        genre
            && self
                .apercu
                .to_lowercase()
                .contains(&mot.trim().to_lowercase())
    }
}

#[derive(Clone)]
pub struct Fichier {
    pub nom: String,
    pub chemin: String,
}

pub enum Nouvelle {
    Infos(Infos),
    Copies(Option<Vec<Copie>>),
    Recopiee(String),
    Applis(Vec<Appli>),
    Fichiers(Vec<Fichier>),
    Avis(Vec<Avis>),
    Services(Vec<Service>),
    Traduit(std::result::Result<String, &'static str>),
    Posee(String),
    Meteo(String),
    Consigne(Consigne),
    Muettes(HashSet<String>),
    Ranges(Vec<String>),
    Ondes(bool, Ondes),
    Souci(&'static str),
    Parole(String),
    Muette,
    Page(&'static str, Option<Feuille>),
    Colle(String),
    Sources(Vec<Source>),
    SousTitre(String),
    SousTitresFinis,
    Presence(bool),
    Explique,
}

fn aide(mots: &[&str]) -> Option<String> {
    let s = Command::new("wsl.exe")
        .args(AIDE)
        .args(mots)
        .creation_flags(SANS_FENETRE)
        .output()
        .ok()?;
    s.status
        .success()
        .then(|| String::from_utf8_lossy(&s.stdout).into_owned())
}

fn avis() -> Result<Vec<Avis>> {
    static LUS: Mutex<Option<HashMap<u32, (Avis, u64)>>> = Mutex::new(None);
    let l = UserNotificationListener::Current()?
        .GetNotificationsAsync(NotificationKinds::Toast)?
        .join()?;
    let ici = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let lire = |n: &UserNotification| -> Result<(Avis, u64)> {
        let a = n.AppInfo()?;
        let vue = n.Notification()?.Visual()?;
        let textes: Vec<String> = vue
            .Bindings()?
            .into_iter()
            .next()
            .and_then(|b| b.GetTextElements().ok())
            .into_iter()
            .flatten()
            .filter_map(|t| t.Text().ok().map(|t| t.to_string()))
            .collect();
        let quand = n.CreationTime()?.UniversalTime / 10_000_000 - DE_1601_A_1970;
        let a = Avis {
            id: n.Id()?,
            appli: a.DisplayInfo()?.DisplayName()?.to_string(),
            cible: a.AppUserModelId()?.to_string(),
            texte: joindre(&textes),
            age: 0,
        };
        Ok((a, quand as u64))
    };
    let mut lus = LUS.lock().unwrap_or_else(|e| e.into_inner());
    let mut avant = lus.take().unwrap_or_default();
    let ensemble: HashMap<u32, (Avis, u64)> = l
        .into_iter()
        .filter_map(|n| {
            let id = n.Id().ok()?;
            Some((id, avant.remove(&id).or_else(|| lire(&n).ok())?))
        })
        .collect();
    let r = ensemble
        .values()
        .map(|(a, quand)| Avis {
            age: ici.saturating_sub(*quand),
            ..a.clone()
        })
        .collect();
    *lus = Some(ensemble);
    Ok(r)
}

fn traduire(langue: &str) -> std::result::Result<String, &'static str> {
    let lire = || -> Result<String> {
        let c = Clipboard::GetContent()?;
        Ok(c.GetTextAsync()?.join()?.to_string())
    };
    let texte = lire().unwrap_or_default();
    if texte.trim().is_empty() {
        return Err("Copie d’abord un texte.");
    }
    if texte.chars().count() > 6000 {
        return Err("Ce texte est trop long : 6 000 lettres au plus.");
    }
    let rate = "La traduction n’est pas arrivée. Réessaie.";
    let mut e = Command::new("wsl.exe")
        .args(AIDE)
        .args(["traduit", langue])
        .creation_flags(SANS_FENETRE)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| rate)?;
    if let Some(mut s) = e.stdin.take() {
        s.write_all(texte.as_bytes()).map_err(|_| rate)?;
    }
    let s = e.wait_with_output().map_err(|_| rate)?;
    let t = String::from_utf8_lossy(&s.stdout).trim().to_string();
    if s.status.success() && !t.is_empty() {
        Ok(t)
    } else {
        Err(rate)
    }
}

fn historique() -> Result<Vec<(String, ClipboardHistoryItem)>> {
    Clipboard::GetHistoryItemsAsync()?
        .join()?
        .Items()?
        .into_iter()
        .map(|i| Ok((i.Id()?.to_string(), i)))
        .collect()
}

fn resumer(i: &ClipboardHistoryItem) -> Result<String> {
    let c = i.Content()?;
    if c.Contains(&StandardDataFormats::Text()?)? {
        return Ok(apercu(&c.GetTextAsync()?.join()?.to_string()));
    }
    Ok(if c.Contains(&StandardDataFormats::Bitmap()?)? {
        "Image".into()
    } else {
        String::new()
    })
}

fn est_image(i: &ClipboardHistoryItem) -> bool {
    let voir = || -> Result<bool> {
        let c = i.Content()?;
        Ok(!c.Contains(&StandardDataFormats::Text()?)?
            && c.Contains(&StandardDataFormats::Bitmap()?)?)
    };
    voir().unwrap_or(false)
}

fn coller() -> Result<String> {
    let c = Clipboard::GetContent()?;
    Ok(c.GetTextAsync()?.join()?.to_string())
}

fn pages(mots: &[&str], entree: &str) -> Option<String> {
    let mut e = Command::new("wsl.exe")
        .args(PAGES)
        .args(mots)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(SANS_FENETRE)
        .spawn()
        .ok()?;
    e.stdin.take()?.write_all(entree.as_bytes()).ok()?;
    let s = e.wait_with_output().ok()?;
    s.status
        .success()
        .then(|| String::from_utf8_lossy(&s.stdout).into_owned())
}

fn copies() -> Option<Vec<Copie>> {
    if !Clipboard::IsHistoryEnabled().unwrap_or(false) {
        return None;
    }
    let l = historique().ok()?;
    Some(
        l.iter()
            .filter_map(|(id, i)| {
                let apercu = resumer(i).ok().filter(|a| !a.is_empty())?;
                Some(Copie {
                    id: id.clone(),
                    apercu,
                    image: est_image(i),
                })
            })
            .take(20)
            .collect(),
    )
}

fn recopier(id: &str) -> Option<Nouvelle> {
    let l = historique().ok()?;
    let (_, i) = l.iter().find(|(n, _)| n == id)?;
    (Clipboard::SetHistoryItemAsContent(i).ok()? == SetHistoryItemAsContentStatus::Success)
        .then(|| Nouvelle::Recopiee(id.into()))
}

pub fn applis() -> Result<Vec<Appli>> {
    let mut l = Vec::new();
    unsafe {
        let d: IShellItem = SHCreateItemFromParsingName(w!("shell:AppsFolder"), None)?;
        let e: IEnumShellItems = d.BindToHandler(None, &BHID_EnumItems)?;
        let mut lot = [None];
        while e.Next(&mut lot, None).is_ok() {
            let Some(i) = lot[0].take() else { break };
            let lire = |f| -> Result<String> {
                let p = i.GetDisplayName(f)?;
                let t = p.to_string();
                CoTaskMemFree(Some(p.0.cast()));
                Ok(t?)
            };
            let a = Appli {
                nom: lire(SIGDN_NORMALDISPLAY)?,
                cible: lire(SIGDN_PARENTRELATIVEPARSING)?,
            };
            if utile(&a) {
                l.push(a);
            }
        }
    }
    Ok(l)
}

const EVITES: [&str; 8] = [
    "node_modules",
    "target",
    "appdata",
    "__pycache__",
    "venv",
    "env",
    "library",
    "intermediate",
];

pub fn fichiers() -> Vec<Fichier> {
    let base = PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default());
    let debut = Instant::now();
    let mut file: VecDeque<(PathBuf, u32)> = [
        "OneDrive\\Desktop",
        "Desktop",
        "Documents",
        "Downloads",
        "Pictures",
        "Videos",
        "Music",
        "OneDrive",
        "dev",
    ]
    .iter()
    .map(|d| (base.join(d), 0))
    .collect();
    let mut vus = HashSet::new();
    let mut l = Vec::new();
    while let Some((d, n)) = file.pop_front() {
        if l.len() >= 60_000 || debut.elapsed().as_secs() >= 6 {
            break;
        }
        if !vus.insert(d.clone()) {
            continue;
        }
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let nom = e.file_name().to_string_lossy().into_owned();
            let Ok(genre) = e.file_type() else { continue };
            if nom.starts_with(['.', '$', '~']) || genre.is_symlink() {
                continue;
            }
            if genre.is_dir() {
                if n >= 6 || EVITES.contains(&nom.to_lowercase().as_str()) {
                    continue;
                }
                file.push_back((e.path(), n + 1));
            }
            l.push(Fichier {
                nom,
                chemin: e.path().to_string_lossy().into_owned(),
            });
        }
    }
    l
}

fn poser(a: &Appli) -> Result<String> {
    let nom: String = a
        .nom
        .chars()
        .map(|c| if "\\/:*?\"<>|".contains(c) { ' ' } else { c })
        .collect();
    unsafe {
        let d = SHGetKnownFolderPath(&FOLDERID_Desktop, KF_FLAG_DEFAULT, None)?;
        let bureau = d.to_string();
        CoTaskMemFree(Some(d.0.cast()));
        let place = PathBuf::from(bureau?).join(format!("{}.lnk", nom.trim()));
        if place.exists() {
            return Ok(format!("{} est déjà sur le bureau.", a.nom));
        }
        let cible = large(&adresse(&a.cible));
        let mut id = std::ptr::null_mut();
        SHParseDisplayName(ptr(&cible), None, &mut id, 0, None)?;
        let lien: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        let mis = lien.cast::<IPersistIDList>().and_then(|l| l.SetIDList(id));
        CoTaskMemFree(Some(id.cast()));
        mis?;
        let f = large(&place.to_string_lossy());
        lien.cast::<IPersistFile>()?.Save(ptr(&f), true)?;
    }
    Ok(format!("{} est posée sur le bureau.", a.nom))
}

fn meteo() -> Result<String> {
    let adresse = w!("https://wttr.in/?format=%t,%20%C&lang=fr&m");
    let t = HttpClient::new()?
        .GetStringAsync(&Uri::CreateUri(&HSTRING::from_wide(unsafe {
            adresse.as_wide()
        }))?)?
        .join()?
        .to_string();
    let t = t.trim().trim_start_matches('+');
    Ok(match t.split_once(", ") {
        Some((degres, ciel)) if degres.contains('°') && ciel.len() < 80 => {
            format!("{degres}, {}", ciel.to_lowercase())
        }
        _ => "Indisponible".into(),
    })
}

fn copier(t: &str) -> Result<()> {
    let p = DataPackage::new()?;
    p.SetText(&HSTRING::from(t))?;
    Clipboard::SetContent(&p)?;
    Clipboard::Flush()
}

#[derive(Clone, Copy)]
pub struct Facteur {
    pub barre: isize,
    pub message: u32,
}

impl Facteur {
    fn partir(self, f: impl FnOnce() -> Option<Nouvelle> + Send + 'static) {
        std::thread::spawn(move || {
            let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
            if let Some(n) = f() {
                self.poster(n);
            }
        });
    }

    pub fn poster(self, n: Nouvelle) {
        let p = Box::into_raw(Box::new(n));
        let h = HWND(self.barre as *mut _);
        let l = LPARAM(p as isize);
        if unsafe { PostMessageW(Some(h), self.message, WPARAM(0), l) }.is_err() {
            drop(unsafe { Box::from_raw(p) });
        }
    }

    pub fn infos(self) {
        self.partir(|| aide(&[]).map(|t| Nouvelle::Infos(Infos::lire(&t))));
    }

    pub fn page(self, nom: &'static str) {
        self.partir(move || {
            let f = pages(&["page", nom], "");
            Some(Nouvelle::Page(nom, f.map(|t| Feuille::lire(&t))))
        });
    }

    pub fn faire(self, nom: &'static str, quoi: &str, texte: &str) {
        let entree = format!("{nom}\n{quoi}\n{}", texte.replace('\n', " "));
        self.partir(move || {
            let f = pages(&["faire"], &entree);
            Some(Nouvelle::Page(nom, f.map(|t| Feuille::lire(&t))))
        });
    }

    pub fn code(self, ordre: &'static str, entree: String) {
        self.partir(move || {
            pages(&[ordre], &entree)?;
            (ordre == "explique").then_some(Nouvelle::Explique)
        });
    }

    pub fn coller(self) {
        self.partir(|| coller().ok().map(Nouvelle::Colle));
    }

    pub fn sources(self) {
        self.partir(|| Some(Nouvelle::Sources(machine::sources())));
    }

    pub fn presence(self) {
        self.partir(|| {
            let vue = camera::regarder();
            let telephone = (vue == Vue::Aveugle).then(radios::telephone_ici).flatten();
            Some(Nouvelle::Presence(parti(vue, telephone)))
        });
    }

    pub fn copies(self) {
        self.partir(|| Some(Nouvelle::Copies(copies())));
    }

    pub fn avis(self) {
        self.partir(|| avis().ok().map(Nouvelle::Avis));
    }

    fn agir(
        self,
        wifi: bool,
        f: impl FnOnce() -> std::result::Result<(), &'static str> + Send + 'static,
    ) {
        self.partir(move || {
            let mot = f().err().unwrap_or_default();
            self.poster(Nouvelle::Souci(mot));
            self.ondes(wifi);
            None
        });
    }

    pub fn ondes(self, wifi: bool) {
        self.partir(move || {
            let o = if wifi {
                radios::lire_wifi()
            } else {
                radios::lire_bluetooth()
            };
            Some(Nouvelle::Ondes(wifi, o))
        });
    }

    pub fn sonder(self) {
        self.partir(move || {
            radios::chercher();
            std::thread::sleep(std::time::Duration::from_secs(4));
            self.ondes(true);
            None
        });
    }

    pub fn radio(self, wifi: bool, oui: bool) {
        self.agir(wifi, move || radios::basculer(wifi, oui));
    }

    pub fn vpn(self, oui: bool) {
        self.agir(true, move || radios::basculer_vpn(oui));
    }

    pub fn joindre(self, r: Reseau, cle: Option<String>) {
        self.agir(true, move || radios::joindre(&r, cle.as_deref()));
    }

    pub fn relier(self, a: Appareil) {
        self.agir(false, move || radios::relier(&a));
    }

    pub fn bannieres(self) {
        self.partir(|| Some(Nouvelle::Muettes(systeme::prendre_bannieres())));
    }

    pub fn meteo(self) {
        self.partir(|| {
            let rate = |_| "Indisponible".to_string();
            Some(Nouvelle::Meteo(meteo().unwrap_or_else(rate)))
        });
    }

    pub fn ranger(self, dossier: String, debut: u64) {
        self.partir(move || {
            let l = systeme::ranger_telechargements(&dossier, debut);
            (!l.is_empty()).then_some(Nouvelle::Ranges(l))
        });
    }

    pub fn couleurs(self, c: Option<[String; 3]>) {
        self.partir(move || {
            match &c {
                Some([a, b, e]) => aide(&["couleur", a, b, e]),
                None => aide(&["couleur"]),
            };
            None
        });
    }

    pub fn services(self) {
        self.partir(|| aide(&["services"]).map(|t| Nouvelle::Services(services(&t))));
    }

    pub fn traduire(self, langue: &'static str) {
        self.partir(move || Some(Nouvelle::Traduit(traduire(langue))));
    }

    pub fn applis(self) {
        self.partir(|| applis().ok().map(Nouvelle::Applis));
    }

    pub fn poser(self, a: Appli) {
        self.partir(move || {
            let rate = |_| format!("Impossible de poser {} sur le bureau.", a.nom);
            Some(Nouvelle::Posee(poser(&a).unwrap_or_else(rate)))
        });
    }

    pub fn fichiers(self) {
        self.partir(|| Some(Nouvelle::Fichiers(fichiers())));
    }

    pub fn copier(self, t: String) {
        self.partir(move || {
            let _ = copier(&t);
            None
        });
    }

    pub fn recopier(self, id: String) {
        self.partir(move || recopier(&id));
    }

    pub fn aller(self, agent: String) {
        self.partir(move || {
            aide(&["va", &agent]);
            None
        });
    }
}
