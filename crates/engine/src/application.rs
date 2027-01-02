use std::sync::Arc;
use std::time::Instant;

use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId};

use crate::camera::CameraOrbitale;
use crate::graphique::ContexteGraphique;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionApplication {
    Continuer,
    Quitter,
}

/// Le dt réel plafonné (secondes) depuis l'image précédente est transmis à
/// la fermeture : la simulation l'accumule pour avancer à pas fixe.
pub type FermetureImage<'a> = Box<
    dyn FnMut(
            &mut ContexteGraphique,
            &mut CameraOrbitale,
            &EntreesClavier,
            f64,
        ) -> ActionApplication
        + 'a,
>;

const DT_MAX: f64 = 0.1;

#[cfg(target_os = "linux")]
fn creer_boucle() -> anyhow::Result<EventLoop<()>> {
    use winit::platform::x11::EventLoopBuilderExtX11;

    // X11 forcé sous Linux : WSLg gère mal les fenêtres Wayland (cadre
    // fantôme à la maximisation, wslg#1521) et n'émet pas DeviceEvent.
    // XWayland est toujours disponible dans cet environnement.
    EventLoop::builder()
        .with_x11()
        .build()
        .map_err(|e| anyhow::anyhow!("boucle d'événements X11: {e}"))
}

#[cfg(not(target_os = "linux"))]
fn creer_boucle() -> anyhow::Result<EventLoop<()>> {
    EventLoop::new().map_err(|e| anyhow::anyhow!("boucle d'événements: {e}"))
}

pub fn demarrer(
    titre: &str,
    camera: CameraOrbitale,
    fermeture: FermetureImage<'_>,
) -> anyhow::Result<()> {
    let boucle = creer_boucle()?;
    boucle.set_control_flow(ControlFlow::Poll);

    let mut application = Application {
        titre: titre.to_owned(),
        camera: Some(camera),
        fenetre: None,
        contexte: None,
        souris_pressee: false,
        position_curseur: None,
        entrees: EntreesClavier::default(),
        fermeture,
        derniere_image: Instant::now(),
        mesure_fps: Instant::now(),
        images: 0,
        fps: None,
        afficher_fps: false,
    };

    boucle.run_app(&mut application)?;
    Ok(())
}

#[derive(Default, Clone, Copy)]
pub struct EntreesClavier {
    pub avancer: bool,
    pub reculer: bool,
    pub gauche: bool,
    pub droite: bool,
    pub avancer_zqsd: bool,
    pub reculer_zqsd: bool,
    pub gauche_zqsd: bool,
    pub droite_zqsd: bool,
    /// E enfoncé depuis la dernière image (front unitaire, pas l'état tenu).
    pub interagir: bool,
    /// E actuellement maintenu.
    pub interagir_maintenu: bool,
    /// Échap enfoncé depuis la dernière image (front unitaire).
    pub echappe: bool,
    /// J enfoncé depuis la dernière image (front unitaire).
    pub journal: bool,
    /// I enfoncé depuis la dernière image (front unitaire).
    pub inventaire: bool,
    /// C enfoncé depuis la dernière image (front unitaire).
    pub chat: bool,
}

impl EntreesClavier {
    fn definir(&mut self, touche: &Key, pressée: bool) {
        match touche {
            Key::Character(caractere) => match caractere.as_str() {
                "z" | "w" => {
                    self.avancer = pressée;
                    self.avancer_zqsd = pressée;
                }
                "s" => {
                    self.reculer = pressée;
                    self.reculer_zqsd = pressée;
                }
                "q" | "a" => {
                    self.gauche = pressée;
                    self.gauche_zqsd = pressée;
                }
                "d" => {
                    self.droite = pressée;
                    self.droite_zqsd = pressée;
                }
                _ => {}
            },
            Key::Named(nommée) => match nommée {
                NamedKey::ArrowUp => self.avancer = pressée,
                NamedKey::ArrowDown => self.reculer = pressée,
                NamedKey::ArrowLeft => self.gauche = pressée,
                NamedKey::ArrowRight => self.droite = pressée,
                _ => {}
            },
            _ => {}
        }
    }

