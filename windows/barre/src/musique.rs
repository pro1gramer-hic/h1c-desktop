use h1c_barre::couleurs::{Couleur, flouter, moyenne, pochette};
use h1c_barre::paroles::{self, Ligne};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::Data::Json::{JsonArray, JsonValueType};
use windows::Foundation::Uri;
use windows::Graphics::Imaging::{
    BitmapAlphaMode, BitmapDecoder, BitmapInterpolationMode, BitmapPixelFormat, BitmapTransform,
    ColorManagementMode, ExifOrientationMode,
};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Seance,
    GlobalSystemMediaTransportControlsSessionManager as Regie,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Statut,
};
use windows::Web::Http::HttpClient;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
use windows::core::{HSTRING, Result};

const DEPUIS_1601: u64 = 11_644_473_600;
const ECART: f64 = 10.0;

pub enum Ordre {
    Pause,
    Precedent,
    Suivant,
    Paroles(String, Vec<Ligne>),
}

pub const COTE: u32 = 192;
pub const PETIT: u32 = 32;
const ESSAIS: u32 = 14;
const ATTENTE: u32 = 2;

pub struct Jaquette {
    pub pixels: Vec<u32>,
    pub couleur: Option<Couleur>,
    pub fond: Couleur,
    pub flou: Vec<u32>,
}

#[derive(Clone)]
pub struct Morceau {
    pub titre: String,
    pub artiste: String,
    pub joue: bool,
    pub duree: f64,
    pub paroles: Arc<Vec<Ligne>>,
    pub jaquette: Option<Arc<Jaquette>>,
    pub decalage: f64,
    position: f64,
    quand: Instant,
}

impl Morceau {
    pub fn position(&self) -> f64 {
        if self.joue {
            self.position + self.quand.elapsed().as_secs_f64()
        } else {
            self.position
        }
    }

    pub fn ligne(&self) -> Option<usize> {
        paroles::ligne_a(&self.paroles, self.position() + 0.15 + self.decalage)
    }

    pub fn cle(&self) -> String {
        format!("{}\n{}\n{:.0}", self.titre, self.artiste, self.duree)
    }

    fn proche(&self, a: &Morceau) -> bool {
        self.joue == a.joue
            && self.cle() == a.cle()
            && Arc::ptr_eq(&self.paroles, &a.paroles)
            && self.jaquette.is_some() == a.jaquette.is_some()
            && (self.position() - a.position()).abs() < 0.4
    }
}

fn seance(r: &Regie) -> Result<Seance> {
    let toutes = r.GetSessions()?;
    for s in &toutes {
        if s.GetPlaybackInfo()?.PlaybackStatus()? == Statut::Playing {
            return Ok(s);
        }
    }
    r.GetCurrentSession()
}

fn lire(s: &Seance) -> Result<Morceau> {
    let p = s.TryGetMediaPropertiesAsync()?.join()?;
    let t = s.GetTimelineProperties()?;
    let joue = s.GetPlaybackInfo()?.PlaybackStatus()? == Statut::Playing;
    let secondes = |d: windows::Foundation::TimeSpan| d.Duration as f64 / 1e7;
    let maintenant = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
        + DEPUIS_1601 as f64;
    let age = maintenant - t.LastUpdatedTime()?.UniversalTime as f64 / 1e7;
    let duree = secondes(t.EndTime()?) - secondes(t.StartTime()?);
    let mut position = secondes(t.Position()?);
    if joue && (0.0..36_000.0).contains(&age) {
        position += age;
    }
    if duree > 0.0 {
        position = position.min(duree);
    }
    let (titre, artiste) = paroles::nettoyer(&p.Title()?.to_string(), &p.Artist()?.to_string());
    Ok(Morceau {
        titre,
        artiste,
        joue,
        duree,
        decalage: 0.0,
        position,
        quand: Instant::now(),
        paroles: Arc::default(),
        jaquette: None,
    })
}

fn jaquette(s: &Seance) -> Result<Jaquette> {
    let flux = s
        .TryGetMediaPropertiesAsync()?
        .join()?
        .Thumbnail()?
        .OpenReadAsync()?
        .join()?;
    let image = BitmapDecoder::CreateAsync(&flux)?.join()?;
    let t = BitmapTransform::new()?;
    t.SetScaledWidth(COTE)?;
    t.SetScaledHeight(COTE)?;
    t.SetInterpolationMode(BitmapInterpolationMode::Fant)?;
    let octets = image
        .GetPixelDataTransformedAsync(
            BitmapPixelFormat::Bgra8,
            BitmapAlphaMode::Premultiplied,
            &t,
            ExifOrientationMode::RespectExifOrientation,
            ColorManagementMode::DoNotColorManage,
        )?
        .join()?
        .DetachPixelData()?;
    let pixels: Vec<u32> = octets
        .as_chunks()
        .0
        .iter()
        .map(|o| u32::from_le_bytes(*o))
        .collect();
    let petite: Vec<u32> = pixels
        .as_chunks::<{ COTE as usize }>()
        .0
        .iter()
        .step_by(6)
        .flat_map(|l| l.iter().step_by(6).copied())
        .collect();
    Ok(Jaquette {
        couleur: pochette(&petite),
        fond: moyenne(&petite),
        flou: flouter(&petite, PETIT as usize),
        pixels,
    })
}

