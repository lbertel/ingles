//! Prueba real de la ventana: pulsa la barra espaciadora, graba 1,5 s del micrófono y termina.
//! Uso: cargo run --release --example recorrido [leccion|prueba]     (sin sonido y sin tocar los datos del usuario)
use eframe::egui::{self, Event, Key, RawInput};
use ingles::{gui::{App, Seccion}, lecciones::LECCIONES, nucleo::{Estado, Nucleo, Opciones}, prueba::Habilidad, situaciones::situacion};
use std::{path::PathBuf, time::{Duration, Instant}};

struct Recorrido {
    app: App,
    paso: usize,
    desde: Instant,
    barra: bool,
    leccion: bool,
    prueba: bool,
    hablo: bool,
    oida: bool,
}

impl Recorrido {
    fn seguir(&mut self, que: &str) {
        println!("{:5.1} s  {que}  (estado {:?}, aviso {:?})", self.desde.elapsed().as_secs_f32(), self.app.estado(), self.app.aviso());
        self.paso += 1;
        self.desde = Instant::now();
    }
}

impl eframe::App for Recorrido {
    fn raw_input_hook(&mut self, _: &egui::Context, entrada: &mut RawInput) {
        if std::mem::take(&mut self.barra) {
            for pressed in [true, false] {
                entrada.events.push(Event::Key { key: Key::Space, physical_key: None, pressed, repeat: false, modifiers: Default::default() });
            }
        }
    }

    fn logic(&mut self, ctx: &egui::Context, marco: &mut eframe::Frame) {
        self.app.logic(ctx, marco);
        let (e, t) = (self.app.estado(), self.desde.elapsed());
        match self.paso {
            0 if self.prueba => {
                self.app.examinar(Habilidad::Hablar);
                self.app.empezar_prueba();
                // Hasta oír la frase entera no se puede grabar.
                self.paso = 2;
                self.seguir("empezar la prueba de hablar mientras carga");
            }
            3 if self.prueba && !self.oida => {
                if e == Estado::Hablando { self.hablo = true; }
                if self.hablo && e == Estado::Libre { self.oida = true; self.barra = true; println!("{:5.1} s  frase oída; barra: grabar", t.as_secs_f32()); }
            }
            0 if self.leccion => {
                self.app.leccion(&LECCIONES[0]);
                self.app.paso_siguiente();
                self.seguir("empezar una lección mientras carga");
            }
            0 => { self.app.conversar(situacion("presentarse").unwrap()); self.seguir("elegir situación mientras carga"); }
            1 if e == Estado::Hablando => self.seguir("el profesor saluda"),
            2 if t > Duration::from_millis(500) => { self.barra = true; self.seguir("barra: interrumpir y grabar"); }
            3 if e == Estado::Grabando => self.seguir("graba"),
            4 if t > Duration::from_millis(1500) => { self.barra = true; self.seguir("barra: terminar"); }
            5 if matches!(e, Estado::Libre | Estado::Hablando) => self.seguir("respuesta o aviso"),
            6 if self.prueba => { self.app.ver(Seccion::Progreso); self.seguir("dejar la prueba"); }
            6 if self.leccion => { self.app.ver(Seccion::Lecciones); self.seguir("dejar la lección"); }
            6 => { self.app.terminar(); self.seguir("terminar"); }
            7 if t > Duration::from_secs(1) && e == Estado::Libre => { self.seguir("fin"); ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
            _ if t > Duration::from_secs(20) => { println!("ATASCADO en el paso {}", self.paso); std::process::exit(1); }
            _ => {}
        }
        ctx.request_repaint_after(Duration::from_millis(20));
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        self.app.dibujar(ui);
    }
}

fn main() -> eframe::Result {
    let modelos = PathBuf::from(std::env::var_os("HOME").unwrap()).join(".local/share/ingles/modelos");
    let opciones = eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_app_id("ingles-recorrido"), ..Default::default() };
    eframe::run_native("Recorrido", opciones, Box::new(move |cc| {
        let ctx = cc.egui_ctx.clone();
        let (n, eventos) = Nucleo::lanzar(Opciones { modelos, datos: None, mudo: true }, move || ctx.request_repaint());
        Ok(Box::new(Recorrido { app: App::nueva(&cc.egui_ctx, Some(n), eventos, None), paso: 0, desde: Instant::now(), barra: false, leccion: std::env::args().any(|a| a == "leccion"), prueba: std::env::args().any(|a| a == "prueba"), hablo: false, oida: false }))
    }))
}
