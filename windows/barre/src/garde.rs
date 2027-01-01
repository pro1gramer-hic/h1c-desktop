const REPIT: u64 = 120_000;

pub fn a_relancer(arret: bool, vivant: bool, marche: u64) -> bool {
    !arret && !vivant && marche >= REPIT
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relance_ce_qui_est_tombe() {
        assert!(a_relancer(false, false, 600_000));
    }

    #[test]
    fn laisse_ce_qui_tourne_ou_qu_on_a_eteint() {
        assert!(!a_relancer(false, true, 600_000));
        assert!(!a_relancer(true, false, 600_000));
    }

    #[test]
    fn attend_la_fin_du_demarrage_de_windows() {
        assert!(!a_relancer(false, false, 30_000));
    }
}
