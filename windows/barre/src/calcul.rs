struct Lecteur<'a> {
    reste: &'a [char],
}

impl Lecteur<'_> {
    fn prendre(&mut self, c: char) -> bool {
        let oui = self.reste.first() == Some(&c);
        if oui {
            self.reste = &self.reste[1..];
        }
        oui
    }

    fn somme(&mut self) -> Option<f64> {
        let mut v = self.produit()?;
        loop {
            if self.prendre('+') {
                v += self.produit()?;
            } else if self.prendre('-') {
                v -= self.produit()?;
            } else {
                return Some(v);
            }
        }
    }

    fn produit(&mut self) -> Option<f64> {
        let mut v = self.signe()?;
        loop {
            if self.prendre('*') {
                v *= self.signe()?;
            } else if self.prendre('/') {
                v /= self.signe()?;
            } else {
                return Some(v);
            }
        }
    }

    fn signe(&mut self) -> Option<f64> {
        if self.prendre('-') {
            return Some(-self.signe()?);
        }
        let base = self.atome()?;
        if self.prendre('^') {
            return Some(base.powf(self.signe()?));
        }
        Some(base)
    }

    fn mot(&mut self, garder: fn(&char) -> bool) -> String {
        let n = self.reste.iter().take_while(|c| garder(c)).count();
        let (mot, reste) = self.reste.split_at(n);
        self.reste = reste;
        mot.iter().collect()
    }

    fn atome(&mut self) -> Option<f64> {
        let v = if self.prendre('(') {
            let v = self.somme()?;
            self.prendre(')').then_some(v)?
        } else if self.reste.first()?.is_ascii_digit() {
            self.mot(|c| c.is_ascii_digit() || *c == '.').parse().ok()?
        } else {
            let nom = self.mot(|c| c.is_ascii_alphabetic());
            if nom == "pi" {
                std::f64::consts::PI
            } else {
                let f: fn(f64) -> f64 = match nom.as_str() {
                    "sqrt" | "racine" => f64::sqrt,
                    "sin" => f64::sin,
                    "cos" => f64::cos,
                    "tan" => f64::tan,
                    "log" => f64::log10,
                    "ln" => f64::ln,
                    "abs" => f64::abs,
                    "round" => f64::round,
                    "floor" => f64::floor,
                    "ceil" => f64::ceil,
                    _ => return None,
                };
                self.prendre('(').then_some(())?;
                let v = self.somme()?;
                self.prendre(')').then_some(f(v))?
            }
        };
        Some(if self.prendre('%') { v / 100.0 } else { v })
    }
}

pub fn calculer(t: &str) -> Option<String> {
    let signes: Vec<char> = t
        .trim_start_matches('=')
        .to_lowercase()
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| match c {
            '×' => '*',
            '÷' | ':' => '/',
            ',' => '.',
            c => c,
        })
        .collect();
    if signes.len() > 200 {
        return None;
    }
    let mut l = Lecteur { reste: &signes };
    let v = l.somme()?;
    (l.reste.is_empty() && v.is_finite()).then(|| ecrire(v))
}

fn ecrire(v: f64) -> String {
    let t = format!("{v:.10}");
    let t = t.trim_end_matches('0').trim_end_matches('.');
    if t == "-0" { "0" } else { t }.replace('.', ",")
}

pub fn ressemble(t: &str) -> bool {
    t.starts_with('=')
        || (t.chars().any(|c| c.is_ascii_digit()) && t.chars().any(|c| "+-*/×÷^%(".contains(c)))
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn calcule() {
        for (t, r) in [
            ("7 × 8", "56"),
            ("2+3*4", "14"),
            ("(2+3)*4", "20"),
            ("10-4-3", "3"),
            ("2^3^2", "512"),
            ("-2^2", "-4"),
            ("0,1+0,2", "0,3"),
            ("=sqrt(16)/2", "2"),
            ("200*15%", "30"),
            ("round(pi*100)", "314"),
        ] {
            assert_eq!(calculer(t).as_deref(), Some(r), "{t}");
        }
    }

    #[test]
    fn refuse() {
        for t in ["", "1/0", "2+", "(2", "2)", "exec(1)", "1.2.3", "sqrt(-1)"] {
            assert_eq!(calculer(t), None, "{t}");
        }
        assert!(ressemble("7*8") && ressemble("=pi"));
        assert!(!ressemble("firefox") && !ressemble("7zip"));
    }
}
