//! Boucle d'application : fenêtre winit + frame loop, pilotée par une
//! fermeture fournie par le jeu.
//!
//! Volontairement minimal pour le jalon M0 : l'API se limitera quand les
//! besoins réels (input, caméra, physique) apparaîtront.

use std::sync::Arc;

use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId};

use crate::graphics::GpuContext;

/// Type de retour de la fermeture de frame.
pub type FrameFn<'a> = Box<dyn FnMut(&mut GpuContext, f64) + 'a>;

/// Crée la fenêtre, démarre la boucle d'événements et appelle `on_frame`
/// à chaque frame avec le contexte GPU et le temps écoulé (secondes).
/// Échap ou la croix ferment l'application.
pub fn run(title: &str, on_frame: FrameFn<'_>) -> anyhow::Result<()> {
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut runner = Runner {
        title: title.to_owned(),
        window: None,
        gpu: None,
        on_frame,
        start: std::time::Instant::now(),
    };

    event_loop.run_app(&mut runner)?;
    Ok(())
}

struct Runner<'a> {
    title: String,
    window: Option<Arc<Window>>,
    gpu: Option<GpuContext>,
    on_frame: FrameFn<'a>,
    start: std::time::Instant,
}

impl ApplicationHandler for Runner<'_> {
    /// Création de la fenêtre et du contexte GPU à la (re)prise de l'app.
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let attrs = Window::default_attributes()
            .with_title(&self.title)
            .with_inner_size(winit::dpi::LogicalSize::new(1280, 720));
        let window = Arc::new(
            event_loop
                .create_window(attrs)
                .expect("création de la fenêtre"),
        );
        self.window = Some(window.clone());
        // request_adapter / request_device sont async : on bloque ici au
        // démarrage seulement — acceptable pour une initialisation unique.
        self.gpu = Some(pollster::block_on(GpuContext::new(window.clone()))
            .expect("initialisation du contexte GPU"));
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        state: ElementState::Pressed,
                        logical_key: key,
                        ..
                    },
                ..
            } => {
                if key == Key::Named(NamedKey::Escape) {
                    event_loop.exit();
                }
            }
            WindowEvent::Resized(size) => {
                if let Some(gpu) = &mut self.gpu {
                    gpu.resize(size.width, size.height);
                }
            }
            WindowEvent::RedrawRequested => {
                let Some((window, gpu)) = self.window.as_ref().zip(self.gpu.as_mut()) else {
                    return;
                };
                let t = self.start.elapsed().as_secs_f64();
                (self.on_frame)(gpu, t);
                window.request_redraw();
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}