fn chercher(titre: &str, artiste: &str, duree: f64) -> Result<Vec<Ligne>> {
    let adresse = format!(
        "https://lrclib.net/api/search?track_name={}&artist_name={}",
        paroles::encoder(titre),
        paroles::encoder(artiste)
    );
    let client = HttpClient::new()?;
    let texte = client
        .GetStringAsync(&Uri::CreateUri(&HSTRING::from(adresse))?)?
        .join()?;
    let mut choix: Option<(f64, String)> = None;
    for v in &JsonArray::Parse(&texte)? {
        let o = v.GetObject()?;
        let cle = HSTRING::from("syncedLyrics");
        if o.GetNamedValue(&cle)?.ValueType()? != JsonValueType::String {
            continue;
        }
        let Ok(d) = o.GetNamedNumber(&HSTRING::from("duration")) else {
            continue;
        };
        let ecart = if duree > 0.0 { (d - duree).abs() } else { 0.0 };
        if ecart <= ECART && choix.as_ref().is_none_or(|c| ecart < c.0) {
            choix = Some((ecart, o.GetNamedString(&cle)?.to_string()));
        }
    }
    Ok(choix.map(|c| paroles::lire(&c.1)).unwrap_or_default())
}

pub enum Touche {
    Pause,
    Lecture,
    Precedent,
    Suivant,
}

fn seance_du_moment() -> Result<Seance> {
    seance(&Regie::RequestAsync()?.join()?)
}

pub fn maintenant() -> Option<Morceau> {
    let m = lire(&seance_du_moment().ok()?).ok()?;
    (!m.titre.is_empty()).then_some(m)
}

pub fn appuyer(t: Touche) -> bool {
    seance_du_moment()
        .and_then(|s| {
            match t {
                Touche::Pause => s.TryPauseAsync(),
                Touche::Lecture => s.TryPlayAsync(),
                Touche::Precedent => s.TrySkipPreviousAsync(),
                Touche::Suivant => s.TrySkipNextAsync(),
            }?
            .join()
        })
        .unwrap_or(false)
}

pub fn ecouter(barre: isize, message: u32) -> Sender<Ordre> {
    let (envoi, canal) = channel();
    let retour = envoi.clone();
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let Ok(r) = Regie::RequestAsync().and_then(|r| r.join()) else {
            return;
        };
        boucle(&r, &canal, &retour, barre, message);
    });
    envoi
}

fn boucle(r: &Regie, canal: &Receiver<Ordre>, retour: &Sender<Ordre>, barre: isize, message: u32) {
    let mut dernier: Option<Morceau> = None;
    let mut trouvees: (String, Arc<Vec<Ligne>>) = Default::default();
    let mut image: (String, u32, Option<Arc<Jaquette>>) = Default::default();
    loop {
        let s = seance(r).ok();
        match canal.recv_timeout(Duration::from_millis(400)) {
            Ok(Ordre::Paroles(cle, l)) if cle == trouvees.0 && !l.is_empty() => {
                trouvees.1 = Arc::new(l)
            }
            Ok(o) => {
                if let Some(s) = &s {
                    let _ = match o {
                        Ordre::Pause => s.TryTogglePlayPauseAsync(),
                        Ordre::Precedent => s.TrySkipPreviousAsync(),
                        Ordre::Suivant => s.TrySkipNextAsync(),
                        Ordre::Paroles(..) => continue,
                    };
                }
            }
            Err(_) => {}
        }
        let mut m = s
            .as_ref()
            .and_then(|s| lire(s).ok())
            .filter(|m| !m.titre.is_empty());
        if let Some(m) = &mut m {
            let cle = m.cle();
            if m.joue && cle != trouvees.0 {
                trouvees = (cle.clone(), Arc::default());
                let (envoi, t, a, d) =
                    (retour.clone(), m.titre.clone(), m.artiste.clone(), m.duree);
                std::thread::spawn(move || {
                    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
                    let l = (0..3).find_map(|i| {
                        std::thread::sleep(Duration::from_secs(3 * i));
                        chercher(&t, &a, d).ok()
                    });
                    let _ = envoi.send(Ordre::Paroles(cle, l.unwrap_or_default()));
                });
            }
            if m.cle() != image.0 {
                image = (m.cle(), 0, None);
            }
            if image.2.is_none() && image.1 < ESSAIS {
                image.1 += 1;
            }
            if image.2.is_none() && (ATTENTE..ESSAIS).contains(&image.1) {
                image.2 = s.as_ref().and_then(|s| jaquette(s).ok()).map(Arc::new);
            }
            m.jaquette.clone_from(&image.2);
            if m.cle() == trouvees.0 {
                m.paroles = trouvees.1.clone();
            }
        }
        let pareil = match (&m, &dernier) {
            (Some(a), Some(b)) => a.proche(b),
            (None, None) => true,
            _ => false,
        };
        if !pareil {
            dernier.clone_from(&m);
            let p = Box::into_raw(Box::new(m));
            let h = HWND(barre as *mut _);
            if unsafe { PostMessageW(Some(h), message, WPARAM(0), LPARAM(p as isize)) }.is_err() {
                drop(unsafe { Box::from_raw(p) });
            }
        }
    }
}
