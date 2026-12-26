use h1c_bureaux::carte::{HAUTEUR, Image, LARGEUR};
use h1c_bureaux::grille::Grille;
use std::ffi::c_void;
use windows::Win32::Foundation::{
    COLORREF, CloseHandle, HANDLE, HWND, LPARAM, POINT, RECT, SIZE, WPARAM,
};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, SelectObject,
};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::AccessibleObjectFromPoint;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_KEYUP, MOUSEEVENTF_LEFTDOWN,
    MOUSEEVENTF_LEFTUP, MOUSEINPUT, SendInput, VIRTUAL_KEY,
};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, PWSTR, w};

const BARRE: u32 = WM_APP + 3;
pub const MARQUE: usize = 0x6831_6362;
const COQUILLE: [&str; 10] = [
    "h1c-toile",
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
    "Windows.UI.Core.CoreWindow",
    "XamlExplorerHostIslandWindow",
    "ForegroundStaging",
    "MultitaskingViewFrame",
    "h1c-bureaux",
];
const EPINGLES: [&str; 1] = ["ilot"];
const ROLE_ICONE: i32 = 34;

pub fn hwnd(h: isize) -> HWND {
    HWND(h as *mut c_void)
}

pub fn classe(h: HWND) -> String {
    let mut t = [0u16; 128];
    let n = unsafe { GetClassNameW(h, &mut t) };
    String::from_utf16_lossy(&t[..n.max(0) as usize])
}

pub fn programme(h: HWND) -> String {
    let mut pid = 0;
    let mut t = [0u16; 512];
    let mut n = t.len() as u32;
    unsafe {
        GetWindowThreadProcessId(h, Some(&mut pid));
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return String::new();
        };
        let lu = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(t.as_mut_ptr()), &mut n);
        let _ = CloseHandle(p);
        if lu.is_err() {
            return String::new();
        }
    }
    let chemin = String::from_utf16_lossy(&t[..n as usize]).to_lowercase();
    let nom = chemin.rsplit('\\').next().unwrap_or_default();
    nom.trim_end_matches(".exe").to_string()
}

pub fn rect(h: HWND) -> Option<RECT> {
    let mut r = RECT::default();
    unsafe { GetWindowRect(h, &mut r) }.ok()?;
    (r.right > r.left && r.bottom > r.top).then_some(r)
}

pub fn milieu(r: &RECT) -> (i32, i32) {
    ((r.left + r.right) / 2, (r.top + r.bottom) / 2)
}

pub fn presente(h: HWND) -> bool {
    unsafe { IsWindowVisible(h).as_bool() && !IsIconic(h).as_bool() }
}

fn affichee(h: HWND) -> bool {
    if !presente(h) || rect(h).is_none() {
        return false;
    }
    let mut cachee = 0u32;
    let _ = unsafe { DwmGetWindowAttribute(h, DWMWA_CLOAKED, (&raw mut cachee).cast(), 4) };
    cachee == 0 && !COQUILLE.contains(&classe(h).as_str())
}

fn libre(h: HWND) -> bool {
    let style = unsafe { GetWindowLongW(h, GWL_EXSTYLE) } as u32;
    let possedee = unsafe { GetWindow(h, GW_OWNER) }.is_ok_and(|o| !o.is_invalid());
    if style & WS_EX_TOOLWINDOW.0 != 0 && !possedee {
        return false;
    }
    !EPINGLES.contains(&programme(h).as_str()) && deplacable(h)
}

pub fn gerable(h: HWND) -> bool {
    affichee(h) && libre(h)
}

#[derive(Clone, Copy)]
pub struct Fenetre {
    pub h: isize,
    pub r: RECT,
    pub fixe: bool,
}

fn deplacable(h: HWND) -> bool {
    let options = SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS;
    unsafe { SetWindowPos(h, None, 0, 0, 0, 0, options) }.is_ok()
}

pub fn visibles() -> Vec<Fenetre> {
    unsafe extern "system" fn noter(h: HWND, l: LPARAM) -> BOOL {
        let liste = unsafe { &mut *(l.0 as *mut Vec<isize>) };
        liste.push(h.0 as isize);
        true.into()
    }
    let mut toutes: Vec<isize> = Vec::new();
    let _ = unsafe { EnumWindows(Some(noter), LPARAM(&raw mut toutes as isize)) };
    toutes
        .into_iter()
        .filter(|&h| affichee(hwnd(h)))
        .filter_map(|h| {
            let r = rect(hwnd(h))?;
            Some(Fenetre {
                h,
                r,
                fixe: !libre(hwnd(h)),
            })
        })
        .collect()
}

pub fn fenetres() -> Vec<(isize, RECT)> {
    visibles()
        .into_iter()
        .filter(|f| !f.fixe)
        .map(|f| (f.h, f.r))
        .collect()
}

pub fn placer(h: isize, x: i32, y: i32) {
    let options =
        SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_ASYNCWINDOWPOS;
    let _ = unsafe { SetWindowPos(hwnd(h), None, x, y, 0, 0, options) };
}

pub fn grille() -> Grille {
    unsafe {
        Grille {
            x: GetSystemMetrics(SM_XVIRTUALSCREEN),
            y: GetSystemMetrics(SM_YVIRTUALSCREEN),
            largeur: GetSystemMetrics(SM_CXVIRTUALSCREEN),
            hauteur: GetSystemMetrics(SM_CYVIRTUALSCREEN),
        }
    }
}

