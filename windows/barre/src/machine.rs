use crate::rendu::{large, ptr};
use h1c_barre::format::{Batterie, application};
use std::collections::HashMap;
use std::ffi::c_void;
use windows::Wdk::System::SystemInformation::{
    NtQuerySystemInformation, SystemProcessorPerformanceInformation,
};
use windows::Win32::Devices::Display::{
    DISPLAY_BRIGHTNESS, IOCTL_VIDEO_QUERY_DISPLAY_BRIGHTNESS, IOCTL_VIDEO_SET_DISPLAY_BRIGHTNESS,
};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Foundation::{CloseHandle, GENERIC_READ, GENERIC_WRITE, HANDLE, HWND, RECT};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::*;
use windows::Win32::Media::KernelStreaming::{
    IKsControl, KSIDENTIFIER, KSIDENTIFIER_0_0, KSPROPERTY_TYPE_GET, KSPROPSETID_BtAudio,
};
use windows::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2};
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::IO::DeviceIoControl;
use windows::Win32::System::Power::*;
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowTextW, GetWindowThreadProcessId, SPI_GETWORKAREA, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    SystemParametersInfoW,
};
use windows::core::{
    GUID, HRESULT, IUnknown, IUnknown_Vtbl, Interface, PCWSTR, PWSTR, Result, interface, w,
};

#[interface("f8679f50-850a-41cf-9c72-430f290290c8")]
unsafe trait IReglageAudio: IUnknown {
    unsafe fn r1(&self) -> HRESULT;
    unsafe fn r2(&self) -> HRESULT;
    unsafe fn r3(&self) -> HRESULT;
    unsafe fn r4(&self) -> HRESULT;
    unsafe fn r5(&self) -> HRESULT;
    unsafe fn r6(&self) -> HRESULT;
    unsafe fn r7(&self) -> HRESULT;
    unsafe fn r8(&self) -> HRESULT;
    unsafe fn r9(&self) -> HRESULT;
    unsafe fn r10(&self) -> HRESULT;
    unsafe fn defaut(&self, id: PCWSTR, role: ERole) -> HRESULT;
}

const REGLAGE_AUDIO: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);

#[derive(Clone, Default, PartialEq)]
pub struct Sortie {
    pub id: String,
    pub nom: String,
    pub active: bool,
}

fn audio() -> Result<IMMDeviceEnumerator> {
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}

fn volume() -> Result<IAudioEndpointVolume> {
    unsafe {
        audio()?
            .GetDefaultAudioEndpoint(eRender, eMultimedia)?
            .Activate(CLSCTX_ALL, None)
    }
}

pub fn octets_reseau() -> (u64, u64) {
    let mut t = std::ptr::null_mut();
    if unsafe { GetIfTable2(&mut t) }.is_err() || t.is_null() {
        return (0, 0);
    }
    unsafe {
        let l = std::slice::from_raw_parts((*t).Table.as_ptr(), (*t).NumEntries as usize);
        let somme = l
            .iter()
            .filter(|i| i.InterfaceAndOperStatusFlags._bitfield & 1 == 1)
            .fold((0, 0), |(a, b), i| (a + i.InOctets, b + i.OutOctets));
        FreeMibTable(t.cast());
        somme
    }
}

pub fn lire_volume() -> Option<(f32, bool)> {
    let v = volume().ok()?;
    unsafe {
        Some((
            v.GetMasterVolumeLevelScalar().ok()?,
            v.GetMute().ok()?.as_bool(),
        ))
    }
}

pub fn regler_volume(n: f32) {
    if let Ok(v) = volume() {
        unsafe {
            let _ = v.SetMasterVolumeLevelScalar(n.clamp(0.0, 1.0), std::ptr::null());
            let _ = v.SetMute(false, std::ptr::null());
        }
    }
}

#[derive(Clone)]
pub struct Source {
    pub nom: String,
    chemin: String,
    pub volume: f32,
}

