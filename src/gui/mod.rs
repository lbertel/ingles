//! La ventana. Solo dibuja y pide cosas al núcleo; nunca espera a los modelos.
mod paleta;
mod tema;
mod traducir;
mod vocabulario;

use crate::{
    datos::{Datos, Error},
    lecciones::{self, Ejercicio, Leccion},
    niveles::{INICIAL, NIVELES, posicion},
    nucleo::{Estado, Evento, Nucleo, Orden},
    prueba::{Examen, HABILIDADES, Habilidad, Item, POR_NIVEL},
    situaciones::{SITUACIONES, Situacion, del_nivel},
    texto::{cambios, coincide},
    textos::{ESCRIBIR, ESCUCHAR, LEER, Tarea, Texto},
    voz::VOCES,
};
use eframe::egui::{
    self, Align, Align2, CentralPanel, Color32, Context, Event, FontId, Frame, Key, Layout, Panel, Pos2,
    ProgressBar, Rect, RichText, Role, ScrollArea, Sense, Stroke, StrokeKind, TextEdit, TextFormat, Ui,
    UiBuilder, WidgetInfo, pos2, text::LayoutJob, vec2,
};
use paleta::Palette;
use std::{collections::HashMap, sync::mpsc::Receiver, time::{Duration, Instant}};
use tema::{Tonos, color_suave, principal, suave};

/// Ancho cómodo de lectura.
const COLUMNA: f32 = 760.0;
/// Frases por repaso: corto, para que no dé pereza empezar.
const POR_REPASO: i64 = 5;

struct Burbuja {
    mia: bool,
    texto: String,
}

struct Correccion {
    dicho: String,
    correcto: String,
    guardar: bool,
}

#[derive(Default)]
struct Repaso {
    frases: Vec<Error>,
    i: usize,
    /// Lo que dijo ahora y si coincide.
    respuesta: Option<(String, bool)>,
    borrar: bool,
    aciertos: usize,
}

struct Clase {
    l: &'static Leccion,
    /// 0 es la explicación; luego un paso por ejercicio, y el resumen.
    paso: usize,
    /// Lo que dijo y la respuesta aceptada con la que coincide.
    respuesta: Option<(String, Option<&'static str>)>,
    guardar: bool,
    aciertos: usize,
}

impl Clase {
    fn ejercicio(&self) -> Option<&'static Ejercicio> {
        self.l.ejercicios.get(self.paso.checked_sub(1)?)
    }
}

/// Escuchar o leer un texto y responder.
struct Comprension {
    t: &'static Texto,
    elegidas: [Option<usize>; 3],
    corregido: bool,
    /// Ya pulsó «Escuchar» alguna vez.
    oido: bool,
    dictado: String,
    dictado_corregido: bool,
    /// Pidió ver el diálogo sin hacer el dictado.
    ver_texto: bool,
}

impl Comprension {
    fn aciertos(&self) -> usize {
        let preguntas = self.t.preguntas.iter().zip(self.elegidas).filter(|(p, e)| *e == Some(p.correcta)).count();
        preguntas + (self.dictado_corregido && self.t.dictado.is_some_and(|d| coincide(d, &self.dictado))) as usize
    }

