use crate::rendu::{large, ptr};
use crate::sources::Facteur;
use crate::systeme;
use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::os::windows::io::{FromRawHandle, RawHandle};
use std::path::PathBuf;
use std::time::Duration;
use windows::Data::Json::JsonObject;
use windows::Win32::Foundation::{ERROR_PIPE_CONNECTED, INVALID_HANDLE_VALUE};
use windows::Win32::Storage::FileSystem::PIPE_ACCESS_INBOUND;
use windows::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE,
    PIPE_UNLIMITED_INSTANCES,
};
use windows::core::HSTRING;

const TAILLE: u64 = 65_536;
const VOIE: &str = r"\\.\pipe\ilot-editor-";

struct Porte {
    voie: String,
    jeton: String,
}

fn porte() -> Option<Porte> {
    let f = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("ilot\\editor.json");
    let j = JsonObject::Parse(&HSTRING::from(std::fs::read_to_string(f).ok()?)).ok()?;
    let mot = |c: &str| {
        let v = j.GetNamedString(&HSTRING::from(c)).ok()?.to_string();
        (!v.is_empty()).then_some(v)
    };
    let p = Porte {
        voie: mot("pipe")?,
        jeton: mot("token")?,
    };
    p.voie.starts_with(VOIE).then_some(p)
}

fn recevoir(l: &str, jeton: &str, facteur: Facteur) {
    let Ok(j) = JsonObject::Parse(&HSTRING::from(l)) else {
        return;
    };
    let mot = |c: &str| {
        j.GetNamedString(&HSTRING::from(c))
            .map(|v| v.to_string())
            .unwrap_or_default()
    };
    if mot("type") != "explain" || mot("token") != jeton {
        return;
    }
    let _ = j.Remove(&HSTRING::from("token"));
    let Ok(propre) = j.Stringify() else { return };
    if mot("reason") == "selection" {
        facteur.code("retiens", propre.to_string());
    } else if systeme::lire("code-pause").trim() == "oui" {
        facteur.code("explique", propre.to_string());
    }
}

fn servir(f: File, jeton: &str, facteur: Facteur) {
    let mut lecteur = BufReader::new(f);
    let mut l = Vec::new();
    loop {
        l.clear();
        let n = lecteur.by_ref().take(TAILLE).read_until(b'\n', &mut l);
        if !n.is_ok_and(|n| n > 0) || l.last() != Some(&b'\n') {
            return;
        }
        if let Ok(t) = std::str::from_utf8(&l) {
            recevoir(t.trim(), jeton, facteur);
        }
    }
}

pub fn ecouter(facteur: Facteur) {
    std::thread::spawn(move || {
        let Some(p) = porte() else { return };
        let voie = large(&p.voie);
        loop {
            let h = unsafe {
                CreateNamedPipeW(
                    ptr(&voie),
                    PIPE_ACCESS_INBOUND,
                    PIPE_TYPE_BYTE | PIPE_REJECT_REMOTE_CLIENTS,
                    PIPE_UNLIMITED_INSTANCES,
                    0,
                    TAILLE as u32,
                    0,
                    None,
                )
            };
            if h == INVALID_HANDLE_VALUE {
                std::thread::sleep(Duration::from_secs(30));
                continue;
            }
            let f = unsafe { File::from_raw_handle(h.0 as RawHandle) };
            let r = unsafe { ConnectNamedPipe(h, None) };
            if r.is_ok() || r.is_err_and(|e| e.code() == ERROR_PIPE_CONNECTED.to_hresult()) {
                let jeton = p.jeton.clone();
                std::thread::spawn(move || servir(f, &jeton, facteur));
            }
        }
    });
}
