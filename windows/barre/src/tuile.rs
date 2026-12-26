pub const TUILE: usize = 160;
const MARGE: f32 = 6.0;
const PUISSANCE: f32 = 5.0;
const REFLET: f32 = 5.0;

type Pixel = [f32; 4];

fn lire(p: u32) -> Pixel {
    [16, 8, 0, 24].map(|d| ((p >> d) & 0xff) as f32 / 255.0)
}

fn ecrire(p: Pixel) -> u32 {
    let o = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    o(p[3]) << 24 | o(p[0]) << 16 | o(p[1]) << 8 | o(p[2])
}

struct Icone<'a> {
    pixels: &'a [u32],
    l: usize,
    cadre: (usize, usize, usize, usize),
}

impl Icone<'_> {
    fn en(&self, x: usize, y: usize) -> Pixel {
        lire(self.pixels[y * self.l + x])
    }

    fn moyenne(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> Pixel {
        let (gx, gy, gl, gh) = self.cadre;
        let bornes = |d: f32, f: f32, n: usize| {
            let a = ((d.max(0.0) * n as f32) as usize).min(n - 1);
            let b = ((f * n as f32).ceil() as usize).clamp(a + 1, n);
            (a, b - 1)
        };
        let (a, b) = bornes(x0, x1, gl);
        let (c, d) = bornes(y0, y1, gh);
        let mut s = [0.0; 4];
        for y in c..=d {
            for x in a..=b {
                let p = self.en(gx + x, gy + y);
                for k in 0..4 {
                    s[k] += p[k];
                }
            }
        }
        let n = ((b - a + 1) * (d - c + 1)) as f32;
        s.map(|v| v / n)
    }
}

pub fn creuse(pixels: &[u32]) -> bool {
    pixels.iter().filter(|p| **p >> 24 > 40).count() * 6 < pixels.len()
}

fn cadre(pixels: &[u32], l: usize, h: usize) -> Option<(usize, usize, usize, usize)> {
    let (mut x0, mut y0, mut x1, mut y1) = (l, h, 0, 0);
    for (i, _) in pixels.iter().enumerate().filter(|(_, p)| **p >> 24 > 40) {
        let (x, y) = (i % l, i / l);
        (x0, x1) = (x0.min(x), x1.max(x));
        (y0, y1) = (y0.min(y), y1.max(y));
    }
    (x1 >= x0 && y1 >= y0).then(|| (x0, y0, x1 - x0 + 1, y1 - y0 + 1))
}

#[derive(Debug, PartialEq)]
enum Forme {
    Pleine,
    Ronde(Pixel),
    Libre { sombre: bool },
}

fn bords(i: &Icone) -> f32 {
    let (gx, gy, l, h) = i.cadre;
    let plein = |x: usize, y: usize| i.en(gx + x, gy + y)[3] > 0.6;
    let part =
        |n: usize, f: &dyn Fn(usize) -> bool| (0..n).filter(|&k| f(k)).count() as f32 / n as f32;
    let (dx, dy) = (l / 24, h / 24);
    [
        part(l, &|x| plein(x, dy)),
        part(l, &|x| plein(x, h - 1 - dy)),
        part(h, &|y| plein(dx, y)),
        part(h, &|y| plein(l - 1 - dx, y)),
    ]
    .into_iter()
    .fold(1.0, f32::min)
}

fn forme(i: &Icone) -> Forme {
    let (gx, gy, l, h) = i.cadre;
    let (mut opaques, mut clarte, mut poids) = (0usize, 0.0, 0.0);
    for y in 0..h {
        for x in 0..l {
            let p = i.en(gx + x, gy + y);
            opaques += usize::from(p[3] > 0.6);
            clarte += 0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2];
            poids += p[3];
        }
    }
    let couverture = opaques as f32 / (l * h) as f32;
    let carree = (l as f32 / h as f32 - 1.0).abs() < 0.08;
    if carree && couverture > 0.88 && bords(i) > 0.6 {
        return Forme::Pleine;
    }
    if carree && couverture > 0.74 && couverture < 0.84 {
        let mut s = [0.0; 3];
        for k in 0..48 {
            let a = k as f32 / 48.0 * std::f32::consts::TAU;
            let en = |v: f32, n: usize| ((0.5 + v * 0.44) * n as f32) as usize;
            let p = i.en(gx + en(a.cos(), l), gy + en(a.sin(), h));
            for (t, v) in s.iter_mut().zip(p) {
                *t += v / p[3].max(0.01) / 48.0;
            }
        }
        return Forme::Ronde([s[0], s[1], s[2], 1.0]);
    }
    Forme::Libre {
        sombre: clarte / f32::max(poids, 0.01) < 0.12,
    }
}

fn profondeur(x: f32, y: f32) -> f32 {
    let r = TUILE as f32 / 2.0 - MARGE;
    let c = TUILE as f32 / 2.0;
    let (u, v) = (((x - c) / r).abs(), ((y - c) / r).abs());
    let d = (u.powf(PUISSANCE) + v.powf(PUISSANCE)).powf(1.0 / PUISSANCE);
    (1.0 - d) * r + 0.5
}