fn chaque_source(mut f: impl FnMut(&str, &ISimpleAudioVolume)) -> Result<()> {
    unsafe {
        let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let g: IAudioSessionManager2 = e
            .GetDefaultAudioEndpoint(eRender, eMultimedia)?
            .Activate(CLSCTX_ALL, None)?;
        let l = g.GetSessionEnumerator()?;
        for i in 0..l.GetCount()? {
            let Ok(c) = l
                .GetSession(i)
                .and_then(|c| c.cast::<IAudioSessionControl2>())
            else {
                continue;
            };
            let vive = c.GetState().is_ok_and(|e| e != AudioSessionStateExpired);
            let pid = c.GetProcessId().unwrap_or(0);
            if let Some(p) = (vive && pid != 0).then(|| chemin(pid)).flatten()
                && !p.to_lowercase().starts_with("c:\\windows\\")
                && let Ok(v) = c.cast()
            {
                f(&p, &v);
            }
        }
    }
    Ok(())
}

pub fn sources() -> Vec<Source> {
    let mut noms = Noms::default();
    let mut l: Vec<Source> = Vec::new();
    let _ = chaque_source(|p, v| {
        if !l.iter().any(|s| s.chemin == p) {
            l.push(Source {
                nom: noms.de(p),
                chemin: p.into(),
                volume: unsafe { v.GetMasterVolume() }.unwrap_or(1.0),
            });
        }
    });
    l
}

pub fn regler_source(s: &Source) {
    let _ = chaque_source(|p, v| {
        if p == s.chemin {
            let _ = unsafe { v.SetMasterVolume(s.volume.clamp(0.0, 1.0), std::ptr::null()) };
        }
    });
}

pub fn couper(muet: bool) {
    if let Ok(v) = volume() {
        let _ = unsafe { v.SetMute(muet, std::ptr::null()) };
    }
}

fn identifiant(d: &IMMDevice) -> Option<String> {
    unsafe {
        let p = d.GetId().ok()?;
        let t = p.to_string().ok();
        CoTaskMemFree(Some(p.0.cast()));
        t
    }
}

pub fn sorties() -> Vec<Sortie> {
    let lire = || -> Result<Vec<Sortie>> {
        unsafe {
            let e = audio()?;
            let defaut = e
                .GetDefaultAudioEndpoint(eRender, eMultimedia)
                .ok()
                .and_then(|d| identifiant(&d));
            let c = e.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
            Ok((0..c.GetCount()?)
                .filter_map(|i| {
                    let d = c.Item(i).ok()?;
                    let id = identifiant(&d)?;
                    let p = d.OpenPropertyStore(STGM_READ).ok()?;
                    let nom = p.GetValue(&PKEY_Device_FriendlyName).ok()?.to_string();
                    Some(Sortie {
                        active: Some(&id) == defaut.as_ref(),
                        id,
                        nom,
                    })
                })
                .collect())
        }
    };
    lire().unwrap_or_default()
}

fn liaison(e: &IMMDeviceEnumerator, d: &IMMDevice) -> Result<IKsControl> {
    unsafe {
        let t: IDeviceTopology = d.Activate(CLSCTX_ALL, None)?;
        let p = t.GetConnector(0)?.GetDeviceIdConnectedTo()?;
        let filtre = e.GetDevice(PCWSTR(p.0));
        CoTaskMemFree(Some(p.0.cast()));
        filtre?.Activate(CLSCTX_ALL, None)
    }
}

pub fn liaisons(nom: &str, joindre: bool) -> usize {
    let mut demande = KSIDENTIFIER::default();
    demande.Anonymous.Anonymous = KSIDENTIFIER_0_0 {
        Set: KSPROPSETID_BtAudio,
        Id: if joindre { 0 } else { 1 },
        Flags: KSPROPERTY_TYPE_GET,
    };
    let lire = || -> Result<usize> {
        unsafe {
            let e = audio()?;
            let etats = DEVICE_STATE(DEVICE_STATE_ACTIVE.0 | DEVICE_STATE_UNPLUGGED.0);
            let c = e.EnumAudioEndpoints(eAll, etats)?;
            let mut n = 0;
            for i in 0..c.GetCount()? {
                let d = c.Item(i)?;
                let p = d.OpenPropertyStore(STGM_READ)?;
                let ici = p.GetValue(&PKEY_Device_FriendlyName)?.to_string();
                if !ici.contains(nom) {
                    continue;
                }
                let mut rendu = 0;
                let taille = size_of::<KSIDENTIFIER>() as u32;
                n += usize::from(liaison(&e, &d).is_ok_and(|k| {
                    k.KsProperty(&demande, taille, std::ptr::null_mut(), 0, &mut rendu)
                        .is_ok()
                }));
            }
            Ok(n)
        }
    };
    lire().unwrap_or(0)
}

