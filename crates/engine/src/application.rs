use std::sync::Arc;

use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId};

use crate::camera::CameraOrbitale;
use crate::graphique::ContexteGraphique;

pub type FermetureImage<'a> =
    Box<dyn FnMut(&mut ContexteGraphique, &mut CameraOrbitale, &EntreesClavier, f64) + 'a>;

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
        debut: std::time::Instant::now(),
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
}

impl EntreesClavier {
    fn definir(&mut self, touche: &Key, pressée: bool) {
        match touche {
            Key::Character(caractere) => match caractere.as_str() {
                "z" | "w" => self.avancer = pressée,
                "s" => self.reculer = pressée,
                "q" | "a" => self.gauche = pressée,
                "d" => self.droite = pressée,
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
    debut: std::time::Instant,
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

    fn rendre_image(&mut self) {
        let (Some(fenetre), Some(contexte), Some(camera)) = (
            self.fenetre.as_ref(),
            self.contexte.as_mut(),
            self.camera.as_mut(),
        ) else {
            return;
        };
        let temps = self.debut.elapsed().as_secs_f64();
        (self.fermeture)(contexte, camera, &self.entrees, temps);
        fenetre.request_redraw();
    }

    fn gerer_evenement(&mut self, evenement: WindowEvent) {
        let consomme = self
            .contexte
            .as_mut()
            .and_then(|contexte| contexte.interface_mut())
            .zip(self.fenetre.clone())
            .map(|(interface, fenetre)| interface.gerer_evenement(&fenetre, &evenement).consumed)
            .unwrap_or(false);
        if consomme {
            return;
        }
        match evenement {
            WindowEvent::KeyboardInput { event, .. } => {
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
                if event.logical_key == Key::Named(NamedKey::Escape)
                    && event.state == ElementState::Pressed =>
            {
                // Échap ferme toujours, même quand l'interface capte le clavier.
                boucle.exit()
            }
            WindowEvent::RedrawRequested => self.rendre_image(),
            _ => self.gerer_evenement(evenement),
        }
    }

    fn about_to_wait(&mut self, _boucle: &ActiveEventLoop) {
        if let Some(fenetre) = &self.fenetre {
            fenetre.request_redraw();
        }
    }
}
