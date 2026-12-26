#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trait {
    Aller(f32, f32),
    Ligne(f32, f32),
    Courbe([f32; 6]),
    Arc {
        rx: f32,
        ry: f32,
        grand: bool,
        horaire: bool,
        x: f32,
        y: f32,
    },
    Fermer,
}

struct Lecteur<'a> {
    s: &'a [u8],
    i: usize,
}

impl Lecteur<'_> {
    fn sauter(&mut self) {
        while self
            .s
            .get(self.i)
            .is_some_and(|c| matches!(c, b' ' | b',' | b'\n'))
        {
            self.i += 1;
        }
    }

    fn commande(&mut self) -> Option<u8> {
        self.sauter();
        let c = *self.s.get(self.i)?;
        c.is_ascii_alphabetic().then(|| {
            self.i += 1;
            c
        })
    }

    fn nombre(&mut self) -> Option<f32> {
        self.sauter();
        let debut = self.i;
        let mut point = false;
        while let Some(&c) = self.s.get(self.i) {
            match c {
                b'-' | b'+' if self.i == debut => {}
                b'.' if !point => point = true,
                b'0'..=b'9' => {}
                _ => break,
            }
            self.i += 1;
        }
        std::str::from_utf8(&self.s[debut..self.i])
            .ok()?
            .parse()
            .ok()
    }

    fn drapeau(&mut self) -> Option<bool> {
        self.sauter();
        let c = *self.s.get(self.i)?;
        self.i += 1;
        Some(c == b'1')
    }
}

pub fn lire(chemin: &str) -> Option<Vec<Trait>> {
    let mut l = Lecteur {
        s: chemin.as_bytes(),
        i: 0,
    };
    let (mut x, mut y, mut dx, mut dy) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let mut courante = 0u8;
    let mut sortie = Vec::new();
    loop {
        l.sauter();
        if l.i >= l.s.len() {
            return Some(sortie);
        }
        courante = match l.commande() {
            Some(c) => c,
            None if courante == b'M' => b'L',
            None if courante == b'm' => b'l',
            None if courante == 0 || courante.eq_ignore_ascii_case(&b'z') => return None,
            None => courante,
        };
        let (ox, oy) = if courante.is_ascii_lowercase() {
            (x, y)
        } else {
            (0.0, 0.0)
        };
        match courante.to_ascii_uppercase() {
            b'M' => {
                (x, y) = (ox + l.nombre()?, oy + l.nombre()?);
                (dx, dy) = (x, y);
                sortie.push(Trait::Aller(x, y));
            }
            b'L' => {
                (x, y) = (ox + l.nombre()?, oy + l.nombre()?);
                sortie.push(Trait::Ligne(x, y));
            }
            b'H' => {
                x = ox + l.nombre()?;
                sortie.push(Trait::Ligne(x, y));
            }
            b'V' => {
                y = oy + l.nombre()?;
                sortie.push(Trait::Ligne(x, y));
            }
            b'C' => {
                let mut p = [0.0; 6];
                for (i, v) in p.iter_mut().enumerate() {
                    *v = l.nombre()? + if i % 2 == 0 { ox } else { oy };
                }
                (x, y) = (p[4], p[5]);
                sortie.push(Trait::Courbe(p));
            }
            b'A' => {
                let (rx, ry) = (l.nombre()?, l.nombre()?);
                l.nombre()?;
                let (grand, horaire) = (l.drapeau()?, l.drapeau()?);
                (x, y) = (ox + l.nombre()?, oy + l.nombre()?);
                sortie.push(Trait::Arc {
                    rx,
                    ry,
                    grand,
                    horaire,
                    x,
                    y,
                });
            }
            b'Z' => {
                (x, y) = (dx, dy);
                sortie.push(Trait::Fermer);
            }
            _ => return None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relatif_et_enchaine() {
        assert_eq!(
            lire("m14.5 5-7 7 7 7"),
            Some(vec![
                Trait::Aller(14.5, 5.0),
                Trait::Ligne(7.5, 12.0),
                Trait::Ligne(14.5, 19.0)
            ])
        );
    }

    #[test]
    fn fermeture_puis_nouveau_trace() {
        let t = lire("M11 5 6 9H3v6zM15 9l1 1").unwrap();
        assert_eq!(t[2], Trait::Ligne(3.0, 9.0));
        assert_eq!(t[3], Trait::Ligne(3.0, 15.0));
        assert_eq!(t[4], Trait::Fermer);
        assert_eq!(t[6], Trait::Ligne(16.0, 10.0));
    }

    #[test]
    fn arc() {
        assert_eq!(
            lire("M15.5 9a4 4 0 0 1 0 6").unwrap()[1],
            Trait::Arc {
                rx: 4.0,
                ry: 4.0,
                grand: false,
                horaire: true,
                x: 15.5,
                y: 15.0
            }
        );
    }

    #[test]
    fn illisible() {
        assert_eq!(lire("5 5"), None);
        assert_eq!(lire("M5"), None);
        assert_eq!(lire("Q1 1 2 2"), None);
    }
}
