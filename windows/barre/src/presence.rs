pub const CASES: (usize, usize) = (32, 18);
const NUIT: u32 = 16;
const ECART: i32 = 14;
const PART: usize = 14;
const CALME: u32 = 15;
const REPRISE: u64 = 15;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vue {
    Quelquun,
    Personne,
    Aveugle,
}

pub fn parti(vue: Vue, telephone: Option<bool>) -> bool {
    match vue {
        Vue::Quelquun => false,
        Vue::Personne => true,
        Vue::Aveugle => telephone == Some(false),
    }
}

pub fn faut_il_regarder(repos: u32, depuis: Option<u64>) -> bool {
    repos >= CALME && depuis.is_none_or(|d| d >= REPRISE)
}

pub fn grille(gris: &[u8], pas: usize, large: usize, haut: usize) -> Option<Vec<u8>> {
    let (cl, ch) = (large / CASES.0, haut / CASES.1);
    if cl == 0 || ch == 0 || gris.len() < pas * haut || pas < large {
        return None;
    }
    let mut g = Vec::with_capacity(CASES.0 * CASES.1);
    for y in 0..CASES.1 {
        for x in 0..CASES.0 {
            let somme: u32 = (0..ch)
                .flat_map(|j| {
                    let d = (y * ch + j) * pas + x * cl;
                    &gris[d..d + cl]
                })
                .map(|&v| u32::from(v))
                .sum();
            g.push((somme / (cl * ch) as u32) as u8);
        }
    }
    Some(g)
}

fn moyenne(g: &[u8]) -> u32 {
    g.iter().map(|&v| u32::from(v)).sum::<u32>() / g.len().max(1) as u32
}

pub fn noir(g: &[u8]) -> bool {
    moyenne(g) < NUIT
}

pub fn bouge(a: &[u8], b: &[u8]) -> bool {
    let decale = moyenne(b) as i32 - moyenne(a) as i32;
    let n = a
        .iter()
        .zip(b)
        .filter(|&(&a, &b)| (i32::from(b) - i32::from(a) - decale).abs() > ECART)
        .count();
    n >= PART
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn le_telephone_ne_decide_que_si_la_camera_ne_voit_rien() {
        assert!(parti(Vue::Personne, None) && parti(Vue::Personne, Some(true)));
        assert!(!parti(Vue::Quelquun, Some(false)));
        assert!(parti(Vue::Aveugle, Some(false)));
        assert!(!parti(Vue::Aveugle, Some(true)) && !parti(Vue::Aveugle, None));
    }

    #[test]
    fn regarde_seulement_quand_le_pc_est_calme() {
        assert!(!faut_il_regarder(14, None));
        assert!(faut_il_regarder(15, None));
        assert!(!faut_il_regarder(500, Some(14)));
        assert!(faut_il_regarder(500, Some(15)));
    }

    #[test]
    fn reduit_une_image() {
        let (l, h, pas) = (64, 36, 70);
        let mut i = vec![0u8; pas * h];
        for y in 0..2 {
            i[y * pas] = 100;
            i[y * pas + 1] = 100;
        }
        let g = grille(&i, pas, l, h).unwrap();
        assert_eq!((g.len(), g[0], g[1]), (32 * 18, 100, 0));
        assert_eq!(grille(&i, pas, l, 400), None);
        assert_eq!(grille(&i, pas, 10, h), None);
    }

    #[test]
    fn voit_un_mouvement_mais_pas_un_changement_de_lumiere() {
        let a = vec![90u8; 576];
        let clair = vec![120u8; 576];
        assert!(!bouge(&a, &clair));
        let mut b = a.clone();
        b[100..130].fill(160);
        assert!(bouge(&a, &b));
        assert!(noir(&[5; 576]) && !noir(&a));
    }
}