    fn total(&self) -> usize {
        self.t.preguntas.len() + self.t.dictado.is_some() as usize
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Seccion {
    Conversar,
    Lecciones,
    Escuchar,
    Leer,
    Escribir,
    Vocabulario,
    Traducir,
    Progreso,
}

/// La prueba de nivel de una habilidad.
struct Prueba {
    examen: Examen,
    /// Antes de empezar se explican las reglas.
    empezada: bool,
    /// Veces que ha sonado la pregunta actual.
    sonadas: usize,
    elegida: Option<usize>,
    escrito: String,
    /// Cuántos niveles superó, al terminar.
    resultado: Option<usize>,
}

enum Pantalla {
    Prueba(Prueba),
    Leccion(Clase),
    Comprension(Comprension),
    Redaccion(&'static Tarea),
    Vocabulario(vocabulario::Practica),
    Inicio,
    Charla,
    Correcciones,
    Repaso(Repaso),
}

pub struct App {
    nucleo: Option<Nucleo>,
    eventos: Receiver<Evento>,
    datos: Option<Datos>,
    paletas: Option<Receiver<Palette>>,
    pantalla: Pantalla,
    listo: bool,
    fallo: Option<String>,
    estado: Estado,
    /// Se pidió algo al micrófono y aún no hay respuesta: evita dobles pulsaciones.
    esperando: bool,
    aviso: Option<String>,
    voz: usize,
    /// Posición en `NIVELES`.
    nivel: usize,
    /// El profesor elegido para conversar.
    nube: bool,
    /// Quién lleva la charla abierta: puede volver a este PC si la nube falla.
    en_nube: bool,
    seccion: Seccion,
    /// Lo que el usuario lleva escrito y de qué tarea; se guarda al salir de ella.
    borrador: String,
    /// La tarea que se está corrigiendo; `None` si es una conversación.
    tarea: Option<&'static Tarea>,
    hechas: HashMap<String, (i64, i64)>,
    pendientes: i64,
    /// Las pruebas de cada habilidad: niveles superados y fecha, la más nueva primero.
    pruebas: [Vec<(usize, String)>; 4],
    /// Conversaciones, frases en repaso y frases aprendidas.
    resumen: (i64, i64, i64),
    /// Sesiones de cada situación, en el orden de `SITUACIONES`.
    veces: Vec<i64>,
    situacion: &'static Situacion,
    /// El núcleo ya empezó esta conversación; lo que llegue antes es de la anterior.
    empezada: bool,
    burbujas: Vec<Burbuja>,
    respondiendo: bool,
    progreso: usize,
    grabando_desde: Instant,
    escrito: Option<String>,
    /// Llevar el cursor al cuadro de texto en cuanto se dibuje.
    enfocar: bool,
    #[cfg(test)]
    pedidas: std::cell::RefCell<Vec<Orden>>,
    revisando: Option<usize>,
    revisado: bool,
    sin_revisar: usize,
    correcciones: Vec<Correccion>,
    /// El texto pegado y lo que lleva explicado: se conserva al cambiar de pantalla.
    analisis: traducir::Analisis,
}

impl App {
    /// Sin núcleo (capturas de pantalla) las órdenes no hacen nada.
    pub fn nueva(ctx: &Context, nucleo: Option<Nucleo>, eventos: Receiver<Evento>, datos: Option<Datos>) -> Self {
        tema::preparar(ctx);
        let paleta = Palette::load();
        tema::colores(ctx, paleta);
        let mut app = Self {
            nucleo,
            eventos,
            datos,
            paletas: Some(paleta::watch(ctx, paleta)),
            pantalla: Pantalla::Inicio,
            listo: false,
            fallo: None,
            estado: Estado::Libre,
            esperando: false,
            aviso: None,
            voz: 0,
            nivel: INICIAL,
            nube: false,
            en_nube: false,
            seccion: Seccion::Conversar,
            borrador: String::new(),
            tarea: None,
            hechas: HashMap::new(),
            pendientes: 0,
            pruebas: Default::default(),
            resumen: (0, 0, 0),
            veces: vec![0; SITUACIONES.len()],
            situacion: &SITUACIONES[0],
            empezada: false,
            burbujas: Vec::new(),
            respondiendo: false,
            progreso: 0,
            grabando_desde: Instant::now(),
            escrito: None,
            enfocar: false,
            #[cfg(test)]
            pedidas: Default::default(),
            revisando: None,
            revisado: false,
            sin_revisar: 0,
            correcciones: Vec::new(),
            analisis: Default::default(),
        };
        let voz = app.con_datos(|d| d.ajuste("voz")).flatten();
        if let Some(v) = voz.and_then(|v| VOCES.iter().position(|x| x.0 == v)) {
            app.voz = v;
            app.pedir(Orden::Voz(v));
        }
        let nivel = app.con_datos(|d| d.ajuste("nivel")).flatten();
        if let Some(n) = nivel.and_then(|n| posicion(&n)) { app.nivel = n; }
        app.pedir(Orden::Nivel(&NIVELES[app.nivel]));
        app.nube = app.con_datos(|d| d.ajuste("profesor")).flatten().is_some_and(|p| p == "nube");
        app.pedir(Orden::Nube(app.nube));
        app.contar();
        app
    }

    fn pedir(&self, o: Orden) {
        #[cfg(test)]
        self.pedidas.borrow_mut().push(o);
        #[cfg(not(test))]
        if let Some(n) = &self.nucleo { n.pedir(o); }
    }

    /// Un fallo de la base de datos se avisa, pero no impide conversar.
    fn con_datos<T>(&mut self, f: impl FnOnce(&Datos) -> crate::Res<T>) -> Option<T> {
        match f(self.datos.as_ref()?) {
            Ok(x) => Some(x),
            Err(e) => {
                self.aviso = Some(format!("No pude usar tus datos guardados: {e}"));
                None
            }
        }
    }

    fn contar(&mut self) {
        if let Some((p, v)) = self.con_datos(|d| {
            Ok((d.cuantos_pendientes()?, SITUACIONES.iter().map(|s| d.veces(s.clave)).collect::<crate::Res<_>>()?))
        }) {
            (self.pendientes, self.veces) = (p, v);
        }
        if let Some(h) = self.con_datos(|d| d.lecciones()) { self.hechas = h; }
        if let Some(r) = self.con_datos(|d| d.resumen()) { self.resumen = r; }
        for h in HABILIDADES {
            if let Some(v) = self.con_datos(|d| d.pruebas(h.clave())) {
                self.pruebas[h as usize] = v.into_iter().map(|(n, f)| (posicion(&n).map_or(0, |n| n + 1), f)).collect();
            }
        }
    }

    // --- Lo que llega del núcleo ---

    pub fn recibir(&mut self, e: Evento) {
        let charla = matches!(self.pantalla, Pantalla::Charla) && self.empezada;
        let correcciones = matches!(self.pantalla, Pantalla::Correcciones);
        match e {
            Evento::Listo(_) => self.listo = true,
            Evento::Fallo(e) => self.fallo = Some(e),
            Evento::Estado(e) => {
                if e == Estado::Grabando { self.grabando_desde = Instant::now(); }
                self.estado = e;
                self.esperando = false;
            }
            Evento::Conversacion => self.empezada = true,
            Evento::EnNube(si) => self.en_nube = si,
            Evento::Tu(t, _) => {
                self.aviso = None;
                if let Pantalla::Repaso(r) = &mut self.pantalla {
                    let Some(f) = r.frases.get(r.i).filter(|_| r.respuesta.is_none()) else { return };
                    let bien = coincide(&f.correcto, &t);
                    let correcto = f.correcto.clone();
                    r.respuesta = Some((t, bien));
                    self.pedir(Orden::Decir(correcto));
                } else if let Pantalla::Leccion(c) = &mut self.pantalla {
                    let Some(e) = c.ejercicio().filter(|_| c.respuesta.is_none()) else { return };
                    let acierto = e.acierto(&t);
                    // Al repetir, un fallo suele ser de la transcripción: no se guarda si no se pide.
                    c.guardar = matches!(e, Ejercicio::Decir(..));
                    c.respuesta = Some((t, acierto));
                    self.pedir(Orden::Decir(acierto.unwrap_or(e.modelo()).into()));
                } else if let Pantalla::Prueba(p) = &self.pantalla {
                    if p.empezada && p.resultado.is_none() { let bien = p.examen.item().bien(&t); self.contestar(bien); }
                } else if charla {
                    self.burbujas.push(Burbuja { mia: true, texto: t });
                }
            }
            Evento::Trozo(t) if charla => {
                if !self.respondiendo {
                    self.respondiendo = true;
                    self.burbujas.push(Burbuja { mia: false, texto: String::new() });
                }
                self.burbujas.last_mut().unwrap().texto.push_str(&t);
            }
            Evento::FinRespuesta => self.respondiendo = false,
            Evento::TurnoFallido(e) => {
                if self.respondiendo { self.burbujas.pop(); }
                self.respondiendo = false;
                // Lo dicho vuelve al cuadro de texto: así se puede reenviar sin repetirlo.
                if self.burbujas.last().is_some_and(|b| b.mia) {
                    self.escrito = self.burbujas.pop().map(|b| b.texto);
                }
                self.aviso = Some(format!("El profesor no pudo contestar: {e}"));
            }
            Evento::Progreso(n) if charla => self.progreso = n,
            Evento::Aviso(a) => {
                self.esperando = false;
                self.aviso = Some(a);
            }
            Evento::SinPronunciar(p) => self.aviso = Some(format!("La voz se saltó: {}. No está en su diccionario.", p.join(", "))),
            Evento::Revisando(n) if correcciones => self.revisando = Some(n),
            Evento::Correccion { dicho, correcto } if correcciones => {
                self.correcciones.push(Correccion { dicho, correcto, guardar: true });
            }
            Evento::FinCorrecciones { sin_revisar } if correcciones => {
                self.revisado = true;
                self.sin_revisar = sin_revisar;
                if let (Some(t), Some(n)) = (self.tarea, self.revisando) {
                    let bien = n.saturating_sub(self.correcciones.len() + sin_revisar);
                    if n > 0 && sin_revisar < n { self.con_datos(|d| d.guardar_leccion(t.clave, bien, n)); }
                }
            }
            Evento::Explicada { vez, r } => self.explicada(vez, r),
            Evento::Guardados => self.contar(),
            Evento::Tiempos { .. } | Evento::Trozo(_) | Evento::Progreso(_) | Evento::Revisando(_)
            | Evento::Correccion { .. } | Evento::FinCorrecciones { .. } => {}
        }
    }

    pub fn estado(&self) -> Estado {
        self.estado
    }

    pub fn aviso(&self) -> Option<&str> {
        self.fallo.as_deref().or(self.aviso.as_deref())
    }

    // --- Cambios de pantalla ---

    pub fn conversar(&mut self, s: &'static Situacion) {
        self.situacion = s;
        self.pantalla = Pantalla::Charla;
        (self.empezada, self.respondiendo, self.progreso) = (false, false, 0);
        (self.escrito, self.aviso) = (None, None);
        self.burbujas.clear();
        self.pedir(Orden::Conversar(s));
    }

    pub fn repasar(&mut self) {
        let Some(frases) = self.con_datos(|d| d.pendientes(POR_REPASO)) else { return };
        if frases.is_empty() { return; }
        (self.escrito, self.aviso) = (None, None);
        self.pantalla = Pantalla::Repaso(Repaso { frases, ..Default::default() });
        self.pedir(Orden::Repasar);
    }

    pub fn leccion(&mut self, l: &'static Leccion) {
        (self.escrito, self.aviso) = (None, None);
        self.pantalla = Pantalla::Leccion(Clase { l, paso: 0, respuesta: None, guardar: false, aciertos: 0 });
    }

    /// Pasa al ejercicio siguiente o al resumen.
    pub fn paso_siguiente(&mut self) {
        let Pantalla::Leccion(c) = &mut self.pantalla else { return };
        c.paso += 1;
        c.respuesta = None;
        let (l, paso, aciertos, ejercicio) = (c.l, c.paso, c.aciertos, c.ejercicio());
        self.aviso = None;
        if self.escrito.is_some() { (self.escrito, self.enfocar) = (Some(String::new()), true); }
        self.pedir(Orden::Callar);
        match ejercicio {
            Some(e) => {
                if paso == 1 { self.pedir(Orden::Repasar); }
                if let Ejercicio::Repetir(f) = e { self.pedir(Orden::Decir((*f).into())); }
            }
            None => {
                self.pedir(Orden::Dejar);
                self.con_datos(|d| d.guardar_leccion(l.clave, aciertos, l.ejercicios.len()));
            }
        }
    }

    pub fn terminar(&mut self) {
        self.aviso = None;
        if !self.burbujas.iter().any(|b| b.mia) { return self.inicio(); }
        self.tarea = None;
        self.corregir(Orden::Corregir);
    }

    fn corregir(&mut self, o: Orden) {
        self.pantalla = Pantalla::Correcciones;
        (self.revisando, self.revisado, self.sin_revisar) = (None, false, 0);
        self.correcciones.clear();
        self.pedir(o);
    }

    pub fn ver(&mut self, s: Seccion) {
        self.seccion = s;
        self.inicio();
    }

    pub fn comprension(&mut self, t: &'static Texto) {
        self.aviso = None;
        self.pantalla = Pantalla::Comprension(Comprension {
            t, elegidas: [None; 3], corregido: false, oido: false, dictado: String::new(), dictado_corregido: false, ver_texto: false,
        });
    }

    /// Elige respuestas y las corrige; para las capturas y las pruebas.
    pub fn responder(&mut self, elegidas: [usize; 3]) {
        if let Pantalla::Comprension(c) = &mut self.pantalla { (c.elegidas, c.corregido) = (elegidas.map(Some), true); }
    }

    pub fn redactar(&mut self, t: &'static Tarea) {
        self.aviso = None;
        self.borrador = self.con_datos(|d| d.ajuste(&format!("borrador-{}", t.clave))).flatten().unwrap_or_default();
        self.enfocar = true;
        self.pantalla = Pantalla::Redaccion(t);
    }

    /// Lo escrito no se pierde al volver, al corregir ni al cerrar la ventana.
    fn guardar_borrador(&mut self) {
        let Pantalla::Redaccion(t) = self.pantalla else { return };
        let texto = self.borrador.clone();
        self.con_datos(|d| d.cambiar_ajuste(&format!("borrador-{}", t.clave), &texto));
    }

    pub fn entregar(&mut self) {
        let Pantalla::Redaccion(t) = self.pantalla else { return };
        self.guardar_borrador();
        self.tarea = Some(t);
        self.corregir(Orden::CorregirTexto(self.borrador.clone()));
    }

    pub fn examinar(&mut self, h: Habilidad) {
        (self.escrito, self.aviso) = (None, None);
        self.pantalla = Pantalla::Prueba(Prueba {
            examen: Examen::nuevo(h), empezada: false, sonadas: 0, elegida: None, escrito: String::new(), resultado: None,
        });
    }

    pub fn empezar_prueba(&mut self) {
        let Pantalla::Prueba(p) = &mut self.pantalla else { return };
        p.empezada = true;
        if p.examen.habilidad == Habilidad::Hablar { self.pedir(Orden::Repasar); }
        self.presentar();
    }

    /// Hace sonar la pregunta, si tiene audio, y prepara el cuadro de texto.
    fn presentar(&mut self) {
        self.enfocar = true;
        // A la velocidad normal, sea cual sea el nivel elegido: así las pruebas se pueden comparar.
        let ritmo = 1.0 / NIVELES[self.nivel].velocidad;
        let Pantalla::Prueba(p) = &mut self.pantalla else { return };
        let Some(lineas) = p.examen.item().audio() else { return };
        p.sonadas += 1;
        self.esperando = true;
        self.pedir(Orden::Leer(lineas, ritmo));
    }

    /// Apunta la respuesta, sin decir si es correcta, y pasa a la pregunta siguiente o al resultado.
    pub fn contestar(&mut self, bien: bool) {
        let Pantalla::Prueba(p) = &mut self.pantalla else { return };
        (p.sonadas, p.elegida) = (0, None);
        p.escrito.clear();
        p.resultado = p.examen.responder(bien);
        let (h, resultado) = (p.examen.habilidad, p.resultado);
        self.aviso = None;
        let Some(n) = resultado else { return self.presentar() };
        self.pedir(Orden::Dejar);
        self.con_datos(|d| d.guardar_prueba(h.clave(), n.checked_sub(1).map_or("", |n| NIVELES[n].clave)));
        self.contar();
    }

    fn cambiar_nivel(&mut self, i: usize) {
        self.nivel = i;
        self.con_datos(|d| d.cambiar_ajuste("nivel", NIVELES[i].clave));
        self.pedir(Orden::Nivel(&NIVELES[i]));
    }

    pub fn elegir_profesor(&mut self, nube: bool) {
        self.nube = nube;
        self.aviso = None;
        self.con_datos(|d| d.cambiar_ajuste("profesor", if nube { "nube" } else { "local" }));
        self.pedir(Orden::Nube(nube));
    }

    /// El nivel que toca practicar: el siguiente al superado, o el elegido si no hay prueba.
    fn por_practicar(&self, h: Habilidad) -> usize {
        self.pruebas[h as usize].first().map_or(self.nivel, |p| p.0.min(NIVELES.len() - 1))
    }

    fn practicar(&mut self, h: Habilidad) {
        let n = self.por_practicar(h);
        if n != self.nivel { self.cambiar_nivel(n); }
        self.ver(match h {
            Habilidad::Escuchar => Seccion::Escuchar,
            Habilidad::Leer => Seccion::Leer,
            Habilidad::Escribir => Seccion::Escribir,
            Habilidad::Hablar => Seccion::Lecciones,
        });
    }

    /// Actividades hechas y totales de una habilidad en un nivel.
    fn actividades(&self, h: Habilidad, nivel: usize) -> (usize, usize) {
        let claves: Vec<&str> = match h {
            Habilidad::Escuchar => ESCUCHAR.iter().filter(|t| t.nivel == nivel).map(|t| t.clave).collect(),
            Habilidad::Leer => LEER.iter().filter(|t| t.nivel == nivel).map(|t| t.clave).collect(),
            Habilidad::Escribir => ESCRIBIR.iter().filter(|t| t.nivel == nivel).map(|t| t.clave).collect(),
            Habilidad::Hablar => lecciones::del_nivel(nivel).map(|l| l.clave).collect(),
        };
        (claves.iter().filter(|c| self.hechas.contains_key(**c)).count(), claves.len())
    }

    fn inicio(&mut self) {
        self.pantalla = Pantalla::Inicio;
        (self.aviso, self.escrito) = (None, None);
        self.pedir(Orden::Dejar);
        self.contar();
        self.seguir_explicando();
    }

    // --- Dibujo ---

    fn pantalla_inicio(&mut self, ui: &mut Ui) {
        ui.add_space(24.0);
        ui.horizontal(|ui| {
            ui.heading("¿Qué quieres practicar?");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // Al revés, porque se colocan de derecha a izquierda.
                for (i, nombre) in [(1, "Hombre"), (0, "Mujer")] {
                    if ui.selectable_label(self.voz == i, nombre).on_hover_text("Elegir esta voz y oírla").clicked() {
                        self.voz = i;
                        self.con_datos(|d| d.cambiar_ajuste("voz", VOCES[i].0));
                        self.pedir(Orden::Voz(i));
                        self.pedir(Orden::Decir("Hi! Let's practice together.".into()));
                    }
                }
                ui.label(suave(ui, "Voz:"));
            });
        });
        ui.horizontal(|ui| {
            ui.label(suave(ui, "Nivel:"));
            ui.spacing_mut().item_spacing.x = 4.0;
            for (i, n) in NIVELES.iter().enumerate() {
                if ui.selectable_label(self.nivel == i, n.clave).on_hover_text(n.nombre).clicked() && self.nivel != i {
                    self.cambiar_nivel(i);
                }
            }
        });
        let n = &NIVELES[self.nivel];
        ui.label(suave(ui, format!("{}. {}", n.nombre, n.descripcion)));
        ui.add_space(8.0);

        if self.pendientes > 0 {
            tarjeta(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(match self.pendientes {
                            1 => "Tienes 1 frase para repasar".to_owned(),
                            n => format!("Tienes {n} frases para repasar"),
                        }).size(18.0));
                        ui.label(suave(ui, "Repite bien lo que otro día dijiste mal. Es corto."));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.add(principal(ui, "Repasar")).clicked() { self.repasar(); }
                    });
                });
            });
            ui.add_space(8.0);
        }

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            // Más estrechos que un botón normal: así caben todos en una línea.
            ui.spacing_mut().button_padding.x = 9.0;
            for (s, texto) in [(Seccion::Conversar, "Conversar"), (Seccion::Lecciones, "Lecciones"), (Seccion::Escuchar, "Escuchar"),
                (Seccion::Leer, "Leer"), (Seccion::Escribir, "Escribir"),
                (Seccion::Vocabulario, "Vocabulario"), (Seccion::Traducir, "Traducir"), (Seccion::Progreso, "Progreso")] {
                if ui.selectable_label(self.seccion == s, texto).clicked() { self.seccion = s; }
            }
        });
        ui.add_space(4.0);
        match self.seccion {
            Seccion::Conversar => {}
            Seccion::Lecciones => return self.lista_lecciones(ui),
            Seccion::Escuchar => return self.lista_textos(ui, &ESCUCHAR, "Oyes un diálogo, respondes y escribes una frase de oído"),
            Seccion::Leer => return self.lista_textos(ui, &LEER, "Lees un texto corto y respondes tres preguntas"),
            Seccion::Escribir => return self.lista_tareas(ui),
            Seccion::Vocabulario => return self.lista_vocabulario(ui),
            Seccion::Traducir => return self.traducir(ui),
            Seccion::Progreso => return self.progreso(ui),
        }

        ui.horizontal(|ui| {
            ui.label(suave(ui, "Profesor:"));
            ui.spacing_mut().item_spacing.x = 4.0;
            for (nube, nombre) in [(false, "En este PC"), (true, "En la nube")] {
                if ui.selectable_label(self.nube == nube, nombre).clicked() && self.nube != nube { self.elegir_profesor(nube); }
            }
        });
        ui.label(suave(ui, if self.nube {
            "Conversa mejor, pero necesita internet y gasta tu cuota de Antigravity. El texto de lo que dices se envía a Google, que puede revisarlo: no cuentes nada confidencial. Tu voz no se envía."
        } else {
            "Funciona sin internet y nada de lo que dices sale de este ordenador."
        }).small());
        ui.add_space(4.0);

        let hueco = 12.0;
        let columnas = if ui.available_width() >= 620.0 { 2 } else { 1 };
        let ancho = (ui.available_width() - hueco * (columnas - 1) as f32) / columnas as f32;
        let mut elegida = None;
        let del_nivel: Vec<_> = del_nivel(self.nivel).collect();
        for grupo in del_nivel.chunks(columnas) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = hueco;
                for s in grupo {
                    let i = SITUACIONES.iter().position(|x| x.clave == s.clave).unwrap();
                    let mut pie = match s.turnos() { 0 => "Sin límite".to_owned(), n => format!("{n} respuestas") };
                    match self.veces[i] {
                        0 => {}
                        1 => pie.push_str("  ·  Practicada 1 vez"),
                        n => pie.push_str(&format!("  ·  Practicada {n} veces")),
                    }
                    if tarjeta_boton(ui, s.nombre, s.descripcion, &pie, false, ancho) { elegida = Some(*s); }
                }
            });
            ui.add_space(4.0);
        }
        if let Some(s) = elegida { self.conversar(s); }
        ui.add_space(8.0);
        ui.label(suave(ui, "Usa auriculares: así el micrófono no oye al profesor. Tu voz no sale de este ordenador."));
    }

    fn lista_lecciones(&mut self, ui: &mut Ui) {
        let mut elegida = None;
        let mut siguiente = true;
        for l in lecciones::del_nivel(self.nivel) {
            let hecha = self.hechas.get(l.clave);
            let mut pie = format!("{} ejercicios", l.ejercicios.len());
            // La primera sin hacer se destaca: así no hay que decidir por dónde seguir.
            let toca = hecha.is_none() && std::mem::take(&mut siguiente);
            match hecha {
                Some((a, t)) => pie = format!("✔ Hecha: {a} de {t} bien"),
                None if toca => pie.push_str("  ·  Te toca esta"),
                None => {}
            }
            if tarjeta_boton(ui, &format!("Puedo {}", l.puedo), l.tema, &pie, toca, ui.available_width()) { elegida = Some(l); }
            ui.add_space(4.0);
        }
        if let Some(l) = elegida { self.leccion(l); }
    }

    fn progreso(&mut self, ui: &mut Ui) {
        let (mut examinar, mut practicar) = (None, None);
        // Solo una acción destacada: la primera prueba sin hacer.
        let primera = HABILIDADES.into_iter().find(|h| self.pruebas[*h as usize].is_empty());
        for h in HABILIDADES {
            let pruebas = &self.pruebas[h as usize];
            let nivel = self.por_practicar(h);
            let (hechas, total) = self.actividades(h, nivel);
            tarjeta(ui, |ui| {
                ui.label(RichText::new(h.nombre()).size(18.0));
                match pruebas.first() {
                    None => { ui.label(suave(ui, "Aún no sabes tu nivel: haz la prueba.")); }
                    Some((n, fecha)) => {
                        let antes = pruebas.get(1).map(|p| format!("  ·  Antes: {}", p.0.checked_sub(1).map_or("sin superar A1", |n| NIVELES[n].clave)));
                        ui.label(superado(*n));
                        ui.label(suave(ui, format!("Prueba del {fecha}{}", antes.unwrap_or_default())).small());
                    }
                }
                ui.add_space(4.0);
                ui.add(ProgressBar::new(hechas as f32 / total as f32).desired_height(6.0));
                let que = if h == Habilidad::Hablar { "Lecciones" } else { "Actividades" };
                ui.label(suave(ui, format!("{que} de {}: {hechas} de {total} hechas", NIVELES[nivel].clave)).small());
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    let boton = if primera == Some(h) { principal(ui, "Hacer la prueba") }
                        else { egui::Button::new(if pruebas.is_empty() { "Hacer la prueba" } else { "Repetir la prueba" }) };
                    if ui.add(boton).clicked() { examinar = Some(h); }
                    if ui.button(format!("Practicar {}", NIVELES[nivel].clave)).clicked() { practicar = Some(h); }
                });
            });
            ui.add_space(4.0);
        }
        let (charlas, repaso, aprendidas) = self.resumen;
        ui.add_space(4.0);
        ui.label(format!("Conversaciones: {charlas}  ·  Frases en repaso: {repaso}  ·  Ya aprendidas: {aprendidas}"));
        ui.label(suave(ui, "El nivel es orientativo: no equivale a un examen oficial. Las preguntas son siempre las mismas, así que espera unas semanas antes de repetir una prueba.").small());
        ui.add_space(12.0);
        if let Some(h) = examinar { self.examinar(h); } else if let Some(h) = practicar { self.practicar(h); }
    }

    fn pantalla_prueba(&mut self, ui: &mut Ui) {
        let (mut salir, mut empezar, mut otra_vez, mut practicar) = (false, false, false, false);
        let mut respuesta = None;
        let (listo, sonando) = (self.listo, self.esperando || self.estado == Estado::Hablando);
        let Pantalla::Prueba(p) = &mut self.pantalla else { return };
        let h = p.examen.habilidad;
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(format!("Prueba de nivel: {}", h.nombre().to_lowercase())).size(22.0));
                if p.empezada && p.resultado.is_none() {
                    ui.add(ProgressBar::new(p.examen.i as f32 / POR_NIVEL as f32).desired_height(6.0).desired_width(220.0));
                    ui.label(suave(ui, format!("Parte {}  ·  Pregunta {}", p.examen.nivel + 1, p.examen.i + 1)).small());
                }
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if p.resultado.is_none() { salir = ui.button("Dejar la prueba").on_hover_text("No se guarda el resultado").clicked(); }
            });
        });
        ui.add_space(16.0);

        if let Some(n) = p.resultado {
            tarjeta(ui, |ui| {
                ui.label(RichText::new(superado(n)).size(24.0));
                ui.label(if n == NIVELES.len() { "Es lo más alto que mide esta prueba. Sigue practicando C1.".to_owned() }
                    else { format!("Lo siguiente es practicar {}.", NIVELES[n].clave) });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let siguiente = NIVELES[n.min(NIVELES.len() - 1)].clave;
                    practicar = ui.add(principal(ui, format!("Practicar {siguiente}"))).clicked();
                    salir = ui.button("Ver mi progreso").clicked();
                });
            });
            ui.add_space(8.0);
            ui.label(suave(ui, match h {
                Habilidad::Escribir => "Mide la gramática al escribir, no la redacción de textos largos.",
                Habilidad::Hablar => "Mide si entiendes y construyes frases habladas. No mide la pronunciación, y un fallo del micrófono puede bajarte el nivel.",
                _ => "Es orientativo: son pocas preguntas y no equivale a un examen oficial.",
            }).small());
        } else if !p.empezada {
            tarjeta(ui, |ui| {
                ui.add(egui::Label::new(RichText::new(h.instrucciones()).size(18.0)).wrap());
                ui.add_space(8.0);
                ui.label("Empieza fácil y se va complicando. Termina sola cuando ya resulta difícil: es normal fallar al final.");
                ui.label("No verás si aciertas hasta terminar. Si no sabes una respuesta, dilo: adivinar daría un nivel que no es el tuyo.");
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    empezar = ui.add_enabled(listo, principal(ui, "Empezar")).clicked();
                    if !listo { ui.label(suave(ui, "Preparando la voz…")); }
                });
            });
        } else {
            let item = p.examen.item();
            tarjeta(ui, |ui| {
                match item {
                    Item::Oir(..) => {
                        ui.horizontal(|ui| {
                            let texto = if p.sonadas < 2 { "Oír otra vez" } else { "Ya la oíste dos veces" };
                            otra_vez = ui.add_enabled(!sonando && p.sonadas < 2, egui::Button::new(texto)).clicked();
                            if sonando { ui.label(suave(ui, "Escucha…")); }
                        });
                    }
                    Item::Leer(t, _) => { ui.add(egui::Label::new(RichText::new(*t).size(20.0)).wrap()); }
                    Item::Hueco(t, _) => {
                        ui.add(egui::Label::new(RichText::new(*t).size(20.0)).wrap());
                        ui.add_space(8.0);
                        let r = ui.add(TextEdit::singleline(&mut p.escrito).hint_text("Lo que va en el hueco").desired_width(320.0));
                        if std::mem::take(&mut self.enfocar) { r.request_focus(); }
                        if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && !p.escrito.trim().is_empty() {
                            respuesta = Some(item.bien(&p.escrito));
                        }
                    }
                    Item::Repetir(_) => {
                        ui.label(RichText::new(if sonando { "Escucha con atención…" } else { "Ahora repítela igual" }).size(20.0));
                        ui.label(suave(ui, "Si no la recuerdas entera, di lo que puedas."));
                    }
                }
                if let Some(q) = item.eleccion() {
                    ui.add_space(8.0);
                    ui.add(egui::Label::new(RichText::new(q.texto).size(18.0)).wrap());
                    for (j, o) in q.opciones.iter().enumerate() {
                        if ui.radio(p.elegida == Some(j), *o).clicked() { p.elegida = Some(j); }
                    }
                }
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if h != Habilidad::Hablar {
                    let completa = p.elegida.is_some() || !p.escrito.trim().is_empty();
                    if ui.add_enabled(completa, principal(ui, "Siguiente")).clicked() {
                        respuesta = Some(item.eleccion().map_or_else(|| item.bien(&p.escrito), |q| p.elegida == Some(q.correcta)));
                    }
                }
                let puede = h != Habilidad::Hablar || !sonando && self.estado == Estado::Libre;
                if ui.add_enabled(puede, egui::Button::new("No lo sé")).clicked() { respuesta = Some(false); }
            });
        }

        if practicar { self.practicar(h); }
        else if salir { self.ver(Seccion::Progreso); }
        else if empezar { self.empezar_prueba(); }
        else if otra_vez { self.presentar(); }
        else if let Some(bien) = respuesta { self.contestar(bien); }
    }

    fn hecha(&self, clave: &str) -> Option<String> {
        self.hechas.get(clave).map(|(a, t)| format!("✔ Hecha: {a} de {t} bien"))
    }

    fn lista_textos(&mut self, ui: &mut Ui, lista: &'static [Texto], que: &str) {
        let (mut elegido, mut siguiente) = (None, true);
        for t in lista.iter().filter(|t| t.nivel == self.nivel) {
            let hecha = self.hecha(t.clave);
            let toca = hecha.is_none() && std::mem::take(&mut siguiente);
            let pie = hecha.unwrap_or_else(|| if toca { "Te toca este" } else { "Sin hacer" }.into());
            if tarjeta_boton(ui, t.titulo, que, &pie, toca, ui.available_width()) { elegido = Some(t); }
            ui.add_space(4.0);
        }
        if let Some(t) = elegido { self.comprension(t); }
    }

    fn lista_tareas(&mut self, ui: &mut Ui) {
        let (mut elegida, mut siguiente) = (None, true);
        for t in ESCRIBIR.iter().filter(|t| t.nivel == self.nivel) {
            let hecha = self.hechas.get(t.clave).map(|(a, n)| format!("✔ Hecha: {a} de {n} frases sin errores"));
            let toca = hecha.is_none() && std::mem::take(&mut siguiente);
            let largo = format!("De {} a {} palabras", t.palabras.0, t.palabras.1);
            let pie = hecha.unwrap_or_else(|| if toca { format!("{largo}  ·  Te toca esta") } else { largo });
            if tarjeta_boton(ui, t.titulo, t.encargo, &pie, toca, ui.available_width()) { elegida = Some(t); }
            ui.add_space(4.0);
        }
        if let Some(t) = elegida { self.redactar(t); }
    }

    fn pantalla_comprension(&mut self, ui: &mut Ui) {
        let (mut leer, mut salir, mut guardar) = (None, false, false);
        let hablando = self.estado == Estado::Hablando;
        let listo = self.listo;
        let Pantalla::Comprension(c) = &mut self.pantalla else { return };
        let escucha = c.t.dictado.is_some();
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                salir = ui.button("Salir").clicked();
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    ui.add(egui::Label::new(RichText::new(c.t.titulo).size(22.0)).wrap());
                    ui.label(suave(ui, if escucha { "Escucha las veces que quieras y responde" } else { "Lee el texto y responde" }));
                });
            });
        });
        ui.add_space(8.0);

        let audio = |ui: &mut Ui, leer: &mut Option<(bool, f32)>, destacado: bool| {
            ui.horizontal_wrapped(|ui| {
                let boton = if destacado { principal(ui, "Escuchar") } else { egui::Button::new("Escuchar") };
                if ui.add_enabled(listo, boton).clicked() { *leer = Some((true, 1.0)); }
                if ui.add_enabled(listo, egui::Button::new("Más despacio")).clicked() { *leer = Some((true, 0.8)); }
                if hablando && ui.button("Callar").clicked() { *leer = Some((false, 1.0)); }
                if !listo { ui.label(suave(ui, "Preparando la voz…")); }
            });
        };
        if escucha { audio(ui, &mut leer, !c.oido); ui.add_space(8.0); }
        // El diálogo se enseña después del dictado: antes le quitaría el sentido.
        if !escucha || c.dictado_corregido || c.ver_texto {
            tarjeta(ui, |ui| {
                for (quien, linea) in c.t.lineas {
                    let texto = if escucha { format!("{}  {linea}", ["A:", "B:"][*quien]) } else { (*linea).to_owned() };
                    ui.add(egui::Label::new(RichText::new(texto).size(18.0)).wrap());
                    ui.add_space(4.0);
                }
                if !escucha { audio(ui, &mut leer, false); }
            });
            ui.add_space(4.0);
        }
        // Al escuchar, las palabras ayudan antes; no desvelan las respuestas.
        // Con espacios duros, cada palabra baja de línea junto a su traducción.
        let palabras: Vec<_> = c.t.vocabulario.iter().map(|(en, es)| format!("{en} = {es}").replace(' ', "\u{a0}")).collect();
        ui.add(egui::Label::new(suave(ui, format!("Vocabulario:  {}", palabras.join("  ·  ")))).wrap());
        ui.add_space(8.0);

        let tonos = Tonos::de(ui);
        for (i, p) in c.t.preguntas.iter().enumerate() {
            tarjeta(ui, |ui| {
                ui.add(egui::Label::new(RichText::new(format!("{}. {}", i + 1, p.texto)).size(18.0)).wrap());
                for (j, o) in p.opciones.iter().enumerate() {
                    let elegida = c.elegidas[i] == Some(j);
                    if !c.corregido {
                        if ui.radio(elegida, *o).clicked() { c.elegidas[i] = Some(j); }
                    } else if j == p.correcta {
                        let nota = if elegida { "" } else { "  (era esta)" };
                        ui.label(RichText::new(format!("✔ {o}{nota}")).color(tonos.bien));
                    } else if elegida {
                        ui.label(RichText::new(format!("✘ {o}")).color(tonos.mal).strikethrough());
                    } else {
                        ui.label(suave(ui, format!("    {o}")));
                    }
                }
            });
            ui.add_space(4.0);
        }

        if !c.corregido {
            let faltan = c.elegidas.iter().filter(|e| e.is_none()).count();
            ui.horizontal(|ui| {
                if ui.add_enabled(faltan == 0, principal(ui, "Comprobar")).clicked() {
                    c.corregido = true;
                    guardar = true;
                }
                if faltan > 0 { ui.label(suave(ui, format!("Te faltan {faltan} por responder"))); }
            });
        } else {
            if let Some(d) = c.t.dictado {
                tarjeta(ui, |ui| {
                    ui.label(RichText::new("Dictado").size(18.0));
                    if !c.dictado_corregido {
                        ui.label(suave(ui, "Escucha una frase del diálogo y escríbela. Después verás el texto completo."));
                        if ui.add_enabled(listo, egui::Button::new("Escuchar la frase")).clicked() { leer = Some((true, 0.0)); }
                        let r = ui.add(TextEdit::singleline(&mut c.dictado).hint_text("Escribe lo que oyes").desired_width(f32::INFINITY));
                        let enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                        let lleno = !c.dictado.trim().is_empty();
                        ui.horizontal_wrapped(|ui| {
                            if (ui.add_enabled(lleno, egui::Button::new("Comprobar el dictado")).clicked() || enter) && lleno {
                                c.dictado_corregido = true;
                                guardar = true;
                            }
                            if !c.ver_texto && ui.button("Ver el texto sin hacerlo").clicked() { c.ver_texto = true; }
                        });
                    } else if coincide(d, &c.dictado) {
                        ui.label(RichText::new("✔ ¡Bien!").color(tonos.bien));
                        ui.label(RichText::new(d).size(18.0));
                    } else {
                        comparada(ui, d, &c.dictado, tonos.mal, true);
                        comparada(ui, &c.dictado, d, tonos.bien, false);
                    }
                });
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                salir |= ui.add(principal(ui, "Terminar")).clicked();
                ui.label(format!("Bien: {} de {}", c.aciertos(), c.total()));
            });
        }
        ui.add_space(16.0);

        let orden = leer.map(|(sonar, ritmo)| match (sonar, c.t.dictado) {
            (false, _) => Orden::Callar,
            // Ritmo 0: solo la frase del dictado.
            (true, Some(d)) if ritmo == 0.0 => Orden::Decir(d.into()),
            _ => { c.oido = true; Orden::Leer(c.t.lineas, ritmo) }
        });
        let resultado = guardar.then(|| (c.t.clave, c.aciertos(), c.total()));
        if let Some(o) = orden { self.pedir(o); }
        if let Some((clave, a, n)) = resultado { self.con_datos(|d| d.guardar_leccion(clave, a, n)); }
        if salir { self.inicio(); }
    }

    fn pantalla_redaccion(&mut self, ui: &mut Ui) {
        let Pantalla::Redaccion(t) = self.pantalla else { return };
        let (mut salir, mut entregar) = (false, false);
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                salir = ui.button("Salir").on_hover_text("Lo que has escrito se guarda").clicked();
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    ui.add(egui::Label::new(RichText::new(t.titulo).size(22.0)).wrap());
                    ui.add(egui::Label::new(RichText::new(t.encargo).size(17.0)).wrap());
                });
            });
        });
        ui.add_space(4.0);
        ui.add(egui::Label::new(suave(ui, format!("Te puede ayudar:  {}", t.ayudas.join("   ")))).wrap());
        ui.add_space(8.0);
        let r = ui.add(TextEdit::multiline(&mut self.borrador).hint_text("Escribe en inglés").font(FontId::proportional(18.0))
            .desired_rows(9).desired_width(f32::INFINITY).margin(12.0));
        if std::mem::take(&mut self.enfocar) { r.request_focus(); }
        let n = self.borrador.split_whitespace().count();
        let (min, max) = t.palabras;
        ui.horizontal(|ui| {
            entregar = ui.add_enabled(n >= 3 && self.listo, principal(ui, "Corregir")).clicked();
            ui.label(suave(ui, match n {
                n if n < min => format!("{n} palabras. Intenta llegar a {min}"),
                n if n <= max => format!("{n} palabras. Buen tamaño"),
                n => format!("{n} palabras. Con {max} bastaba"),
            }));
            if !self.listo { ui.label(suave(ui, "Preparando al profesor…")); }
        });
        ui.label(suave(ui, "El profesor revisa la gramática frase por frase. No juzga si las ideas están bien explicadas.").small());
        if let Some(a) = &self.aviso { ui.label(RichText::new(a).color(ui.visuals().warn_fg_color)); }
        if salir { self.guardar_borrador(); self.inicio(); } else if entregar { self.entregar(); }
    }

    fn pantalla_leccion(&mut self, ui: &mut Ui) {
        let (mut decir, mut avanzar, mut salir, mut charla, mut guardar) = (None, false, false, None, None);
        let Pantalla::Leccion(c) = &mut self.pantalla else { return };
        let total = c.l.ejercicios.len();
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            // El botón reserva su sitio primero: un título largo baja de línea y no lo empuja.
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                if c.paso <= total { salir = ui.button("Salir").clicked(); }
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    ui.add(egui::Label::new(RichText::new(format!("Puedo {}", c.l.puedo)).size(19.0)).wrap());
                    ui.add(ProgressBar::new(c.paso.saturating_sub(1) as f32 / total as f32).desired_height(6.0).desired_width(220.0));
                    let donde = match c.paso { 0 => "Explicación".to_owned(), n if n <= total => format!("Ejercicio {n} de {total}"), _ => "Terminada".to_owned() };
                    ui.label(suave(ui, donde).small());
                });
            });
        });
        ui.add_space(12.0);
        let t = Tonos::de(ui);
        let enter = ui.memory(|m| m.focused()).is_none() && ui.input(|i| i.key_pressed(Key::Enter));

        if c.paso == 0 {
            ui.label(RichText::new(c.l.tema).size(22.0));
            for p in c.l.explicacion { ui.add(egui::Label::new(RichText::new(*p).size(17.0)).wrap()); ui.add_space(2.0); }
            ui.add_space(8.0);
            for (en, es) in c.l.ejemplos {
                tarjeta(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button("Escuchar").clicked() { decir = Some((*en).to_owned()); }
                            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                                ui.add(egui::Label::new(RichText::new(*en).size(18.0)).wrap());
                                ui.label(suave(ui, *es));
                            });
                        });
                    });
                });
            }
            ui.add_space(12.0);
            avanzar = ui.add(principal(ui, "Empezar los ejercicios")).clicked() || enter;
            ui.add_space(12.0);
        } else if let Some(e) = c.ejercicio() {
            tarjeta(ui, |ui| {
                match e {
                    Ejercicio::Repetir(f) => {
                        ui.label(suave(ui, "Escucha y repite"));
                        ui.add(egui::Label::new(RichText::new(*f).size(22.0)).wrap());
                    }
                    Ejercicio::Decir(es, _) => {
                        ui.label(suave(ui, "Dilo en inglés"));
                        ui.add(egui::Label::new(RichText::new(*es).size(22.0)).wrap());
                    }
                }
                ui.add_space(8.0);
                let Some((dicho, acierto)) = c.respuesta.clone() else {
                    if matches!(e, Ejercicio::Repetir(_)) && ui.button("Escuchar otra vez").clicked() { decir = Some(e.modelo().to_owned()); }
                    return;
                };
                let correcta = acierto.unwrap_or(e.modelo());
                if acierto.is_some() {
                    ui.label(RichText::new("✔ ¡Bien!").color(t.bien).size(18.0));
                    ui.add(egui::Label::new(RichText::new(correcta).size(18.0)).wrap());
                } else {
                    ui.label(suave(ui, "Entendí").small());
                    comparada(ui, correcta, &dicho, t.mal, true);
                    ui.add_space(4.0);
                    ui.label(suave(ui, "Una forma correcta").small());
                    comparada(ui, &dicho, correcta, t.bien, false);
                    ui.checkbox(&mut c.guardar, "Repasar otro día");
                }
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    if ui.add(principal(ui, "Siguiente")).clicked() || enter {
                        avanzar = true;
                        if acierto.is_some() { c.aciertos += 1; }
                        else if c.guardar { guardar = Some((dicho.clone(), correcta)); }
                    }
                    if ui.button("Escuchar").clicked() { decir = Some(correcta.to_owned()); }
                    if acierto.is_none() {
                        if ui.button("Intentar otra vez").clicked() { c.respuesta = None; }
                        if ui.button("La dije bien").on_hover_text("Si el programa te entendió mal o tu forma también es correcta").clicked() {
                            c.aciertos += 1;
                            avanzar = true;
                        }
                    }
                });
            });
        } else {
            ui.vertical_centered(|ui| {
                ui.add_space(32.0);
                ui.heading("Lección terminada");
                ui.label(format!("Bien: {} de {total}.", c.aciertos));
                ui.label(suave(ui, "Ahora úsalo hablando: es lo que hace que se quede."));
                ui.add_space(12.0);
                if ui.add(principal(ui, "Usarlo en una conversación")).clicked() || enter { charla = Some(&c.l.charla); }
                salir = ui.button("Volver a las lecciones").clicked();
            });
        }

        if let Some((dicho, correcta)) = guardar { self.con_datos(|d| d.guardar_error(&dicho, correcta)); }
        if avanzar { self.paso_siguiente(); }
        else if let Some(s) = charla { self.conversar(s); }
        else if salir { self.inicio(); }
        else if let Some(t) = decir { self.pedir(Orden::Decir(t)); }
    }

    fn cabecera_charla(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(format!("{}  ·  {}", self.situacion.nombre, NIVELES[self.nivel].clave)).size(19.0));
                if self.empezada {
                    ui.label(suave(ui, if self.en_nube { "Profesor en la nube: se envía tu texto" } else { "Profesor en este PC" }).small());
                }
                let total = self.situacion.turnos();
                if total > 0 {
                    let n = self.progreso.min(total);
                    ui.add(ProgressBar::new(n as f32 / total as f32).desired_height(6.0).desired_width(220.0));
                    ui.label(suave(ui, format!("Respuesta {n} de {total}")).small());
                } else {
                    ui.label(suave(ui, "Sin límite: termina cuando quieras").small());
                }
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let hablo = self.burbujas.iter().any(|b| b.mia);
                let fin = hablo && self.situacion.turnos() > 0 && self.progreso >= self.situacion.turnos();
                let texto = if hablo { "Terminar y ver correcciones" } else { "Volver al inicio" };
                let boton = if fin { principal(ui, texto) } else { egui::Button::new(texto) };
                if ui.add(boton).clicked() { self.terminar(); }
            });
        });
    }

    fn conversacion(&mut self, ui: &mut Ui) {
        if self.burbujas.is_empty() {
            ui.add_space(ui.available_height() * 0.35);
            ui.vertical_centered(|ui| {
                ui.spinner();
                ui.label(suave(ui, if self.listo { "El profesor va a saludarte…" } else { "Preparando la voz y al profesor…" }));
            });
            return;
        }
        ScrollArea::vertical().auto_shrink(false).stick_to_bottom(true).show(ui, |ui| {
            columna(ui, |ui| {
                ui.add_space(12.0);
                for b in &self.burbujas { burbuja(ui, b); }
            });
        });
    }

    /// El micrófono y todo lo que se puede hacer ahora. Lo comparten la charla y el repaso.
    fn controles(&mut self, ui: &mut Ui) {
        let charla = matches!(self.pantalla, Pantalla::Charla);
        // En la prueba hay que oír la frase entera, y no vale escribirla.
        let prueba = matches!(self.pantalla, Pantalla::Prueba(_));
        let ocupado = !self.listo || self.esperando || prueba && self.estado == Estado::Hablando || charla && !self.empezada
            || matches!(self.estado, Estado::Pensando | Estado::Transcribiendo | Estado::Corrigiendo);
        let grabando = self.estado == Estado::Grabando;
        let hablando = self.estado == Estado::Hablando;

        if let Some(a) = self.aviso.clone() {
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Entendido").clicked() { self.aviso = None; }
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.add(egui::Label::new(RichText::new(a).color(ui.visuals().warn_fg_color)).wrap());
                    });
                });
            });
        }

        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 92.0), Sense::hover());
        let mut pulsado = boton_micro(ui, rect.center(), ocupado, grabando, self.nucleo.as_ref().map_or(0.4, |n| n.volumen.leer()));
        // Espacio, sin contar la repetición de la tecla ni cuando se escribe o se navega con Tab.
        if ui.memory(|m| m.focused()).is_none() {
            pulsado |= ui.input_mut(|i| {
                let antes = i.events.len();
                i.events.retain(|e| !matches!(e, Event::Key { key: Key::Space, pressed: true, repeat: false, .. }));
                i.events.len() < antes
            });
        }
        if pulsado && !ocupado {
            self.esperando = true;
            self.aviso = None;
            self.pedir(if grabando { Orden::Terminar } else { Orden::Grabar });
        }
        if grabando && ui.input(|i| i.key_pressed(Key::Escape)) { self.pedir(Orden::CancelarGrabacion); }

        // A los lados del micrófono, lo secundario; no se mueve de sitio al cambiar de estado.
        let lado = |izquierda: bool| {
            let c = rect.center().x;
            if izquierda { Rect::from_min_max(rect.min, pos2(c - 60.0, rect.max.y)) }
            else { Rect::from_min_max(pos2(c + 60.0, rect.min.y), rect.max) }
        };
        ui.scope_builder(UiBuilder::new().max_rect(lado(true)).layout(Layout::right_to_left(Align::Center)), |ui| {
            if charla {
                let ultima = self.burbujas.iter().rev().find(|b| !b.mia).map(|b| b.texto.clone());
                if ui.add_enabled(!ocupado && !grabando && ultima.is_some(), egui::Button::new("Repetir")).clicked() {
                    self.pedir(Orden::Decir(ultima.unwrap()));
                }
            }
        });
        ui.scope_builder(UiBuilder::new().max_rect(lado(false)).layout(Layout::left_to_right(Align::Center)), |ui| {
            if grabando {
                if ui.button("Cancelar").on_hover_text("Escape").clicked() { self.pedir(Orden::CancelarGrabacion); }
            } else if prueba {
            } else if hablando {
                if ui.button("Callar").clicked() { self.pedir(Orden::Callar); }
            } else if ui.add_enabled(!ocupado, egui::Button::new("Escribir").selected(self.escrito.is_some())).clicked() {
                self.escrito = if self.escrito.is_some() { None } else { Some(String::new()) };
                self.enfocar = true;
            }
        });

        // Los lados pueden quedar vacíos: el texto va siempre debajo del micrófono.
        ui.advance_cursor_after_rect(rect);
        ui.vertical_centered(|ui| {
            let texto = if !self.listo { "Preparando la voz y al profesor…".to_owned() }
            else if self.esperando || charla && !self.empezada { "Un momento…".to_owned() }
            else {
                match self.estado {
                    Estado::Libre => "Pulsa el micrófono o la barra espaciadora para hablar".to_owned(),
                    Estado::Hablando if prueba => "Escucha la frase entera".to_owned(),
                    Estado::Hablando => "Escucha. Pulsa el micrófono si quieres responder ya".to_owned(),
                    Estado::Grabando => {
                        let s = self.grabando_desde.elapsed().as_secs();
                        format!("Te escucho  {}:{:02}  ·  Pulsa otra vez al terminar", s / 60, s % 60)
                    }
                    Estado::Transcribiendo => "Entendiendo lo que dijiste…".to_owned(),
                    Estado::Pensando => "El profesor está pensando…".to_owned(),
                    Estado::Corrigiendo => "Terminando de revisar la conversación anterior…".to_owned(),
                }
            };
            ui.label(texto);
        });
        if grabando { ui.ctx().request_repaint_after(Duration::from_millis(40)); }

        if let Some(t) = &mut self.escrito {
            let mut enviar = false;
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    enviar = ui.add_enabled(!ocupado && !t.trim().is_empty(), egui::Button::new("Enviar")).clicked();
                    let r = ui.add(TextEdit::singleline(t).hint_text("Escribe en inglés").desired_width(f32::INFINITY));
                    if std::mem::take(&mut self.enfocar) { r.request_focus(); }
                    enviar |= !ocupado && !t.trim().is_empty() && r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                });
            });
            if enviar {
                let t = t.trim().to_owned();
                self.escrito = Some(String::new());
                self.enfocar = true;
                self.esperando = charla;
                self.pedir(Orden::Escribir(t));
            }
        }
        ui.add_space(6.0);
    }

    fn pantalla_correcciones(&mut self, ui: &mut Ui) {
        ui.add_space(24.0);
        ui.heading("Tus correcciones");
        let n = self.correcciones.len();
        if !self.revisado {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(match self.revisando {
                    Some(1) => "Revisando 1 frase…".to_owned(),
                    Some(f) => format!("Revisando {f} frases…"),
                    None => "Un momento…".to_owned(),
                });
            });
        } else if n == 0 && self.sin_revisar == 0 {
            ui.label("Muy bien: no encontré errores de gramática.");
        } else if n > 0 {
            ui.label(suave(ui, if self.tarea.is_some() { "Quita la marca de las que no quieras repasar. El profesor también puede equivocarse." }
                else { "Quita la marca si no lo dijiste así: a veces el programa entiende mal una palabra." }));
        }
        if self.sin_revisar > 0 {
            ui.label(RichText::new(format!("No pude revisar {} de tus frases.", self.sin_revisar)).color(ui.visuals().warn_fg_color));
        }
        if let Some(a) = &self.aviso { ui.label(RichText::new(a).color(ui.visuals().warn_fg_color)); }
        ui.add_space(8.0);
        let mut decir = None;
        for c in &mut self.correcciones {
            tarjeta(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(suave(ui, if self.tarea.is_some() { "Escribiste" } else { "Dijiste" }).small());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.checkbox(&mut c.guardar, "Repasar otro día");
                    });
                });
                let t = Tonos::de(ui);
                comparada(ui, &c.correcto, &c.dicho, t.mal, true);
                ui.add_space(4.0);
                ui.label(suave(ui, "Mejor").small());
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("Escuchar").clicked() { decir = Some(c.correcto.clone()); }
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| comparada(ui, &c.dicho, &c.correcto, t.bien, false));
                    });
                });
            });
            ui.add_space(4.0);
        }
        if let Some(t) = decir { self.pedir(Orden::Decir(t)); }
    }

    fn pie_correcciones(&mut self, ui: &mut Ui) {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let marcadas = self.correcciones.iter().filter(|c| c.guardar).count();
            if marcadas > 0 {
                let texto = match marcadas {
                    1 => "Guardar 1 frase para repasar".to_owned(),
                    n => format!("Guardar {n} frases para repasar"),
                };
                if ui.add_enabled(self.revisado, principal(ui, texto)).clicked() {
                    let v = self.correcciones.drain(..).filter(|c| c.guardar).map(|c| (c.dicho, c.correcto)).collect();
                    self.pedir(Orden::GuardarErrores(v));
                    self.inicio();
                }
                if ui.button("Salir sin guardar").clicked() { self.inicio(); }
            } else if ui.add(principal(ui, "Volver al inicio")).clicked() {
                self.inicio();
            }
        });
        ui.add_space(6.0);
    }

    fn pantalla_repaso(&mut self, ui: &mut Ui) {
        let (mut decir, mut resultado, mut borrar, mut salir) = (None, None, false, false);
        let Pantalla::Repaso(r) = &mut self.pantalla else { return };
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new("Repaso").size(19.0));
                let (n, total) = (r.i.min(r.frases.len()), r.frases.len());
                ui.add(ProgressBar::new(n as f32 / total as f32).desired_height(6.0).desired_width(220.0));
                ui.label(suave(ui, if n < total { format!("Frase {} de {total}", n + 1) } else { "Terminado".into() }).small());
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if r.i < r.frases.len() { salir = ui.button("Dejarlo para luego").clicked(); }
            });
        });
        ui.add_space(20.0);
        if let Some(f) = r.frases.get(r.i) {
            tarjeta(ui, |ui| {
                ui.label(suave(ui, "Otro día dijiste").small());
                ui.label(RichText::new(&f.dicho).size(20.0));
                ui.add_space(8.0);
                let t = Tonos::de(ui);
                match &r.respuesta {
                    None => { ui.label("Tiene un error. ¿Cómo se dice bien?"); }
                    Some((ahora, bien)) => {
                        if *bien {
                            ui.label(RichText::new("✔ ¡Bien!").color(t.bien).size(18.0));
                        } else {
                            ui.label(suave(ui, "Ahora entendí").small());
                            comparada(ui, &f.correcto, ahora, t.mal, true);
                            ui.add_space(4.0);
                            ui.label(suave(ui, "La frase correcta es").small());
                        }
                        comparada(ui, if *bien { &f.correcto } else { ahora }, &f.correcto, t.bien, false);
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if ui.add(principal(ui, "Siguiente")).clicked()
                                || ui.memory(|m| m.focused()).is_none() && ui.input(|i| i.key_pressed(Key::Enter)) { resultado = Some(*bien); }
                            if ui.button("Escuchar").clicked() { decir = Some(f.correcto.clone()); }
                            if !bien && ui.button("La dije bien").on_hover_text("Si el programa te entendió mal o tu forma también es correcta").clicked() {
                                resultado = Some(true);
                            }
                        });
                    }
                }
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if r.borrar {
                    ui.label("¿Quitar esta frase del repaso para siempre?");
                    borrar = ui.button("Sí, quitarla").clicked();
                    if ui.button("No").clicked() { r.borrar = false; }
                } else if ui.add(egui::Button::new(suave(ui, "Quitar esta frase").small()).frame(false)).clicked() {
                    r.borrar = true;
                }
            });
        } else {
            ui.vertical_centered(|ui| {
                ui.add_space(40.0);
                ui.heading("Repaso terminado");
                ui.label(format!("Bien: {} de {}. Las que fallaste vuelven mañana.", r.aciertos, r.frases.len()));
                ui.add_space(12.0);
                salir = ui.add(principal(ui, "Volver al inicio")).clicked();
            });
        }

        if let Some(bien) = resultado {
            let e = r.frases[r.i].clone();
            r.aciertos += bien as usize;
            self.avanzar();
            self.con_datos(|d| d.repasado(&e, bien));
        } else if borrar {
            let e = r.frases.remove(r.i);
            r.i = r.i.wrapping_sub(1);
            self.avanzar();
            self.con_datos(|d| d.borrar_error(e.id));
        } else if salir {
            self.inicio();
        }
        if let Some(t) = decir { self.pedir(Orden::Decir(t)); }
    }

    fn avanzar(&mut self) {
        let Pantalla::Repaso(r) = &mut self.pantalla else { return };
        r.i = r.i.wrapping_add(1);
        (r.respuesta, r.borrar) = (None, false);
        let fin = r.i >= r.frases.len();
        let vacio = r.frases.is_empty();
        self.pedir(Orden::Callar);
        if vacio { self.inicio(); } else if fin { self.pedir(Orden::Dejar); }
    }

    pub fn dibujar(&mut self, ui: &mut Ui) {
        if let Some(e) = self.fallo.clone() {
            CentralPanel::default().show(ui, |ui| columna(ui, |ui| {
                ui.add_space(60.0);
                ui.heading("No se puede empezar");
                ui.label(RichText::new(e).color(ui.visuals().error_fg_color));
                ui.label("Corrige el problema y vuelve a abrir la aplicación. Tus datos guardados siguen ahí.");
            }));
            return;
        }
        match &self.pantalla {
            Pantalla::Inicio => {
                Panel::bottom("estado").show(ui, |ui| columna(ui, |ui| {
                    ui.horizontal(|ui| {
                        if let Some(a) = &self.aviso {
                            ui.label(RichText::new(a).color(ui.visuals().warn_fg_color));
                        } else if self.listo {
                            ui.label(suave(ui, "Todo listo").small());
                        } else {
                            ui.add(egui::Spinner::new().size(14.0));
                            ui.label(suave(ui, "Preparando la voz y al profesor. Ya puedes elegir.").small());
                        }
                    });
                }));
                CentralPanel::default().show(ui, |ui| {
                    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| columna(ui, |ui| self.pantalla_inicio(ui)));
                });
            }
            Pantalla::Charla => {
                Panel::top("cabecera").show(ui, |ui| columna(ui, |ui| {
                    ui.add_space(8.0);
                    self.cabecera_charla(ui);
                    ui.add_space(4.0);
                }));
                Panel::bottom("controles").show(ui, |ui| columna(ui, |ui| self.controles(ui)));
                CentralPanel::default().show(ui, |ui| self.conversacion(ui));
            }
            Pantalla::Correcciones => {
                Panel::bottom("pie").show(ui, |ui| columna(ui, |ui| self.pie_correcciones(ui)));
                CentralPanel::default().show(ui, |ui| {
                    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| columna(ui, |ui| self.pantalla_correcciones(ui)));
                });
            }
            Pantalla::Prueba(p) => {
                if p.examen.habilidad == Habilidad::Hablar && p.empezada && p.resultado.is_none() {
                    Panel::bottom("controles").show(ui, |ui| columna(ui, |ui| self.controles(ui)));
                }
                CentralPanel::default().show(ui, |ui| {
                    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| columna(ui, |ui| self.pantalla_prueba(ui)));
                });
            }
            Pantalla::Comprension(_) => {
                CentralPanel::default().show(ui, |ui| {
                    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| columna(ui, |ui| self.pantalla_comprension(ui)));
                });
            }
            Pantalla::Vocabulario(_) => {
                CentralPanel::default().show(ui, |ui| {
                    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| columna(ui, |ui| self.pantalla_vocabulario(ui)));
                });
            }
            Pantalla::Redaccion(_) => {
                CentralPanel::default().show(ui, |ui| {
                    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| columna(ui, |ui| self.pantalla_redaccion(ui)));
                });
            }
            Pantalla::Leccion(c) => {
                if c.ejercicio().is_some() && c.respuesta.is_none() {
                    Panel::bottom("controles").show(ui, |ui| columna(ui, |ui| self.controles(ui)));
                }
                CentralPanel::default().show(ui, |ui| {
                    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| columna(ui, |ui| self.pantalla_leccion(ui)));
                });
            }
            Pantalla::Repaso(r) => {
                if r.respuesta.is_none() && r.i < r.frases.len() {
                    Panel::bottom("controles").show(ui, |ui| columna(ui, |ui| self.controles(ui)));
                }
                CentralPanel::default().show(ui, |ui| {
                    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| columna(ui, |ui| self.pantalla_repaso(ui)));
                });
            }
        }
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        if let Some(p) = self.paletas.as_ref().and_then(|r| r.try_iter().last()) { tema::colores(ctx, Some(p)); }
        while let Ok(e) = self.eventos.try_recv() { self.recibir(e); }
    }

    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.dibujar(ui);
    }

    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.guardar_borrador();
    }
}