pub fn choisir_sortie(id: &str) {
    let id = large(id);
    unsafe {
        if let Ok(r) = CoCreateInstance::<_, IReglageAudio>(&REGLAGE_AUDIO, None, CLSCTX_ALL) {
            for role in [eConsole, eMultimedia, eCommunications] {
                let _ = r.defaut(ptr(&id), role);
            }
        }
    }
}

pub fn batterie() -> Option<Batterie> {
    let mut e = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut e) }.ok()?;
    if e.BatteryFlag & 128 != 0 || e.BatteryLifePercent > 100 {
        return None;
    }
    let mut b = SYSTEM_BATTERY_STATE::default();
    let lu = unsafe {
        CallNtPowerInformation(
            SystemBatteryState,
            None,
            0,
            Some((&raw mut b).cast()),
            size_of::<SYSTEM_BATTERY_STATE>() as u32,
        )
    };
    let secteur = e.ACLineStatus == 1;
    let charge = e.BatteryFlag & 8 != 0;
    let debit = (b.Rate as i32).unsigned_abs();
    let quantite = if charge {
        b.MaxCapacity.saturating_sub(b.RemainingCapacity)
    } else {
        b.RemainingCapacity
    };
    let reste = (lu.is_ok() && debit > 500 && debit < 200_000 && (charge || !secteur))
        .then(|| (u64::from(quantite) * 3600 / u64::from(debit)) as u32);
    Some(Batterie {
        pour_cent: e.BatteryLifePercent,
        secteur,
        charge,
        reste,
    })
}

fn ecran<T>(f: impl FnOnce(HANDLE) -> Option<T>) -> Option<T> {
    unsafe {
        let h = CreateFileW(
            w!("\\\\.\\LCD"),
            (GENERIC_READ | GENERIC_WRITE).0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_FLAGS_AND_ATTRIBUTES(0),
            None,
        )
        .ok()?;
        let r = f(h);
        let _ = CloseHandle(h);
        r
    }
}

pub fn lire_luminosite() -> Option<u8> {
    ecran(|h| {
        let mut d = DISPLAY_BRIGHTNESS::default();
        let mut n = 0;
        unsafe {
            DeviceIoControl(
                h,
                IOCTL_VIDEO_QUERY_DISPLAY_BRIGHTNESS,
                None,
                0,
                Some((&raw mut d).cast()),
                size_of::<DISPLAY_BRIGHTNESS>() as u32,
                Some(&mut n),
                None,
            )
        }
        .ok()?;
        Some(if batterie().is_none_or(|b| b.secteur) {
            d.ucACBrightness
        } else {
            d.ucDCBrightness
        })
    })
}

pub fn regler_luminosite(n: u8) {
    ecran(|h| {
        let d = DISPLAY_BRIGHTNESS {
            ucDisplayPolicy: 3,
            ucACBrightness: n,
            ucDCBrightness: n,
        };
        unsafe {
            DeviceIoControl(
                h,
                IOCTL_VIDEO_SET_DISPLAY_BRIGHTNESS,
                Some((&raw const d).cast()),
                size_of::<DISPLAY_BRIGHTNESS>() as u32,
                None,
                0,
                None,
                None,
            )
        }
        .ok()
    });
}

const ENERGIES: [GUID; 3] = [
    GUID::from_u128(0x961cc777_2547_4f9d_8174_7d86181b8a7a),
    GUID::from_u128(0),
    GUID::from_u128(0xded574b5_45a0_4f42_8737_46345c09c238),
];

#[link(name = "powrprof", kind = "raw-dylib")]
unsafe extern "system" {
    fn PowerGetEffectiveOverlayScheme(g: *mut GUID) -> u32;
    fn PowerSetActiveOverlayScheme(g: GUID) -> u32;
}

