use crate::systeme::{dossier, ecrire, lire};
use h1c_barre::verrou::{de_hexa, en_hexa};
use windows::Win32::Security::Cryptography::*;

const FICHIER: &str = "code";
const TOURS: u64 = 300_000;

fn melanger(code: &str, sel: &[u8]) -> Option<[u8; 32]> {
    let mut cle = [0; 32];
    let algo = BCRYPT_HMAC_SHA256_ALG_HANDLE;
    let r = unsafe {
        BCryptDeriveKeyPBKDF2(algo, Some(code.as_bytes()), Some(sel), TOURS, &mut cle, 0)
    };
    r.is_ok().then_some(cle)
}

fn garde() -> Option<(Vec<u8>, Vec<u8>)> {
    let t = lire(FICHIER);
    let (sel, cle) = t.trim().split_once(':')?;
    Some((de_hexa(sel)?, de_hexa(cle)?)).filter(|(s, c)| s.len() == 16 && c.len() == 32)
}

pub fn existe() -> bool {
    garde().is_some()
}

pub fn juste(code: &str) -> bool {
    garde().is_some_and(|(sel, cle)| melanger(code, &sel).is_some_and(|c| c[..] == cle[..]))
}

pub fn poser(code: &str) -> bool {
    let mut sel = [0; 16];
    let r = unsafe { BCryptGenRandom(None, &mut sel, BCRYPT_USE_SYSTEM_PREFERRED_RNG) };
    let Some(cle) = r.is_ok().then(|| melanger(code, &sel)).flatten() else {
        return false;
    };
    ecrire(FICHIER, &format!("{}:{}", en_hexa(&sel), en_hexa(&cle)));
    juste(code)
}

pub fn retirer() {
    let _ = std::fs::remove_file(dossier().join(FICHIER));
}