// --- Piezas ---

fn superado(niveles: usize) -> String {
    match niveles.checked_sub(1) {
        Some(n) => format!("Nivel superado: {}", NIVELES[n].clave),
        None => "Empiezas desde A1".into(),
    }
}

/// Contenido centrado, con un ancho cómodo de leer.
fn columna(ui: &mut Ui, f: impl FnOnce(&mut Ui)) {
    let r = ui.available_rect_before_wrap();
    let ancho = (r.width() - 24.0).min(COLUMNA);
    let dentro = Rect::from_min_size(pos2(r.center().x - ancho / 2.0, r.top()), vec2(ancho, r.height()));
    ui.scope_builder(UiBuilder::new().max_rect(dentro), |ui| {
        ui.set_width(ancho);
        f(ui);
    });
}

fn tarjeta(ui: &mut Ui, f: impl FnOnce(&mut Ui)) {
    Frame::new().fill(Tonos::de(ui).tarjeta).corner_radius(10).inner_margin(16).show(ui, |ui| {
        ui.set_width(ui.available_width());
        f(ui);
    });
}

/// Toda la tarjeta es el botón: un blanco grande y accesible con Tab.
fn tarjeta_boton(ui: &mut Ui, titulo: &str, descripcion: &str, pie: &str, destacada: bool, ancho: f32) -> bool {
    let g = ui.painter().layout(descripcion.to_owned(), FontId::proportional(14.0), color_suave(ui), ancho - 28.0);
    let alto = (g.size().y + 85.0).max(104.0);
    let (rect, r) = ui.allocate_exact_size(vec2(ancho, alto), Sense::click());
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, titulo));
    let activo = r.hovered() || r.has_focus();
    let t = Tonos::de(ui);
    let borde = if activo || destacada { Stroke::new(2.0, t.acento) } else { ui.visuals().widgets.inactive.bg_stroke };
    let p = ui.painter();
    p.rect(rect, 10.0, t.tarjeta, borde, StrokeKind::Inside);
    let dentro = rect.shrink(14.0);
    let texto = ui.visuals().text_color();
    p.text(dentro.min, Align2::LEFT_TOP, titulo, FontId::proportional(18.0), texto);
    p.galley(dentro.min + vec2(0.0, 27.0), g, texto);
    p.text(dentro.left_bottom(), Align2::LEFT_BOTTOM, pie, FontId::proportional(13.0), color_suave(ui));
    r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

