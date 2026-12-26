use crate::machine::liaisons;
use crate::rendu::{large, ptr};
use h1c_barre::reseaux::{Appareil, Reseau, profil, ranger, ranger_appareils};
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::time::Duration;
use windows::Devices::Bluetooth::{
    BluetoothCacheMode, BluetoothConnectionStatus, BluetoothDevice, BluetoothError,
    BluetoothLEDevice, BluetoothMajorClass,
};
use windows::Devices::Enumeration::{DeviceInformation, DeviceInformationKind};
use windows::Devices::Radios::{Radio, RadioAccessStatus, RadioKind, RadioState};
use windows::Foundation::IReference;
use windows::Win32::Foundation::{ERROR_ACCESS_DENIED, HANDLE};
use windows::Win32::NetworkManagement::WiFi::*;
use windows::core::{GUID, HSTRING, Interface, PCWSTR, Result};

const TAILSCALE: &str = r"C:\Program Files\Tailscale\tailscale.exe";
const SANS_FENETRE: u32 = 0x0800_0000;
const CONTENEUR: &str = "System.Devices.Aep.ContainerId";
const BATTERIE: &str = "{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2";
const RATE: &str = "Windows n’a pas accepté.";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ondes {
    pub wifi: Option<bool>,
    pub cache: bool,
    pub reseaux: Vec<Reseau>,
    pub vpn: Option<bool>,
    pub bluetooth: Option<bool>,
    pub appareils: Vec<Appareil>,
}

struct Client(HANDLE);

impl Client {
    fn ouvrir() -> Option<Client> {
        let (mut version, mut h) = (0, HANDLE::default());
        (unsafe { WlanOpenHandle(2, None, &mut version, &mut h) } == 0).then_some(Client(h))
    }

    fn carte(&self) -> Option<GUID> {
        let mut p: *mut WLAN_INTERFACE_INFO_LIST = std::ptr::null_mut();
        unsafe {
            if WlanEnumInterfaces(self.0, None, &mut p) != 0 {
                return None;
            }
            let g = ((*p).dwNumberOfItems > 0).then(|| (*p).InterfaceInfo[0].InterfaceGuid);
            WlanFreeMemory(p.cast());
            g
        }
    }

    fn voir<T>(
        &self,
        f: impl Fn(&WLAN_AVAILABLE_NETWORK) -> Option<T>,
    ) -> std::result::Result<Vec<T>, u32> {
        let carte = self.carte().ok_or(0u32)?;
        let mut p: *mut WLAN_AVAILABLE_NETWORK_LIST = std::ptr::null_mut();
        unsafe {
            let e = WlanGetAvailableNetworkList(self.0, &carte, 0, None, &mut p);
            if e != 0 {
                return Err(e);
            }
            let l = std::slice::from_raw_parts(
                (&raw const (*p).Network).cast::<WLAN_AVAILABLE_NETWORK>(),
                (*p).dwNumberOfItems as usize,
            );
            let r = l.iter().filter_map(f).collect();
            WlanFreeMemory(p.cast());
            Ok(r)
        }
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        unsafe { WlanCloseHandle(self.0, None) };
    }
}

fn nom(n: &WLAN_AVAILABLE_NETWORK) -> String {
    let l = (n.dot11Ssid.uSSIDLength as usize).min(32);
    String::from_utf8_lossy(&n.dot11Ssid.ucSSID[..l]).into_owned()
}

fn reseaux() -> std::result::Result<Vec<Reseau>, u32> {
    let c = Client::ouvrir().ok_or(0u32)?;
    c.voir(|n| {
        Some(Reseau {
            nom: nom(n),
            signal: n.wlanSignalQuality,
            protege: n.bSecurityEnabled.as_bool(),
            connu: n.dwFlags & WLAN_AVAILABLE_NETWORK_HAS_PROFILE != 0,
            actif: n.dwFlags & WLAN_AVAILABLE_NETWORK_CONNECTED != 0,
            moderne: n.dot11DefaultAuthAlgorithm == DOT11_AUTH_ALGO_WPA3_SAE,
        })
    })
    .map(ranger)
}

pub fn chercher() {
    if let Some(c) = Client::ouvrir()
        && let Some(g) = c.carte()
    {
        unsafe { WlanScan(c.0, &g, None, None, None) };
    }
}

