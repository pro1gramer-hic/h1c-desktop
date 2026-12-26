use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::Duration;
use windows::Win32::Foundation::{COLORREF, HWND, RECT};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::Shell::{ABM_GETSTATE, ABS_AUTOHIDE, APPBARDATA, SHAppBarMessage};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{Result, w};

static DEJA: AtomicBool = AtomicBool::new(false);

fn volet() -> Option<HWND> {
    unsafe { FindWindowW(w!("TopLevelWindowForOverflowXamlIsland"), None) }
        .ok()
        .filter(|&h| unsafe { IsWindowVisible(h) }.as_bool())
}

fn masquee_seule() -> bool {
    let mut d = APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        ..Default::default()
    };
    unsafe { SHAppBarMessage(ABM_GETSTATE, &mut d) as u32 & ABS_AUTOHIDE != 0 }
}

pub fn effacer_windows(oui: bool) {
    let Ok(h) = (unsafe { FindWindowW(w!("Shell_TrayWnd"), None) }) else {
        return;
    };
    let oui = oui && masquee_seule();
    let voulu = (WS_EX_LAYERED | WS_EX_TRANSPARENT).0 as i32;
    unsafe {
        let genre = GetWindowLongW(h, GWL_EXSTYLE);
        if oui == (genre & voulu == voulu) {
            return;
        }
        if oui {
            SetWindowLongW(h, GWL_EXSTYLE, genre | voulu);
            let _ = SetLayeredWindowAttributes(h, COLORREF(0), 0, LWA_ALPHA);
        } else {
            let _ = SetLayeredWindowAttributes(h, COLORREF(0), 255, LWA_ALPHA);
            SetWindowLongW(h, GWL_EXSTYLE, genre & !voulu);
        }
    }
}

pub fn est_volet(h: HWND) -> bool {
    unsafe { FindWindowW(w!("TopLevelWindowForOverflowXamlIsland"), None) }.is_ok_and(|v| v == h)
}

pub fn retenir() {
    DEJA.store(volet().is_some(), Relaxed);
}

fn invoquer() -> Result<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let a: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
        let tiroir = FindWindowW(w!("Shell_TrayWnd"), None)?;
        let pont = w!("Windows.UI.Composition.DesktopWindowContentBridge");
        let barre = a.ElementFromHandle(FindWindowExW(Some(tiroir), None, pont, None)?)?;
        let classe = a.CreatePropertyCondition(
            UIA_ClassNamePropertyId,
            &VARIANT::from("SystemTray.NormalButton"),
        )?;
        let bouton = barre.FindFirst(TreeScope_Descendants, &classe)?;
        let geste: IUIAutomationInvokePattern = bouton.GetCurrentPatternAs(UIA_InvokePatternId)?;
        geste.Invoke()
    }
}

fn poser(h: HWND, milieu: i32, haut: i32) {
    let mut r = RECT::default();
    unsafe {
        if GetWindowRect(h, &mut r).is_err() {
            return;
        }
        let x = milieu - (r.right - r.left) / 2;
        let options = SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
        let _ = SetWindowPos(h, None, x, haut, 0, 0, options);
    }
}

pub fn basculer(milieu: i32, haut: i32) {
    if DEJA.load(Relaxed) && volet().is_none() {
        return;
    }
    let ouvrir = volet().is_none();
    std::thread::spawn(move || {
        if invoquer().is_err() || !ouvrir {
            return;
        }
        for _ in 0..60 {
            if let Some(h) = volet() {
                poser(h, milieu, haut);
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    });
}
