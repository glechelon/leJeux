use engine::graphique::ContexteGraphique;

use crate::scene::Scene;
use crate::simulation::gestions::GestionnaireQuetes;
use crate::simulation::interlocuteurs::GestionnaireInterlocuteurs;
use crate::simulation::inventaire::GestionnaireInventaire;
use crate::simulation::schema::SceneDonnees;
use crate::simulation::Monde;

pub struct SessionPartie {
    pub(crate) monde: Monde,
    pub(crate) scene: Scene,
    pub(crate) donnees: SceneDonnees,
}

impl SessionPartie {
    pub fn nouvelle(donnees: SceneDonnees, contexte: &mut ContexteGraphique) -> Self {
        let gestionnaire_quetes = GestionnaireQuetes::charger().expect("chargement des quêtes");
        let gestionnaire_interlocuteurs =
            GestionnaireInterlocuteurs::charger().expect("chargement des interlocuteurs");
        Self::nouvelle_avec_gestionnaires(
            donnees,
            gestionnaire_quetes,
            GestionnaireInventaire::nouveau(),
            gestionnaire_interlocuteurs,
            contexte,
        )
    }

    pub fn nouvelle_avec_gestionnaire(
        donnees: SceneDonnees,
        gestionnaire_quetes: GestionnaireQuetes,
        contexte: &mut ContexteGraphique,
    ) -> Self {
        let gestionnaire_interlocuteurs =
            GestionnaireInterlocuteurs::embarquees().expect("interlocuteurs embarqués");
        Self::nouvelle_avec_gestionnaires(
            donnees,
            gestionnaire_quetes,
            GestionnaireInventaire::nouveau(),
            gestionnaire_interlocuteurs,
            contexte,
        )
    }

    pub fn nouvelle_avec_gestionnaires(
        donnees: SceneDonnees,
        gestionnaire_quetes: GestionnaireQuetes,
        gestionnaire_inventaire: GestionnaireInventaire,
        gestionnaire_interlocuteurs: GestionnaireInterlocuteurs,
        contexte: &mut ContexteGraphique,
    ) -> Self {
        let scene = construire_scene(&donnees, &gestionnaire_interlocuteurs, contexte);
        let monde = Monde::nouveau_avec_gestionnaires(
            &donnees,
            gestionnaire_quetes,
            gestionnaire_inventaire,
            gestionnaire_interlocuteurs,
        );
        Self {
            monde,
            scene,
            donnees,
        }
    }

    pub fn changer_scene(self, donnees: SceneDonnees, contexte: &mut ContexteGraphique) -> Self {
        let SessionPartie {
            monde,
            scene: ancienne_scene,
            ..
        } = self;
        let (gestionnaire_quetes, gestionnaire_inventaire, gestionnaire_interlocuteurs) =
            monde.into_gestionnaires();
        let nouvelle_session = Self::nouvelle_avec_gestionnaires(
            donnees,
            gestionnaire_quetes,
            gestionnaire_inventaire,
            gestionnaire_interlocuteurs,
            contexte,
        );
        drop(ancienne_scene);
        nouvelle_session
    }
}

fn construire_scene(
    donnees: &SceneDonnees,
    interlocuteurs: &GestionnaireInterlocuteurs,
    contexte: &mut ContexteGraphique,
) -> Scene {
    let construite = Scene::construire(
        donnees,
        interlocuteurs,
        &contexte.device,
        &contexte.queue,
        contexte.dispositions(),
    )
    .expect("construction de la scène");
    contexte.definir_ambiance(construite.ambiance());
    construite
}