pub fn joindre(r: &Reseau, cle: Option<&str>) -> std::result::Result<(), &'static str> {
    const REFUS: &str = "Connexion impossible. Vérifie le mot de passe.";
    let c = Client::ouvrir().ok_or(RATE)?;
    let carte = c.carte().ok_or("Aucune carte Wi-Fi.")?;
    let neuf = !r.connu;
    if neuf {
        let x = large(&profil(&r.nom, cle, r.moderne));
        let mut raison = 0;
        let e = unsafe {
            WlanSetProfile(
                c.0,
                &carte,
                WLAN_PROFILE_USER,
                ptr(&x),
                PCWSTR::null(),
                false,
                None,
                &mut raison,
            )
        };
        if e != 0 {
            return Err(REFUS);
        }
    }
    let connu = c
        .voir(|n| {
            (nom(n) == r.nom && n.strProfileName[0] != 0).then_some(n.strProfileName.to_vec())
        })
        .ok()
        .and_then(|l| l.into_iter().next())
        .unwrap_or_else(|| large(&r.nom));
    let p = WLAN_CONNECTION_PARAMETERS {
        wlanConnectionMode: wlan_connection_mode_profile,
        strProfile: ptr(&connu),
        dot11BssType: dot11_BSS_type_any,
        ..Default::default()
    };
    let parti = unsafe { WlanConnect(c.0, &carte, &p, None) } == 0;
    for _ in 0..if parti { 24 } else { 0 } {
        std::thread::sleep(Duration::from_millis(500));
        if reseaux().is_ok_and(|l| l.iter().any(|x| x.actif && x.nom == r.nom)) {
            return Ok(());
        }
    }
    if neuf {
        unsafe { WlanDeleteProfile(c.0, &carte, ptr(&connu), None) };
        return Err(if cle.is_some() {
            REFUS
        } else {
            "Connexion impossible."
        });
    }
    Err("Connexion impossible. Rapproche-toi du réseau et réessaie.")
}

fn radio(sorte: RadioKind) -> Option<Radio> {
    Radio::GetRadiosAsync()
        .and_then(|r| r.join())
        .ok()?
        .into_iter()
        .find(|r| r.Kind().is_ok_and(|k| k == sorte))
}

fn allumee(sorte: RadioKind) -> Option<bool> {
    radio(sorte)?.State().ok().map(|e| e == RadioState::On)
}

pub fn basculer(wifi: bool, oui: bool) -> std::result::Result<(), &'static str> {
    let sorte = if wifi {
        RadioKind::WiFi
    } else {
        RadioKind::Bluetooth
    };
    let fait = || -> Result<bool> {
        if Radio::RequestAccessAsync()?.join()? != RadioAccessStatus::Allowed {
            return Ok(false);
        }
        let Some(r) = radio(sorte) else {
            return Ok(false);
        };
        let e = if oui { RadioState::On } else { RadioState::Off };
        Ok(r.SetStateAsync(e)?.join()? == RadioAccessStatus::Allowed)
    };
    fait().unwrap_or(false).then_some(()).ok_or(RATE)
}

fn tailscale(mots: &[&str]) -> Option<String> {
    let s = Command::new(TAILSCALE)
        .args(mots)
        .creation_flags(SANS_FENETRE)
        .output()
        .ok()?;
    s.status
        .success()
        .then(|| String::from_utf8_lossy(&s.stdout).into_owned())
}

fn vpn() -> Option<bool> {
    tailscale(&["status", "--json"]).map(|t| {
        t.lines()
            .any(|l| l.contains("\"BackendState\"") && l.contains("\"Running\""))
    })
}

pub fn basculer_vpn(oui: bool) -> std::result::Result<(), &'static str> {
    tailscale(if oui {
        &["up", "--timeout", "12s"]
    } else {
        &["down"]
    })
    .map(|_| ())
    .ok_or("Tailscale n’a pas répondu.")
}

fn conteneur(d: &DeviceInformation) -> Option<GUID> {
    let v = d
        .Properties()
        .ok()?
        .Lookup(&HSTRING::from(CONTENEUR))
        .ok()?;
    v.cast::<IReference<GUID>>().ok()?.Value().ok()
}

fn batterie(c: &GUID) -> Option<u8> {
    let filtre = HSTRING::from(format!("System.Devices.ContainerId:=\"{{{c:?}}}\""));
    let voulu = vec![HSTRING::from(BATTERIE)].into();
    DeviceInformation::FindAllAsyncWithKindAqsFilterAndAdditionalProperties(
        &filtre,
        Some(&voulu),
        DeviceInformationKind::Device,
    )
    .ok()?
    .join()
    .ok()?
    .into_iter()
    .find_map(|n| {
        let v = n.Properties().ok()?.Lookup(&HSTRING::from(BATTERIE)).ok()?;
        let n = v.cast::<IReference<u8>>().ok()?.Value().ok()?;
        Some(n.min(100))
    })
}