pub fn lire_energie() -> Option<usize> {
    let mut g = GUID::zeroed();
    if unsafe { PowerGetEffectiveOverlayScheme(&mut g) } != 0 {
        return None;
    }
    ENERGIES.iter().position(|e| *e == g)
}

pub fn regler_energie(n: usize) {
    if let Some(g) = ENERGIES.get(n) {
        unsafe { PowerSetActiveOverlayScheme(*g) };
    }
}

pub fn eveil(garder: bool) {
    let e = if garder {
        ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED
    } else {
        ES_CONTINUOUS
    };
    unsafe { SetThreadExecutionState(e) };
}

pub fn dormir() {
    let _ = unsafe { SetSuspendState(false, false, false) };
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Coeur {
    repos: i64,
    noyau: i64,
    utilisateur: i64,
    dpc: i64,
    interruption: i64,
    nombre: u32,
}

#[derive(Default)]
pub struct Processeur {
    avant: Vec<Coeur>,
}

impl Processeur {
    pub fn mesurer(&mut self) -> Vec<f32> {
        let mut c = vec![Coeur::default(); 256];
        let mut n = 0u32;
        let lu = unsafe {
            NtQuerySystemInformation(
                SystemProcessorPerformanceInformation,
                c.as_mut_ptr().cast::<c_void>(),
                (c.len() * size_of::<Coeur>()) as u32,
                &mut n,
            )
        };
        if lu.is_err() {
            return Vec::new();
        }
        c.truncate(n as usize / size_of::<Coeur>());
        let charges = c
            .iter()
            .zip(&self.avant)
            .map(|(a, b)| {
                let total = (a.noyau - b.noyau) + (a.utilisateur - b.utilisateur);
                let repos = a.repos - b.repos;
                if total > 0 {
                    ((total - repos) as f32 / total as f32).clamp(0.0, 1.0)
                } else {
                    0.0
                }
            })
            .collect();
        self.avant = c;
        charges
    }
}

pub fn memoire() -> (u64, u64) {
    let mut m = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    let _ = unsafe { GlobalMemoryStatusEx(&mut m) };
    (m.ullTotalPhys - m.ullAvailPhys, m.ullTotalPhys)
}

pub fn disques() -> Vec<(char, u64, u64)> {
    let masque = unsafe { GetLogicalDrives() };
    ('A'..='Z')
        .enumerate()
        .filter(|(i, _)| masque & (1 << i) != 0)
        .filter_map(|(_, c)| {
            let racine = large(&format!("{c}:\\"));
            let (mut total, mut libre) = (0, 0);
            unsafe {
                if GetDriveTypeW(ptr(&racine)) != 3 {
                    return None;
                }
                GetDiskFreeSpaceExW(ptr(&racine), None, Some(&mut total), Some(&mut libre)).ok()?;
            }
            Some((c, total - libre, total))
        })
        .collect()
}

pub fn chemin(pid: u32) -> Option<String> {
    let mut t = [0u16; 512];
    let mut n = t.len() as u32;
    unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let lu = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(t.as_mut_ptr()), &mut n);
        let _ = CloseHandle(p);
        lu.ok()?;
    }
    Some(String::from_utf16_lossy(&t[..n as usize]))
}

fn description(chemin: &str) -> Option<String> {
    let c = large(chemin);
    unsafe {
        let n = GetFileVersionInfoSizeW(ptr(&c), None);
        if n == 0 {
            return None;
        }
        let mut d = vec![0u8; n as usize];
        GetFileVersionInfoW(ptr(&c), None, n, d.as_mut_ptr().cast()).ok()?;
        let lire = |cle: &str| {
            let cle = large(cle);
            let (mut p, mut l) = (std::ptr::null_mut(), 0u32);
            VerQueryValueW(d.as_ptr().cast(), ptr(&cle), &mut p, &mut l)
                .as_bool()
                .then_some((p, l))
        };
        let (p, l) = lire("\\VarFileInfo\\Translation")?;
        if l < 4 {
            return None;
        }
        let langue = std::slice::from_raw_parts(p.cast::<u16>(), 2);
        let (p, l) = lire(&format!(
            "\\StringFileInfo\\{:04x}{:04x}\\FileDescription",
            langue[0], langue[1]
        ))?;
        if l == 0 {
            return None;
        }
        PCWSTR(p.cast()).to_string().ok()
    }
}

