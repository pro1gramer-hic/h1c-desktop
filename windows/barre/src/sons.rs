use std::f32::consts::TAU;

const HZ: u32 = 44_100;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Son {
    Ouverture,
    Fermeture,
    Avis,
    Combat,
    FinCombat,
    Batterie,
    Branche,
    Mode,
    Veille,
    Tic,
    Acquis,
    Intrusion,
}

type Note = (f32, f32, f32);

impl Son {
    fn notes(self) -> &'static [Note] {
        match self {
            Son::Ouverture => &[
                (523.0, 0.0, 0.5),
                (659.0, 0.09, 0.5),
                (784.0, 0.18, 0.55),
                (1047.0, 0.3, 0.9),
            ],
            Son::Fermeture => &[(1047.0, 0.0, 0.45), (784.0, 0.12, 0.5), (523.0, 0.26, 0.9)],
            Son::Avis => &[(1175.0, 0.0, 0.14), (1568.0, 0.09, 0.35)],
            Son::Combat => &[(196.0, 0.0, 0.35), (294.0, 0.12, 0.35), (392.0, 0.24, 0.8)],
            Son::FinCombat => &[(392.0, 0.0, 0.25), (587.0, 0.13, 0.25), (784.0, 0.26, 0.8)],
            Son::Batterie => &[(587.0, 0.0, 0.2), (440.0, 0.18, 0.45)],
            Son::Branche => &[(494.0, 0.0, 0.15), (988.0, 0.08, 0.4)],
            Son::Mode => &[(880.0, 0.0, 0.22), (1319.0, 0.1, 0.6)],
            Son::Veille => &[(659.0, 0.0, 0.6), (494.0, 0.2, 0.9)],
            Son::Acquis => &[(1760.0, 0.0, 0.07), (2349.0, 0.08, 0.24)],
            Son::Intrusion => &[
                (880.0, 0.0, 0.5),
                (587.0, 0.35, 0.5),
                (880.0, 0.7, 0.5),
                (587.0, 1.05, 0.5),
                (880.0, 1.4, 0.5),
                (587.0, 1.75, 0.5),
                (880.0, 2.1, 0.5),
                (587.0, 2.45, 1.0),
            ],
            Son::Tic => &[(1319.0, 0.0, 0.06)],
        }
    }

    pub fn onde(self) -> Vec<i16> {
        let notes = self.notes();
        let fin = notes.iter().map(|n| n.1 + n.2).fold(0.0, f32::max) + 0.05;
        let mut l = vec![0.0f32; (fin * HZ as f32) as usize];
        for &(f, depart, duree) in notes {
            let d = (depart * HZ as f32) as usize;
            for i in 0..(duree * HZ as f32) as usize {
                let t = i as f32 / HZ as f32;
                let force = (t / 0.008).min(1.0) * (-6.9 * t / duree).exp() * 0.16;
                let v: f32 = [(1.0, 1.0), (2.01, 0.28), (3.0, 0.09)]
                    .iter()
                    .map(|(k, a)| (TAU * f * k * t).sin() * a)
                    .sum();
                if let Some(x) = l.get_mut(d + i) {
                    *x += v * force;
                }
            }
        }
        l.iter()
            .map(|v| (v.clamp(-1.0, 1.0) * 32_767.0) as i16)
            .collect()
    }

    pub fn wav(self) -> Vec<u8> {
        emballer(&self.onde())
    }

    pub fn avec(self, phrase: &[u8]) -> Vec<u8> {
        let mut l = self.onde();
        let depart = (HZ as f32 * 0.55) as usize;
        for (i, v) in deballer(phrase).enumerate() {
            match l.get_mut(depart + i) {
                Some(x) => *x = x.saturating_add(v),
                None => l.push(v),
            }
        }
        emballer(&l)
    }
}

fn deballer(w: &[u8]) -> impl Iterator<Item = i16> {
    let debut = w
        .windows(4)
        .position(|m| m == b"data")
        .map_or(w.len(), |i| i + 8);
    let sons = w.get(debut..).unwrap_or_default().as_chunks::<2>().0;
    sons.iter().map(|o| i16::from_le_bytes(*o))
}

fn emballer(onde: &[i16]) -> Vec<u8> {
    let n = onde.len() as u32 * 2;
    let mut w = Vec::with_capacity(44 + n as usize);
    w.extend(b"RIFF");
    w.extend((36 + n).to_le_bytes());
    w.extend(b"WAVEfmt ");
    w.extend(16u32.to_le_bytes());
    w.extend(1u16.to_le_bytes());
    w.extend(1u16.to_le_bytes());
    w.extend(HZ.to_le_bytes());
    w.extend((HZ * 2).to_le_bytes());
    w.extend(2u16.to_le_bytes());
    w.extend(16u16.to_le_bytes());
    w.extend(b"data");
    w.extend(n.to_le_bytes());
    w.extend(onde.iter().flat_map(|v| v.to_le_bytes()));
    w
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn un_fichier_wav_juste() {
        let w = Son::Avis.wav();
        assert_eq!(&w[..4], b"RIFF");
        assert_eq!(&w[36..40], b"data");
        let n = u32::from_le_bytes([w[40], w[41], w[42], w[43]]) as usize;
        assert_eq!(w.len(), 44 + n);
    }

    #[test]
    fn la_phrase_suit_le_carillon() {
        let phrase = emballer(&[1_000; 88_200]);
        let l: Vec<i16> = deballer(&Son::Tic.avec(&phrase)).collect();
        assert!(l.len() > 88_200);
        assert_eq!(l.last(), Some(&1_000));
        assert_eq!(Son::Tic.avec(b"abime"), Son::Tic.wav());
    }

    #[test]
    fn audible_sans_saturer() {
        for s in [Son::Ouverture, Son::Combat, Son::Batterie, Son::Tic] {
            let fort = s.onde().iter().map(|v| v.unsigned_abs()).max().unwrap();
            assert!((2_000..20_000).contains(&fort), "{s:?} {fort}");
        }
    }
}