fn burbuja(ui: &mut Ui, b: &Burbuja) {
    let t = Tonos::de(ui);
    let (total, margen) = (ui.available_width(), vec2(16.0, 11.0));
    let texto = ui.visuals().text_color();
    // El modelo a veces separa las frases con saltos de línea.
    let limpio = b.texto.split_whitespace().collect::<Vec<_>>().join(" ");
    let g = ui.painter().layout(limpio, FontId::proportional(18.0), texto, total * 0.8 - 2.0 * margen.x);
    let quien = if b.mia { "Tú" } else { "Profesor" };
    let tam = g.size() + 2.0 * margen;
    let (rect, r) = ui.allocate_exact_size(vec2(total, tam.y + 20.0), Sense::hover());
    r.widget_info(|| WidgetInfo::labeled(Role::Label, true, format!("{quien}: {}", b.texto)));
    let x = if b.mia { rect.right() - tam.x } else { rect.left() };
    let caja = Rect::from_min_size(pos2(x, rect.top() + 18.0), tam);
    let (alinea, borde) = if b.mia { (Align2::RIGHT_TOP, rect.right_top()) } else { (Align2::LEFT_TOP, rect.left_top()) };
    ui.painter().text(borde, alinea, quien, FontId::proportional(13.0), color_suave(ui));
    ui.painter().rect_filled(caja, 12.0, if b.mia { t.burbuja } else { t.tarjeta });
    ui.painter().galley(caja.min + margen, g, texto);
    ui.add_space(6.0);
}