pub fn tailler(pixels: &[u32], l: usize, h: usize) -> Option<Vec<u32>> {
    let icone = Icone {
        pixels,
        l,
        cadre: cadre(pixels, l, h)?,
    };
    let forme = forme(&icone);
    let part = match forme {
        Forme::Pleine | Forme::Ronde(_) => 1.0,
        Forme::Libre { .. } => 0.72,
    };
    let cote = TUILE as f32 - 2.0 * MARGE;
    let (_, _, gl, gh) = icone.cadre;
    let grand = gl.max(gh) as f32;
    let (il, ih) = (
        cote * part * gl as f32 / grand,
        cote * part * gh as f32 / grand,
    );
    let (ix, iy) = ((TUILE as f32 - il) / 2.0, (TUILE as f32 - ih) / 2.0);
    let mut sortie = Vec::with_capacity(TUILE * TUILE);
    for y in 0..TUILE {
        for x in 0..TUILE {
            let (fx, fy) = (x as f32, y as f32);
            let k = fy / TUILE as f32;
            let fond = match forme {
                Forme::Ronde(c) => c,
                Forme::Libre { sombre: true } => {
                    [1.0 - 0.1 * k, 1.0 - 0.09 * k, 1.0 - 0.07 * k, 1.0]
                }
                _ => [0.19 - 0.09 * k, 0.2 - 0.09 * k, 0.235 - 0.1 * k, 1.0],
            };
            let dedans =
                fx + 0.5 >= ix && fx + 0.5 < ix + il && fy + 0.5 >= iy && fy + 0.5 < iy + ih;
            let p = if dedans {
                icone.moyenne(
                    (fx - ix) / il,
                    (fy - iy) / ih,
                    (fx + 1.0 - ix) / il,
                    (fy + 1.0 - iy) / ih,
                )
            } else {
                [0.0; 4]
            };
            let bord = profondeur(fx + 0.5, fy + 0.5);
            let m = bord.clamp(0.0, 1.0);
            let reflet = (1.0 - bord / REFLET).clamp(0.0, 1.0) * (0.34 - 0.2 * k);
            let mut r = [0.0; 4];
            for c in 0..4 {
                let v = p[c] + fond[c] * (1.0 - p[3]);
                r[c] = (v + (1.0 - v) * reflet) * m;
            }
            sortie.push(ecrire(r));
        }
    }
    Some(sortie)
}

#[cfg(test)]
mod essais {
    use super::*;

    const N: usize = 64;

    fn peindre(f: impl Fn(f32, f32) -> u32) -> Vec<u32> {
        (0..N * N)
            .map(|i| f((i % N) as f32 + 0.5 - 32.0, (i / N) as f32 + 0.5 - 32.0))
            .collect()
    }

    fn genre(p: &[u32]) -> Forme {
        forme(&Icone {
            pixels: p,
            l: N,
            cadre: cadre(p, N, N).unwrap(),
        })
    }

    #[test]
    fn reconnait_les_formes() {
        let carre = peindre(|x, y| {
            if x.abs().max(y.abs()) < 24.0 {
                0xff33_66cc
            } else {
                0
            }
        });
        let rond = peindre(|x, y| if x.hypot(y) < 30.0 { 0xff58_65f2 } else { 0 });
        let croix = peindre(|x, y| {
            if x.abs().min(y.abs()) < 5.0 {
                0xffff_ffff
            } else {
                0
            }
        });
        assert_eq!(genre(&carre), Forme::Pleine);
        assert!(matches!(genre(&rond), Forme::Ronde(c) if (c[2] - 0.95).abs() < 0.02));
        assert_eq!(genre(&croix), Forme::Libre { sombre: false });
        let encre = peindre(|x, y| {
            if x.abs().min(y.abs()) < 5.0 {
                0xff08_0808
            } else {
                0
            }
        });
        assert_eq!(genre(&encre), Forme::Libre { sombre: true });
        let entaille = peindre(|x, y| {
            if x.abs().max(y.abs()) < 24.0 && !(x < -18.0 && y < 12.0) {
                0xff33_66cc
            } else {
                0
            }
        });
        assert_eq!(genre(&entaille), Forme::Libre { sombre: false });
    }

    #[test]
    fn meme_format_pour_toutes() {
        for t in [24.0, 8.0] {
            let p = peindre(|x, y| {
                if x.abs().max(y.abs()) < t {
                    0xff33_66cc
                } else {
                    0
                }
            });
            let r = tailler(&p, N, N).unwrap();
            assert_eq!(r.len(), TUILE * TUILE);
            assert_eq!(r[0], 0);
            assert_eq!(r[TUILE * 80 + 80], 0xff33_66cc);
            assert_eq!(r[TUILE * 80 + 9] >> 24, 255);
        }
        assert_eq!(tailler(&[0; 16], 4, 4), None);
    }

    #[test]
    fn repere_une_icone_perdue_dans_son_cadre() {
        let point = |n: usize| -> Vec<u32> {
            (0..64 * 64)
                .map(|i| u32::from(i % 64 < n && i / 64 < n) * 0xffff_ffff)
                .collect()
        };
        assert!(creuse(&point(12)));
        assert!(!creuse(&point(40)));
    }
}
