use crate::dock::{self, adresse};
use crate::machine::{self, Noms};
use crate::radios;
use crate::rendu::{large, ptr};
use crate::{code, guet, musique, sources, systeme};
use h1c_barre::chercher::{classer, plat};
use h1c_barre::format::{etat_batterie, gigas};
use h1c_barre::modes::Garde;
use h1c_barre::pilotage::{niveau, touches, viser};
use h1c_barre::regles::{REGLES, Regles};
use h1c_barre::reseaux::cle_valable;
use h1c_barre::verrou::code_valable;
use std::collections::HashMap;
use std::io::Read;
use std::time::Duration;
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::System::Shutdown::LockWorkStation;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_TERMINATE, TerminateProcess};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::w;

type Rendu = Result<String, String>;

pub const CLE_VOULUE: &str = "mot de passe";
const ENERGIES: [&str; 3] = ["eco", "equilibre", "performance"];
const GARDES: [&str; 5] = [
    "windowsterminal.exe",
    "explorer.exe",
    "h1c-barre.exe",
    "h1c-bureaux.exe",
    "applicationframehost.exe",
];

pub fn piloter(mots: &[&str]) -> Rendu {
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    match mots {
        ["etat"] => Ok(etat()),
        ["son", r @ ..] => son(r),
        ["lumiere", r @ ..] => lumiere(r),
        ["energie", r @ ..] => energie(r),
        ["musique", r @ ..] => jouer(r),
        ["wifi", r @ ..] => wifi(r),
        ["bluetooth", r @ ..] => bluetooth(r),
        ["vpn", v @ ("on" | "off")] => {
            radios::basculer_vpn(*v == "on")?;
            Ok(format!("VPN {v}"))
        }
        ["applis", r @ ..] => applis(&r.join(" ")),
        ["ouvre", r @ ..] if !r.is_empty() => ouvre(&r.join(" ")),
        ["cherche", r @ ..] if !r.is_empty() => cherche(&r.join(" ")),
        ["programmes"] => Ok(programmes()),
        ["reglage"] => Ok(reglages()),
        ["verrouille"] => unsafe { LockWorkStation() }
            .map(|_| "Verrouillé".into())
            .map_err(|e| e.message()),
        ["code"] => {
            let c = cle().ok_or("Aucun code reçu.")?;
            if !code_valable(&c) {
                return Err("Le code a entre 4 et 12 chiffres.".into());
            }
            if !code::poser(&c) {
                return Err("Le code n'a pas pu être enregistré.".into());
            }
            Ok("Code enregistré.".into())
        }
        ["code", "retirer"] => {
            code::retirer();
            Ok("Code retiré : « Verrouiller » ouvre l'écran de Windows.".into())
        }
        ["dors"] => {
            machine::dormir();
            Ok(String::new())
        }
        ["fenetres"] => Ok(lister(&fenetres())),
        [
            v @ ("fenetre" | "ferme" | "reduis" | "agrandis" | "vise" | "arrete"),
            r @ ..,
        ] => fenetre(v, &r.join(" ")),
        ["dans", nom, r @ ..] if !r.is_empty() => dans(nom, r),
        r => geste(r),
    }
}

fn pour_cent(n: f32) -> i32 {
    (n * 100.0).round() as i32
}

fn dire_volume() -> String {
    match machine::lire_volume() {
        Some((n, muet)) => format!("{} %{}", pour_cent(n), if muet { ", muet" } else { "" }),
        None => "aucune sortie".into(),
    }
}

fn oui(o: Option<bool>) -> &'static str {
    match o {
        Some(true) => "allumé",
        Some(false) => "éteint",
        None => "absent",
    }
}

