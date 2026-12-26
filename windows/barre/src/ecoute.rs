use h1c_barre::spectre::{BANDES, TAILLE, analyser};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::time::Duration;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::*;
use windows::core::Result;

static ACTIF: AtomicBool = AtomicBool::new(false);
static VIVANT: AtomicBool = AtomicBool::new(false);
static NIVEAUX: [AtomicU32; BANDES] = [const { AtomicU32::new(0) }; BANDES];
const TAMPON: i64 = 2_000_000;
const SILENCE: u32 = 6;

pub fn niveaux() -> [f32; BANDES] {
    std::array::from_fn(|i| f32::from_bits(NIVEAUX[i].load(Relaxed)))
}

fn poser(l: &[f32; BANDES]) {
    for (n, v) in NIVEAUX.iter().zip(l) {
        n.store(v.to_bits(), Relaxed);
    }
}

pub fn ecouter(oui: bool) {
    ACTIF.store(oui, Relaxed);
    if !oui || VIVANT.swap(true, Relaxed) {
        return;
    }
    std::thread::spawn(|| {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        while ACTIF.load(Relaxed) {
            let _ = suivre();
            poser(&[0.0; BANDES]);
            std::thread::sleep(Duration::from_millis(500));
        }
        VIVANT.store(false, Relaxed);
    });
}

fn sortie() -> Result<(IMMDevice, String)> {
    unsafe {
        let l: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let d = l.GetDefaultAudioEndpoint(eRender, eMultimedia)?;
        let p = d.GetId()?;
        let id = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0.cast()));
        Ok((d, id))
    }
}

pub struct Boucle {
    client: IAudioClient,
    capture: IAudioCaptureClient,
    voies: usize,
    pub hz: f32,
    id: String,
}

impl Boucle {
    pub fn changee(&self) -> bool {
        sortie().is_ok_and(|s| s.1 != self.id)
    }
}

impl Drop for Boucle {
    fn drop(&mut self) {
        let _ = unsafe { self.client.Stop() };
    }
}

pub fn ouvrir() -> Result<Boucle> {
    let (d, id) = sortie()?;
    unsafe {
        let client: IAudioClient = d.Activate(CLSCTX_ALL, None)?;
        let f = client.GetMixFormat()?;
        let (voies, hz, bits) = ((*f).nChannels, (*f).nSamplesPerSec, (*f).wBitsPerSample);
        let r = client.Initialize(
            AUDCLNT_SHAREMODE_SHARED,
            AUDCLNT_STREAMFLAGS_LOOPBACK,
            TAMPON,
            0,
            f,
            None,
        );
        CoTaskMemFree(Some(f.cast()));
        r?;
        if bits != 32 || voies == 0 {
            return Err(AUDCLNT_E_UNSUPPORTED_FORMAT.into());
        }
        let capture = client.GetService()?;
        client.Start()?;
        Ok(Boucle {
            client,
            capture,
            voies: voies as usize,
            hz: hz as f32,
            id,
        })
    }
}

fn suivre() -> Result<()> {
    let b = ouvrir()?;
    let mut onde = [0.0; TAILLE];
    let (mut tour, mut vides) = (0u32, 0u32);
    while ACTIF.load(Relaxed) {
        std::thread::sleep(Duration::from_millis(20));
        let lu = vider(&b, |sons| {
            let n = sons.len();
            let garde = n.min(TAILLE);
            onde.rotate_left(garde);
            for (o, s) in onde[TAILLE - garde..].iter_mut().zip(sons.skip(n - garde)) {
                *o = s;
            }
        })?;
        vides = if lu { 0 } else { vides + 1 };
        if vides == SILENCE {
            onde = [0.0; TAILLE];
        }
        poser(&analyser(&onde, b.hz));
        tour += 1;
        if tour.is_multiple_of(100) && b.changee() {
            break;
        }
    }
    Ok(())
}

pub fn vider(
    b: &Boucle,
    mut f: impl FnMut(&mut dyn ExactSizeIterator<Item = f32>),
) -> Result<bool> {
    let mut lu = false;
    unsafe {
        while b.capture.GetNextPacketSize()? > 0 {
            let (mut p, mut n, mut etat) = (std::ptr::null_mut(), 0, 0);
            b.capture.GetBuffer(&mut p, &mut n, &mut etat, None, None)?;
            let muet = etat & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0;
            if muet || p.is_null() {
                f(&mut std::iter::repeat_n(0.0, n as usize));
            } else {
                let sons = std::slice::from_raw_parts(p.cast::<f32>(), n as usize * b.voies);
                f(&mut sons
                    .chunks_exact(b.voies)
                    .map(|s| s.iter().sum::<f32>() / b.voies as f32));
            }
            b.capture.ReleaseBuffer(n)?;
            lu = true;
        }
    }
    Ok(lu)
}
