use crate::rendu::{large, ptr};
use h1c_barre::couleurs::Couleur;
use h1c_barre::format::entre_guillemets;
use h1c_barre::modes::{dossier_sur, en_cours};
use h1c_barre::sons::Son;
use h1c_barre::temoins::{self, Temoin};
use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;
use windows::Win32::Foundation::{ERROR_SUCCESS, HMODULE, HWND};
use windows::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_COLOR_DEFAULT, DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{GetDC, ReleaseDC};
use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_FLAGS, SND_MEMORY, SND_NODEFAULT};
use windows::Win32::System::Power::{CallNtPowerInformation, SystemExecutionState};
use windows::Win32::System::Registry::*;
use windows::Win32::System::RemoteDesktop::{
    NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification,
};
use windows::Win32::System::Shutdown::LockWorkStation;
use windows::Win32::System::SystemInformation::{
    GetSystemTimeAsFileTime, GetTickCount, GetTickCount64,
};
use windows::Win32::UI::ColorSystem::SetDeviceGammaRamp;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::Shell::{
    QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState, ShellExecuteW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{PCWSTR, PWSTR, w};

const ACCES: &str =
    r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore";
const AVIS: &str = r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings";
const DEMARRAGE: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const ECRAN_VOULU: u32 = 2;
const DE_1601_A_1970: u64 = 11_644_473_600;

pub fn dossier() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("h1c")
}

pub fn prenom() -> &'static str {
    static PRENOM: OnceLock<String> = OnceLock::new();
    PRENOM.get_or_init(|| lire("prenom").trim().to_string())
}

pub fn marche() -> u64 {
    unsafe { GetTickCount64() }
}

pub fn seul(programme: impl AsRef<OsStr>) -> Command {
    let mut c = Command::new(programme);
    c.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    c
}

pub fn terminal(mots: &[&str]) -> bool {
    let base = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default());
    let exe = base.join("Microsoft").join("WindowsApps").join("wt.exe");
    let (exe, suite) = (
        large(&exe.to_string_lossy()),
        large(&entre_guillemets(mots)),
    );
    let h = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            ptr(&exe),
            ptr(&suite),
            None,
            SW_SHOWNORMAL,
        )
    };
    h.0 as isize > 32
}

pub fn lire(nom: &str) -> String {
    std::fs::read_to_string(dossier().join(nom)).unwrap_or_default()
}

pub fn lire_frais(nom: &str, secondes: u64) -> String {
    let age = std::fs::metadata(dossier().join(nom))
        .and_then(|m| m.modified())
        .map(|t| t.elapsed().map_or(0, |a| a.as_secs()));
    if age.is_ok_and(|a| a <= secondes) {
        lire(nom)
    } else {
        String::new()
    }
}

pub fn ecrire(nom: &str, texte: &str) {
    let d = dossier();
    let _ = std::fs::create_dir_all(&d);
    let _ = std::fs::write(d.join(nom), texte);
}

pub fn maintenant() -> u64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

pub fn sonner(s: Son) {
    static ONDES: OnceLock<Mutex<HashMap<Son, &'static [u8]>>> = OnceLock::new();
    let Ok(mut m) = ONDES.get_or_init(Mutex::default).lock() else {
        return;
    };
    let onde = *m.entry(s).or_insert_with(|| s.wav().leak());
    let options = SND_MEMORY | SND_ASYNC | SND_NODEFAULT;
    let _ = unsafe { PlaySoundW(PCWSTR(onde.as_ptr().cast()), None::<HMODULE>, options) };
}

pub fn annoncer(s: Son, cle: &str) {
    static EN_COURS: Mutex<Option<Vec<u8>>> = Mutex::new(None);
    let voix = match lire("voix-ciel").trim() {
        "yandere" => "yandere",
        _ => "normale",
    };
    let fichier = dossier().join("phrases").join(format!("{voix}-{cle}.wav"));
    let Ok(phrase) = std::fs::read(fichier) else {
        return sonner(s);
    };
    let onde = s.avec(&phrase);
    let mut place = EN_COURS.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        let _ = PlaySoundW(PCWSTR::null(), None::<HMODULE>, SND_FLAGS(0));
        let onde = place.insert(onde);
        let options = SND_MEMORY | SND_ASYNC | SND_NODEFAULT;
        let _ = PlaySoundW(PCWSTR(onde.as_ptr().cast()), None::<HMODULE>, options);
    }
}

pub fn suivre_session(h: HWND) {
    let _ = unsafe { WTSRegisterSessionNotification(h, NOTIFY_FOR_THIS_SESSION) };
}

pub fn jeu_exclusif() -> bool {
    unsafe { SHQueryUserNotificationState() }.is_ok_and(|e| e == QUNS_RUNNING_D3D_FULL_SCREEN)
}

