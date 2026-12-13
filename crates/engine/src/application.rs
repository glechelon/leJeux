use std::sync::Arc;

use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId};

use crate::graphique::ContexteGraphique;

pub type FermetureImage<'a> = Box<dyn FnMut(&mut ContexteGraphique, f64) + 'a>;

pub fn demarrer(titre: &str, fermeture: FermetureImage<'_>) -> anyhow::Result<()> {
    let boucle = EventLoop::new()?;
    boucle.set_control_flow(ControlFlow::Poll);

    let mut application = Application {
        titre: titre.to_owned(),
        fenetre: None,
        contexte: None,
        fermeture,
        debut: std::time::Instant::now(),
    };

    boucle.run_app(&mut application)?;
    Ok(())
}

struct Application<'a> {
    titre: String,
    fenetre: Option<Arc<Window>>,
    contexte: Option<ContexteGraphique>,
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
            WindowEvent::Resized(taille) => {
                if let Some(contexte) = &mut self.contexte {
                    contexte.redimensionner(taille.width, taille.height);
                }
            }
            WindowEvent::RedrawRequested => {
                let Some((fenetre, contexte)) =
                    self.fenetre.as_ref().zip(self.contexte.as_mut())
                else {
                    return;
                };
                let temps = self.debut.elapsed().as_secs_f64();
                (self.fermeture)(contexte, temps);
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