#[derive(Default)]
pub struct Noms(HashMap<String, String>);

impl Noms {
    pub fn de(&mut self, chemin: &str) -> String {
        if let Some(n) = self.0.get(chemin) {
            return n.clone();
        }
        let fichier = chemin.rsplit('\\').next().unwrap_or_default();
        let nom = application(
            &description(chemin).unwrap_or_default(),
            fichier.trim_end_matches(".exe"),
        );
        self.0.insert(chemin.to_string(), nom.clone());
        nom
    }
}

pub fn gourmands(noms: &mut Noms, combien: usize) -> Vec<(String, u64)> {
    let mut par_chemin: HashMap<String, u64> = HashMap::new();
    unsafe {
        let Ok(photo) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return Vec::new();
        };
        let mut e = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut suite = Process32FirstW(photo, &mut e).is_ok();
        while suite {
            if let Some(m) = occupation(e.th32ProcessID) {
                let n = e.szExeFile.iter().position(|&c| c == 0).unwrap_or(0);
                let c = chemin(e.th32ProcessID)
                    .unwrap_or_else(|| String::from_utf16_lossy(&e.szExeFile[..n]));
                *par_chemin.entry(c).or_default() += m;
            }
            suite = Process32NextW(photo, &mut e).is_ok();
        }
        let _ = CloseHandle(photo);
    }
    let mut liste: Vec<_> = par_chemin.into_iter().collect();
    liste.sort_by_key(|(_, m)| std::cmp::Reverse(*m));
    liste
        .into_iter()
        .take(combien)
        .map(|(c, m)| (noms.de(&c), m))
        .collect()
}

fn occupation(pid: u32) -> Option<u64> {
    let mut m = PROCESS_MEMORY_COUNTERS::default();
    unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let lu = GetProcessMemoryInfo(p, &mut m, size_of::<PROCESS_MEMORY_COUNTERS>() as u32);
        let _ = CloseHandle(p);
        lu.ok()?;
    }
    Some(m.WorkingSetSize as u64)
}

pub fn place() -> RECT {
    let mut r = RECT::default();
    let options = SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0);
    let _ =
        unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, Some((&raw mut r).cast()), options) };
    r
}

pub fn fenetre(h: HWND) -> (String, String) {
    let mut t = [0u16; 256];
    let mut pid = 0;
    let n = unsafe {
        GetWindowThreadProcessId(h, Some(&mut pid));
        GetWindowTextW(h, &mut t)
    };
    (
        chemin(pid).unwrap_or_default(),
        String::from_utf16_lossy(&t[..n.max(0) as usize]),
    )
}

pub fn bande(gauche: i32, y: i32, droite: i32) -> Vec<u32> {
    pixels((gauche, y, droite - gauche, 1), (240, 1))
}

pub fn pixels((x, y, l, h): (i32, i32, i32, i32), (large, haut): (i32, i32)) -> Vec<u32> {
    let format = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: large,
            biHeight: -haut,
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        },
        ..Default::default()
    };
    unsafe {
        let ecran = GetDC(None);
        let memoire = CreateCompatibleDC(Some(ecran));
        let mut p = std::ptr::null_mut();
        let image = CreateDIBSection(Some(memoire), &format, DIB_RGB_COLORS, &mut p, None, 0);
        let mut pixels = Vec::new();
        if let Ok(image) = image {
            let avant = SelectObject(memoire, image.into());
            SetStretchBltMode(memoire, COLORONCOLOR);
            if StretchBlt(memoire, 0, 0, large, haut, Some(ecran), x, y, l, h, SRCCOPY).as_bool() {
                let _ = GdiFlush();
                pixels =
                    std::slice::from_raw_parts(p.cast::<u32>(), (large * haut) as usize).to_vec();
            }
            SelectObject(memoire, avant);
            let _ = DeleteObject(image.into());
        }
        let _ = DeleteDC(memoire);
        ReleaseDC(None, ecran);
        pixels
    }
}
