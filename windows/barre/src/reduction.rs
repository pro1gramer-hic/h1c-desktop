pub const HZ: f64 = 16_000.0;

pub struct Reduction {
    pas: f64,
    place: f64,
    somme: f32,
    n: u32,
}

impl Reduction {
    pub fn depuis(hz: f32) -> Reduction {
        Reduction {
            pas: (f64::from(hz) / HZ).max(1.0),
            place: 0.0,
            somme: 0.0,
            n: 0,
        }
    }

    pub fn suivre(&mut self, onde: impl Iterator<Item = f32>, vers: &mut Vec<u8>) {
        for s in onde {
            self.somme += s;
            self.n += 1;
            self.place += 1.0;
            if self.place >= self.pas {
                vers.extend((self.somme / self.n as f32).to_le_bytes());
                self.place -= self.pas;
                (self.somme, self.n) = (0.0, 0);
            }
        }
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn garde_la_duree_et_le_niveau() {
        for hz in [48_000.0, 44_100.0, 16_000.0] {
            let mut v = Vec::new();
            let mut r = Reduction::depuis(hz);
            for _ in 0..10 {
                r.suivre(std::iter::repeat_n(0.5, hz as usize / 10), &mut v);
            }
            assert!((v.len() / 4).abs_diff(16_000) <= 1, "{hz}");
            assert!(v.chunks(4).all(|b| b == 0.5f32.to_le_bytes()));
        }
    }
}
