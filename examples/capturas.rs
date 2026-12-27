//! Recorre las pantallas con datos ficticios y guarda una imagen de cada una (formato PPM).
//! Uso: cargo run --release --example capturas <carpeta> [zoom]
//! No carga modelos ni toca los datos del usuario.
use eframe::egui;
use ingles::{datos::Datos, explicar::Explicacion, gui::{App, Seccion}, lecciones::LECCIONES, nucleo::{Estado::*, Evento, Evento::*}, prueba::Habilidad, situaciones::situacion, textos::{ESCRIBIR, ESCUCHAR, LEER}, vocabulario::LISTAS};
use std::{path::PathBuf, sync::mpsc::channel, time::{Duration, Instant}};

type Escena = (&'static str, fn(&mut App));

fn tu(t: &str) -> Evento {
    Tu(t.into(), Vec::new())
}

fn varios(a: &mut App, e: impl IntoIterator<Item = Evento>) {
    e.into_iter().for_each(|e| a.recibir(e));
}

const ESCENAS: [Escena; 34] = [
    ("01-inicio-cargando", |_| {}),
    ("02-inicio", |a| a.recibir(Listo(2.0))),
    ("03-charla-empezando", |a| a.conversar(situacion("presentarse").unwrap())),
    ("04-charla", |a| varios(a, [
        Conversacion, Estado(Pensando), Trozo("Hi there! Nice to meet you. What is your name?".into()), FinRespuesta, Estado(Hablando),
        tu("Hello, my name is Luis and I am from Colombia."), Progreso(1),
        Trozo("Nice to meet you, Luis. What city are you from? Tell me one thing that you really like about it.".into()), FinRespuesta,
        Estado(Libre),
    ])),
    ("05-grabando", |a| a.recibir(Estado(Grabando))),
    ("06-pensando", |a| varios(a, [Estado(Transcribiendo), tu("I am from Medellin and I like the weather because is always good."), Estado(Pensando)])),
    ("07-aviso", |a| varios(a, [Estado(Libre), Aviso("No te entendí. Acércate al micrófono y repite.".into()), Progreso(8)])),
    ("08-corrigiendo", |a| { a.terminar(); a.recibir(Revisando(6)); }),
    ("09-correcciones", |a| varios(a, [
        Correccion { dicho: "I like the weather because is always good.".into(), correcto: "I like the weather because it is always good.".into() },
        Correccion { dicho: "I has two brothers.".into(), correcto: "I have two brothers.".into() },
        FinCorrecciones { sin_revisar: 0 },
    ])),
    ("10-repaso", |a| { a.recibir(Estado(Libre)); a.repasar(); }),
    ("11-repaso-fallo", |a| a.recibir(tu("I work with computers since five years"))),
    ("12-leccion", |a| a.leccion(&LECCIONES[1])),
    ("13-ejercicio", |a| { a.paso_siguiente(); a.paso_siguiente(); a.paso_siguiente(); }),
    ("14-ejercicio-fallo", |a| a.recibir(tu("I has two brother"))),
    ("15-lecciones", |a| a.ver(Seccion::Lecciones)),
    ("16-escuchar", |a| a.comprension(&ESCUCHAR[0])),
    ("17-escuchar-corregido", |a| a.responder([1, 1, 2])),
    ("18-leer", |a| a.comprension(&LEER[0])),
    ("19-escribir", |a| a.redactar(&ESCRIBIR[0])),
    ("20-tareas", |a| a.ver(Seccion::Escribir)),
    ("21-progreso", |a| a.ver(Seccion::Progreso)),
    ("22-prueba-reglas", |a| a.examinar(Habilidad::Escuchar)),
    ("23-prueba-escuchar", |a| { a.empezar_prueba(); a.recibir(Estado(Hablando)); }),
    ("24-prueba-escribir", |a| { a.recibir(Estado(Libre)); a.examinar(Habilidad::Escribir); a.empezar_prueba(); }),
    ("25-prueba-hablar", |a| { a.examinar(Habilidad::Hablar); a.empezar_prueba(); a.recibir(Estado(Hablando)); a.recibir(Estado(Libre)); }),
    ("27-inicio-nube", |a| { a.ver(Seccion::Conversar); a.elegir_profesor(true); }),
    ("28-charla-nube", |a| { a.conversar(situacion("presentarse").unwrap()); varios(a, [Conversacion, EnNube(true), Trozo("Hi there! What is your name?".into()), FinRespuesta, Estado(Libre)]); }),
    ("26-prueba-resultado", |a| [true, true, true, true, false, false].into_iter().for_each(|b| a.contestar(b))),
    ("29-traducir", |a| a.ver(Seccion::Traducir)),
    ("30-traducido", |a| {
        a.explicar("I have worked here for five years. If I had more time, I would learn to play the guitar.");
        a.recibir(Explicada { vez: 1, r: Ok(Explicacion {
            traduccion: "Llevo cinco años trabajando aquí.".into(),
            motivos: vec!["«have worked»: Se usa el presente perfecto porque la acción empezó en el pasado y continúa ahora.".into(),
                "«for five years»: «for» indica cuánto dura algo. Con la fecha de inicio se usa «since».".into()],
        }) });
    }),
    ("31-vocabulario", |a| a.ver(Seccion::Vocabulario)),
    ("32-palabras", |a| a.vocabulario(&LISTAS[0])),
    ("33-significado", |a| { a.empezar_vocabulario(); a.elegir_significado(0); }),
    ("34-completar", |a| for _ in 0..8 { a.elegir_significado(0); a.siguiente_palabra(); }),
];

struct Fotos {
    app: App,
    carpeta: PathBuf,
    i: usize,
    desde: Instant,
    pedida: bool,
}

impl eframe::App for Fotos {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        self.app.dibujar(ui);
        let ctx = ui.ctx().clone();
        ctx.request_repaint();
        let t = self.desde.elapsed();
        if t > Duration::from_millis(350) && !self.pedida {
            self.pedida = true;
            let ruta = self.carpeta.join(format!("{}.ppm", ESCENAS[self.i].0));
            ctx.request_screenshot(move |img| {
                let mut v = format!("P6 {} {} 255\n", img.resolution()[0], img.resolution()[1]).into_bytes();
                v.extend(img.pixels().iter().flat_map(|p| [p.r(), p.g(), p.b()]));
                std::fs::write(ruta, v).expect("no se pudo guardar la captura");
            });
        } else if t > Duration::from_millis(600) {
            if self.i + 1 == ESCENAS.len() { return ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
            self.i += 1;
            ESCENAS[self.i].1(&mut self.app);
            (self.desde, self.pedida) = (Instant::now(), false);
        }
    }
}

fn main() -> eframe::Result {
    let carpeta = PathBuf::from(std::env::args().nth(1).expect("indica una carpeta"));
    let zoom: f32 = std::env::args().nth(2).map_or(1.0, |z| z.parse().expect("zoom"));
    std::fs::create_dir_all(&carpeta).unwrap();
    let base = carpeta.join("ficticia.db");
    let _ = std::fs::remove_file(&base);
    let datos = Datos::abrir(&base).unwrap();
    datos.guardar_error("I work with computers since five years.", "I have worked with computers for five years.").unwrap();
    datos.guardar_error("She don't like it.", "She doesn't like it.").unwrap();
    datos.guardar_leccion("a1-ser", 5, 6).unwrap();
    datos.guardar_prueba("leer", "A1").unwrap();
    datos.guardar_prueba("leer", "A2").unwrap();
    datos.guardar_turno("presentarse", "Hi", "Hello").unwrap();
    let opciones = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_app_id("ingles-capturas").with_inner_size([900.0, 780.0]),
        ..Default::default()
    };
    eframe::run_native("Capturas", opciones, Box::new(move |cc| {
        cc.egui_ctx.set_zoom_factor(zoom);
        let app = App::nueva(&cc.egui_ctx, None, channel().1, Some(datos));
        Ok(Box::new(Fotos { app, carpeta, i: 0, desde: Instant::now(), pedida: false }))
    }))
}
