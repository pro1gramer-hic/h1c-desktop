use super::*;
use crate::carte::equerres;
use crate::rendu::{Boite, Toile, boite};
use h1c_barre::boutons::{Point, trouver};
use h1c_barre::regles::Regle;
use windows::Win32::Graphics::Dwm::{
    DWM_WINDOW_CORNER_PREFERENCE, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS,
    DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DEFAULT, DWMWCP_DONOTROUND, DWMWINDOWATTRIBUTE,
    DwmGetWindowAttribute, DwmSetWindowAttribute,
};
use windows::Win32::UI::Accessibility::UnhookWinEvent;

const COIN: f32 = 24.0;
const BRAS: f32 = 18.0;
const ROND: f32 = 6.5;
const PAS: f32 = 20.0;
const MARGE: i32 = 14;
const ZONE: (i32, i32) = (160, 64);
const ESSAIS: u8 = 12;
const TEINTES: [u32; 3] = [0xfebc2e, 0x28c840, 0xff5f57];

pub struct Monture {
    boutons: (HWND, Surface),
    coins: Vec<(HWND, Surface)>,
    cible: isize,
    cle: String,
    modeles: HashMap<String, [Point; 3]>,
    essais: u8,
    lieu: RECT,
    fond: Couleur,
    accent: Couleur,
    survol: Option<usize>,
    appui: Option<usize>,
    droits: Vec<isize>,
    guet: Option<HWINEVENTHOOK>,
}

fn attribut<T: Default>(h: HWND, quoi: DWMWINDOWATTRIBUTE) -> T {
    let mut v = T::default();
    let taille = size_of::<T>() as u32;
    let _ = unsafe { DwmGetWindowAttribute(h, quoi, (&raw mut v).cast(), taille) };
    v
}

fn angles(h: isize, p: DWM_WINDOW_CORNER_PREFERENCE) {
    let taille = size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32;
    let _ = unsafe {
        DwmSetWindowAttribute(
            HWND(h as *mut _),
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&raw const p).cast(),
            taille,
        )
    };
}

fn encadrable(h: HWND) -> bool {
    unsafe {
        IsWindowVisible(h).as_bool()
            && !IsIconic(h).as_bool()
            && GetWindowLongW(h, GWL_STYLE) as u32 & WS_CAPTION.0 == WS_CAPTION.0
            && attribut::<u32>(h, DWMWA_CLOAKED) == 0
    }
}

fn epinglee(h: HWND) -> bool {
    unsafe { GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 != 0 }
}

fn recouvert(cible: HWND, signe: HWND) -> bool {
    let mut h = cible;
    for _ in 0..400 {
        match unsafe { GetWindow(h, GW_HWNDPREV) } {
            Ok(p) if p == signe => return false,
            Ok(p) if !p.is_invalid() => h = p,
            _ => return true,
        }
    }
    false
}

fn poser(h: HWND, x: i32, y: i32, l: i32, t: i32, devant: Option<bool>) {
    let options = SWP_NOACTIVATE | SWP_SHOWWINDOW;
    unsafe {
        if let Some(epinglee) = devant {
            let _ = SetWindowPos(h, Some(HWND_TOPMOST), x, y, l, t, options);
            if !epinglee {
                let _ = SetWindowPos(h, Some(HWND_NOTOPMOST), x, y, l, t, options);
            }
        } else {
            let _ = SetWindowPos(h, None, x, y, l, t, options | SWP_NOZORDER);
        }
    }
}

impl Monture {
    pub fn new(boutons: (HWND, Surface), coins: Vec<(HWND, Surface)>) -> Monture {
        Monture {
            boutons,
            coins,
            cible: 0,
            cle: String::new(),
            modeles: HashMap::new(),
            essais: 0,
            lieu: RECT::default(),
            fond: Couleur::hex(0),
            accent: Couleur::hex(0),
            survol: None,
            appui: None,
            droits: Vec::new(),
            guet: None,
        }
    }

    pub fn a_moi(&self, h: HWND) -> bool {
        h == self.boutons.0 || self.coins.iter().any(|c| c.0 == h)
    }

    pub fn cacher(&mut self) {
        self.lieu = RECT::default();
        for h in self.coins.iter().map(|c| c.0).chain([self.boutons.0]) {
            let _ = unsafe { ShowWindow(h, SW_HIDE) };
        }
    }

    fn place(&self) -> Option<RECT> {
        let [a, _, c] = *self.modeles.get(&self.cle)?;
        let (x, y) = (self.lieu.right - ZONE.0, self.lieu.top);
        Some(RECT {
            left: x + a.0 - MARGE,
            top: y + c.1 - MARGE + 2,
            right: x + c.0 + MARGE,
            bottom: y + c.1 + MARGE - 2,
        })
    }

    pub fn rendre(&mut self) {
        self.cacher();
        for h in self.droits.drain(..) {
            angles(h, DWMWCP_DEFAULT);
        }
        if let Some(g) = self.guet.take() {
            let _ = unsafe { UnhookWinEvent(g) };
        }
        self.cible = 0;
    }
}