fn etat() -> String {
    let (wifi, bluetooth) = std::thread::scope(|s| {
        let w = s.spawn(radios::lire_wifi);
        let b = s.spawn(radios::lire_bluetooth);
        (w.join().unwrap_or_default(), b.join().unwrap_or_default())
    });
    let mut l = vec![("Son", dire_volume())];
    if let Some(n) = machine::lire_luminosite() {
        l.push(("Lumière", format!("{n} %")));
    }
    if let Some(b) = machine::batterie() {
        l.push((
            "Batterie",
            format!("{} %, {}", b.pour_cent, etat_batterie(&b)),
        ));
    }
    if let Some(n) = machine::lire_energie() {
        l.push(("Énergie", ENERGIES[n].into()));
    }
    let (pris, total) = machine::memoire();
    l.push(("Mémoire", format!("{} sur {}", gigas(pris), gigas(total))));
    for (c, pris, total) in machine::disques() {
        let reste = gigas(total - pris);
        l.push((
            "Disque",
            format!("{c}: {reste} libres sur {}", gigas(total)),
        ));
    }
    let reseau = wifi.reseaux.iter().find(|r| r.actif);
    l.push((
        "Wi-Fi",
        reseau.map_or(oui(wifi.wifi).into(), |r| r.nom.clone()),
    ));
    l.push(("VPN", oui(wifi.vpn).into()));
    let relies: Vec<&str> = bluetooth
        .appareils
        .iter()
        .filter(|a| a.connecte)
        .map(|a| a.nom.as_str())
        .collect();
    l.push((
        "Bluetooth",
        if relies.is_empty() {
            oui(bluetooth.bluetooth).into()
        } else {
            relies.join(", ")
        },
    ));
    l.push(("Musique", morceau()));
    l.push((
        "Mode",
        Garde::lire(&systeme::lire("mode")).mode.nom().into(),
    ));
    l.iter()
        .map(|(n, v)| format!("{n:<10} {v}\n"))
        .collect::<String>()
}

fn choisir(noms: &[String], cherche: &str) -> Result<usize, String> {
    match viser(noms, cherche)[..] {
        [i] => Ok(i),
        [] => Err(format!("Rien trouvé pour « {cherche} ».")),
        ref l => Err(l.iter().fold(
            "Plusieurs possibilités, donne le numéro :".into(),
            |t, &i| format!("{t}\n{:>3}  {}", i + 1, noms[i]),
        )),
    }
}

fn numeroter(l: impl Iterator<Item = (bool, String)>) -> String {
    l.enumerate()
        .map(|(i, (actif, t))| format!("{:>3} {} {t}\n", i + 1, if actif { '*' } else { ' ' }))
        .collect()
}

fn son(r: &[&str]) -> Rendu {
    match r {
        [] => {}
        ["muet"] => machine::couper(true),
        ["parle"] => machine::couper(false),
        ["sorties"] => {
            let l = machine::sorties();
            return Ok(numeroter(l.into_iter().map(|s| (s.active, s.nom))));
        }
        ["sortie", nom @ ..] => {
            let l = machine::sorties();
            let noms: Vec<String> = l.iter().map(|s| s.nom.clone()).collect();
            let i = choisir(&noms, &nom.join(" "))?;
            machine::choisir_sortie(&l[i].id);
            return Ok(noms[i].clone());
        }
        [n] => {
            let ici = machine::lire_volume().ok_or("Aucune sortie audio.")?.0;
            let n = niveau(n, pour_cent(ici)).ok_or("Un nombre de 0 à 100, +10 ou -10.")?;
            machine::regler_volume(f32::from(n) / 100.0);
        }
        _ => return Err("h1c son [0-100|+10|-10|muet|parle|sorties|sortie nom]".into()),
    }
    Ok(dire_volume())
}

fn lumiere(r: &[&str]) -> Rendu {
    let ici = machine::lire_luminosite().ok_or("Cet écran ne se règle pas.")?;
    if let [n] = r {
        let n = niveau(n, ici.into()).ok_or("Un nombre de 0 à 100, +10 ou -10.")?;
        machine::regler_luminosite(n);
        return Ok(format!("{n} %"));
    }
    Ok(format!("{ici} %"))
}

fn energie(r: &[&str]) -> Rendu {
    if let [m] = r {
        let n = ENERGIES
            .iter()
            .position(|e| *e == plat(m))
            .ok_or("h1c energie eco|equilibre|performance")?;
        machine::regler_energie(n);
    }
    let n = machine::lire_energie().ok_or("Réglage illisible.")?;
    Ok(ENERGIES[n].into())
}

fn morceau() -> String {
    match musique::maintenant() {
        Some(m) => {
            let suite = if m.joue { "" } else { " (en pause)" };
            if m.artiste.is_empty() {
                format!("{}{suite}", m.titre)
            } else {
                format!("{}, {}{suite}", m.titre, m.artiste)
            }
        }
        None => "rien".into(),
    }
}

