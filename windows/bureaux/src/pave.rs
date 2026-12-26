use h1c_bureaux::doigts::{Contact, Geste, Suivi, Trame};
use std::collections::HashMap;
use std::ffi::c_void;
use windows::Win32::Devices::HumanInterfaceDevice::{
    HIDP_CAPS, HIDP_STATUS_SUCCESS, HIDP_VALUE_CAPS, HidP_GetCaps, HidP_GetUsageValue,
    HidP_GetUsages, HidP_GetValueCaps, HidP_Input, PHIDP_PREPARSED_DATA,
};
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM};
use windows::Win32::UI::Input::{
    GetRawInputData, GetRawInputDeviceInfoW, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER,
    RID_INPUT, RIDEV_INPUTSINK, RIDI_PREPARSEDDATA, RIM_TYPEHID, RegisterRawInputDevices,
};
use windows::core::Result;

const NUMERIQUE: u16 = 0x0D;
const PAVE: u16 = 0x05;
const POSE: u16 = 0x42;
const IDENTITE: u16 = 0x51;
const NOMBRE: u16 = 0x54;
const GENERIQUE: u16 = 0x01;
const X: u16 = 0x30;
const Y: u16 = 0x31;

struct Appareil {
    memoire: Vec<u64>,
    doigts: Vec<u16>,
    etendue: (f64, f64),
}

#[derive(Default)]
pub struct Pave {
    appareils: HashMap<isize, Option<Appareil>>,
    trame: Trame,
    suivi: Suivi,
}

pub fn ecouter(h: HWND) -> Result<()> {
    let pave = RAWINPUTDEVICE {
        usUsagePage: NUMERIQUE,
        usUsage: PAVE,
        dwFlags: RIDEV_INPUTSINK,
        hwndTarget: h,
    };
    unsafe { RegisterRawInputDevices(&[pave], size_of::<RAWINPUTDEVICE>() as u32) }
}

impl Appareil {
    fn ouvrir(h: HANDLE) -> Option<Appareil> {
        let mut taille = 0;
        unsafe { GetRawInputDeviceInfoW(Some(h), RIDI_PREPARSEDDATA, None, &mut taille) };
        if taille == 0 {
            return None;
        }
        let mut memoire = vec![0u64; (taille as usize).div_ceil(8)];
        let ou = memoire.as_mut_ptr().cast::<c_void>();
        let lu =
            unsafe { GetRawInputDeviceInfoW(Some(h), RIDI_PREPARSEDDATA, Some(ou), &mut taille) };
        if lu == u32::MAX {
            return None;
        }
        let mut appareil = Appareil {
            memoire,
            doigts: Vec::new(),
            etendue: (1.0, 1.0),
        };
        let mut caps = HIDP_CAPS::default();
        if unsafe { HidP_GetCaps(appareil.donnees(), &mut caps) } != HIDP_STATUS_SUCCESS {
            return None;
        }
        let mut nombre = caps.NumberInputValueCaps;
        let mut valeurs = vec![HIDP_VALUE_CAPS::default(); usize::from(nombre)];
        let lu = unsafe {
            HidP_GetValueCaps(
                HidP_Input,
                valeurs.as_mut_ptr(),
                &mut nombre,
                appareil.donnees(),
            )
        };
        if lu != HIDP_STATUS_SUCCESS {
            return None;
        }
        for v in &valeurs[..usize::from(nombre)] {
            let usage = unsafe { v.Anonymous.NotRange.Usage };
            match (v.UsagePage, usage) {
                (NUMERIQUE, IDENTITE) => appareil.doigts.push(v.LinkCollection),
                (GENERIQUE, X) => appareil.etendue.0 = f64::from(v.LogicalMax.max(1)),
                (GENERIQUE, Y) => appareil.etendue.1 = f64::from(v.LogicalMax.max(1)),
                _ => {}
            }
        }
        appareil.doigts.sort_unstable();
        Some(appareil)
    }

