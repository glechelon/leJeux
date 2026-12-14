//! Accumulateur de temps réel : détermine combien de pas de simulation
//! fixes doivent s'exécuter pour rattraper le temps écoulé, indépendamment
//! du rythme de rendu.

pub struct PasFixe {
    pas: f32,
    accumulateur: f32,
}

impl PasFixe {
    pub fn nouveau(pas: f32) -> Self {
        Self {
            pas,
            accumulateur: 0.0,
        }
    }

    pub fn avancer(&mut self, duree: f32) -> usize {
        self.accumulateur += duree.max(0.0);
        let mut nombre_pas = 0;
        while self.accumulateur >= self.pas {
            self.accumulateur -= self.pas;
            nombre_pas += 1;
        }
        nombre_pas
    }
}

#[cfg(test)]
mod tests;