fn bouton(t: &Toile, i: usize, (x, y): (f32, f32), vise: Option<usize>, appui: bool) {
    let vive = Couleur::hex(TEINTES[i]);
    let c = if appui {
        vive.vers(Couleur::hex(0), 0.32)
    } else {
        vive
    };
    t.point(x, y, ROND, c);
    if vise.is_none() {
        return;
    }
    let encre = Couleur::hex(0).a(if vise == Some(i) { 0.8 } else { 0.5 });
    let d = 2.6;
    if i == 2 {
        t.rayon((x - d, y - d), (x + d, y + d), 1.3, encre);
        t.rayon((x - d, y + d), (x + d, y - d), 1.3, encre);
    } else {
        t.rayon((x - 3.2, y), (x + 3.2, y), 1.3, encre);
        if i == 1 {
            t.rayon((x, y - 3.2), (x, y + 3.2), 1.3, encre);
        }
    }
}

impl Application {
    pub fn encadrer(&mut self) {
        let cible = self.active;
        let h = HWND(cible as *mut _);
        if !self.amb.regles.a(Regle::Fenetres) {
            return self.cadre.rendre();
        }
        if self.plein || self.envol.actif() || !encadrable(h) {
            return self.cadre.cacher();
        }
        let neuve = cible != self.cadre.cible;
        if neuve {
            self.adopter(h);
        }
        let dessous = recouvert(h, self.cadre.coins[0].0);
        let lieu: RECT = attribut(h, DWMWA_EXTENDED_FRAME_BOUNDS);
        if neuve || dessous || lieu != self.cadre.lieu {
            self.cadre.lieu = lieu;
            self.poser_cadre(neuve || dessous);
        }
    }

    fn adopter(&mut self, h: HWND) {
        let c = &mut self.cadre;
        c.cible = h.0 as isize;
        c.essais = 0;
        c.survol = None;
        if !c.droits.contains(&c.cible) {
            c.droits.push(c.cible);
        }
        angles(c.cible, DWMWCP_DONOTROUND);
        let _ = unsafe { ShowWindow(c.boutons.0, SW_HIDE) };
        unsafe {
            if let Some(g) = c.guet.take() {
                let _ = UnhookWinEvent(g);
            }
            let mut p = 0;
            GetWindowThreadProcessId(h, Some(&mut p));
            let evt = EVENT_OBJECT_LOCATIONCHANGE;
            let g = SetWinEventHook(evt, evt, None, Some(bouge), p, 0, WINEVENT_OUTOFCONTEXT);
            c.guet = (!g.is_invalid()).then_some(g);
        }
    }

    fn poser_cadre(&mut self, devant: bool) {
        let e = echelle(self.barre);
        let h = HWND(self.cadre.cible as *mut _);
        let grande = unsafe { IsZoomed(h) }.as_bool();
        self.cadre.cle = format!("{}\t{grande}", machine::fenetre(h).0);
        let devant = devant.then(|| epinglee(h));
        self.poser_boutons(devant);
        let cote = (COIN * e) as i32;
        let r = self.cadre.lieu;
        for (i, (f, _)) in self.cadre.coins.iter().enumerate() {
            let x = if i % 2 == 0 { r.left } else { r.right - cote };
            let y = if i < 2 { r.top } else { r.bottom - cote };
            poser(*f, x, y, cote, cote, devant);
        }
        self.peindre_coins();
    }

    pub fn peindre_coins(&mut self) {
        let e = echelle(self.barre);
        let cote = (COIN * e) as u32;
        let accent = self.palette.accent;
        self.cadre.accent = accent;
        for (i, (_, s)) in self.cadre.coins.iter_mut().enumerate() {
            if s.redimensionner((cote, cote), e).is_err() {
                renaitre();
            }
            let grand = COIN * 4.0;
            let x = if i % 2 == 0 {
                1.25
            } else {
                COIN - 1.25 - grand
            };
            let y = if i < 2 { 1.25 } else { COIN - 1.25 - grand };
            let b = Boite {
                x,
                y,
                l: grand,
                h: grand,
            };
            if s.dessiner(&self.r, true, |t| equerres(t, b, BRAS, accent))
                .is_err()
            {
                renaitre();
            }
        }
    }

    fn poser_boutons(&mut self, devant: Option<bool>) {
        let Some(r) = self.cadre.place() else {
            let _ = unsafe { ShowWindow(self.cadre.boutons.0, SW_HIDE) };
            return;
        };
        self.colorer_boutons();
        self.peindre_boutons();
        let (l, h) = (r.right - r.left, r.bottom - r.top);
        poser(self.cadre.boutons.0, r.left, r.top, l, h, devant);
    }

