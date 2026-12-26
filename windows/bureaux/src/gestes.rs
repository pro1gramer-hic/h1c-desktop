use crate::pave::{self, Pave};
use crate::systeme;
use h1c_bureaux::bords::Bords;
use h1c_bureaux::doigts::Geste;
use std::cell::RefCell;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, Ordering::SeqCst};
use std::sync::mpsc::Sender;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_LBUTTON, VK_MBUTTON, VK_RBUTTON,
};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{Result, w};

pub const LIBRE: u8 = 0;
pub const TENU: u8 = 1;
pub const LACHE: u8 = 2;
pub const ORDRE: u32 = WM_APP + 1;
pub const QUITTER: usize = 0;

pub static ETAT: AtomicU8 = AtomicU8::new(LIBRE);
pub static DEPLACEMENT: AtomicBool = AtomicBool::new(false);
pub static ARRET: AtomicBool = AtomicBool::new(false);
static PAR_DOIGTS: AtomicBool = AtomicBool::new(false);
static DOIGT_X: AtomicI32 = AtomicI32::new(0);
static DOIGT_Y: AtomicI32 = AtomicI32::new(0);
static CANAL: OnceLock<Sender<Message>> = OnceLock::new();

thread_local! {
    static BORDS: RefCell<Bords> = RefCell::default();
    static PAVE: RefCell<Pave> = RefCell::default();
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Genre {
    Souris,
    Doigts,
}

#[derive(Clone, Copy, Debug)]
pub enum Message {
    Appui(Genre, POINT),
    Bord(i32, i32),
    Avant(isize),
    Tire(isize),
    Ecran,
    Aller(i32),
    Quitter,
}

fn dire(m: Message) {
    if let Some(c) = CANAL.get() {
        let _ = c.send(m);
    }
}

fn arreter() {
    ARRET.store(true, SeqCst);
    dire(Message::Quitter);
}

fn bouton_tenu() -> bool {
    [VK_LBUTTON, VK_MBUTTON, VK_RBUTTON]
        .iter()
        .any(|b| unsafe { GetAsyncKeyState(b.0.into()) } < 0)
}

pub fn position(genre: Genre) -> POINT {
    match genre {
        Genre::Souris => systeme::curseur(),
        Genre::Doigts => POINT {
            x: DOIGT_X.load(SeqCst),
            y: DOIGT_Y.load(SeqCst),
        },
    }
}

fn prendre(genre: Genre, p: POINT) -> bool {
    if ETAT.compare_exchange(LIBRE, TENU, SeqCst, SeqCst).is_err() {
        return false;
    }
    PAR_DOIGTS.store(genre == Genre::Doigts, SeqCst);
    dire(Message::Appui(genre, p));
    true
}

fn lacher(genre: Genre) -> bool {
    PAR_DOIGTS.load(SeqCst) == (genre == Genre::Doigts)
        && ETAT.compare_exchange(TENU, LACHE, SeqCst, SeqCst).is_ok()
}

fn doigts(g: Geste) {
    match g {
        Geste::Debut => {
            DOIGT_X.store(0, SeqCst);
            DOIGT_Y.store(0, SeqCst);
            if !systeme::plein_ecran() {
                prendre(Genre::Doigts, POINT::default());
            }
        }
        Geste::Bouge(x, y) => {
            let (px, py) = systeme::grille().pas();
            DOIGT_X.store((x * px) as i32, SeqCst);
            DOIGT_Y.store((y * py) as i32, SeqCst);
        }
        Geste::Fin => {
            lacher(Genre::Doigts);
        }
    }
}

fn avaler(message: u32, info: &MSLLHOOKSTRUCT) -> bool {
    match message {
        WM_MOUSEMOVE => {
            let pousse = BORDS.with_borrow_mut(|b| {
                b.pousser(&systeme::grille(), info.pt.x, info.pt.y, info.time)
            });
            if let Some((dc, dl)) = pousse
                && ETAT.load(SeqCst) == LIBRE
                && !bouton_tenu()
                && !systeme::plein_ecran()
                && !(dl > 0 && systeme::sur_barre_du_bas(info.pt))
            {
                dire(Message::Bord(dc, dl));
            }
            false
        }
        WM_LBUTTONDOWN if ETAT.load(SeqCst) == LIBRE => {
            systeme::sur_bureau(info.pt) && prendre(Genre::Souris, info.pt)
        }
        WM_LBUTTONDOWN | WM_LBUTTONUP => lacher(Genre::Souris),
        _ => false,
    }
}

unsafe extern "system" fn souris(code: i32, message: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let info = unsafe { &*(l.0 as *const MSLLHOOKSTRUCT) };
        if info.dwExtraInfo != systeme::MARQUE && avaler(message.0 as u32, info) {
            return LRESULT(1);
        }
    }
    unsafe { CallNextHookEx(None, code, message, l) }
}