fn jouer(r: &[&str]) -> Rendu {
    if let [quoi] = r {
        let o = match *quoi {
            "pause" => musique::Touche::Pause,
            "lecture" => musique::Touche::Lecture,
            "suivant" => musique::Touche::Suivant,
            "precedent" => musique::Touche::Precedent,
            _ => return Err("h1c musique [pause|lecture|suivant|precedent]".into()),
        };
        if !musique::appuyer(o) {
            return Err("Aucune musique à commander.".into());
        }
        std::thread::sleep(Duration::from_millis(700));
    }
    Ok(morceau())
}

fn cle() -> Option<String> {
    let mut t = String::new();
    std::io::stdin().take(200).read_to_string(&mut t).ok()?;
    let t = t.trim_end_matches(['\r', '\n']);
    (!t.is_empty()).then(|| t.to_string())
}

fn wifi(r: &[&str]) -> Rendu {
    match r {
        [v @ ("on" | "off")] => {
            radios::basculer(true, *v == "on")?;
            Ok(format!("Wi-Fi {v}"))
        }
        ["liste"] => {
            radios::chercher();
            std::thread::sleep(Duration::from_secs(3));
            let o = radios::lire_wifi();
            if o.cache {
                return Err("Windows cache les réseaux : active la localisation.".into());
            }
            Ok(numeroter(o.reseaux.into_iter().map(|r| {
                let genre = match (r.connu, r.protege) {
                    (true, _) => "connu",
                    (_, true) => "mot de passe",
                    _ => "ouvert",
                };
                (r.actif, format!("{:>3} %  {}  ({genre})", r.signal, r.nom))
            })))
        }
        ["joindre", nom @ ..] => {
            let l = radios::lire_wifi().reseaux;
            let noms: Vec<String> = l.iter().map(|r| r.nom.clone()).collect();
            let r = &l[choisir(&noms, &nom.join(" "))?];
            let k = if r.protege && !r.connu {
                let k = cle().ok_or(CLE_VOULUE)?;
                if !cle_valable(&k) {
                    return Err("Le mot de passe a entre 8 et 63 caractères.".into());
                }
                Some(k)
            } else {
                None
            };
            radios::joindre(r, k.as_deref())?;
            Ok(format!("Connecté à {}", r.nom))
        }
        _ => Err("h1c wifi on|off|liste|joindre nom".into()),
    }
}

fn bluetooth(r: &[&str]) -> Rendu {
    match r {
        [v @ ("on" | "off")] => {
            radios::basculer(false, *v == "on")?;
            Ok(format!("Bluetooth {v}"))
        }
        ["liste"] => Ok(numeroter(
            radios::lire_bluetooth().appareils.into_iter().map(|a| {
                let b = a.batterie.map(|b| format!("  {b} %")).unwrap_or_default();
                (a.connecte, a.nom + &b)
            }),
        )),
        ["relier", nom @ ..] => {
            let l = radios::lire_bluetooth().appareils;
            let noms: Vec<String> = l.iter().map(|a| a.nom.clone()).collect();
            let a = &l[choisir(&noms, &nom.join(" "))?];
            radios::relier(a)?;
            let fait = if a.connecte {
                "déconnecté"
            } else {
                "connecté"
            };
            Ok(format!("{} {fait}", a.nom))
        }
        _ => Err("h1c bluetooth on|off|liste|relier nom".into()),
    }
}

fn applis(mot: &str) -> Rendu {
    let l = sources::applis().map_err(|e| e.message())?;
    let mut noms: Vec<String> = classer(&l, &HashMap::new(), mot, usize::MAX)
        .into_iter()
        .map(|a| a.nom.clone())
        .collect();
    noms.sort_by_key(|n| plat(n));
    noms.dedup();
    Ok(noms.join("\n"))
}

fn lancer(cible: &str) -> Result<(), String> {
    let c = large(cible);
    let h = unsafe { ShellExecuteW(None, w!("open"), ptr(&c), None, None, SW_SHOWNORMAL) };
    if h.0 as isize > 32 {
        Ok(())
    } else {
        Err(format!("Windows n’a pas pu ouvrir « {cible} »."))
    }
}

