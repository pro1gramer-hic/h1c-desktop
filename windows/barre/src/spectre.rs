use std::f32::consts::{PI, TAU};

pub const TAILLE: usize = 1024;
pub const BANDES: usize = 14;
const GRAVE: f32 = 55.0;
const AIGU: f32 = 11_000.0;
const PLANCHER: f32 = -62.0;
const PLAFOND: f32 = -14.0;
const MONTEE: f32 = 26.0;
const CHUTE: f32 = 7.0;

fn transformer(re: &mut [f32; TAILLE], im: &mut [f32; TAILLE]) {
    let bits = TAILLE.trailing_zeros();
    for i in 0..TAILLE {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut pas = 2;
    while pas <= TAILLE {
        let demi = pas / 2;
        for debut in (0..TAILLE).step_by(pas) {
            for k in 0..demi {
                let (s, c) = (-PI * k as f32 / demi as f32).sin_cos();
                let (a, b) = (debut + k, debut + k + demi);
                let (x, y) = (re[b] * c - im[b] * s, re[b] * s + im[b] * c);
                (re[b], im[b]) = (re[a] - x, im[a] - y);
                (re[a], im[a]) = (re[a] + x, im[a] + y);
            }
        }
        pas *= 2;
    }
}

pub fn analyser(onde: &[f32; TAILLE], hz: f32) -> [f32; BANDES] {
    let mut re = *onde;
    let mut im = [0.0; TAILLE];
    for (i, v) in re.iter_mut().enumerate() {
        *v *= 0.5 - 0.5 * (TAU * i as f32 / TAILLE as f32).cos();
    }
    transformer(&mut re, &mut im);
    let raison = AIGU / GRAVE;
    let case = |f: f32| (f * TAILLE as f32 / hz) as usize;
    std::array::from_fn(|b| {
        let bord = |n: usize| case(GRAVE * raison.powf(n as f32 / BANDES as f32));
        let debut = bord(b).clamp(1, TAILLE / 2 - 1);
        let fin = bord(b + 1).clamp(debut + 1, TAILLE / 2);
        let fort = (debut..fin).map(|i| re[i].hypot(im[i])).fold(0.0, f32::max);
        let db = 20.0 * (fort * 4.0 / TAILLE as f32).max(1e-6).log10() + b as f32 * 1.2;
        ((db - PLANCHER) / (PLAFOND - PLANCHER)).clamp(0.0, 1.0)
    })
}

pub fn lisser(avant: &mut [f32; BANDES], but: &[f32; BANDES], dt: f32) {
    for (a, b) in avant.iter_mut().zip(but) {
        let vite = if b > a { MONTEE } else { CHUTE };
        *a += (b - *a) * (1.0 - (-dt * vite).exp());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(f: f32) -> [f32; TAILLE] {
        std::array::from_fn(|i| (TAU * f * i as f32 / 48_000.0).sin() * 0.4)
    }

    fn sommet(l: &[f32; BANDES]) -> usize {
        (0..BANDES).max_by(|&a, &b| l[a].total_cmp(&l[b])).unwrap()
    }

    #[test]
    fn le_silence_est_plat() {
        assert_eq!(analyser(&[0.0; TAILLE], 48_000.0), [0.0; BANDES]);
    }

    #[test]
    fn grave_a_gauche_aigu_a_droite() {
        let [a, b, c] = [110.0, 1_000.0, 8_000.0].map(|f| sommet(&analyser(&note(f), 48_000.0)));
        assert!(a < b && b < c, "{a} {b} {c}");
        assert!(analyser(&note(1_000.0), 48_000.0)[b] > 0.8);
    }

    #[test]
    fn monte_vite_et_descend_doucement() {
        let mut l = [0.0; BANDES];
        lisser(&mut l, &[1.0; BANDES], 0.033);
        let monte = l[0];
        assert!(monte > 0.5);
        l = [1.0; BANDES];
        lisser(&mut l, &[0.0; BANDES], 0.033);
        assert!(1.0 - l[0] < monte / 2.0);
    }
}
