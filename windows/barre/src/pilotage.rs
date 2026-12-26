use crate::chercher::{note, plat};

pub fn niveau(t: &str, actuel: i32) -> Option<u8> {
    let t = t.trim_end_matches('%');
    let n = match t {
        "+" => actuel + 10,
        "-" => actuel - 10,
        _ => {
            let v: i32 = t.parse().ok().filter(|v| (-100..=100).contains(v))?;
            if t.starts_with(['+', '-']) {
                actuel + v
            } else {
                v
            }
        }
    };
    Some(n.clamp(0, 100) as u8)
}

pub fn viser(noms: &[String], cherche: &str) -> Vec<usize> {
    if cherche.is_empty() {
        return Vec::new();
    }
    if let Ok(n) = cherche.parse::<usize>() {
        return (1..=noms.len())
            .contains(&n)
            .then(|| n - 1)
            .into_iter()
            .collect();
    }
    let valeur = |n: &String| {
        if plat(n) == plat(cherche) {
            1000
        } else {
            note(n, cherche)
        }
    };
    let notes: Vec<u32> = noms.iter().map(valeur).collect();
    let haut = notes.iter().copied().max().unwrap_or(0);
    let garde = |(i, n): (usize, &u32)| (*n == haut && haut > 0).then_some(i);
    notes.iter().enumerate().filter_map(garde).collect()
}

const TOUCHES: [(&str, u16); 31] = [
    ("ctrl", 0x11),
    ("maj", 0x10),
    ("shift", 0x10),
    ("alt", 0x12),
    ("win", 0x5B),
    ("windows", 0x5B),
    ("entree", 0x0D),
    ("enter", 0x0D),
    ("echap", 0x1B),
    ("esc", 0x1B),
    ("tab", 0x09),
    ("espace", 0x20),
    ("retour", 0x08),
    ("suppr", 0x2E),
    ("inser", 0x2D),
    ("debut", 0x24),
    ("fin", 0x23),
    ("pageprec", 0x21),
    ("pagesuiv", 0x22),
    ("gauche", 0x25),
    ("haut", 0x26),
    ("droite", 0x27),
    ("bas", 0x28),
    ("impr", 0x2C),
    ("plus", 0xBB),
    ("moins", 0xBD),
    ("muet", 0xAD),
    ("f10", 0x79),
    ("f11", 0x7A),
    ("f12", 0x7B),
    ("menu", 0x5D),
];

pub fn touches(t: &str) -> Option<Vec<u16>> {
    let une = |m: &str| {
        let m = plat(m);
        let mut l = m.chars();
        match (l.next()?, l.next(), l.next()) {
            (c, None, _) if c.is_ascii_alphanumeric() => Some(c.to_ascii_uppercase() as u16),
            ('f', Some(n @ '1'..='9'), None) => Some(0x6F + n as u16 - '0' as u16),
            _ => TOUCHES.iter().find(|(n, _)| *n == m).map(|t| t.1),
        }
    };
    t.split('+').map(une).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regle_un_niveau() {
        assert_eq!(niveau("40", 10), Some(40));
        assert_eq!(niveau("40%", 10), Some(40));
        assert_eq!(niveau("+15", 10), Some(25));
        assert_eq!(niveau("-15", 10), Some(0));
        assert_eq!(niveau("+", 95), Some(100));
        assert_eq!(niveau("-", 50), Some(40));
        for t in ["", "fort", "400", "%"] {
            assert_eq!(niveau(t, 10), None, "{t}");
        }
    }

    #[test]
    fn vise_par_numero_ou_par_nom() {
        let l: Vec<String> = ["Terminal", "Firefox", "Firefox Nightly", "Éditeur"]
            .map(String::from)
            .into();
        assert_eq!(viser(&l, "2"), [1]);
        assert_eq!(viser(&l, "firefox"), [1]);
        assert_eq!(viser(&l, "fire"), [1, 2]);
        assert_eq!(viser(&l, "editeur"), [3]);
        assert!(viser(&l, "9").is_empty());
        assert!(viser(&l, "0").is_empty());
        assert!(viser(&l, "").is_empty());
        assert!(viser(&l, "word").is_empty());
    }

    #[test]
    fn lit_les_raccourcis() {
        assert_eq!(touches("ctrl+maj+t"), Some(vec![0x11, 0x10, 0x54]));
        assert_eq!(touches("Entrée"), Some(vec![0x0D]));
        assert_eq!(touches("alt+f4"), Some(vec![0x12, 0x73]));
        assert_eq!(touches("f11"), Some(vec![0x7A]));
        assert_eq!(touches("5"), Some(vec![0x35]));
        for t in ["", "ctrl+", "truc", "f0"] {
            assert_eq!(touches(t), None, "{t}");
        }
    }
}
