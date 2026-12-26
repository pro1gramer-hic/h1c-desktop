#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cadre {
    pub x: f32,
    pub y: f32,
    pub l: f32,
    pub h: f32,
}

pub fn loger(source: (f32, f32), place: Cadre) -> Cadre {
    let (l, h) = (source.0.max(1.0), source.1.max(1.0));
    let k = (place.l / l).min(place.h / h).min(1.0);
    let (l, h) = (l * k, h * k);
    Cadre {
        x: place.x + (place.l - l) / 2.0,
        y: place.y + (place.h - h) / 2.0,
        l,
        h,
    }
}

pub fn colonnes(n: usize, large: usize, haut: usize) -> usize {
    let mut c = n.clamp(1, large);
    if n > large {
        c = (2..=haut)
            .map(|r| n.div_ceil(r))
            .find(|&c| c <= large)
            .unwrap_or(large);
    }
    c
}

pub fn bureau(fenetre: Cadre, zone: Cadre, ici: i32, marge: f32) -> Option<(i32, Cadre)> {
    let (px, py) = (zone.l + marge, zone.h + marge);
    let milieu = (fenetre.x + fenetre.l / 2.0, fenetre.y + fenetre.h / 2.0);
    let dc = ((milieu.0 - zone.x + marge / 2.0) / px).floor();
    let dl = ((milieu.1 - zone.y + marge / 2.0) / py).floor();
    let (c, l) = ((ici - 1) % 3 + dc as i32, (ici - 1) / 3 + dl as i32);
    if !(0..3).contains(&c) || !(0..3).contains(&l) {
        return None;
    }
    let dedans = Cadre {
        x: (fenetre.x - zone.x - dc * px) / zone.l,
        y: (fenetre.y - zone.y - dl * py) / zone.h,
        l: fenetre.l / zone.l,
        h: fenetre.h / zone.h,
    };
    Some((l * 3 + c + 1, rogner(dedans)))
}

fn rogner(c: Cadre) -> Cadre {
    let (x, y) = (c.x.clamp(0.0, 1.0), c.y.clamp(0.0, 1.0));
    Cadre {
        x,
        y,
        l: (c.x + c.l).clamp(0.0, 1.0) - x,
        h: (c.y + c.h).clamp(0.0, 1.0) - y,
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    fn c(x: f32, y: f32, l: f32, h: f32) -> Cadre {
        Cadre { x, y, l, h }
    }

    #[test]
    fn garde_les_proportions() {
        assert_eq!(
            loger((400.0, 200.0), c(0.0, 0.0, 200.0, 200.0)),
            c(0.0, 50.0, 200.0, 100.0)
        );
        assert_eq!(
            loger((50.0, 50.0), c(0.0, 0.0, 100.0, 100.0)),
            c(25.0, 25.0, 50.0, 50.0)
        );
    }

    #[test]
    fn range_en_lignes_egales() {
        assert_eq!(colonnes(4, 5, 3), 4);
        assert_eq!(colonnes(6, 5, 3), 3);
        assert_eq!(colonnes(11, 5, 3), 4);
        assert_eq!(colonnes(40, 5, 3), 5);
    }

    #[test]
    fn retrouve_le_bureau() {
        let zone = c(0.0, 20.0, 1000.0, 700.0);
        let (n, d) = bureau(c(0.0, 20.0, 1000.0, 700.0), zone, 5, 40.0).unwrap();
        assert_eq!((n, d), (5, c(0.0, 0.0, 1.0, 1.0)));
        let (n, d) = bureau(c(1140.0, 90.0, 500.0, 350.0), zone, 5, 40.0).unwrap();
        assert_eq!(n, 6);
        assert!((d.x - 0.1).abs() < 1e-5 && (d.y - 0.1).abs() < 1e-5);
        let (n, _) = bureau(c(-1040.0, -720.0, 900.0, 600.0), zone, 5, 40.0).unwrap();
        assert_eq!(n, 1);
        assert_eq!(bureau(c(3000.0, 20.0, 100.0, 100.0), zone, 5, 40.0), None);
    }
}
