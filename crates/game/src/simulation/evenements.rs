use std::collections::VecDeque;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EvenementJeu {
    QueteAcceptee(String),
    ObjetRamasse { quete: String, index: usize },
    TraceAnalysee { quete: String, trace: String },
    MessageAssistant(String),
    ConfirmationPoursuite { quete: String, trace: String },
    QueteTerminee(String),
    CaptureDemandee,
    FinDemandee,
}

#[derive(Default)]
pub struct FileEvenements {
    evenements: VecDeque<EvenementJeu>,
}

impl FileEvenements {
    pub fn pousser(&mut self, evenement: EvenementJeu) {
        self.evenements.push_back(evenement);
    }

    pub fn consommer(&mut self) -> Vec<EvenementJeu> {
        self.evenements.drain(..).collect()
    }

    pub fn est_vide(&self) -> bool {
        self.evenements.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_evenements_sont_consommes_dans_ordre() {
        let mut file = FileEvenements::default();
        file.pousser(EvenementJeu::QueteAcceptee("assistant".to_owned()));
        file.pousser(EvenementJeu::CaptureDemandee);

        assert_eq!(
            file.consommer(),
            vec![
                EvenementJeu::QueteAcceptee("assistant".to_owned()),
                EvenementJeu::CaptureDemandee,
            ]
        );
        assert!(file.est_vide());
    }
}
