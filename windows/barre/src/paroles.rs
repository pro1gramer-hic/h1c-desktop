pub type Ligne = (f64, String);

fn instant(t: &str) -> Option<f64> {
    let (m, s) = t.split_once(':')?;
    let (m, s): (u32, f64) = (m.parse().ok()?, s.replace(':', ".").parse().ok()?);
    Some(f64::from(m) * 60.0 + s)
}

pub fn lire(lrc: &str) -> Vec<Ligne> {
    let mut lignes = Vec::new();
    for l in lrc.lines() {
        let (mut reste, mut temps) = (l.trim(), Vec::new());
        while let Some((t, suite)) = reste.strip_prefix('[').and_then(|r| r.split_once(']')) {
            let Some(t) = instant(t) else { break };
            temps.push(t);
            reste = suite.trim();
        }
        lignes.extend(temps.into_iter().map(|t| (t, reste.to_string())));
    }
    lignes.sort_by(|a, b| a.0.total_cmp(&b.0));
    lignes
}

pub fn ligne_a(lignes: &[Ligne], t: f64) -> Option<usize> {
    lignes.partition_point(|l| l.0 <= t).checked_sub(1)
}

const BRUITS: [&str; 12] = [
    "official",
    "officiel",
    "video",
    "vidéo",
    "audio",
    "lyric",
    "lyrics",
    "paroles",
    "visualizer",
    "remaster",
    "remastered",
    "feat",
];

fn est_bruit(t: &str) -> bool {
    let t = t.to_lowercase();
    t.split(|c: char| !c.is_alphanumeric())
        .any(|m| BRUITS.contains(&m) || m == "ft" || m == "clip")
}

fn sans_bruit(titre: &str) -> String {
    let mut t = titre.to_string();
    for (o, f) in [('(', ')'), ('[', ']')] {
        let mut depart = 0;
        while let Some(i) = t[depart..].find(o).map(|i| i + depart) {
            let Some(j) = t[i..].find(f).map(|j| j + i) else {
                break;
            };
            if est_bruit(&t[i..j]) {
                t.replace_range(i..=j, "");
            } else {
                depart = j;
            }
        }
    }
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn nettoyer(titre: &str, artiste: &str) -> (String, String) {
    let artiste = artiste
        .trim_end_matches(" - Topic")
        .trim_end_matches("VEVO")
        .trim();
    let titre = sans_bruit(titre);
    match titre.split_once(" - ") {
        Some((_, fin)) if est_bruit(fin) => {
            let debut = titre.split(" - ").next().unwrap_or_default();
            (debut.trim().to_string(), artiste.to_string())
        }
        Some((a, t)) if !artiste.is_empty() => {
            if t.trim().eq_ignore_ascii_case(artiste) {
                (a.trim().to_string(), artiste.to_string())
            } else {
                (t.trim().to_string(), a.trim().to_string())
            }
        }
        _ => (titre, artiste.to_string()),
    }
}

pub fn encoder(t: &str) -> String {
    t.bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lignes_dans_l_ordre() {
        let l = lire("[ar:Quelqu'un]\n[00:12.50]Deux\n[00:01.00][01:00.00] Un\nsans temps");
        assert_eq!(
            l,
            vec![
                (1.0, "Un".into()),
                (12.5, "Deux".into()),
                (60.0, "Un".into())
            ]
        );
    }

    #[test]
    fn ligne_du_moment() {
        let l = lire("[00:10.00]a\n[00:20.00]b");
        assert_eq!(
            [5.0, 10.0, 19.9, 500.0].map(|t| ligne_a(&l, t)),
            [None, Some(0), Some(0), Some(1)]
        );
        assert_eq!(ligne_a(&[], 3.0), None);
    }

    #[test]
    fn titres_propres() {
        let n = |t, a| nettoyer(t, a);
        assert_eq!(
            n("Artiste - Chanson (Official Video)", "ArtisteVEVO"),
            ("Chanson".into(), "Artiste".into())
        );
        assert_eq!(
            n("Chanson - Remastered 2011", "Groupe"),
            ("Chanson".into(), "Groupe".into())
        );
        assert_eq!(
            n("Chanson (Partie 2) [Lyrics]", "Groupe - Topic"),
            ("Chanson (Partie 2)".into(), "Groupe".into())
        );
        assert_eq!(n("Simple", "Groupe"), ("Simple".into(), "Groupe".into()));
        assert_eq!(n("Cassé (oui", "Groupe").0, "Cassé (oui");
    }

    #[test]
    fn adresse() {
        assert_eq!(encoder("l'été & 2"), "l%27%C3%A9t%C3%A9%20%26%202");
    }
}