pub fn annoncer(numero: i32) {
    unsafe {
        if let Ok(h) = FindWindowW(w!("h1c-bureaux"), None) {
            let _ = SetPropW(h, w!("case"), Some(HANDLE(numero as isize as *mut c_void)));
        }
        if let Ok(h) = FindWindowW(w!("h1c-barre"), None) {
            let _ = PostMessageW(Some(h), BARRE, WPARAM(numero as usize), LPARAM(0));
        }
    }
}

pub fn tout_ramener() {
    let g = grille();
    for (h, r) in fenetres() {
        let (x, y) = milieu(&r);
        let (dx, dy) = g.ramener(x, y);
        if (dx, dy) != (0, 0) {
            placer(h, r.left - dx, r.top - dy);
        }
    }
}

pub fn curseur() -> POINT {
    let mut p = POINT::default();
    let _ = unsafe { GetCursorPos(&mut p) };
    p
}

fn sous(p: POINT) -> HWND {
    unsafe { GetAncestor(WindowFromPoint(p), GA_ROOT) }
}

pub fn sur_bureau(p: POINT) -> bool {
    matches!(classe(sous(p)).as_str(), "Progman" | "WorkerW")
}

pub fn sur_barre_du_bas(p: POINT) -> bool {
    let trouvee = unsafe { FindWindowW(w!("h1c-seuil"), None) };
    trouvee
        .ok()
        .and_then(rect)
        .is_some_and(|r| (r.left..r.right).contains(&p.x))
}

pub fn plein_ecran() -> bool {
    let h = unsafe { GetForegroundWindow() };
    let g = grille();
    let titre = unsafe { GetWindowLongW(h, GWL_STYLE) } as u32 & WS_CAPTION.0 == WS_CAPTION.0;
    let couvre = rect(h).is_some_and(|r| {
        r.left <= g.x && r.top <= g.y && r.right >= g.x + g.largeur && r.bottom >= g.y + g.hauteur
    });
    couvre && !titre && !COQUILLE.contains(&classe(h).as_str())
}

pub fn sur_icone(p: POINT) -> bool {
    unsafe {
        let mut objet = None;
        let mut enfant = VARIANT::default();
        if AccessibleObjectFromPoint(p, &mut objet, &mut enfant).is_err() {
            return false;
        }
        objet
            .and_then(|o| o.get_accRole(&enfant).ok())
            .is_some_and(|r| r.Anonymous.Anonymous.Anonymous.lVal == ROLE_ICONE)
    }
}

fn envoyer(entrees: &[INPUT]) {
    unsafe { SendInput(entrees, size_of::<INPUT>() as i32) };
}

pub fn bouton(appuyer: bool) {
    let action = if appuyer {
        MOUSEEVENTF_LEFTDOWN
    } else {
        MOUSEEVENTF_LEFTUP
    };
    envoyer(&[INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dwFlags: action,
                dwExtraInfo: MARQUE,
                ..Default::default()
            },
        },
    }]);
}

pub fn touche_neutre() {
    let touche = |relache: bool| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(0xE8),
                dwFlags: if relache {
                    KEYEVENTF_KEYUP
                } else {
                    Default::default()
                },
                dwExtraInfo: MARQUE,
                ..Default::default()
            },
        },
    };
    envoyer(&[touche(false), touche(true)]);
}

pub fn activer(h: Option<isize>) {
    touche_neutre();
    unsafe {
        let cible = h
            .map(hwnd)
            .or_else(|| FindWindowW(w!("Progman"), None).ok());
        if let Some(c) = cible {
            let _ = SetForegroundWindow(c);
        }
    }
}

pub fn peindre(vignette: isize, g: &Grille, image: &Image) {
    unsafe {
        let dc = CreateCompatibleDC(None);
        let infos = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: LARGEUR,
                biHeight: -HAUTEUR,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut memoire: *mut c_void = std::ptr::null_mut();
        if let Ok(bitmap) =
            CreateDIBSection(Some(dc), &infos, DIB_RGB_COLORS, &mut memoire, None, 0)
        {
            std::ptr::copy_nonoverlapping(
                image.pixels.as_ptr(),
                memoire.cast(),
                image.pixels.len(),
            );
            let avant = SelectObject(dc, bitmap.into());
            let ou = POINT {
                x: g.x + (g.largeur - LARGEUR) / 2,
                y: g.y + g.hauteur - HAUTEUR - 72,
            };
            let taille = SIZE {
                cx: LARGEUR,
                cy: HAUTEUR,
            };
            let melange = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
                ..Default::default()
            };
            let origine = POINT::default();
            let _ = UpdateLayeredWindow(
                hwnd(vignette),
                None,
                Some(&ou),
                Some(&taille),
                Some(dc),
                Some(&origine),
                COLORREF(0),
                Some(&melange),
                ULW_ALPHA,
            );
            SelectObject(dc, avant);
            let _ = DeleteObject(bitmap.into());
        }
        let _ = DeleteDC(dc);
    }
}

pub fn deployer(toile: isize, vignette: isize, g: &Grille) {
    let options = SWP_NOACTIVATE | SWP_SHOWWINDOW;
    unsafe {
        let sous = FindWindowW(w!("Shell_TrayWnd"), None).unwrap_or(HWND_TOPMOST);
        let _ = SetWindowPos(
            hwnd(vignette),
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            options | SWP_NOMOVE | SWP_NOSIZE,
        );
        let _ = SetWindowPos(
            hwnd(toile),
            Some(sous),
            g.x,
            g.y,
            g.largeur,
            g.hauteur,
            options,
        );
    }
}

pub fn cacher(h: isize) {
    let _ = unsafe { ShowWindow(hwnd(h), SW_HIDE) };
}

pub fn curseur_vers(x: i32, y: i32) {
    let _ = unsafe { SetCursorPos(x, y) };
}
