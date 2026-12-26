use h1c_barre::couleurs::Couleur;
use h1c_barre::trace::{self, Trait};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::c_void;
use std::mem::ManuallyDrop;
use windows::Win32::Foundation::{HMODULE, HWND};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D_RECT_F, D2D_SIZE_F, D2D_SIZE_U, D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_BEZIER_SEGMENT,
    D2D1_COLOR_F, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED, D2D1_FIGURE_END_OPEN,
    D2D1_GRADIENT_STOP, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP};
use windows::Win32::Graphics::Direct3D11::{
    D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION, D3D11CreateDevice, ID3D11Device,
};
use windows::Win32::Graphics::DirectComposition::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::core::{Interface, PCWSTR, Result, w};
use windows_numerics::{Matrix3x2, Vector2};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Boite {
    pub x: f32,
    pub y: f32,
    pub l: f32,
    pub h: f32,
}

pub const fn boite(x: f32, y: f32, l: f32, h: f32) -> Boite {
    Boite { x, y, l, h }
}

impl Boite {
    pub fn contient(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.l && y >= self.y && y < self.y + self.h
    }

    fn d2d(&self) -> D2D_RECT_F {
        D2D_RECT_F {
            left: self.x,
            top: self.y,
            right: self.x + self.l,
            bottom: self.y + self.h,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Fonte {
    Texte,
    Mono,
    Musique,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Style {
    pub fonte: Fonte,
    pub taille: f32,
    pub graisse: i32,
}

pub const fn style(fonte: Fonte, taille: f32, graisse: i32) -> Style {
    Style {
        fonte,
        taille,
        graisse,
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Cote {
    Gauche,
    Centre,
    Droite,
}

type Format = (Fonte, u32, i32);

pub struct Rendu {
    dxgi: IDXGIDevice,
    d2d: ID2D1Device,
    usine: ID2D1Factory1,
    compo: IDCompositionDevice,
    lettres: IDWriteFactory5,
    polices: IDWriteFontCollection1,
    trait_rond: ID2D1StrokeStyle1,
    formats: RefCell<HashMap<Format, IDWriteTextFormat>>,
    icones: RefCell<HashMap<&'static str, ID2D1PathGeometry1>>,
}

fn carte() -> Result<ID3D11Device> {
    let mut d = None;
    for genre in [D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP] {
        let r = unsafe {
            D3D11CreateDevice(
                None,
                genre,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut d),
                None,
                None,
            )
        };
        if r.is_ok() {
            break;
        }
    }
    d.ok_or_else(windows::core::Error::from_thread)
}

fn polices(lettres: &IDWriteFactory5) -> Result<IDWriteFontCollection1> {
    const FICHIERS: [&[u8]; 3] = [
        include_bytes!("../polices/texte.ttf"),
        include_bytes!("../polices/mono.ttf"),
        include_bytes!("../polices/musique.ttf"),
    ];
    unsafe {
        let chargeur = lettres.CreateInMemoryFontFileLoader()?;
        lettres.RegisterFontFileLoader(&chargeur)?;
        let lot = lettres.CreateFontSetBuilder()?;
        for f in FICHIERS {
            let fichier = chargeur.CreateInMemoryFontFileReference(
                lettres,
                f.as_ptr().cast(),
                f.len() as u32,
                None,
            )?;
            lot.AddFontFile(&fichier)?;
        }
        lettres.CreateFontCollectionFromFontSet(&lot.CreateFontSet()?)
    }
}

impl Rendu {
    pub fn new() -> Result<Rendu> {
        unsafe {
            let dxgi: IDXGIDevice = carte()?.cast()?;
            let d2d = D2D1CreateDevice(&dxgi, None)?;
            let usine: ID2D1Factory1 = d2d.GetFactory()?.cast()?;
            let lettres: IDWriteFactory5 = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let rond = D2D1_STROKE_STYLE_PROPERTIES1 {
                startCap: D2D1_CAP_STYLE_ROUND,
                endCap: D2D1_CAP_STYLE_ROUND,
                dashCap: D2D1_CAP_STYLE_ROUND,
                lineJoin: D2D1_LINE_JOIN_ROUND,
                miterLimit: 10.0,
                ..Default::default()
            };
            Ok(Rendu {
                compo: DCompositionCreateDevice(&dxgi)?,
                trait_rond: usine.CreateStrokeStyle(&rond, None)?,
                polices: polices(&lettres)?,
                dxgi,
                d2d,
                usine,
                lettres,
                formats: RefCell::default(),
                icones: RefCell::default(),
            })
        }
    }

    fn format(&self, s: Style) -> Result<IDWriteTextFormat> {
        let cle = (s.fonte, s.taille.to_bits(), s.graisse);
        if let Some(f) = self.formats.borrow().get(&cle) {
            return Ok(f.clone());
        }
        let nom = match s.fonte {
            Fonte::Texte => w!("Onest"),
            Fonte::Mono => w!("JetBrains Mono"),
            Fonte::Musique => w!("h1c Musique"),
        };
        let f = unsafe {
            let f = self.lettres.CreateTextFormat(
                nom,
                &self.polices,
                DWRITE_FONT_WEIGHT(s.graisse),
                if s.fonte == Fonte::Musique {
                    DWRITE_FONT_STYLE_ITALIC
                } else {
                    DWRITE_FONT_STYLE_NORMAL
                },
                DWRITE_FONT_STRETCH_NORMAL,
                s.taille,
                w!("fr-FR"),
            )?;
            f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
            f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
            let coupe = DWRITE_TRIMMING {
                granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                ..Default::default()
            };
            f.SetTrimming(&coupe, &self.lettres.CreateEllipsisTrimmingSign(&f)?)?;
            f
        };
        self.formats.borrow_mut().insert(cle, f.clone());
        Ok(f)
    }

    fn icone(&self, chemin: &'static str) -> Result<ID2D1PathGeometry1> {
        if let Some(g) = self.icones.borrow().get(chemin) {
            return Ok(g.clone());
        }
        let g = unsafe {
            let g = self.usine.CreatePathGeometry()?;
            let s = g.Open()?;
            let mut ouvert = false;
            for t in trace::lire(chemin).unwrap_or_default() {
                match t {
                    Trait::Aller(x, y) => {
                        if ouvert {
                            s.EndFigure(D2D1_FIGURE_END_OPEN);
                        }
                        s.BeginFigure(Vector2 { X: x, Y: y }, D2D1_FIGURE_BEGIN_FILLED);
                        ouvert = true;
                    }
                    Trait::Ligne(x, y) => s.AddLine(Vector2 { X: x, Y: y }),
                    Trait::Courbe([a, b, c, d, e, f]) => s.AddBezier(&D2D1_BEZIER_SEGMENT {
                        point1: Vector2 { X: a, Y: b },
                        point2: Vector2 { X: c, Y: d },
                        point3: Vector2 { X: e, Y: f },
                    }),
                    Trait::Arc {
                        rx,
                        ry,
                        grand,
                        horaire,
                        x,
                        y,
                    } => s.AddArc(&D2D1_ARC_SEGMENT {
                        point: Vector2 { X: x, Y: y },
                        size: D2D_SIZE_F {
                            width: rx,
                            height: ry,
                        },
                        rotationAngle: 0.0,
                        sweepDirection: if horaire {
                            D2D1_SWEEP_DIRECTION_CLOCKWISE
                        } else {
                            D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE
                        },
                        arcSize: if grand {
                            D2D1_ARC_SIZE_LARGE
                        } else {
                            D2D1_ARC_SIZE_SMALL
                        },
                    }),
                    Trait::Fermer => {
                        s.EndFigure(D2D1_FIGURE_END_CLOSED);
                        ouvert = false;
                    }
                }
            }
            if ouvert {
                s.EndFigure(D2D1_FIGURE_END_OPEN);
            }
            s.Close()?;
            g
        };
        self.icones.borrow_mut().insert(chemin, g.clone());
        Ok(g)
    }

    fn courbe(&self, de: f32, a: f32, duree: f64) -> Result<IDCompositionAnimation> {
        let (t, d) = (duree as f32, a - de);
        unsafe {
            let c = self.compo.CreateAnimation()?;
            c.AddCubic(0.0, de, 3.0 * d / t, -3.0 * d / (t * t), d / (t * t * t))?;
            c.End(duree, a)?;
            Ok(c)
        }
    }
}

pub struct Surface {
    chaine: IDXGISwapChain1,
    dc: ID2D1DeviceContext,
    pinceau: ID2D1SolidColorBrush,
    visuel: IDCompositionVisual,
    _cible: IDCompositionTarget,
    taille: (u32, u32),
    echelle: f32,
}

impl Surface {
    pub fn new(r: &Rendu, h: HWND, taille: (u32, u32), echelle: f32) -> Result<Surface> {
        let d = DXGI_SWAP_CHAIN_DESC1 {
            Width: taille.0.max(1),
            Height: taille.1.max(1),
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            Scaling: DXGI_SCALING_STRETCH,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
            AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
            ..Default::default()
        };
        unsafe {
            let usine: IDXGIFactory2 = r.dxgi.GetAdapter()?.GetParent()?;
            let chaine = usine.CreateSwapChainForComposition(&r.dxgi, &d, None)?;
            let dc = r
                .d2d
                .CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            dc.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            let cible = r.compo.CreateTargetForHwnd(h, true)?;
            let visuel = r.compo.CreateVisual()?;
            visuel.SetContent(&chaine)?;
            cible.SetRoot(&visuel)?;
            r.compo.Commit()?;
            let s = Surface {
                pinceau: dc.CreateSolidColorBrush(&D2D1_COLOR_F::default(), None)?,
                chaine,
                dc,
                visuel,
                _cible: cible,
                taille,
                echelle,
            };
            s.viser()?;
            Ok(s)
        }
    }

    fn viser(&self) -> Result<()> {
        let p = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
            ..Default::default()
        };
        unsafe {
            let fond: IDXGISurface = self.chaine.GetBuffer(0)?;
            let b = self.dc.CreateBitmapFromDxgiSurface(&fond, Some(&p))?;
            self.dc.SetTarget(&b);
        }
        Ok(())
    }

    pub fn redimensionner(&mut self, taille: (u32, u32), echelle: f32) -> Result<()> {
        self.echelle = echelle;
        if taille == self.taille {
            return Ok(());
        }
        self.taille = taille;
        unsafe {
            self.dc.SetTarget(None);
            self.chaine.ResizeBuffers(
                0,
                taille.0.max(1),
                taille.1.max(1),
                DXGI_FORMAT_UNKNOWN,
                DXGI_SWAP_CHAIN_FLAG(0),
            )?;
        }
        self.viser()
    }

    pub fn dessiner(&self, r: &Rendu, montrer: bool, f: impl FnOnce(&Toile)) -> Result<()> {
        unsafe {
            self.dc.BeginDraw();
            self.dc.SetTransform(&Matrix3x2::identity());
            self.dc.Clear(Some(&D2D1_COLOR_F::default()));
            f(&Toile { r, s: self });
            self.dc.EndDraw(None, None)?;
            if montrer {
                self.chaine.Present(0, DXGI_PRESENT(0)).ok()?;
            }
            Ok(())
        }
    }

    pub fn charger(&self, pixels: &[u32], cote: (u32, u32)) -> Result<Image> {
        let p = D2D1_BITMAP_PROPERTIES {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            ..Default::default()
        };
        let taille = D2D_SIZE_U {
            width: cote.0,
            height: cote.1,
        };
        let cible: &ID2D1RenderTarget = &self.dc;
        unsafe { cible.CreateBitmap(taille, Some(pixels.as_ptr().cast()), cote.0 * 4, &p) }
    }

    pub fn apparaitre(&self, r: &Rendu, duree: f64) -> Result<()> {
        unsafe {
            let effet = r.compo.CreateEffectGroup()?;
            if duree > 0.0 {
                effet.SetOpacity(&r.courbe(0.0, 1.0, duree)?)?;
                self.visuel
                    .SetOffsetY(&r.courbe(-10.0 * self.echelle, 0.0, duree * 1.4)?)?;
            } else {
                effet.SetOpacity2(1.0)?;
                self.visuel.SetOffsetY2(0.0)?;
            }
            self.visuel.SetEffect(&effet)?;
            r.compo.Commit()
        }
    }
}

pub type Image = ID2D1Bitmap;

pub struct Toile<'a> {
    r: &'a Rendu,
    s: &'a Surface,
}

impl Toile<'_> {
    fn couleur(&self, c: Couleur) -> &ID2D1SolidColorBrush {
        let c = D2D1_COLOR_F {
            r: c.r,
            g: c.v,
            b: c.b,
            a: c.a,
        };
        unsafe { self.s.pinceau.SetColor(&c) };
        &self.s.pinceau
    }

    fn placer(&self, x: f32, y: f32, k: f32) {
        let e = self.s.echelle;
        let m = Matrix3x2 {
            M11: e * k,
            M12: 0.0,
            M21: 0.0,
            M22: e * k,
            M31: x * e,
            M32: y * e,
        };
        unsafe { self.s.dc.SetTransform(&m) };
    }

    pub fn aplat(&self, b: Boite, rayon: f32, c: Couleur) {
        self.placer(0.0, 0.0, 1.0);
        let r = D2D1_ROUNDED_RECT {
            rect: b.d2d(),
            radiusX: rayon,
            radiusY: rayon,
        };
        unsafe { self.s.dc.FillRoundedRectangle(&r, self.couleur(c)) };
    }

    pub fn contour(&self, b: Boite, rayon: f32, c: Couleur) {
        self.placer(0.0, 0.0, 1.0);
        let r = D2D1_ROUNDED_RECT {
            rect: boite(b.x + 0.5, b.y + 0.5, b.l - 1.0, b.h - 1.0).d2d(),
            radiusX: rayon,
            radiusY: rayon,
        };
        unsafe {
            self.s
                .dc
                .DrawRoundedRectangle(&r, self.couleur(c), 1.0, None)
        };
    }

    pub fn rayon(&self, (x, y): (f32, f32), (u, v): (f32, f32), large: f32, c: Couleur) {
        self.placer(0.0, 0.0, 1.0);
        let p = self.couleur(c);
        let (a, b) = (Vector2 { X: x, Y: y }, Vector2 { X: u, Y: v });
        unsafe { self.s.dc.DrawLine(a, b, p, large, None) };
    }

    pub fn point(&self, x: f32, y: f32, rayon: f32, c: Couleur) {
        self.aplat(
            boite(x - rayon, y - rayon, rayon * 2.0, rayon * 2.0),
            rayon,
            c,
        );
    }

    pub fn icone(&self, chemin: &'static str, x: f32, y: f32, taille: f32, c: Couleur) {
        let Ok(g) = self.r.icone(chemin) else { return };
        self.placer(x, y, taille / 24.0);
        unsafe {
            self.s
                .dc
                .DrawGeometry(&g, self.couleur(c), 1.9, &self.r.trait_rond)
        };
    }

    pub fn image(&self, i: &Image, b: Boite) {
        self.placer(0.0, 0.0, 1.0);
        unsafe {
            self.s.dc.DrawBitmap(
                i,
                Some(&b.d2d()),
                1.0,
                D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC,
                None,
                None,
            );
        }
    }

    pub fn tranche(&self, i: &Image, source: Boite, b: Boite, opacite: f32) {
        self.placer(0.0, 0.0, 1.0);
        unsafe {
            self.s.dc.DrawBitmap(
                i,
                Some(&b.d2d()),
                opacite,
                D2D1_INTERPOLATION_MODE_LINEAR,
                Some(&source.d2d()),
                None,
            );
        }
    }

    pub fn halo(&self, centre: (f32, f32), rayon: f32, c: Couleur) {
        self.placer(0.0, 0.0, 1.0);
        let arret = |position, a| D2D1_GRADIENT_STOP {
            position,
            color: D2D1_COLOR_F {
                r: c.r,
                g: c.v,
                b: c.b,
                a,
            },
        };
        let arrets = [arret(0.0, c.a), arret(0.45, c.a * 0.42), arret(1.0, 0.0)];
        let place = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
            center: Vector2 {
                X: centre.0,
                Y: centre.1,
            },
            radiusX: rayon,
            radiusY: rayon,
            ..Default::default()
        };
        let rond = D2D1_ELLIPSE {
            point: place.center,
            radiusX: rayon,
            radiusY: rayon,
        };
        let cible: &ID2D1RenderTarget = &self.s.dc;
        unsafe {
            let pinceau = cible
                .CreateGradientStopCollection(&arrets, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)
                .and_then(|a| cible.CreateRadialGradientBrush(&place, None, &a));
            if let Ok(p) = pinceau {
                cible.FillEllipse(&rond, &p);
            }
        }
    }

    pub fn calque(&self, b: Boite, rayon: f32, opacite: f32, f: impl FnOnce()) {
        let forme = D2D1_ROUNDED_RECT {
            rect: b.d2d(),
            radiusX: rayon,
            radiusY: rayon,
        };
        let Ok(g) = (unsafe { self.r.usine.CreateRoundedRectangleGeometry(&forme) }) else {
            return;
        };
        self.placer(0.0, 0.0, 1.0);
        let mut l = D2D1_LAYER_PARAMETERS1 {
            contentBounds: b.d2d(),
            geometricMask: ManuallyDrop::new(g.cast().ok()),
            maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            maskTransform: Matrix3x2::identity(),
            opacity: opacite,
            ..Default::default()
        };
        unsafe {
            self.s.dc.PushLayer(&l, None);
            f();
            self.s.dc.PopLayer();
            ManuallyDrop::drop(&mut l.geometricMask);
        }
    }

    fn mise_en_page(&self, t: &str, s: Style, l: f32, h: f32) -> Option<IDWriteTextLayout> {
        let t: Vec<u16> = t.encode_utf16().collect();
        let f = self.r.format(s).ok()?;
        unsafe { self.r.lettres.CreateTextLayout(&t, &f, l.max(0.0), h) }.ok()
    }

    pub fn largeur(&self, t: &str, s: Style) -> f32 {
        let mut m = DWRITE_TEXT_METRICS::default();
        self.mise_en_page(t, s, 4000.0, 100.0)
            .and_then(|p| unsafe { p.GetMetrics(&mut m) }.ok())
            .map_or(0.0, |()| m.widthIncludingTrailingWhitespace.ceil())
    }

    pub fn paragraphe(&self, t: &str, b: Boite, s: Style, c: Couleur) {
        if let Some(p) = self.mise_en_page(t, s, b.l, b.h) {
            unsafe {
                let _ = p.SetWordWrapping(DWRITE_WORD_WRAPPING_WRAP);
                let _ =
                    p.SetLineSpacing(DWRITE_LINE_SPACING_METHOD_UNIFORM, s.taille * 1.3, s.taille);
            }
            self.poser(&p, b, Cote::Gauche, c);
        }
    }

    pub fn texte(&self, t: &str, b: Boite, s: Style, cote: Cote, c: Couleur) {
        if let Some(p) = self.mise_en_page(t, s, b.l, b.h) {
            self.poser(&p, b, cote, c);
        }
    }

    fn poser(&self, p: &IDWriteTextLayout, b: Boite, cote: Cote, c: Couleur) {
        self.placer(0.0, 0.0, 1.0);
        let a = match cote {
            Cote::Gauche => DWRITE_TEXT_ALIGNMENT_LEADING,
            Cote::Centre => DWRITE_TEXT_ALIGNMENT_CENTER,
            Cote::Droite => DWRITE_TEXT_ALIGNMENT_TRAILING,
        };
        unsafe {
            let _ = p.SetTextAlignment(a);
            self.s.dc.DrawTextLayout(
                Vector2 { X: b.x, Y: b.y },
                p,
                self.couleur(c),
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
            );
        }
    }
}

pub fn voile(h: HWND, teinte: Couleur) {
    #[repr(C)]
    struct Regle {
        etat: i32,
        drapeaux: i32,
        couleur: u32,
        anime: i32,
    }
    #[repr(C)]
    struct Donnee {
        attribut: u32,
        valeur: *mut c_void,
        taille: usize,
    }
    type Fonction = unsafe extern "system" fn(HWND, *mut Donnee) -> i32;
    use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    use windows::core::s;
    let trouvee = unsafe { GetModuleHandleW(w!("user32.dll")) }
        .ok()
        .and_then(|m| unsafe { GetProcAddress(m, s!("SetWindowCompositionAttribute")) });
    let Some(f) = trouvee else { return };
    let f: Fonction = unsafe { std::mem::transmute(f) };
    let mut r = Regle {
        etat: 4,
        drapeaux: 0,
        couleur: teinte.abgr(),
        anime: 0,
    };
    let mut d = Donnee {
        attribut: 19,
        valeur: (&raw mut r).cast(),
        taille: size_of::<Regle>(),
    };
    unsafe { f(h, &mut d) };
}

pub fn large(t: &str) -> Vec<u16> {
    t.encode_utf16().chain([0]).collect()
}

pub fn ptr(t: &[u16]) -> PCWSTR {
    PCWSTR(t.as_ptr())
}