    fn definir_zqsd(&mut self, touche: &Key, pressee: bool) {
        if let Key::Character(caractere) = touche {
            match caractere.as_str() {
                "z" | "w" => self.avancer_zqsd = pressee,
                "s" => self.reculer_zqsd = pressee,
                "q" | "a" => self.gauche_zqsd = pressee,
                "d" => self.droite_zqsd = pressee,
                _ => {}
            }
        }
    }
}

struct Application<'a> {
    titre: String,
    camera: Option<CameraOrbitale>,
    fenetre: Option<Arc<Window>>,
    contexte: Option<ContexteGraphique>,
    souris_pressee: bool,
    position_curseur: Option<(f64, f64)>,
    entrees: EntreesClavier,
    fermeture: FermetureImage<'a>,
    derniere_image: Instant,
    mesure_fps: Instant,
    images: u32,
    fps: Option<f32>,
    afficher_fps: bool,
}

impl Application<'_> {
    fn gerer_bouton_souris(&mut self, etat: ElementState, bouton: MouseButton) {
        self.souris_pressee = etat == ElementState::Pressed && bouton == MouseButton::Left;
        if self.souris_pressee {
            self.position_curseur = None;
        }
    }

    fn gerer_deplacement_curseur(&mut self, position: winit::dpi::PhysicalPosition<f64>) {
        if self.souris_pressee {
            if let Some((ancien_x, ancien_y)) = self.position_curseur {
                if let Some(camera) = &mut self.camera {
                    let delta = (position.x - ancien_x, position.y - ancien_y);
                    camera.orbiter(delta.0 as f32 * 0.006, delta.1 as f32 * 0.006);
                }
            }
        }
        self.position_curseur = Some((position.x, position.y));
    }

    fn gerer_molette(&mut self, delta: winit::event::MouseScrollDelta) {
        let Some(camera) = &mut self.camera else {
            return;
        };
        match delta {
            winit::event::MouseScrollDelta::LineDelta(_, lignes) => {
                camera.zoomer(lignes * 0.4);
            }
            winit::event::MouseScrollDelta::PixelDelta(pixels) => {
                camera.zoomer(pixels.y as f32 * 0.01);
            }
        }
    }

    fn gerer_redimensionnement(&mut self, taille: winit::dpi::PhysicalSize<u32>) {
        if let Some(contexte) = &mut self.contexte {
            contexte.redimensionner(taille.width, taille.height);
        }
    }

    fn rendre_image(&mut self, boucle: &ActiveEventLoop) {
        let dt = self.derniere_image.elapsed().as_secs_f64().min(DT_MAX);
        self.derniere_image = Instant::now();
        let fps = self.actualiser_fps();
        let (Some(fenetre), Some(contexte), Some(camera)) = (
            self.fenetre.as_ref(),
            self.contexte.as_mut(),
            self.camera.as_mut(),
        ) else {
            return;
        };
        contexte.definir_fps(self.afficher_fps.then_some(fps).flatten());
        let action = (self.fermeture)(contexte, camera, &self.entrees, dt);
        self.entrees.interagir = false;
        self.entrees.echappe = false;
        self.entrees.journal = false;
        self.entrees.inventaire = false;
        self.entrees.chat = false;
        if action == ActionApplication::Quitter {
            boucle.exit();
            return;
        }
        fenetre.request_redraw();
    }

    fn actualiser_fps(&mut self) -> Option<f32> {
        self.images += 1;
        let seconde_ecoulee = self.mesure_fps.elapsed().as_secs_f32();
        if seconde_ecoulee >= 1.0 {
            self.fps = Some(self.images as f32 / seconde_ecoulee);
            self.images = 0;
            self.mesure_fps = Instant::now();
        }
        self.fps
    }

    fn gerer_evenement(&mut self, evenement: WindowEvent) {
        if let WindowEvent::KeyboardInput { event, .. } = &evenement {
            self.entrees
                .definir_zqsd(&event.logical_key, event.state == ElementState::Pressed);
        }
        if let WindowEvent::KeyboardInput { event, .. } = &evenement {
            if est_echappe_presse(&event.logical_key, event.state, event.repeat) {
                self.entrees.echappe = true;
            }
        }
        let etat_e = match &evenement {
            WindowEvent::KeyboardInput { event, .. } if matches!(&event.logical_key, Key::Character(caractere) if caractere.as_str() == "e") => {
                Some(event.state)
            }
            _ => None,
        };
        if let Some(etat) = etat_e {
            self.entrees.interagir_maintenu = etat == ElementState::Pressed;
        }
        let consomme = self
            .contexte
            .as_mut()
            .and_then(|contexte| contexte.interface_mut())
            .zip(self.fenetre.clone())
            .map(|(interface, fenetre)| interface.gerer_evenement(&fenetre, &evenement).consumed)
            .unwrap_or(false);
        if consomme {
            if let WindowEvent::KeyboardInput { event, .. } = &evenement {
                if event.state == ElementState::Released {
                    self.entrees.definir(&event.logical_key, false);
                }
            }
            if etat_e.is_some() {
                self.entrees.interagir_maintenu = false;
            }
            return;
        }
        match evenement {
            WindowEvent::KeyboardInput { event, .. } => {
                if event.state == ElementState::Pressed && !event.repeat {
                    if let Key::Character(caractere) = &event.logical_key {
                        match caractere.as_str() {
                            "e" => self.entrees.interagir = true,
                            "j" | "J" => self.entrees.journal = true,
                            "i" | "I" => self.entrees.inventaire = true,
                            "c" | "C" => self.entrees.chat = true,
                            _ => {}
                        }
                    }
                }
                self.entrees
                    .definir(&event.logical_key, event.state == ElementState::Pressed);
            }
            WindowEvent::MouseInput { state, button, .. } => {
                self.gerer_bouton_souris(state, button);
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.gerer_deplacement_curseur(position);
            }
            WindowEvent::MouseWheel { delta, .. } => self.gerer_molette(delta),
            WindowEvent::Resized(taille) => self.gerer_redimensionnement(taille),
            _ => {}
        }
    }
}

