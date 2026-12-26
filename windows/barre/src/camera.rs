use crate::systeme::repos;
use h1c_barre::presence::{Vue, bouge, grille, noir};
use std::time::{Duration, Instant};
use windows::Devices::Enumeration::{DeviceClass, DeviceInformation};
use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Capture::Frames::{
    MediaFrameReader, MediaFrameReaderStartStatus, MediaFrameSourceKind,
};
use windows::Media::Capture::{
    MediaCapture, MediaCaptureInitializationSettings, MediaCaptureMemoryPreference,
    MediaCaptureSharingMode, StreamingCaptureMode,
};
use windows::Media::FaceAnalysis::FaceDetector;
use windows::Storage::Streams::{Buffer, DataReader};
use windows::core::{HSTRING, Result};

const DUREE: f32 = 5.0;
const REGLAGE: f32 = 1.5;
const VIRTUELLES: [&str; 4] = ["iriun", "virtual", "obs", "droidcam"];

fn webcam() -> Option<HSTRING> {
    DeviceInformation::FindAllAsyncDeviceClass(DeviceClass::VideoCapture)
        .and_then(|o| o.join())
        .ok()?
        .into_iter()
        .find(|d| {
            let nom = d.Name().map(|n| n.to_string().to_lowercase());
            nom.is_ok_and(|n| !VIRTUELLES.iter().any(|v| n.contains(v)))
        })?
        .Id()
        .ok()
}

fn ouvrir() -> Result<Option<(MediaCapture, MediaFrameReader)>> {
    let Some(id) = webcam() else { return Ok(None) };
    let s = MediaCaptureInitializationSettings::new()?;
    s.SetVideoDeviceId(&id)?;
    s.SetStreamingCaptureMode(StreamingCaptureMode::Video)?;
    s.SetMemoryPreference(MediaCaptureMemoryPreference::Cpu)?;
    s.SetSharingMode(MediaCaptureSharingMode::SharedReadOnly)?;
    let c = MediaCapture::new()?;
    c.InitializeWithSettingsAsync(&s)?.join()?;
    let source = c.FrameSources()?.into_iter().find_map(|p| {
        let s = p.Value().ok()?;
        (s.Info().ok()?.SourceKind().ok()? == MediaFrameSourceKind::Color).then_some(s)
    });
    let Some(source) = source else {
        return Ok(None);
    };
    let l = c.CreateFrameReaderAsync(&source)?.join()?;
    let parti = l.StartAsync()?.join()? == MediaFrameReaderStartStatus::Success;
    Ok(parti.then_some((c, l)))
}

fn prendre(l: &MediaFrameReader) -> Result<SoftwareBitmap> {
    let i = l
        .TryAcquireLatestFrame()?
        .VideoMediaFrame()?
        .SoftwareBitmap()?;
    SoftwareBitmap::Convert(&i, BitmapPixelFormat::Gray8)
}

fn cases(i: &SoftwareBitmap) -> Result<Option<Vec<u8>>> {
    let (l, h) = (i.PixelWidth()? as usize, i.PixelHeight()? as usize);
    let b = Buffer::Create((l * h * 2) as u32)?;
    i.CopyToBuffer(&b)?;
    let mut o = vec![0; b.Length()? as usize];
    DataReader::FromBuffer(&b)?.ReadBytes(&mut o)?;
    Ok(grille(&o, o.len() / h.max(1), l, h))
}

fn guetter(l: &MediaFrameReader) -> Result<Vue> {
    let visages = FaceDetector::CreateAsync()?.join()?;
    let debut = Instant::now();
    let mut avant: Option<Vec<u8>> = None;
    let mut claires = 0;
    while debut.elapsed().as_secs_f32() < DUREE {
        std::thread::sleep(Duration::from_millis(400));
        if repos() < 2 {
            return Ok(Vue::Quelquun);
        }
        let Ok(i) = prendre(l) else { continue };
        let Some(g) = cases(&i)? else { continue };
        if noir(&g) || debut.elapsed().as_secs_f32() < REGLAGE {
            continue;
        }
        claires += 1;
        let visage = visages.DetectFacesAsync(&i)?.join()?.Size()? > 0;
        if visage || avant.as_ref().is_some_and(|a| bouge(a, &g)) {
            return Ok(Vue::Quelquun);
        }
        avant = Some(g);
    }
    Ok(if claires >= 5 {
        Vue::Personne
    } else {
        Vue::Aveugle
    })
}

pub fn regarder() -> Vue {
    let Ok(Some((c, l))) = ouvrir() else {
        return Vue::Aveugle;
    };
    let v = guetter(&l).unwrap_or(Vue::Aveugle);
    let _ = l.StopAsync().and_then(|o| o.join());
    let _ = l.Close();
    let _ = c.Close();
    v
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    #[ignore = "allume la vraie webcam et appelle le vrai téléphone"]
    fn regarde_pour_de_vrai() {
        let d = Instant::now();
        println!(
            "vue={:?} en {:.1} s, repos {} s",
            regarder(),
            d.elapsed().as_secs_f32(),
            repos()
        );
        let d = Instant::now();
        println!(
            "telephone={:?} en {:.1} s",
            crate::radios::telephone_ici(),
            d.elapsed().as_secs_f32()
        );
    }
}
