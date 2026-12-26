#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Couleur {
    pub r: f32,
    pub v: f32,
    pub b: f32,
    pub a: f32,
}

impl Couleur {
    pub const fn hex(n: u32) -> Couleur {
        Couleur {
            r: ((n >> 16) & 0xff) as f32 / 255.0,
            v: ((n >> 8) & 0xff) as f32 / 255.0,
            b: (n & 0xff) as f32 / 255.0,
            a: 1.0,
        }
    }

    pub const fn a(self, a: f32) -> Couleur {
        Couleur { a, ..self }
    }

    fn luminance(self) -> f32 {
        let l = |v: f32| {
            if v <= 0.040_45 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * l(self.r) + 0.7152 * l(self.v) + 0.0722 * l(self.b)
    }

    pub fn contraste(self, autre: Couleur) -> f32 {
        let (a, b) = (self.luminance(), autre.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    pub fn vers(self, c: Couleur, t: f32) -> Couleur {
        Couleur {
            r: self.r + (c.r - self.r) * t,
            v: self.v + (c.v - self.v) * t,
            b: self.b + (c.b - self.b) * t,
            a: self.a,
        }
    }

    fn lisible(self, fond: Couleur, but: Couleur, minimum: f32) -> Couleur {
        (0..=10)
            .map(|i| self.vers(but, i as f32 / 10.0))
            .find(|c| c.contraste(fond) >= minimum)
            .unwrap_or(but)
    }

    fn profonde(self) -> Couleur {
        let gris = (self.r + self.v + self.b) / 3.0;
        let vif = |x: f32| (gris + (x - gris) * 1.9).max(0.0);
        let c = Couleur {
            r: vif(self.r),
            v: vif(self.v),
            b: vif(self.b),
            a: 1.0,
        };
        let noir = Couleur::hex(0);
        (0..=40)
            .map(|i| c.vers(noir, i as f32 / 40.0))
            .find(|e| e.luminance() <= 0.017)
            .unwrap_or(noir)
    }

    pub fn hexa(self) -> String {
        let o = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        format!("#{:02x}{:02x}{:02x}", o(self.r), o(self.v), o(self.b))
    }

    pub fn abgr(self) -> u32 {
        let o = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
        o(self.a) << 24 | o(self.b) << 16 | o(self.v) << 8 | o(self.r)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub encre: Couleur,
    pub creme: Couleur,
    pub sourd: Couleur,
    pub accent: Couleur,
    pub second: Couleur,
    pub rouge: Couleur,
}

impl Palette {
    pub fn teintee(self, c: Couleur) -> Palette {
        Palette {
            encre: self.encre.vers(c, 0.06),
            accent: c.lisible(self.encre, self.creme, 4.5),
            second: c.vers(self.creme, 0.5),
            ..self
        }
    }

    pub fn chanson(self, c: Option<Couleur>, moyenne: Couleur) -> Palette {
        let encre = c.map_or_else(
            || {
                let vif = self.encre.vers(moyenne, 0.32);
                (0..=10)
                    .map(|i| vif.vers(self.encre, i as f32 / 10.0))
                    .find(|e| e.luminance() <= 0.03)
                    .unwrap_or(self.encre)
            },
            Couleur::profonde,
        );
        let accent = c.unwrap_or(self.accent);
        Palette {
            encre,
            sourd: self.sourd.lisible(encre, self.creme, 4.5),
            accent: accent.lisible(encre, self.creme, 4.5),
            second: accent.vers(self.creme, 0.5),
            ..self
        }
    }

    pub fn combat(self) -> Palette {
        self.teintee(Couleur::hex(0xff5a68))
    }

    pub fn vers(self, but: Palette, t: f32) -> Palette {
        Palette {
            encre: self.encre.vers(but.encre, t),
            creme: self.creme.vers(but.creme, t),
            sourd: self.sourd.vers(but.sourd, t),
            accent: self.accent.vers(but.accent, t),
            second: self.second.vers(but.second, t),
            rouge: self.rouge.vers(but.rouge, t),
        }
    }

    pub fn sur(self, fond: Couleur) -> Palette {
        let noir = Couleur::hex(0x05090c);
        let but = if self.creme.contraste(fond) >= noir.contraste(fond) {
            self.creme
        } else {
            noir
        };
        Palette {
            encre: fond,
            creme: but,
            sourd: self.sourd.lisible(fond, but, 4.5),
            accent: self.accent.lisible(fond, but, 3.0),
            second: self.second.lisible(fond, but, 3.0),
            rouge: self.rouge.lisible(fond, but, 3.0),
        }
    }
}

pub fn pochette(pixels: &[u32]) -> Option<Couleur> {
    let mut tranches = [(0.0f32, 0.0f32); 24];
    let mut gardes = 0;
    for p in pixels {
        let c = Couleur::hex(p & 0x00ff_ffff);
        let (haut, bas) = (c.r.max(c.v).max(c.b), c.r.min(c.v).min(c.b));
        let (clarte, ecart) = ((haut + bas) / 2.0, haut - bas);
        if ecart <= 0.0 || !(0.12..=0.92).contains(&clarte) {
            continue;
        }
        let vivacite = ecart / (1.0 - (2.0 * clarte - 1.0).abs());
        if vivacite < 0.18 {
            continue;
        }
        let teinte = if haut == c.r {
            ((c.v - c.b) / ecart).rem_euclid(6.0)
        } else if haut == c.v {
            (c.b - c.r) / ecart + 2.0
        } else {
            (c.r - c.v) / ecart + 4.0
        } * 60.0;
        let poids = vivacite * (1.0 - (clarte - 0.5).abs());
        let t = &mut tranches[(teinte / 15.0) as usize % 24];
        t.0 += poids;
        t.1 += poids * vivacite;
        gardes += 1;
    }
    if gardes * 50 < pixels.len() || gardes == 0 {
        return None;
    }
    let (k, t) = tranches
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.0.total_cmp(&b.1.0))?;
    let h = k as f32 * 15.0 + 7.5;
    let s = (t.1 / t.0).clamp(0.5, 0.78);
    let canal = |n: f32| {
        let k = (n + h / 30.0) % 12.0;
        0.74 - s * 0.26 * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
    };
    Some(Couleur {
        r: canal(0.0),
        v: canal(8.0),
        b: canal(4.0),
        a: 1.0,
    })
}

fn somme(pixels: impl Iterator<Item = u32>) -> Couleur {
    let mut n = 0.0f32;
    let mut s = Couleur::hex(0);
    for p in pixels {
        let c = Couleur::hex(p & 0x00ff_ffff);
        (s.r, s.v, s.b, n) = (s.r + c.r, s.v + c.v, s.b + c.b, n + 1.0);
    }
    let n = n.max(1.0);
    Couleur {
        r: s.r / n,
        v: s.v / n,
        b: s.b / n,
        a: 1.0,
    }
}

pub fn moyenne(pixels: &[u32]) -> Couleur {
    somme(pixels.iter().copied())
}

pub fn flouter(pixels: &[u32], cote: usize) -> Vec<u32> {
    let mut l = pixels.to_vec();
    for _ in 0..2 {
        for (pas, ligne) in [(1, cote), (cote, 1)] {
            let avant = l.clone();
            for i in 0..cote {
                for j in 0..cote {
                    let voisins = (j.saturating_sub(4)..=(j + 4).min(cote - 1))
                        .map(|k| avant[i * ligne + k * pas]);
                    let c = somme(voisins);
                    let abgr = Couleur {
                        r: c.b,
                        b: c.r,
                        ..c
                    }
                    .abgr();
                    l[i * ligne + j * pas] = abgr;
                }
            }
        }
    }
    l
}

pub fn dominante(pixels: &[u32]) -> Option<Couleur> {
    let mut compte = std::collections::HashMap::new();
    for p in pixels {
        *compte.entry(p & 0x00ff_ffff).or_insert(0u32) += 1;
    }
    compte
        .into_iter()
        .max_by_key(|&(c, n)| (n, c))
        .map(|(c, _)| Couleur::hex(c))
}

const FOND: Palette = Palette {
    encre: Couleur::hex(0x08131c),
    creme: Couleur::hex(0xeef6f8),
    sourd: Couleur::hex(0x9db4bf),
    accent: Couleur::hex(0x8fdcf2),
    second: Couleur::hex(0xd8ad69),
    rouge: Couleur::hex(0xff5a68),
};

pub fn palette(nom: &str) -> Palette {
    match nom.trim() {
        "arcade" => Palette {
            encre: Couleur::hex(0x0b0912),
            accent: Couleur::hex(0xff4fa3),
            second: Couleur::hex(0x35e0e6),
            ..FOND
        },
        "modele" => Palette {
            encre: Couleur::hex(0x15121b),
            creme: Couleur::hex(0xfff8ef),
            sourd: Couleur::hex(0xb3a9ba),
            accent: Couleur::hex(0xf0b98d),
            second: Couleur::hex(0xfff8ef),
            ..FOND
        },
        _ => FOND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_pochette_teinte_le_fond_sans_perdre_la_lecture() {
        for m in [0xffffff, 0xff2020, 0x2040ff, 0x101010] {
            let p = FOND.chanson(None, Couleur::hex(m));
            assert!(p.creme.contraste(p.encre) >= 7.0, "{m:x}");
            assert!(p.accent.contraste(p.encre) >= 4.5, "{m:x}");
        }
        let rouge = FOND.chanson(Some(Couleur::hex(0xff8080)), Couleur::hex(0xc02020));
        assert!(rouge.encre.r > FOND.encre.r + 0.08);
    }

    #[test]
    fn le_fond_garde_la_teinte_de_l_album() {
        let gris = Couleur::hex(0x707478);
        let beige = FOND.chanson(Some(Couleur::hex(0xdec59c)), gris);
        assert!(beige.encre.r > beige.encre.b + 0.06);
        for c in [0xdec59c, 0xf08cb4, 0x8cb4f0, 0x96e6a0, 0xb48cf0] {
            let p = FOND.chanson(Some(Couleur::hex(c)), gris);
            assert!(p.creme.contraste(p.encre) >= 7.0, "{c:x}");
            assert!(p.sourd.contraste(p.encre) >= 4.5, "{c:x}");
            assert!(p.accent.contraste(p.encre) >= 4.5, "{c:x}");
        }
    }

    #[test]
    fn flou_et_moyenne() {
        assert_eq!(moyenne(&[0xffff0000, 0xff0000ff]).hexa(), "#800080");
        let uni = vec![0xff30_6090; 64];
        assert_eq!(flouter(&uni, 8), uni);
        let mut l = vec![0xff00_0000; 64];
        l[0] = 0xffff_ffff;
        let f = flouter(&l, 8);
        assert!(f[0] & 0xff < 0xff && f[9] & 0xff > 0);
    }

    #[test]
    fn hexadecimal() {
        let c = Couleur::hex(0xff8000);
        assert_eq!((c.r, c.b, c.a), (1.0, 0.0, 1.0));
        assert_eq!(c.a(0.5).abgr(), 0x800080ff);
    }

    #[test]
    fn lisible_sur_toute_fenetre() {
        for fond in [
            0xffffff, 0xf3f3f3, 0x2b2b2b, 0x000000, 0x808080, 0xff4fa3, 0x0078d4,
        ] {
            let fond = Couleur::hex(fond);
            for nom in ["fond", "arcade", "modele"] {
                let p = palette(nom).sur(fond);
                assert!(p.creme.contraste(fond) >= 4.4, "{nom} {fond:?}");
                assert!(p.accent.contraste(fond) >= 3.0, "{nom} {fond:?}");
            }
        }
    }

    #[test]
    fn couleur_la_plus_presente() {
        let l = [0xff2b_2b2b, 0x002b_2b2b, 0xffff_ffff];
        assert_eq!(dominante(&l), Some(Couleur::hex(0x2b2b2b)));
        assert_eq!(dominante(&[]), None);
    }

    #[test]
    fn la_pochette_donne_sa_couleur() {
        let c = pochette(&[0x1030_a0; 100].map(|p: u32| p | 0xff00_0000)).unwrap();
        assert!(c.b > c.r && c.b > c.v, "{c:?}");
        let c = pochette(&[0xffc0_2020; 64]).unwrap();
        assert!(c.r > c.v && c.r > c.b, "{c:?}");
        assert_eq!(pochette(&[0xff80_8080; 64]), None);
        assert_eq!(pochette(&[]), None);
    }

    #[test]
    fn teintee_reste_lisible() {
        for (nom, c) in [
            ("fond", 0x2030a0),
            ("arcade", 0xff5a68),
            ("modele", 0x101010),
        ] {
            let p = palette(nom).teintee(Couleur::hex(c));
            assert!(p.accent.contraste(p.encre) >= 3.5, "{nom}");
            assert!(p.creme.contraste(p.encre) >= 10.0, "{nom}");
        }
        assert_eq!(Couleur::hex(0xff8000).hexa(), "#ff8000");
    }

    #[test]
    fn trois_palettes_distinctes() {
        let accents = ["fond", "arcade\r\n", "modele"].map(|n| palette(n).accent);
        assert_ne!(accents[0], accents[1]);
        assert_ne!(accents[1], accents[2]);
        assert_eq!(palette("inconnue"), palette("fond"));
    }
}
