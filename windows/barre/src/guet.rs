use h1c_barre::touches::{NEUTRE, Ordre, Tenues, Touches};
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering::Relaxed};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const MARQUE: usize = 0x6831_6331;
const REPRISE: u32 = 10_000;
const RELANCE: u32 = 15;

static BARRE: AtomicIsize = AtomicIsize::new(0);
pub static PLEIN: AtomicBool = AtomicBool::new(false);
pub static VERROU: AtomicBool = AtomicBool::new(false);
pub const TOUCHE: u32 = WM_APP + 9;
pub const CODE: u32 = WM_APP + 10;

thread_local! {
    static TOUCHES: RefCell<Touches> = RefCell::default();
}

pub const ORDRES: [Ordre; 9] = [
    Ordre::Lanceur,
    Ordre::Neuf,
    Ordre::Suivante,
    Ordre::Precedente,
    Ordre::Valider,
    Ordre::Annuler,
    Ordre::Raccourcis,
    Ordre::Fiche,
    Ordre::Verrou,
];

fn frappe(vk: VIRTUAL_KEY, f: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                dwFlags: f,
                dwExtraInfo: MARQUE,
                ..Default::default()
            },
        },
    }
}

fn envoyer(l: &[INPUT]) {
    unsafe { SendInput(l, size_of::<INPUT>() as i32) };
}

pub fn neutre() {
    let vk = VIRTUAL_KEY(NEUTRE as u16);
    envoyer(&[
        frappe(vk, KEYBD_EVENT_FLAGS(0)),
        frappe(vk, KEYEVENTF_KEYUP),
    ]);
}

unsafe extern "system" fn clavier(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    let suite = || unsafe { CallNextHookEx(None, code, w, l) };
    if code != HC_ACTION as i32 {
        return suite();
    }
    let k = unsafe { &*(l.0 as *const KBDLLHOOKSTRUCT) };
    let bas = matches!(w.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
    if VERROU.load(Relaxed) {
        if !bas || matches!(k.vkCode, 0xAD..=0xB3) {
            return suite();
        }
        let h = HWND(BARRE.load(Relaxed) as *mut _);
        let _ = unsafe { PostMessageW(Some(h), CODE, WPARAM(k.vkCode as usize), LPARAM(0)) };
        return LRESULT(1);
    }
    if PLEIN.load(Relaxed) || k.dwExtraInfo == MARQUE {
        return suite();
    }
    let tenue = |v: VIRTUAL_KEY| unsafe { GetAsyncKeyState(v.0.into()) } < 0;
    let tenues = Tenues {
        alt: tenue(VK_LMENU),
        win: tenue(VK_LWIN) || tenue(VK_RWIN),
        maj: tenue(VK_SHIFT),
        ctrl: tenue(VK_CONTROL),
    };
    if bas && matches!(VIRTUAL_KEY(k.vkCode as u16), VK_LWIN | VK_RWIN) {
        unsafe { SetTimer(None, 0, RELANCE, None) };
    }
    let v = TOUCHES.with(|t| t.borrow_mut().touche(k.vkCode, bas, tenues));
    if v.masquer {
        neutre();
        if !bas {
            let etendue = KEYEVENTF_KEYUP | KEYEVENTF_EXTENDEDKEY;
            envoyer(&[frappe(VIRTUAL_KEY(k.vkCode as u16), etendue)]);
        }
    }
    if let Some(n) = v.ordre.and_then(|o| ORDRES.iter().position(|&x| x == o)) {
        let h = HWND(BARRE.load(Relaxed) as *mut _);
        let _ = unsafe { PostMessageW(Some(h), TOUCHE, WPARAM(n), LPARAM(0)) };
    }
    if v.avaler { LRESULT(1) } else { suite() }
}

pub fn guetter(barre: isize) {
    BARRE.store(barre, Relaxed);
    std::thread::spawn(|| unsafe {
        let poser = || SetWindowsHookExW(WH_KEYBOARD_LL, Some(clavier), None, 0);
        let mut pose = poser();
        let fond = SetTimer(None, 0, REPRISE, None);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            if m.message == WM_TIMER {
                if m.wParam.0 != fond {
                    let _ = KillTimer(None, m.wParam.0);
                }
                if let Ok(h) = pose {
                    let _ = UnhookWindowsHookEx(h);
                }
                pose = poser();
            }
        }
    });
}