/// `texto` con las palabras que no están en `otro` resaltadas; tachadas si `tachar`.
fn comparada(ui: &mut Ui, otro: &str, texto: &str, color: Color32, tachar: bool) {
    let mut job = LayoutJob::default();
    let fuente = FontId::proportional(18.0);
    for (i, (p, nueva)) in cambios(otro, texto).into_iter().enumerate() {
        let mut f = TextFormat::simple(fuente.clone(), if nueva { color } else { ui.visuals().text_color() });
        // No solo color: también una marca que se ve sin distinguir rojo y verde.
        if nueva && tachar { f.strikethrough = Stroke::new(1.5, color); }
        if nueva && !tachar { f.underline = Stroke::new(1.5, color); }
        if i > 0 { job.append(" ", 0.0, TextFormat::simple(fuente.clone(), color)); }
        job.append(p, 0.0, f);
    }
    ui.add(egui::Label::new(job).wrap());
}

fn boton_micro(ui: &mut Ui, centro: Pos2, ocupado: bool, grabando: bool, nivel: f32) -> bool {
    const RADIO: f32 = 36.0;
    let rect = Rect::from_center_size(centro, vec2(RADIO, RADIO) * 2.0);
    let r = ui.interact(rect, ui.scope_id().with("micro"), if ocupado { Sense::hover() } else { Sense::click() });
    let nombre = if grabando { "Terminar de hablar" } else { "Hablar" };
    r.widget_info(|| WidgetInfo::labeled(Role::Button, !ocupado, nombre));
    let t = Tonos::de(ui);
    let apagado = ui.visuals().widgets.inactive.weak_bg_fill;
    let (fondo, tinta) = if ocupado { (apagado, color_suave(ui)) }
        else if grabando { (t.grabando, t.sobre_grabando) }
        else { (t.acento, t.sobre_acento) };
    let p = ui.painter();
    if grabando {
        // El anillo crece con la voz: se ve que el micrófono oye.
        let halo = (nivel.sqrt() * 14.0).min(10.0);
        p.circle_filled(centro, RADIO + halo, t.grabando.gamma_multiply(0.35));
    }
    p.circle_filled(centro, RADIO, fondo);
    if !ocupado && (r.hovered() || r.has_focus()) {
        p.circle_stroke(centro, RADIO + 4.0, Stroke::new(2.0, fondo));
    }
    if ocupado {
        ui.put(Rect::from_center_size(centro, vec2(28.0, 28.0)), egui::Spinner::new().size(28.0).color(tinta));
    } else if grabando {
        p.rect_filled(Rect::from_center_size(centro, vec2(22.0, 22.0)), 4.0, tinta);
    } else {
        let trazo = Stroke::new(3.0, tinta);
        p.rect_filled(Rect::from_center_size(centro - vec2(0.0, 6.0), vec2(13.0, 23.0)), 6.5, tinta);
        let arco: Vec<Pos2> = (0..=16).map(|i| {
            let a = std::f32::consts::PI * i as f32 / 16.0;
            centro + vec2(a.cos() * 12.0, a.sin() * 12.0 - 3.0)
        }).collect();
        p.line(arco, trazo);
        p.line_segment([centro + vec2(0.0, 9.0), centro + vec2(0.0, 16.0)], trazo);
        p.line_segment([centro + vec2(-7.0, 16.0), centro + vec2(7.0, 16.0)], trazo);
    }
    let r = if ocupado { r } else { r.on_hover_cursor(egui::CursorIcon::PointingHand) };
    r.on_hover_text(if ocupado { "Un momento" } else { nombre }).clicked()
}


