use engine::graphique::ContexteGraphique;

use crate::scene::Scene;
use crate::simulation::gestions::GestionnaireQuetes;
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
        Self::nouvelle_avec_gestionnaire(donnees, gestionnaire_quetes, contexte)
    }

    pub fn nouvelle_avec_gestionnaire(
        donnees: SceneDonnees,
        gestionnaire_quetes: GestionnaireQuetes,
        contexte: &mut ContexteGraphique,
    ) -> Self {
        let scene = construire_scene(&donnees, contexte);
        let monde = Monde::nouveau_avec_gestionnaire(&donnees, gestionnaire_quetes);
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
        let gestionnaire_quetes = monde.into_gestionnaire_quetes();
        let nouvelle_session =
            Self::nouvelle_avec_gestionnaire(donnees, gestionnaire_quetes, contexte);
        drop(ancienne_scene);
        nouvelle_session
    }
}

fn construire_scene(donnees: &SceneDonnees, contexte: &mut ContexteGraphique) -> Scene {
    let construite = Scene::construire(
        donnees,
        &contexte.device,
        &contexte.queue,
        contexte.dispositions(),
    )
    .expect("construction de la scène");
    contexte.definir_ambiance(construite.ambiance());
    construite
}
