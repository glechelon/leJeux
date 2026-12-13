use std::sync::Arc;

use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId};

use crate::camera::CameraOrbitale;
use crate::graphique::ContexteGraphique;

pub type FermetureImage<'a> =
    Box<dyn FnMut(&mut ContexteGraphique, &CameraOrbitale, f64) + 'a>;

pub fn demarrer(
    titre: &str,
    camera: CameraOrbitale,
    fermeture: FermetureImage<'_>,
) -> anyhow::Result<()> {
    let boucle = EventLoop::new()?;
    boucle.set_control_flow(ControlFlow::Poll);

    let mut application = Application {
        titre: titre.to_owned(),
        camera: Some(camera),
        fenetre: None,
        contexte: None,
        souris_pressee: false,
        position_curseur: None,
        fermeture,
        debut: std::time::Instant::now(),
    };

    boucle.run_app(&mut application)?;
    Ok(())
}

struct Application<'a> {
    titre: String,
    camera: Option<CameraOrbitale>,
    fenetre: Option<Arc<Window>>,
    contexte: Option<ContexteGraphique>,
    souris_pressee: bool,
    position_curseur: Option<(f64, f64)>,
    fermeture: FermetureImage<'a>,
    debut: std::time::Instant,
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
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        state: ElementState::Pressed,
                        logical_key: touche,
                        ..
                    },
                ..
            } => {
                if touche == Key::Named(NamedKey::Escape) {
                    boucle.exit();
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                self.souris_pressee =
                    state == ElementState::Pressed && button == MouseButton::Left;
                if self.souris_pressee {
                    self.position_curseur = None;
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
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
            WindowEvent::MouseWheel { delta, .. } => {
                if let Some(camera) = &mut self.camera {
                    match delta {
                        winit::event::MouseScrollDelta::LineDelta(_, lignes) => {
                            camera.zoomer(lignes * 0.4);
                        }
                        winit::event::MouseScrollDelta::PixelDelta(pixels) => {
                            camera.zoomer(pixels.y as f32 * 0.01);
                        }
                    }
                }
            }
            WindowEvent::Resized(taille) => {
                if let Some(contexte) = &mut self.contexte {
                    contexte.redimensionner(taille.width, taille.height);
                }
            }
            WindowEvent::RedrawRequested => {
                let (Some(fenetre), Some(contexte), Some(camera)) = (
                    self.fenetre.as_ref(),
                    self.contexte.as_mut(),
                    self.camera.as_ref(),
                ) else {
                    return;
                };
                let temps = self.debut.elapsed().as_secs_f64();
                (self.fermeture)(contexte, camera, temps);
                fenetre.request_redraw();
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _boucle: &ActiveEventLoop) {
        if let Some(fenetre) = &self.fenetre {
            fenetre.request_redraw();
        }
    }
}