unsafe extern "system" fn evenement(
    _: HWINEVENTHOOK,
    quoi: u32,
    h: HWND,
    objet: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    if objet != OBJID_WINDOW.0 || h.is_invalid() {
        return;
    }
    match quoi {
        EVENT_SYSTEM_FOREGROUND => dire(Message::Avant(h.0 as isize)),
        EVENT_SYSTEM_MOVESIZESTART => {
            DEPLACEMENT.store(true, SeqCst);
            dire(Message::Tire(h.0 as isize));
        }
        EVENT_SYSTEM_MOVESIZEEND => DEPLACEMENT.store(false, SeqCst),
        _ => {}
    }
}

unsafe extern "system" fn fenetre(h: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        ORDRE if w.0 == QUITTER => arreter(),
        ORDRE => dire(Message::Aller(w.0 as i32)),
        WM_INPUT => {
            PAVE.with_borrow_mut(|p| p.entree(l))
                .into_iter()
                .for_each(doigts);
            return unsafe { DefWindowProcW(h, message, w, l) };
        }
        WM_DISPLAYCHANGE => dire(Message::Ecran),
        WM_ENDSESSION | WM_CLOSE => arreter(),
        _ => return unsafe { DefWindowProcW(h, message, w, l) },
    }
    LRESULT(0)
}

pub fn creer(canal: Sender<Message>) -> Result<(isize, isize)> {
    let _ = CANAL.set(canal);
    unsafe {
        let module = GetModuleHandleW(None)?;
        let c = WNDCLASSW {
            lpfnWndProc: Some(fenetre),
            hInstance: module.into(),
            lpszClassName: w!("h1c-bureaux"),
            ..Default::default()
        };
        RegisterClassW(&c);
        let style =
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        let h = CreateWindowExW(
            style,
            w!("h1c-bureaux"),
            w!("Bureaux"),
            WS_POPUP,
            0,
            0,
            1,
            1,
            None,
            None,
            Some(module.into()),
            None,
        )?;
        let fond = WNDCLASSW {
            lpszClassName: w!("h1c-toile"),
            ..c
        };
        RegisterClassW(&fond);
        let style = WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        let toile = CreateWindowExW(
            style,
            w!("h1c-toile"),
            w!("Bureaux"),
            WS_POPUP,
            0,
            0,
            1,
            1,
            None,
            None,
            Some(module.into()),
            None,
        )?;
        SetWindowsHookExW(WH_MOUSE_LL, Some(souris), Some(module.into()), 0)?;
        let options = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;
        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(evenement),
            0,
            0,
            options,
        );
        SetWinEventHook(
            EVENT_SYSTEM_MOVESIZESTART,
            EVENT_SYSTEM_MOVESIZEEND,
            None,
            Some(evenement),
            0,
            0,
            options,
        );
        pave::ecouter(h)?;
        Ok((toile.0 as isize, h.0 as isize))
    }
}

pub fn ecouter() {
    let mut m = MSG::default();
    while unsafe { GetMessageW(&mut m, None, 0, 0) }.0 > 0 {
        unsafe { DispatchMessageW(&m) };
    }
}