    fn colorer_boutons(&mut self) -> bool {
        let Some(r) = self.cadre.place() else {
            return false;
        };
        let y = (r.top + r.bottom) / 2;
        let l = machine::pixels((r.left - 9, y, 8, 1), (8, 1));
        let fond = dominante(&l).unwrap_or(self.cadre.fond);
        std::mem::replace(&mut self.cadre.fond, fond) != fond
    }

    fn peindre_boutons(&mut self) {
        let Some(r) = self.cadre.place() else {
            return;
        };
        let e = echelle(self.barre);
        let (l, h) = ((r.right - r.left) as u32, (r.bottom - r.top) as u32);
        let (fond, vise, appui) = (self.cadre.fond, self.cadre.survol, self.cadre.appui);
        let s = &mut self.cadre.boutons.1;
        if s.redimensionner((l, h), e).is_err() {
            renaitre();
        }
        let r = s.dessiner(&self.r, true, |t| {
            let (l, h) = (l as f32 / e, h as f32 / e);
            t.aplat(boite(0.0, 0.0, l, h), 0.0, fond);
            for i in 0..3 {
                let x = l - MARGE as f32 / e - PAS * (2 - i) as f32;
                bouton(
                    t,
                    i,
                    (x, h / 2.0),
                    vise,
                    appui == Some(i) && vise == Some(i),
                );
            }
        });
        if r.is_err() {
            renaitre();
        }
    }

    pub fn tenir_cadre(&mut self) {
        self.encadrer();
        if self.cadre.lieu == RECT::default() {
            return;
        }
        if self.cadre.accent != self.palette.accent {
            self.peindre_coins();
        }
        if self.cadre.modeles.contains_key(&self.cadre.cle) {
            if self.colorer_boutons() {
                self.peindre_boutons();
            }
        } else if self.cadre.essais < ESSAIS {
            self.cadre.essais += 1;
            let (r, (l, h)) = (self.cadre.lieu, ZONE);
            let vue = machine::pixels((r.right - l, r.top, l, h), (l, h));
            if let Some(m) = trouver(&vue, l) {
                self.cadre.modeles.insert(self.cadre.cle.clone(), m);
                self.poser_cadre(true);
            }
        }
    }

    fn viser_bouton(&mut self, i: Option<usize>) {
        if self.cadre.survol != i {
            self.cadre.survol = i;
            self.peindre_boutons();
        }
    }

    fn sous_bouton(&self, x: i32) -> Option<usize> {
        let r = self.cadre.place()?;
        let recul = (r.right - r.left - MARGE - x) as f32 / (PAS * echelle(self.barre));
        (recul < 2.5).then(|| 2 - recul.round().max(0.0) as usize)
    }

    fn enfoncer(&mut self, i: Option<usize>) {
        self.cadre.appui = i;
        self.peindre_boutons();
    }

    fn presser_bouton(&mut self, i: usize) {
        let h = HWND(self.cadre.cible as *mut _);
        self.cadre.survol = None;
        let parti = match i {
            0 => self.reduire(h),
            1 => self.basculer(h),
            _ => self.refermer(h),
        };
        if parti {
            return;
        }
        let grande = unsafe { IsZoomed(h) }.as_bool();
        let ordre = [
            SC_MINIMIZE,
            if grande { SC_RESTORE } else { SC_MAXIMIZE },
            SC_CLOSE,
        ][i];
        let fait =
            unsafe { PostMessageW(Some(h), WM_SYSCOMMAND, WPARAM(ordre as usize), LPARAM(0)) };
        if fait.is_err() {
            self.cadre.modeles.remove(&self.cadre.cle);
            self.cadre.essais = ESSAIS;
            let _ = unsafe { ShowWindow(self.cadre.boutons.0, SW_HIDE) };
        }
    }
}

unsafe extern "system" fn bouge(
    _: HWINEVENTHOOK,
    _: u32,
    h: HWND,
    objet: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    if objet == 0 {
        avec(|a| {
            if h.0 as isize == a.cadre.cible {
                a.encadrer();
            }
        });
    }
}

pub unsafe extern "system" fn procede(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let x = i32::from(l.0 as i16);
    match m {
        WM_MOUSEMOVE => {
            let mut suivi = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: h,
                dwHoverTime: 0,
            };
            let _ = unsafe { TrackMouseEvent(&mut suivi) };
            avec(|a| a.viser_bouton(a.sous_bouton(x)));
        }
        WM_MOUSELEAVE => {
            avec(|a| {
                a.cadre.appui = None;
                a.viser_bouton(None);
            });
        }
        WM_LBUTTONDOWN => {
            avec(|a| a.enfoncer(a.sous_bouton(x)));
        }
        WM_LBUTTONUP => {
            avec(|a| {
                let i = a
                    .sous_bouton(x)
                    .filter(|_| a.cadre.appui == a.sous_bouton(x));
                a.enfoncer(None);
                if let Some(i) = i {
                    a.presser_bouton(i);
                }
            });
        }
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        _ => return unsafe { DefWindowProcW(h, m, w, l) },
    }
    LRESULT(0)
}