fn appareils() -> Vec<Appareil> {
    let choix = [
        (
            BluetoothDevice::GetDeviceSelectorFromPairingState(true),
            false,
        ),
        (
            BluetoothLEDevice::GetDeviceSelectorFromPairingState(true),
            false,
        ),
        (
            BluetoothDevice::GetDeviceSelectorFromConnectionStatus(
                BluetoothConnectionStatus::Connected,
            ),
            true,
        ),
        (
            BluetoothLEDevice::GetDeviceSelectorFromConnectionStatus(
                BluetoothConnectionStatus::Connected,
            ),
            true,
        ),
    ];
    let mut l = Vec::new();
    for (s, connecte) in choix {
        let Ok(s) = s else { continue };
        let voulu = vec![HSTRING::from(CONTENEUR)].into();
        let Ok(vus) =
            DeviceInformation::FindAllAsyncAqsFilterAndAdditionalProperties(&s, Some(&voulu))
                .and_then(|o| o.join())
        else {
            continue;
        };
        for d in vus {
            let batterie = connecte
                .then(|| conteneur(&d).and_then(|c| batterie(&c)))
                .flatten();
            l.push(Appareil {
                id: d.Id().map(|i| i.to_string()).unwrap_or_default(),
                nom: d.Name().map(|n| n.to_string()).unwrap_or_default(),
                connecte,
                batterie,
            });
        }
    }
    ranger_appareils(l)
}

fn telephones() -> Result<Vec<BluetoothDevice>> {
    let s = BluetoothDevice::GetDeviceSelectorFromPairingState(true)?;
    let l = DeviceInformation::FindAllAsyncAqsFilter(&s)?.join()?;
    Ok(l.into_iter()
        .filter_map(|d| {
            BluetoothDevice::FromIdAsync(&d.Id().ok()?)
                .ok()?
                .join()
                .ok()
        })
        .filter(|d| {
            d.ClassOfDevice()
                .and_then(|c| c.MajorClass())
                .is_ok_and(|c| c == BluetoothMajorClass::Phone)
        })
        .collect())
}

pub fn telephone_ici() -> Option<bool> {
    if allumee(RadioKind::Bluetooth) != Some(true) {
        return None;
    }
    let l = telephones().ok().filter(|l| !l.is_empty())?;
    let repond = |t: &BluetoothDevice| {
        t.ConnectionStatus()
            .is_ok_and(|c| c == BluetoothConnectionStatus::Connected)
            || t.GetRfcommServicesWithCacheModeAsync(BluetoothCacheMode::Uncached)
                .and_then(|o| o.join())
                .and_then(|r| r.Error())
                .is_ok_and(|e| e == BluetoothError::Success)
    };
    Some(l.iter().any(|t| repond(t) || repond(t)))
}

pub fn relier(a: &Appareil) -> std::result::Result<(), &'static str> {
    if liaisons(&a.nom, !a.connecte) == 0 {
        return Err("Cet appareil se connecte tout seul quand tu l’allumes.");
    }
    for _ in 0..16 {
        std::thread::sleep(Duration::from_millis(500));
        if appareils()
            .iter()
            .any(|x| x.nom == a.nom && x.connecte != a.connecte)
        {
            return Ok(());
        }
    }
    Err("L’appareil ne répond pas. Allume-le et rapproche-le.")
}

pub fn lire_wifi() -> Ondes {
    let wifi = allumee(RadioKind::WiFi);
    let l = if wifi == Some(true) {
        reseaux()
    } else {
        Ok(Vec::new())
    };
    Ondes {
        wifi,
        cache: l.as_ref().err() == Some(&ERROR_ACCESS_DENIED.0),
        reseaux: l.unwrap_or_default(),
        vpn: vpn(),
        ..Default::default()
    }
}

pub fn lire_bluetooth() -> Ondes {
    let bluetooth = allumee(RadioKind::Bluetooth);
    Ondes {
        appareils: if bluetooth == Some(true) {
            appareils()
        } else {
            Vec::new()
        },
        bluetooth,
        ..Default::default()
    }
}
