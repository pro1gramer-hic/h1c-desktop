use crate::systeme::{self, Fenetre};
use h1c_bureaux::carte::{self, Zone};
use h1c_bureaux::grille::{Grille, Point};
use std::thread::sleep;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Dwm::{
    DWM_THUMBNAIL_PROPERTIES, DWM_TNP_RECTDESTINATION, DWM_TNP_SOURCECLIENTAREAONLY,
    DWM_TNP_VISIBLE, DwmFlush, DwmRegisterThumbnail, DwmUnregisterThumbnail,
    DwmUpdateThumbnailProperties,
};
use windows::Win32::UI::WindowsAndMessaging::FindWindowW;
use windows::core::w;

const POSE: Duration = Duration::from_millis(120);

struct Reflet(isize);

impl Reflet {
    fn new(toile: isize, source: isize) -> Option<Reflet> {
        unsafe { DwmRegisterThumbnail(systeme::hwnd(toile), systeme::hwnd(source)) }
            .ok()
            .map(Reflet)
    }

    fn placer(&self, r: RECT) {
        let p = DWM_THUMBNAIL_PROPERTIES {
            dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_VISIBLE | DWM_TNP_SOURCECLIENTAREAONLY,
            rcDestination: r,
            fVisible: true.into(),
            ..Default::default()
        };
        let _ = unsafe { DwmUpdateThumbnailProperties(self.0, &p) };
    }
}

impl Drop for Reflet {
    fn drop(&mut self) {
        let _ = unsafe { DwmUnregisterThumbnail(self.0) };
    }
}

pub struct Scene {
    toile: isize,
    vignette: isize,
    grille: Grille,
    depart: Point,
    fenetres: Vec<(Fenetre, Option<Reflet>)>,
    zones: Vec<Zone>,
    _fond: Option<Reflet>,
}

pub fn image_suivante() {
    if unsafe { DwmFlush() }.is_err() {
        sleep(Duration::from_millis(8));
    }
}

impl Scene {
    pub fn ouvrir(
        toile: isize,
        vignette: isize,
        grille: Grille,
        camera: Point,
        tenue: isize,
    ) -> Scene {
        let bureau = unsafe { FindWindowW(w!("Progman"), None) }.ok();
        let fond = bureau.and_then(|b| Reflet::new(toile, b.0 as isize).zip(systeme::rect(b)));
        if let Some((reflet, r)) = &fond {
            reflet.placer(decaler(r, -grille.x, -grille.y));
        }
        let mut fenetres: Vec<_> = systeme::visibles()
            .into_iter()
            .rev()
            .map(|mut f| {
                f.fixe |= f.h == tenue;
                let reflet = Reflet::new(toile, f.h);
                (f, reflet)
            })
            .collect();
        fenetres.shrink_to_fit();
        let zones = fenetres
            .iter()
            .filter(|(f, _)| !f.fixe)
            .map(|(f, _)| Zone {
                x: f64::from(f.r.left - grille.x) + camera.x,
                y: f64::from(f.r.top - grille.y) + camera.y,
                l: f64::from(f.r.right - f.r.left),
                h: f64::from(f.r.bottom - f.r.top),
            })
            .collect();
        let scene = Scene {
            toile,
            vignette,
            grille,
            depart: camera,
            fenetres,
            zones,
            _fond: fond.map(|f| f.0),
        };
        scene.montrer(camera);
        systeme::deployer(toile, vignette, &grille);
        scene
    }

    fn decalage(&self, camera: Point) -> (i32, i32) {
        (
            (self.depart.x - camera.x).round() as i32,
            (self.depart.y - camera.y).round() as i32,
        )
    }

    pub fn montrer(&self, camera: Point) {
        let (dx, dy) = self.decalage(camera);
        for (f, reflet) in &self.fenetres {
            let (dx, dy) = if f.fixe { (0, 0) } else { (dx, dy) };
            if let Some(r) = reflet {
                r.placer(decaler(&f.r, dx - self.grille.x, dy - self.grille.y));
            }
        }
        systeme::peindre(
            self.vignette,
            &self.grille,
            &carte::dessiner(&self.grille, camera, &self.zones),
        );
    }

    pub fn fermer(self, camera: Point) {
        let (dx, dy) = self.decalage(camera);
        let bougees: Vec<_> = self
            .fenetres
            .iter()
            .map(|f| f.0)
            .filter(|f| !f.fixe && (dx, dy) != (0, 0))
            .collect();
        for f in &bougees {
            systeme::placer(f.h, f.r.left + dx, f.r.top + dy);
        }
        let debut = Instant::now();
        let posee =
            |f: &Fenetre| systeme::rect(systeme::hwnd(f.h)).is_none_or(|r| r.left == f.r.left + dx);
        while debut.elapsed() < POSE && !bougees.iter().all(posee) {
            image_suivante();
        }
        image_suivante();
        image_suivante();
        systeme::cacher(self.toile);
        image_suivante();
    }
}

fn decaler(r: &RECT, dx: i32, dy: i32) -> RECT {
    RECT {
        left: r.left + dx,
        top: r.top + dy,
        right: r.right + dx,
        bottom: r.bottom + dy,
    }
}
