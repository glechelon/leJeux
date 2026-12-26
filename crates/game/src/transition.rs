const DUREE_FONDU: f32 = 0.8;
const DUREE_NOIR: f32 = 0.2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Etape {
    Terminee,
    FonduSortie,
    Noir,
    FonduEntree,
}

pub struct Transition {
    etape: Etape,
    temps: f32,
}

impl Transition {
    pub fn nouvelle() -> Self {
        Self {
            etape: Etape::Terminee,
            temps: 0.0,
        }
    }

    pub fn demarrer(&mut self) {
        if !self.active() {
            self.etape = Etape::FonduSortie;
            self.temps = 0.0;
        }
    }

    pub fn active(&self) -> bool {
        self.etape != Etape::Terminee
    }

    pub fn opacite(&self) -> f32 {
        match self.etape {
            Etape::Terminee => 0.0,
            Etape::FonduSortie => (self.temps / DUREE_FONDU).clamp(0.0, 1.0),
            Etape::Noir => 1.0,
            Etape::FonduEntree => (1.0 - self.temps / DUREE_FONDU).clamp(0.0, 1.0),
        }
    }

    /// Renvoie true une fois, lorsque le changement de scène doit avoir lieu.
    pub fn mettre_a_jour(&mut self, dt: f32) -> bool {
        self.temps += dt.max(0.0);
        match self.etape {
            Etape::Terminee => false,
            Etape::FonduSortie if self.temps >= DUREE_FONDU => {
                self.etape = Etape::Noir;
                self.temps = 0.0;
                true
            }
            Etape::FonduSortie => false,
            Etape::Noir if self.temps >= DUREE_NOIR => {
                self.etape = Etape::FonduEntree;
                self.temps = 0.0;
                false
            }
            Etape::Noir => false,
            Etape::FonduEntree if self.temps >= DUREE_FONDU => {
                self.etape = Etape::Terminee;
                self.temps = 0.0;
                false
            }
            Etape::FonduEntree => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_fondu_passe_par_le_noir_puis_revient() {
        let mut transition = Transition::nouvelle();
        assert!(!transition.active());
        assert_eq!(transition.opacite(), 0.0);

        transition.demarrer();
        assert!(!transition.mettre_a_jour(DUREE_FONDU / 2.0));
        assert!((transition.opacite() - 0.5).abs() < 1e-6);

        assert!(transition.mettre_a_jour(DUREE_FONDU / 2.0));
        assert_eq!(transition.opacite(), 1.0);
        assert!(!transition.mettre_a_jour(0.0));

        transition.mettre_a_jour(DUREE_NOIR);
        assert!((transition.opacite() - 1.0).abs() < 1e-6);
        transition.mettre_a_jour(DUREE_FONDU / 2.0);
        assert!((transition.opacite() - 0.5).abs() < 1e-6);
        transition.mettre_a_jour(DUREE_FONDU / 2.0);
        assert!(!transition.active());
        assert_eq!(transition.opacite(), 0.0);
    }

    #[test]
    fn le_declenchement_ne_redemarre_pas_un_fondu_en_cours() {
        let mut transition = Transition::nouvelle();
        transition.demarrer();
        transition.mettre_a_jour(DUREE_FONDU / 2.0);
        transition.demarrer();
        assert!((transition.opacite() - 0.5).abs() < 1e-6);
    }
}