#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::situaciones::situacion;
    use std::sync::mpsc::channel;

    struct Banco {
        ctx: Context,
        app: App,
    }

    impl Banco {
        fn nuevo() -> Self {
            let ctx = Context::default();
            let mut app = App::nueva(&ctx, None, channel().1, None);
            app.recibir(Evento::Listo(1.0));
            app.conversar(situacion("presentarse").unwrap());
            app.recibir(Evento::Conversacion);
            app.recibir(Evento::Trozo("Hi! What is your name?".into()));
            app.recibir(Evento::FinRespuesta);
            app.recibir(Evento::Estado(Estado::Libre));
            let mut b = Self { ctx, app };
            b.cuadro(vec![]);
            b.app.pedidas.borrow_mut().clear();
            b
        }

        fn cuadro(&mut self, events: Vec<Event>) {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 780.0))), events, ..Default::default() };
            let app = &mut self.app;
            let _ = self.ctx.run_ui(input, |ui| app.dibujar(ui));
        }

        /// Con `mantener`, la tecla llega tres veces antes de soltarse, como al dejarla pulsada.
        fn tecla(&mut self, key: Key, mantener: bool) {
            let t = |pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Default::default() };
            for _ in 0..if mantener { 3 } else { 1 } { self.cuadro(vec![t(true)]); }
            self.cuadro(vec![t(false)]);
        }

        fn pedidas(&self) -> Vec<&'static str> {
            self.app.pedidas.borrow_mut().drain(..).map(|o| match o {
                Orden::Grabar => "grabar",
                Orden::Terminar => "terminar",
                Orden::CancelarGrabacion => "cancelar",
                Orden::Escribir(_) => "escribir",
                Orden::GuardarErrores(v) => if v.len() == 1 { "guardar 1" } else { "guardar" },
                _ => "otra",
            }).collect()
        }
    }

    #[test]
    fn la_barra_graba_y_termina() {
        let mut b = Banco::nuevo();
        b.tecla(Key::Space, false);
        assert_eq!(b.pedidas(), ["grabar"]);
        // Hasta que el micrófono responde, otra pulsación no cuenta.
        b.tecla(Key::Space, false);
        assert!(b.pedidas().is_empty());
        b.app.recibir(Evento::Estado(Estado::Grabando));
        b.app.esperando = false;
        b.tecla(Key::Space, true);
        assert_eq!(b.pedidas(), ["terminar"], "dejarla pulsada cuenta una vez");
        b.app.recibir(Evento::Estado(Estado::Pensando));
        b.tecla(Key::Space, false);
        assert!(b.pedidas().is_empty(), "no se graba mientras piensa");
    }

    #[test]
    fn escape_cancela_la_grabacion() {
        let mut b = Banco::nuevo();
        b.app.recibir(Evento::Estado(Estado::Grabando));
        b.tecla(Key::Escape, false);
        assert_eq!(b.pedidas(), ["cancelar"]);
    }

    #[test]
    fn al_escribir_la_barra_es_un_espacio() {
        let mut b = Banco::nuevo();
        (b.app.escrito, b.app.enfocar) = (Some(String::new()), true);
        b.cuadro(vec![]);
        b.cuadro(vec![Event::Text("I am".into())]);
        b.cuadro(vec![Event::Text(" ".into())]);
        b.tecla(Key::Space, false);
        b.cuadro(vec![Event::Text("Luis".into())]);
        assert!(b.pedidas().is_empty());
        assert_eq!(b.app.escrito.as_deref(), Some("I am Luis"));
        b.tecla(Key::Enter, false);
        assert_eq!(b.pedidas(), ["escribir"]);
    }

    #[test]
    fn se_ve_quien_lleva_la_charla() {
        let mut b = Banco::nuevo();
        b.app.elegir_profesor(true);
        assert!(matches!(b.app.pedidas.borrow().last(), Some(Orden::Nube(true))));
        b.app.recibir(Evento::EnNube(true));
        assert!(b.app.en_nube);
        // Si la nube falla, la elección se conserva para la próxima charla.
        b.app.recibir(Evento::EnNube(false));
        assert!(b.app.nube && !b.app.en_nube);
    }

    #[test]
    fn si_falla_el_profesor_no_se_pierde_lo_dicho() {
        let mut b = Banco::nuevo();
        b.app.recibir(Evento::Tu("I am Luis".into(), vec![]));
        b.app.recibir(Evento::Trozo("Ni".into()));
        b.app.recibir(Evento::TurnoFallido("x".into()));
        assert_eq!(b.app.burbujas.len(), 1);
        assert_eq!(b.app.escrito.as_deref(), Some("I am Luis"));
    }

    #[test]
    fn lo_de_la_conversacion_anterior_no_se_mezcla() {
        let mut b = Banco::nuevo();
        b.app.conversar(situacion("experiencia").unwrap());
        b.app.recibir(Evento::Trozo("vieja".into()));
        assert!(b.app.burbujas.is_empty());
        b.app.recibir(Evento::Conversacion);
        b.app.recibir(Evento::Trozo("nueva".into()));
        assert_eq!(b.app.burbujas[0].texto, "nueva");
    }

    #[test]
    fn una_leccion_completa() {
        let mut b = Banco::nuevo();
        let l = &lecciones::LECCIONES[0];
        b.app.leccion(l);
        b.tecla(Key::Enter, false);
        assert_eq!(b.app.pedidas.borrow().iter().filter(|o| matches!(o, Orden::Repasar | Orden::Decir(_))).count(), 2);
        for (i, e) in l.ejercicios.iter().enumerate() {
            b.app.recibir(Evento::Tu(if i == 2 { "I am engineer".into() } else { e.modelo().into() }, vec![]));
            // Lo que llegue después de contestar no cambia el resultado.
            b.app.recibir(Evento::Tu("other".into(), vec![]));
            b.tecla(Key::Enter, false);
        }
        let Pantalla::Leccion(c) = &b.app.pantalla else { panic!() };
        assert_eq!((c.paso, c.aciertos), (7, 5));
        b.tecla(Key::Enter, false);
        assert!(matches!(b.app.pantalla, Pantalla::Charla) && b.app.situacion.clave == "l-a1-ser");
    }

    #[test]
    fn comprension_y_dictado() {
        let mut b = Banco::nuevo();
        let t = &ESCUCHAR[0];
        b.app.comprension(t);
        b.cuadro(vec![]);
        b.app.responder([t.preguntas[0].correcta, t.preguntas[1].correcta, (t.preguntas[2].correcta + 1) % 3]);
        b.cuadro(vec![]);
        let Pantalla::Comprension(c) = &mut b.app.pantalla else { panic!() };
        assert_eq!((c.aciertos(), c.total()), (2, 4));
        (c.dictado, c.dictado_corregido) = ("I would like a tea please".into(), true);
        assert_eq!(c.aciertos(), 3);
        b.cuadro(vec![]);
    }

    #[test]
    fn la_redaccion_se_guarda_y_se_puntua() {
        let mut b = Banco::nuevo();
        let ruta = std::env::temp_dir().join(format!("ingles-redaccion-{}.db", std::process::id()));
        b.app.datos = Some(Datos::abrir(&ruta).unwrap());
        b.app.redactar(&ESCRIBIR[0]);
        b.cuadro(vec![]);
        b.cuadro(vec![Event::Text("I is Luis. I like".into())]);
        b.tecla(Key::Space, false);
        b.app.guardar_borrador();
        b.app.inicio();
        b.app.redactar(&ESCRIBIR[0]);
        assert_eq!(b.app.borrador, "I is Luis. I like");
        b.app.entregar();
        b.app.recibir(Evento::Revisando(2));
        b.app.recibir(Evento::Correccion { dicho: "I is Luis.".into(), correcto: "I am Luis.".into() });
        b.app.recibir(Evento::FinCorrecciones { sin_revisar: 0 });
        b.app.inicio();
        std::fs::remove_file(&ruta).unwrap();
        assert_eq!(b.app.hechas.get(ESCRIBIR[0].clave), Some(&(1, 2)));
    }

    #[test]
    fn prueba_de_hablar() {
        let mut b = Banco::nuevo();
        let ruta = std::env::temp_dir().join(format!("ingles-prueba-hablar-{}.db", std::process::id()));
        b.app.datos = Some(Datos::abrir(&ruta).unwrap());
        b.app.examinar(Habilidad::Hablar);
        b.cuadro(vec![]);
        b.app.empezar_prueba();
        b.pedidas();
        // Mientras suena la frase no se puede grabar.
        b.tecla(Key::Space, false);
        b.app.recibir(Evento::Estado(Estado::Hablando));
        b.tecla(Key::Space, false);
        assert!(b.pedidas().is_empty());
        b.app.recibir(Evento::Estado(Estado::Libre));
        b.tecla(Key::Space, false);
        assert_eq!(b.pedidas(), ["grabar"]);
        // Supera A1 y falla dos veces en A2.
        for i in 0..6 {
            let Pantalla::Prueba(p) = &b.app.pantalla else { panic!() };
            let dicho = if i < 4 { p.examen.item().audio().unwrap()[0].1 } else { "I don't know" };
            b.app.recibir(Evento::Tu(dicho.into(), vec![]));
            b.cuadro(vec![]);
        }
        std::fs::remove_file(&ruta).unwrap();
        assert_eq!(b.app.pruebas[Habilidad::Hablar as usize][0].0, 1);
        b.app.practicar(Habilidad::Hablar);
        b.cuadro(vec![]);
        assert!(b.app.nivel == 1 && b.app.seccion == Seccion::Lecciones);
    }

    #[test]
    fn prueba_de_escribir_con_el_teclado() {
        let mut b = Banco::nuevo();
        b.app.examinar(Habilidad::Escribir);
        b.app.empezar_prueba();
        b.cuadro(vec![]);
        for t in ["is", "works"] {
            b.cuadro(vec![]);
            b.cuadro(vec![Event::Text(t.into())]);
            b.tecla(Key::Enter, false);
        }
        let Pantalla::Prueba(p) = &b.app.pantalla else { panic!() };
        assert_eq!((p.examen.nivel, p.examen.i, &*p.escrito, p.resultado), (0, 2, "", None));
    }

    #[test]
    fn traducir_frase_por_frase() {
        use crate::explicar::Explicacion;
        let mut b = Banco::nuevo();
        b.app.ver(Seccion::Traducir);
        let pedidas = |b: &Banco| b.app.pedidas.borrow_mut().drain(..)
            .filter_map(|o| if let Orden::Explicar { vez, frase, .. } = o { Some((vez, frase)) } else { None }).collect::<Vec<_>>();
        let bien = |t: &str| Ok(Explicacion { traduccion: t.into(), motivos: vec!["«I»: x".into()] });
        b.app.explicar("I am here. You are there. Bye.");
        assert_eq!(pedidas(&b), [(1, "I am here.".into())]);
        // En otra pantalla no se pide la siguiente; al volver, sigue.
        b.app.examinar(Habilidad::Leer);
        b.app.recibir(Evento::Explicada { vez: 1, r: bien("Estoy aquí.") });
        assert!(pedidas(&b).is_empty());
        b.app.inicio();
        assert_eq!(pedidas(&b), [(1, "You are there.".into())]);
        b.cuadro(vec![]);
        // Un fallo para, y se puede seguir.
        b.app.recibir(Evento::Explicada { vez: 1, r: Err("x".into()) });
        assert!(pedidas(&b).is_empty() && b.app.aviso.is_some());
        b.app.reanudar();
        assert_eq!(pedidas(&b), [(1, "You are there.".into())]);
        // Lo que llega de un texto anterior no se mezcla con el nuevo.
        b.app.explicar("New text.");
        assert_eq!(pedidas(&b), [(2, "New text.".into())]);
        b.app.recibir(Evento::Explicada { vez: 1, r: bien("viejo") });
        assert!(b.app.analisis.hechas.is_empty());
        b.app.recibir(Evento::Explicada { vez: 2, r: bien("Texto nuevo.") });
        b.cuadro(vec![]);
        assert!(pedidas(&b).is_empty() && b.app.analisis.hechas.len() == 1);
    }

    #[test]
    fn vocabulario_completo() {
        use crate::vocabulario::LISTAS;
        let mut b = Banco::nuevo();
        let ruta = std::env::temp_dir().join(format!("ingles-vocabulario-{}.db", std::process::id()));
        b.app.datos = Some(Datos::abrir(&ruta).unwrap());
        let l = &LISTAS[0];
        b.app.vocabulario(l);
        b.cuadro(vec![]);
        b.tecla(Key::Enter, false);
        let mut hechas = 0;
        loop {
            let Pantalla::Vocabulario(p) = &b.app.pantalla else { panic!() };
            let Some(a) = p.actual() else { break };
            let palabra = &l.palabras[a.palabra];
            hechas += 1;
            // Falla una de cada clase; vuelven al final y entonces acierta.
            let bien = hechas != 2 && hechas != 10;
            if a.escribir {
                b.cuadro(vec![]);
                b.cuadro(vec![Event::Text(if bien { palabra.en } else { "wrong" }.into())]);
                b.tecla(Key::Enter, false);
            } else {
                let i = p.opciones().iter().position(|o| (*o == palabra.es) == bien).unwrap();
                b.app.elegir_significado(i);
            }
            b.cuadro(vec![]);
            b.tecla(Key::Enter, false);
        }
        b.cuadro(vec![]);
        b.app.inicio();
        // Solo la frase mal escrita va al repaso.
        let repaso = b.app.con_datos(|d| d.pendientes(9)).unwrap();
        std::fs::remove_file(&ruta).unwrap();
        assert_eq!((hechas, b.app.hechas.get(l.clave)), (18, Some(&(14, 16))));
        assert!(repaso.len() == 1 && repaso[0].dicho.contains("wrong"));
    }
}
