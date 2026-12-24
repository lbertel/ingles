//! La ventana. Solo dibuja y pide cosas al núcleo; nunca espera a los modelos.
mod paleta;
mod tema;

use crate::{
    datos::{Datos, Error},
    lecciones::{self, Ejercicio, Leccion},
    niveles::{INICIAL, NIVELES, posicion},
    nucleo::{Estado, Evento, Nucleo, Orden},
    situaciones::{SITUACIONES, Situacion, del_nivel},
    texto::{cambios, coincide},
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

enum Pantalla {
    Leccion(Clase),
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
    /// El inicio muestra las lecciones en vez de las situaciones.
    ver_lecciones: bool,
    hechas: HashMap<String, (i64, i64)>,
    pendientes: i64,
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
            ver_lecciones: false,
            hechas: HashMap::new(),
            pendientes: 0,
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
        };
        let voz = app.con_datos(|d| d.ajuste("voz")).flatten();
        if let Some(v) = voz.and_then(|v| VOCES.iter().position(|x| x.0 == v)) {
            app.voz = v;
            app.pedir(Orden::Voz(v));
        }
        let nivel = app.con_datos(|d| d.ajuste("nivel")).flatten();
        if let Some(n) = nivel.and_then(|n| posicion(&n)) { app.nivel = n; }
        app.pedir(Orden::Nivel(&NIVELES[app.nivel]));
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
            }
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
        self.pantalla = Pantalla::Correcciones;
        (self.revisando, self.revisado, self.sin_revisar) = (None, false, 0);
        self.correcciones.clear();
        self.pedir(Orden::Corregir);
    }

    pub fn ver_lecciones(&mut self) {
        self.ver_lecciones = true;
        self.inicio();
    }

    fn inicio(&mut self) {
        self.pantalla = Pantalla::Inicio;
        (self.aviso, self.escrito) = (None, None);
        self.pedir(Orden::Dejar);
        self.contar();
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
                    self.nivel = i;
                    self.con_datos(|d| d.cambiar_ajuste("nivel", n.clave));
                    self.pedir(Orden::Nivel(n));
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

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for (lecciones, texto) in [(false, "Conversar"), (true, "Lecciones")] {
                if ui.selectable_label(self.ver_lecciones == lecciones, texto).clicked() { self.ver_lecciones = lecciones; }
            }
        });
        ui.add_space(4.0);
        if self.ver_lecciones { return self.lista_lecciones(ui); }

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
        if lecciones::del_nivel(self.nivel).next().is_none() {
            tarjeta(ui, |ui| {
                ui.label(RichText::new(format!("Aún no hay lecciones de {}", NIVELES[self.nivel].clave)).size(18.0));
                ui.label(suave(ui, "Por ahora están las de A1 y A2. En este nivel puedes conversar."));
            });
        }
        if let Some(l) = elegida { self.leccion(l); }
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
        let ocupado = !self.listo || self.esperando || charla && !self.empezada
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
            } else if hablando {
                if ui.button("Callar").clicked() { self.pedir(Orden::Callar); }
            } else if ui.add_enabled(!ocupado, egui::Button::new("Escribir").selected(self.escrito.is_some())).clicked() {
                self.escrito = if self.escrito.is_some() { None } else { Some(String::new()) };
                self.enfocar = true;
            }
        });

        ui.vertical_centered(|ui| {
            let texto = if !self.listo { "Preparando la voz y al profesor…".to_owned() }
            else if self.esperando || charla && !self.empezada { "Un momento…".to_owned() }
            else {
                match self.estado {
                    Estado::Libre => "Pulsa el micrófono o la barra espaciadora para hablar".to_owned(),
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
            ui.label("Muy bien: no encontré errores de gramática en lo que dijiste.");
        } else if n > 0 {
            ui.label(suave(ui, "Quita la marca si no lo dijiste así: a veces el programa entiende mal una palabra."));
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
                    ui.label(suave(ui, "Dijiste").small());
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
}

// --- Piezas ---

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
    let (rect, r) = ui.allocate_exact_size(vec2(ancho, 104.0), Sense::click());
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, titulo));
    let activo = r.hovered() || r.has_focus();
    let t = Tonos::de(ui);
    let borde = if activo || destacada { Stroke::new(2.0, t.acento) } else { ui.visuals().widgets.inactive.bg_stroke };
    let p = ui.painter();
    p.rect(rect, 10.0, t.tarjeta, borde, StrokeKind::Inside);
    let dentro = rect.shrink(14.0);
    let texto = ui.visuals().text_color();
    p.text(dentro.min, Align2::LEFT_TOP, titulo, FontId::proportional(18.0), texto);
    let g = p.layout(descripcion.to_owned(), FontId::proportional(14.0), color_suave(ui), dentro.width());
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
}