pub fn contourer(h: isize, c: Option<Couleur>) {
    let c = c.map_or(DWMWA_COLOR_DEFAULT, |c| c.a(0.0).abgr());
    let taille = size_of::<u32>() as u32;
    let h = HWND(h as *mut _);
    let _ = unsafe {
        DwmSetWindowAttribute(h, DWMWA_BORDER_COLOR, std::ptr::from_ref(&c).cast(), taille)
    };
}

pub fn verrouiller() {
    let _ = unsafe { LockWorkStation() };
}

pub fn dernier_geste() -> u32 {
    let mut i = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    let _ = unsafe { GetLastInputInfo(&mut i) };
    i.dwTime
}

pub fn repos() -> u32 {
    unsafe { GetTickCount() }.wrapping_sub(dernier_geste()) / 1000
}

pub fn video() -> bool {
    let mut e = 0u32;
    let r = unsafe {
        CallNtPowerInformation(
            SystemExecutionState,
            None,
            0,
            Some((&raw mut e).cast()),
            size_of::<u32>() as u32,
        )
    };
    r.is_ok() && e & ECRAN_VOULU != 0
}

pub fn chaleur(oui: bool) {
    let mut rampe = [[0u16; 256]; 3];
    let force = if oui { [1.0, 0.82, 0.62] } else { [1.0; 3] };
    for (canal, k) in rampe.iter_mut().zip(force) {
        for (i, v) in canal.iter_mut().enumerate() {
            *v = (i as f32 * 257.0 * k) as u16;
        }
    }
    unsafe {
        let ecran = GetDC(None);
        let _ = SetDeviceGammaRamp(ecran, rampe.as_ptr().cast());
        ReleaseDC(None, ecran);
    }
}

fn nombre(cle: &str, valeur: PCWSTR) -> Option<u32> {
    let c = large(cle);
    let (mut v, mut n) = (0u32, 4u32);
    let r = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            ptr(&c),
            valeur,
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut v).cast()),
            Some(&mut n),
        )
    };
    (r == ERROR_SUCCESS).then_some(v)
}

fn instant(cle: &str, valeur: PCWSTR) -> Option<u64> {
    let c = large(cle);
    let (mut v, mut n) = (0u64, 8u32);
    let r = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            ptr(&c),
            valeur,
            RRF_RT_REG_QWORD,
            None,
            Some((&raw mut v).cast()),
            Some(&mut n),
        )
    };
    (r == ERROR_SUCCESS).then_some(v)
}

pub fn temoins() -> Vec<Temoin> {
    let t = unsafe { GetSystemTimeAsFileTime() };
    let ici = u64::from(t.dwHighDateTime) << 32 | u64::from(t.dwLowDateTime);
    let allumage = ici.saturating_sub(unsafe { GetTickCount64() } * 10_000);
    let mut l = Vec::new();
    for (camera, genre) in [(false, "microphone"), (true, "webcam")] {
        for suite in ["", "\\NonPackaged"] {
            let base = format!("{ACCES}\\{genre}{suite}");
            for cle in sous_cles(&base) {
                let c = format!("{base}\\{cle}");
                let debut = instant(&c, w!("LastUsedTimeStart"));
                let fin = instant(&c, w!("LastUsedTimeStop"));
                if let (Some(d), Some(f)) = (debut, fin)
                    && temoins::en_cours(d, f, allumage)
                    && let Some(appli) = temoins::nommer(&cle)
                {
                    l.push(Temoin { camera, appli });
                }
            }
        }
    }
    l
}

fn regler_banniere(appli: &str, v: Option<u32>) {
    let c = large(&format!("{AVIS}\\{appli}"));
    let nom = w!("ShowBanner");
    unsafe {
        let _ = match v {
            Some(v) => RegSetKeyValueW(
                HKEY_CURRENT_USER,
                ptr(&c),
                nom,
                REG_DWORD.0,
                Some((&raw const v).cast()),
                4,
            ),
            None => RegDeleteKeyValueW(HKEY_CURRENT_USER, ptr(&c), nom),
        };
    }
}

fn sous_cles(chemin: &str) -> Vec<String> {
    let mut l = Vec::new();
    let c = large(chemin);
    let mut h = HKEY::default();
    unsafe {
        if RegOpenKeyExW(HKEY_CURRENT_USER, ptr(&c), None, KEY_READ, &mut h) != ERROR_SUCCESS {
            return l;
        }
        for i in 0.. {
            let mut t = [0u16; 512];
            let mut n = 512;
            let p = Some(PWSTR(t.as_mut_ptr()));
            if RegEnumKeyExW(h, i, p, &mut n, None, None, None, None) != ERROR_SUCCESS {
                break;
            }
            l.push(String::from_utf16_lossy(&t[..n as usize]));
        }
        let _ = RegCloseKey(h);
    }
    l
}