impl ApplicationHandler for Application<'_> {
    fn resumed(&mut self, boucle: &ActiveEventLoop) {
        let attributs = Window::default_attributes()
            .with_title(&self.titre)
            .with_inner_size(winit::dpi::LogicalSize::new(1280, 720));
        let fenetre = Arc::new(
            boucle
                .create_window(attributs)
                .expect("création de la fenêtre"),
        );
        self.fenetre = Some(fenetre.clone());
        self.contexte = Some(
            pollster::block_on(ContexteGraphique::nouveau(fenetre))
                .expect("initialisation du contexte graphique"),
        );
    }

    fn window_event(
        &mut self,
        boucle: &ActiveEventLoop,
        _id_fenetre: WindowId,
        evenement: WindowEvent,
    ) {
        match evenement {
            WindowEvent::CloseRequested => boucle.exit(),
            WindowEvent::KeyboardInput { event, .. }
                if event.logical_key == Key::Named(NamedKey::F3)
                    && event.state == ElementState::Pressed =>
            {
                self.afficher_fps = !self.afficher_fps;
            }
            WindowEvent::RedrawRequested => self.rendre_image(boucle),
            _ => self.gerer_evenement(evenement),
        }
    }

    fn about_to_wait(&mut self, _boucle: &ActiveEventLoop) {
        if let Some(fenetre) = &self.fenetre {
            fenetre.request_redraw();
        }
    }
}

fn est_echappe_presse(touche: &Key, etat: ElementState, repeat: bool) -> bool {
    touche == &Key::Named(NamedKey::Escape) && etat == ElementState::Pressed && !repeat
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn echappe_est_un_front_sans_repetition() {
        let echappe = Key::Named(NamedKey::Escape);
        assert!(est_echappe_presse(&echappe, ElementState::Pressed, false));
        assert!(!est_echappe_presse(&echappe, ElementState::Pressed, true));
        assert!(!est_echappe_presse(&echappe, ElementState::Released, false));
        assert!(!est_echappe_presse(
            &Key::Character("e".into()),
            ElementState::Pressed,
            false
        ));
    }
}