fn ouvre(quoi: &str) -> Rendu {
    if quoi.get(1..3) == Some(":\\") || quoi.starts_with("\\\\") {
        lancer(quoi)?;
        return Ok(quoi.into());
    }
    let l = sources::applis().map_err(|e| e.message())?;
    if let Some(a) = classer(&l, &HashMap::new(), quoi, 1).first() {
        lancer(&adresse(&a.cible))?;
        return Ok(a.nom.clone());
    }
    if quoi.contains('.') || quoi.starts_with("http") {
        let site = h1c_barre::chercher::adresse(quoi);
        lancer(&site)?;
        return Ok(site);
    }
    Err(format!(
        "Aucune appli « {quoi} ». Un fichier ? h1c cherche {quoi}"
    ))
}

fn cherche(mots: &str) -> Rendu {
    let voulus: Vec<String> = mots.split_whitespace().map(plat).collect();
    let l: Vec<String> = sources::fichiers()
        .into_iter()
        .filter(|f| {
            let n = plat(&f.nom);
            voulus.iter().all(|m| n.contains(m))
        })
        .take(40)
        .map(|f| f.chemin)
        .collect();
    if l.is_empty() {
        return Err("Aucun fichier trouvé.".into());
    }
    Ok(l.join("\n"))
}

fn programmes() -> String {
    machine::gourmands(&mut Noms::default(), 15)
        .into_iter()
        .map(|(n, m)| format!("{:>8}  {n}\n", gigas(m)))
        .collect()
}

fn reglages() -> String {
    let r = Regles::lire(&systeme::lire("regles"));
    REGLES
        .iter()
        .map(|&x| {
            let v = if r.a(x) { "on" } else { "off" };
            format!("{:<9} {v:<4} {}\n", x.cle(), x.nom())
        })
        .collect()
}

struct Vue {
    h: HWND,
    appli: String,
    titre: String,
}

fn fenetres() -> Vec<Vue> {
    let mut noms = Noms::default();
    dock::toutes()
        .into_iter()
        .filter_map(|h| {
            let appli = dock::reconnaitre(h, &mut noms)?.nom;
            let titre = machine::fenetre(h).1;
            Some(Vue { h, appli, titre })
        })
        .collect()
}

fn lister(l: &[Vue]) -> String {
    let devant = unsafe { GetForegroundWindow() };
    numeroter(
        l.iter()
            .map(|v| (v.h == devant, format!("{}  {}", v.appli, v.titre))),
    )
}

fn viser_fenetre(nom: &str) -> Result<Vue, String> {
    let mut l = fenetres();
    let applis: Vec<String> = l.iter().map(|v| v.appli.clone()).collect();
    let titres: Vec<String> = l
        .iter()
        .map(|v| format!("{}  {}", v.appli, v.titre))
        .collect();
    let vus = viser(&applis, nom);
    let i = match vus[..] {
        [i] => i,
        [] => choisir(&titres, nom)?,
        ref l => {
            return Err(l
                .iter()
                .fold("Plusieurs fenêtres, donne le numéro :".into(), |t, &i| {
                    format!("{t}\n{:>3}  {}", i + 1, titres[i])
                }));
        }
    };
    Ok(l.swap_remove(i))
}

fn avancer(h: HWND) -> Result<(), String> {
    for _ in 0..4 {
        unsafe {
            guet::neutre();
            if IsIconic(h).as_bool() {
                let _ = ShowWindow(h, SW_RESTORE);
            }
            let _ = SetForegroundWindow(h);
        }
        std::thread::sleep(Duration::from_millis(250));
        if unsafe { GetForegroundWindow() } == h {
            return Ok(());
        }
    }
    Err("Windows garde une autre fenêtre devant.".into())
}

fn fenetre(quoi: &str, nom: &str) -> Rendu {
    let v = viser_fenetre(nom)?;
    let dit = format!("{}  {}", v.appli, v.titre);
    match quoi {
        "fenetre" => avancer(v.h)?,
        "ferme" => unsafe { PostMessageW(Some(v.h), WM_CLOSE, WPARAM(0), LPARAM(0)) }
            .map_err(|e| e.message())?,
        "reduis" => {
            let _ = unsafe { ShowWindow(v.h, SW_MINIMIZE) };
        }
        "agrandis" => {
            let _ = unsafe { ShowWindow(v.h, SW_MAXIMIZE) };
        }
        "arrete" => arreter(v.h)?,
        _ => {}
    }
    Ok(dit)
}