    fn donnees(&self) -> PHIDP_PREPARSED_DATA {
        PHIDP_PREPARSED_DATA(self.memoire.as_ptr() as isize)
    }

    fn valeur(&self, page: u16, groupe: u16, usage: u16, rapport: &[u8]) -> Option<u32> {
        let mut v = 0;
        let lu = unsafe {
            HidP_GetUsageValue(
                HidP_Input,
                page,
                Some(groupe),
                usage,
                &mut v,
                self.donnees(),
                rapport,
            )
        };
        (lu == HIDP_STATUS_SUCCESS).then_some(v)
    }

    fn pose(&self, groupe: u16, rapport: &mut [u8]) -> bool {
        let mut usages = [0u16; 16];
        let mut n = usages.len() as u32;
        let lu = unsafe {
            HidP_GetUsages(
                HidP_Input,
                NUMERIQUE,
                Some(groupe),
                usages.as_mut_ptr(),
                &mut n,
                self.donnees(),
                rapport,
            )
        };
        lu == HIDP_STATUS_SUCCESS && usages[..n as usize].contains(&POSE)
    }

    fn lire(&self, rapport: &mut [u8]) -> Option<(usize, Vec<(Contact, bool)>)> {
        let nombre = self.valeur(NUMERIQUE, 0, NOMBRE, rapport)? as usize;
        let mut lus = Vec::with_capacity(self.doigts.len());
        for &g in &self.doigts {
            let contact = Contact {
                id: self.valeur(NUMERIQUE, g, IDENTITE, rapport)?,
                x: f64::from(self.valeur(GENERIQUE, g, X, rapport)?) / self.etendue.0,
                y: f64::from(self.valeur(GENERIQUE, g, Y, rapport)?) / self.etendue.1,
            };
            lus.push((contact, self.pose(g, rapport)));
        }
        Some((nombre, lus))
    }
}

impl Pave {
    pub fn entree(&mut self, l: LPARAM) -> Vec<Geste> {
        let source = HRAWINPUT(l.0 as *mut c_void);
        let entete = size_of::<RAWINPUTHEADER>() as u32;
        let mut taille = 0;
        unsafe { GetRawInputData(source, RID_INPUT, None, &mut taille, entete) };
        let mut memoire = vec![0u64; (taille as usize).div_ceil(8)];
        let ou = memoire.as_mut_ptr().cast::<c_void>();
        let lu = unsafe { GetRawInputData(source, RID_INPUT, Some(ou), &mut taille, entete) };
        if lu == u32::MAX || (lu as usize) < size_of::<RAWINPUTHEADER>() + 8 {
            return Vec::new();
        }
        let brut = ou.cast::<RAWINPUT>();
        let (appareil, longueur, fois, debut) = unsafe {
            if (*brut).header.dwType != RIM_TYPEHID.0 {
                return Vec::new();
            }
            let hid = &raw const (*brut).data.hid;
            let debut = (&raw const (*hid).bRawData)
                .cast::<u8>()
                .offset_from(ou.cast::<u8>()) as usize;
            (
                (*brut).header.hDevice,
                (*hid).dwSizeHid as usize,
                (*hid).dwCount as usize,
                debut,
            )
        };
        if longueur == 0 || debut + longueur * fois > lu as usize {
            return Vec::new();
        }
        let octets = unsafe { std::slice::from_raw_parts_mut(ou.cast::<u8>(), lu as usize) };
        let Some(a) = self
            .appareils
            .entry(appareil.0 as isize)
            .or_insert_with(|| Appareil::ouvrir(appareil))
        else {
            return Vec::new();
        };
        let mut gestes = Vec::new();
        for rapport in octets[debut..debut + longueur * fois].chunks_mut(longueur) {
            if let Some((nombre, lus)) = a.lire(rapport)
                && let Some(poses) = self.trame.rapport(nombre, &lus)
            {
                gestes.extend(self.suivi.trame(poses));
            }
        }
        gestes
    }
}