const PRISES: &str = "bandeaux-windows";

fn prises() -> Vec<(String, Option<u32>)> {
    lire(PRISES)
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .map(|(a, v)| (a.to_string(), v.parse().ok()))
        .collect()
}

pub fn prendre_bannieres() -> HashSet<String> {
    let mut miennes = prises();
    let mut muettes = HashSet::new();
    let mut neuves = Vec::new();
    for a in sous_cles(AVIS) {
        if miennes.iter().any(|m| m.0 == a) {
            continue;
        }
        match nombre(&format!("{AVIS}\\{a}"), w!("ShowBanner")) {
            Some(0) => {
                muettes.insert(a);
            }
            avant => neuves.push((a, avant)),
        }
    }
    if !neuves.is_empty() {
        miennes.extend(neuves.iter().cloned());
        let t: String = miennes
            .iter()
            .map(|(a, v)| format!("{a}\t{}\n", v.map_or("absent".into(), |v| v.to_string())))
            .collect();
        ecrire(PRISES, &t);
        for (a, _) in &neuves {
            regler_banniere(a, Some(0));
        }
    }
    muettes
}

pub fn rendre_bannieres() {
    for (a, v) in prises() {
        regler_banniere(&a, v);
    }
    let _ = std::fs::remove_file(dossier().join(PRISES));
}

const PROGRAMMES: [(PCWSTR, &str, &str); 2] = [
    (w!("h1c-bureaux"), "h1c-bureaux.exe", ""),
    (w!("h1c-barre"), "h1c-barre.exe", " demarrage"),
];

pub fn au_demarrage() -> bool {
    PROGRAMMES.iter().all(|(nom, _, _)| unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            DEMARRAGE,
            *nom,
            RRF_RT_REG_SZ,
            None,
            None,
            None,
        ) == ERROR_SUCCESS
    })
}

pub fn demarrer_avec_windows(oui: bool) {
    for (nom, exe, suite) in PROGRAMMES {
        let t = format!("\"{}\"{suite}", dossier().join(exe).display());
        let t = large(&t);
        unsafe {
            let _ = if oui {
                RegSetKeyValueW(
                    HKEY_CURRENT_USER,
                    DEMARRAGE,
                    nom,
                    REG_SZ.0,
                    Some(t.as_ptr().cast()),
                    t.len() as u32 * 2,
                )
            } else {
                RegDeleteKeyValueW(HKEY_CURRENT_USER, DEMARRAGE, nom)
            };
        }
    }
}

pub fn dossier_ctf(nom: &str) -> Option<PathBuf> {
    let base = PathBuf::from(std::env::var_os("USERPROFILE")?);
    let d = base.join("Documents").join("CTF").join(dossier_sur(nom)?);
    std::fs::create_dir_all(&d).ok()?;
    Some(d)
}

fn libre(d: &Path, nom: &str) -> PathBuf {
    let (tige, fin) = match nom.rfind('.') {
        Some(i) if i > 0 => nom.split_at(i),
        _ => (nom, ""),
    };
    (2..)
        .map(|n| d.join(format!("{tige} ({n}){fin}")))
        .find(|p| !p.exists())
        .filter(|_| d.join(nom).exists())
        .unwrap_or_else(|| d.join(nom))
}

pub fn ranger_telechargements(vers: &str, debut: u64) -> Vec<String> {
    let base = PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default());
    let noms: Vec<_> = std::fs::read_dir(base.join("Downloads"))
        .into_iter()
        .flatten()
        .flatten()
        .collect();
    let attend: HashSet<String> = noms
        .iter()
        .filter_map(|e| {
            Some(
                e.file_name()
                    .to_string_lossy()
                    .strip_suffix(".part")?
                    .to_string(),
            )
        })
        .collect();
    let ici = maintenant();
    let mut faits = Vec::new();
    for e in noms {
        let nom = e.file_name().to_string_lossy().into_owned();
        let Ok(m) = e.metadata() else { continue };
        let quand = |t: u64| (t / 10_000_000).saturating_sub(DE_1601_A_1970);
        if !m.is_file()
            || m.len() == 0
            || en_cours(&nom)
            || attend.contains(&nom)
            || quand(m.creation_time()) < debut
            || quand(m.last_write_time()) + 3 > ici && quand(m.creation_time()) + 3 > ici
        {
            continue;
        }
        if std::fs::rename(e.path(), libre(Path::new(vers), &nom)).is_ok() {
            faits.push(nom);
        }
    }
    faits
}
