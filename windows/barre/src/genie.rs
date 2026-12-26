#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cadre {
    pub x: f32,
    pub y: f32,
    pub l: f32,
    pub h: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bande {
    pub source: (f32, f32),
    pub x: f32,
    pub y: f32,
    pub l: f32,
    pub h: f32,
}

const PINCEMENT: f32 = 0.42;
const GLISSE: f32 = 0.22;

pub fn doux(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn sortie(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

fn entre(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn melange(a: Cadre, b: Cadre, t: f32) -> Cadre {
    Cadre {
        x: entre(a.x, b.x, t),
        y: entre(a.y, b.y, t),
        l: entre(a.l, b.l, t),
        h: entre(a.h, b.h, t),
    }
}

pub fn retrait(a: Cadre, k: f32) -> Cadre {
    Cadre {
        x: a.x + a.l * (1.0 - k) / 2.0,
        y: a.y + a.h * (1.0 - k) / 2.0,
        l: a.l * k,
        h: a.h * k,
    }
}

pub fn aspirer(f: Cadre, but: Cadre, t: f32, pas: f32) -> Vec<Bande> {
    let pince = doux(t / PINCEMENT);
    let glisse = doux((t - GLISSE) / (1.0 - GLISSE)).powf(1.4);
    let fond = but.y.max(f.y + 1.0);
    let course = fond - f.y;
    let haut = f.y + course * glisse;
    let hauteur = entre(f.h, course, pince);
    let bord = |a: f32, b: f32, y: f32| entre(a, b, pince * doux((y - f.y) / course));
    let n = (f.h / pas).ceil().max(1.0) as usize;
    (0..n)
        .map_while(|i| {
            let (v0, v1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            let (y0, y1) = (haut + hauteur * v0, haut + hauteur * v1);
            if t > 0.0 && y0 >= fond.max(entre(f.y + f.h, fond, pince)) {
                return None;
            }
            let y = (y0 + y1) / 2.0;
            let g = bord(f.x, but.x, y);
            let d = bord(f.x + f.l, but.x + but.l, y);
            Some(Bande {
                source: (f.h * v0, f.h * v1),
                x: g,
                y: y0,
                l: d - g,
                h: y1 - y0,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const F: Cadre = Cadre {
        x: 300.0,
        y: 100.0,
        l: 700.0,
        h: 400.0,
    };
    const BUT: Cadre = Cadre {
        x: 640.0,
        y: 740.0,
        l: 40.0,
        h: 40.0,
    };

    #[test]
    fn part_de_la_fenetre_telle_quelle() {
        let l = aspirer(F, BUT, 0.0, 4.0);
        assert_eq!(l.len(), 100);
        assert!(l.iter().all(|b| b.x == 300.0 && b.l == 700.0));
        assert!((l[0].y - 100.0).abs() < 0.01);
        assert!((l[99].y + l[99].h - 500.0).abs() < 0.01);
    }

    #[test]
    fn finit_dans_licone() {
        assert!(aspirer(F, BUT, 1.0, 4.0).is_empty());
        let l = aspirer(F, BUT, 0.97, 4.0);
        assert!(l.iter().all(|b| b.y > 600.0 && b.l < 200.0));
    }

    #[test]
    fn les_bandes_se_touchent_et_restent_dans_lentonnoir() {
        for i in 0..100 {
            let l = aspirer(F, BUT, i as f32 / 100.0, 4.0);
            for (a, b) in l.iter().zip(l.iter().skip(1)) {
                assert!((a.y + a.h - b.y).abs() < 0.01);
                assert!(b.l <= a.l + 0.01);
            }
            assert!(l.iter().all(|b| b.x >= 299.9 && b.x + b.l <= 1000.1));
        }
    }

    #[test]
    fn marche_pour_une_fenetre_agrandie() {
        let f = Cadre {
            x: 0.0,
            y: 22.0,
            l: 1366.0,
            h: 746.0,
        };
        for i in 0..100 {
            let l = aspirer(f, BUT, i as f32 / 100.0, 4.0);
            assert!(l.iter().all(|b| b.h > 0.0 && b.l > 0.0 && b.y < 768.0));
        }
        assert!(aspirer(f, BUT, 1.0, 4.0).is_empty());
    }

    #[test]
    fn melange_et_retrait() {
        assert_eq!(melange(F, BUT, 0.0), F);
        assert_eq!(melange(F, BUT, 1.0), BUT);
        let r = retrait(F, 0.5);
        assert_eq!((r.x, r.y, r.l, r.h), (475.0, 200.0, 350.0, 200.0));
    }
}
