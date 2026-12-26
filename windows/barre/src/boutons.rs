use std::collections::HashMap;

pub type Point = (i32, i32);

struct Tache {
    x: (i32, i32),
    y: (i32, i32),
}

impl Tache {
    fn large(&self) -> i32 {
        self.x.1 - self.x.0 + 1
    }

    fn haute(&self) -> i32 {
        self.y.1 - self.y.0 + 1
    }

    fn milieu(&self) -> Point {
        ((self.x.0 + self.x.1) / 2, (self.y.0 + self.y.1) / 2)
    }
}

fn loin(a: u32, b: u32) -> bool {
    [0, 8, 16].iter().any(|d| {
        let c = |v: u32| (v >> d & 0xff) as i32;
        (c(a) - c(b)).abs() > 48
    })
}

fn taches(pixels: &[u32], large: i32, fond: u32) -> Vec<Tache> {
    let mut marque: Vec<bool> = pixels.iter().map(|&p| loin(p, fond)).collect();
    let haut = pixels.len() as i32 / large;
    let mut l = Vec::new();
    for depart in 0..marque.len() {
        if !std::mem::take(&mut marque[depart]) {
            continue;
        }
        let (x, y) = (depart as i32 % large, depart as i32 / large);
        let mut t = Tache {
            x: (x, x),
            y: (y, y),
        };
        let mut pile = vec![(x, y)];
        while let Some((x, y)) = pile.pop() {
            t.x = (t.x.0.min(x), t.x.1.max(x));
            t.y = (t.y.0.min(y), t.y.1.max(y));
            for v in (y - 2).max(0)..=(y + 2).min(haut - 1) {
                for u in (x - 2).max(0)..=(x + 2).min(large - 1) {
                    if std::mem::take(&mut marque[(v * large + u) as usize]) {
                        pile.push((u, v));
                    }
                }
            }
        }
        l.push(t);
    }
    l
}

fn trio(l: &[Tache], large: i32) -> Option<[Point; 3]> {
    let carre = |t: &&Tache| (7..=17).contains(&t.large()) && (7..=17).contains(&t.haute());
    let trait_ = |t: &&Tache| (7..=17).contains(&t.large()) && t.haute() <= 3;
    for croix in l.iter().filter(carre) {
        let c = croix.milieu();
        if !(8..=40).contains(&(large - c.0)) {
            continue;
        }
        for boite in l.iter().filter(carre) {
            let b = boite.milieu();
            let pas = c.0 - b.0;
            if !(22..=56).contains(&pas) || (c.1 - b.1).abs() > 3 {
                continue;
            }
            for t in l.iter().filter(trait_) {
                let a = t.milieu();
                if (b.0 - a.0 - pas).abs() <= 3 && (c.1 - a.1).abs() <= 6 {
                    return Some([(a.0, c.1), (b.0, c.1), c]);
                }
            }
        }
    }
    None
}

pub fn trouver(pixels: &[u32], large: i32) -> Option<[Point; 3]> {
    let mut compte = HashMap::new();
    for p in pixels {
        *compte.entry(p & 0x00ff_ffff).or_insert(0u32) += 1;
    }
    let mut fonds: Vec<_> = compte.into_iter().collect();
    fonds.sort_by_key(|f| std::cmp::Reverse(f.1));
    fonds
        .iter()
        .take(3)
        .find_map(|f| trio(&taches(pixels, large, f.0), large))
}

#[cfg(test)]
mod tests {
    use super::*;

    const L: i32 = 160;

    fn image(fond: u32, encre: u32, dessous: u32) -> Vec<u32> {
        let mut p = vec![dessous; (L * 64) as usize];
        p[..(L * 30) as usize].fill(fond);
        for i in 0..10 {
            for (x, y) in [
                (41 + i, 15),
                (87 + i, 10),
                (87 + i, 19),
                (87, 10 + i),
                (96, 10 + i),
                (133 + i, 10 + i),
                (142 - i, 10 + i),
            ] {
                p[(y * L + x) as usize] = encre;
            }
        }
        p
    }

    #[test]
    fn repere_les_trois_boutons() {
        for (fond, encre, dessous) in [
            (0x202020, 0xffffff, 0x0a0b10),
            (0xf3f3f3, 0x101010, 0xffffff),
        ] {
            let r = trouver(&image(fond, encre, dessous), L);
            assert_eq!(r, Some([(45, 14), (91, 14), (137, 14)]));
        }
    }

    #[test]
    fn sans_croix_on_ne_touche_a_rien() {
        let mut p = image(0x202020, 0xffffff, 0x0a0b10);
        for y in 0..30 {
            let y = (y * L) as usize;
            p[y + 125..y + 160].fill(0x202020);
        }
        assert_eq!(trouver(&p, L), None);
        assert_eq!(trouver(&vec![0; (L * 64) as usize], L), None);
    }

    #[test]
    fn trois_icones_ordinaires_ne_trompent_pas() {
        let mut p = image(0x202020, 0xffffff, 0x0a0b10);
        for y in 10..20 {
            p[(y * L + 45) as usize] = 0xffffff;
        }
        assert_eq!(trouver(&p, L), None);
    }
}