fn arreter(h: HWND) -> Result<(), String> {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
    let c = machine::chemin(pid).ok_or("Ce programme est protégé.")?;
    let nom = c.rsplit('\\').next().unwrap_or_default().to_lowercase();
    if GARDES.contains(&nom.as_str()) {
        return Err("Je ne force pas l’arrêt de ce programme.".into());
    }
    unsafe {
        let p = OpenProcess(PROCESS_TERMINATE, false, pid).map_err(|e| e.message())?;
        let r = TerminateProcess(p, 1);
        let _ = CloseHandle(p);
        r.map_err(|e| e.message())
    }
}

fn dans(nom: &str, suite: &[&str]) -> Rendu {
    let avant = unsafe { GetForegroundWindow() };
    let v = viser_fenetre(nom)?;
    avancer(v.h)?;
    let r = geste(suite);
    std::thread::sleep(Duration::from_millis(200));
    if avant != v.h && !avant.is_invalid() {
        let _ = avancer(avant);
    }
    r.map(|_| format!("{}  {}", v.appli, v.titre))
}

fn frappe(vk: u16, code: u16, d: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(vk),
                wScan: code,
                dwFlags: d,
                ..Default::default()
            },
        },
    }
}

fn souris(d: MOUSE_EVENT_FLAGS, donnee: i32) -> INPUT {
    INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                mouseData: donnee as u32,
                dwFlags: d,
                ..Default::default()
            },
        },
    }
}

fn envoyer(l: &[INPUT]) -> Result<(), String> {
    if unsafe { SendInput(l, size_of::<INPUT>() as i32) } as usize == l.len() {
        Ok(())
    } else {
        Err("Windows a bloqué le geste.".into())
    }
}

fn etendue(vk: u16) -> KEYBD_EVENT_FLAGS {
    if matches!(vk, 0x21..=0x28 | 0x2C..=0x2E | 0x5B | 0x5D) {
        KEYEVENTF_EXTENDEDKEY
    } else {
        KEYBD_EVENT_FLAGS(0)
    }
}

fn point(x: &str, y: &str) -> Result<(), String> {
    let lire = |v: &str| v.parse::<i32>().map_err(|_| "Donne x et y en pixels.");
    unsafe { SetCursorPos(lire(x)?, lire(y)?) }.map_err(|e| e.message())
}

fn geste(r: &[&str]) -> Rendu {
    match r {
        ["ecris", t @ ..] if !t.is_empty() => {
            for u in t.join(" ").encode_utf16() {
                let bas = frappe(0, u, KEYEVENTF_UNICODE);
                let haut = frappe(0, u, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP);
                envoyer(&[bas, haut])?;
                std::thread::sleep(Duration::from_millis(6));
            }
        }
        ["touche", t] => {
            let l = touches(t).ok_or("Exemples : entree, ctrl+t, alt+f4, f11")?;
            let bas = l.iter().map(|&v| frappe(v, 0, etendue(v)));
            let haut = l
                .iter()
                .rev()
                .map(|&v| frappe(v, 0, etendue(v) | KEYEVENTF_KEYUP));
            envoyer(&bas.chain(haut).collect::<Vec<_>>())?;
        }
        ["souris"] => {
            let mut p = Default::default();
            unsafe { GetCursorPos(&mut p) }.map_err(|e| e.message())?;
            return Ok(format!("{} {}", p.x, p.y));
        }
        ["souris", x, y] => point(x, y)?,
        ["clic", suite @ ..] => {
            let (droit, suite) = match suite {
                ["droit", s @ ..] => (true, s),
                s => (false, s),
            };
            match suite {
                [] => {}
                [x, y] => point(x, y)?,
                _ => return Err("h1c clic [droit] [x y]".into()),
            }
            let (bas, haut) = if droit {
                (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP)
            } else {
                (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP)
            };
            envoyer(&[souris(bas, 0), souris(haut, 0)])?;
        }
        ["defile", sens @ ("haut" | "bas")] => {
            let n = if *sens == "haut" { 600 } else { -600 };
            envoyer(&[souris(MOUSEEVENTF_WHEEL, n)])?;
        }
        _ => return Err("Commande inconnue : h1c aide".into()),
    }
    Ok(String::new())
}
