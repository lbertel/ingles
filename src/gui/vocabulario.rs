//! Ejercicios de vocabulario: ver las palabras, reconocerlas y escribirlas.
use super::*;
use crate::vocabulario::{LISTAS, Lista, Palabra};
use std::collections::VecDeque;

#[derive(Clone, Copy)]
pub(super) struct Pregunta {
    pub palabra: usize,
    /// Completar el ejemplo; si no, elegir el significado.
    pub escribir: bool,
    /// Se falló antes: ya no cuenta para la nota.
    repetida: bool,
}

pub(super) struct Practica {
    l: &'static Lista,
    empezada: bool,
    /// Las que faltan, con la actual delante. Las falladas vuelven al final.
    cola: VecDeque<Pregunta>,
    /// Cambia el orden de las opciones de una vez a otra.
    azar: usize,
    /// Lo que contestó (vacío: no lo sabía) y si está bien.
    respuesta: Option<(String, bool)>,
    escrito: String,
    guardar: bool,
    aciertos: usize,
}

impl Practica {
    pub fn actual(&self) -> Option<Pregunta> {
        self.cola.front().copied()
    }

    fn palabra(&self) -> Option<&'static Palabra> {
        Some(&self.l.palabras[self.actual()?.palabra])
    }

    fn total(&self) -> usize {
        self.l.palabras.len() * 2
    }

    /// El significado de la palabra actual y el de otras dos de la lista.
    pub fn opciones(&self) -> [&'static str; 3] {
        let (p, n) = (self.actual().map_or(0, |a| a.palabra), self.l.palabras.len());
        let salto = 1 + (self.azar + p) % (n - 2);
        let mut v = [p, (p + salto) % n, (p + salto + 1) % n].map(|i| self.l.palabras[i].es);
        v.rotate_right((self.azar / 7 + p * p) % 3);
        v
    }
}

impl App {
    pub(super) fn lista_vocabulario(&mut self, ui: &mut Ui) {
        let (mut elegida, mut siguiente) = (None, true);
        for l in LISTAS.iter().filter(|l| l.nivel == self.nivel) {
            let hecha = self.hecha(l.clave);
            let toca = hecha.is_none() && std::mem::take(&mut siguiente);
            let pie = hecha.unwrap_or_else(|| format!("{} palabras{}", l.palabras.len(), if toca { "  ·  Te toca esta" } else { "" }));
            let palabras = l.palabras.iter().map(|p| p.en).collect::<Vec<_>>().join(", ");
            if tarjeta_boton(ui, l.titulo, &palabras, &pie, toca, ui.available_width()) { elegida = Some(l); }
            ui.add_space(4.0);
        }
        if let Some(l) = elegida { self.vocabulario(l); }
    }

    pub fn vocabulario(&mut self, l: &'static Lista) {
        self.aviso = None;
        let azar = std::time::UNIX_EPOCH.elapsed().map_or(0, |t| t.as_millis() as usize);
        let n = l.palabras.len();
        // Primero se reconocen todas y después se escriben, empezando cada vez por una distinta.
        let cola = [false, true].into_iter()
            .flat_map(|escribir| (0..n).map(move |i| Pregunta { palabra: (i + azar) % n, escribir, repetida: false })).collect();
        self.pantalla = Pantalla::Vocabulario(Practica {
            l, empezada: false, cola, azar, respuesta: None, escrito: String::new(), guardar: true, aciertos: 0,
        });
    }

    pub fn empezar_vocabulario(&mut self) {
        if let Pantalla::Vocabulario(p) = &mut self.pantalla { p.empezada = true; }
        self.pedir(Orden::Callar);
        self.enfocar = true;
    }

    pub fn elegir_significado(&mut self, i: usize) {
        let Pantalla::Vocabulario(p) = &self.pantalla else { return };
        let (Some(palabra), elegida) = (p.palabra(), p.opciones()[i]) else { return };
        self.contestar_palabra(elegida.into(), elegida == palabra.es);
    }

    fn contestar_palabra(&mut self, dicho: String, bien: bool) {
        let Pantalla::Vocabulario(p) = &mut self.pantalla else { return };
        let Some(palabra) = p.palabra().filter(|_| p.respuesta.is_none()) else { return };
        (p.respuesta, p.guardar) = (Some((dicho, bien)), true);
        self.pedir(Orden::Decir(palabra.ejemplo.into()));
    }

    pub fn siguiente_palabra(&mut self) {
        let Pantalla::Vocabulario(p) = &mut self.pantalla else { return };
        let Some(palabra) = p.palabra() else { return };
        let Some((dicho, bien)) = p.respuesta.take() else { return };
        let Some(q) = p.cola.pop_front() else { return };
        if !bien { p.cola.push_back(Pregunta { repetida: true, ..q }); }
        else if !q.repetida { p.aciertos += 1; }
        p.escrito.clear();
        let guardar = !bien && q.escribir && p.guardar && !dicho.is_empty();
        let fin = p.cola.is_empty().then(|| (p.l.clave, p.aciertos, p.total()));
        self.enfocar = true;
        self.pedir(Orden::Callar);
        if guardar { self.con_datos(|d| d.guardar_error(&palabra.con(&dicho), palabra.ejemplo)); }
        if let Some((clave, a, n)) = fin { self.con_datos(|d| d.guardar_leccion(clave, a, n)); }
    }

    pub(super) fn pantalla_vocabulario(&mut self, ui: &mut Ui) {
        let (mut decir, mut salir, mut empezar, mut siguiente, mut elegida, mut escrita) = (None, false, false, false, None, None);
        let enter = ui.memory(|m| m.focused()).is_none() && ui.input(|i| i.key_pressed(Key::Enter));
        let Pantalla::Vocabulario(p) = &mut self.pantalla else { return };
        let t = Tonos::de(ui);
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(format!("Vocabulario: {}", p.l.titulo.to_lowercase())).size(22.0));
                if p.empezada {
                    let quedan = p.cola.len();
                    ui.add(ProgressBar::new((p.total() - quedan.min(p.total())) as f32 / p.total() as f32).desired_height(6.0).desired_width(220.0));
                    ui.label(suave(ui, match quedan { 0 => "Terminado".to_owned(), 1 => "Queda 1".to_owned(), n => format!("Quedan {n}") }).small());
                } else {
                    ui.label(suave(ui, "Mira y escucha las palabras antes de empezar"));
                }
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if !p.cola.is_empty() { salir = ui.button("Salir").clicked(); }
            });
        });
        ui.add_space(12.0);

        if !p.empezada {
            empezar = ui.add(principal(ui, "Empezar los ejercicios")).clicked() || enter;
            ui.add_space(8.0);
            for w in &p.l.palabras {
                tarjeta(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button("Escuchar").clicked() { decir = Some(format!("{}. {}", w.en, w.ejemplo)); }
                            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                                ui.add(egui::Label::new(RichText::new(format!("{} = {}", w.en, w.es)).size(18.0)).wrap());
                                ui.add(egui::Label::new(suave(ui, w.ejemplo)).wrap());
                            });
                        });
                    });
                });
            }
            ui.add_space(12.0);
        } else if let (Some(q), Some(w)) = (p.actual(), p.palabra()) {
            tarjeta(ui, |ui| {
                if q.escribir {
                    ui.label(suave(ui, "Escribe la palabra que falta"));
                    ui.add(egui::Label::new(RichText::new(w.con("_____")).size(22.0)).wrap());
                    // Con la primera letra, un sinónimo no parece un fallo. En mayúscula: «l» se confunde con «I».
                    ui.label(format!("Significa «{}» y empieza por «{}»", w.es, w.en[..1].to_uppercase()));
                } else {
                    ui.label(suave(ui, "¿Qué significa?"));
                    ui.label(RichText::new(w.en).size(24.0));
                }
                ui.add_space(8.0);
                let Some((dicho, bien)) = p.respuesta.clone() else {
                    if q.escribir {
                        let r = ui.add(TextEdit::singleline(&mut p.escrito).hint_text("Escribe en inglés").desired_width(320.0));
                        if std::mem::take(&mut self.enfocar) { r.request_focus(); }
                        let lleno = !p.escrito.trim().is_empty();
                        let intro = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                        ui.horizontal(|ui| {
                            if ui.add_enabled(lleno, principal(ui, "Comprobar")).clicked() || lleno && intro {
                                escrita = Some(p.escrito.trim().to_owned());
                            }
                            if ui.button("No lo sé").clicked() { escrita = Some(String::new()); }
                        });
                    } else {
                        for (i, o) in p.opciones().into_iter().enumerate() {
                            if ui.button(o).clicked() { elegida = Some(i); }
                        }
                        if ui.button("Escuchar").clicked() { decir = Some(w.en.to_owned()); }
                    }
                    return;
                };
                if bien {
                    ui.label(RichText::new("✔ ¡Bien!").color(t.bien).size(18.0));
                } else if !dicho.is_empty() {
                    ui.label(RichText::new(format!("✘ {dicho}")).color(t.mal).strikethrough().size(18.0));
                }
                ui.add(egui::Label::new(RichText::new(format!("{} = {}", w.en, w.es)).size(18.0)).wrap());
                ui.add(egui::Label::new(suave(ui, w.ejemplo).size(17.0)).wrap());
                if !bien {
                    ui.label(suave(ui, "Te la volveré a preguntar al final.").small());
                    if q.escribir && !dicho.is_empty() { ui.checkbox(&mut p.guardar, "Repasar otro día"); }
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    siguiente = ui.add(principal(ui, "Siguiente")).clicked() || enter;
                    if ui.button("Escuchar").clicked() { decir = Some(w.ejemplo.to_owned()); }
                });
            });
        } else {
            ui.vertical_centered(|ui| {
                ui.add_space(32.0);
                ui.heading("Vocabulario terminado");
                ui.label(format!("Bien a la primera: {} de {}.", p.aciertos, p.total()));
                ui.add_space(12.0);
                salir = ui.add(principal(ui, "Volver a las listas")).clicked() || enter;
            });
        }

        if salir { self.inicio(); }
        else if empezar { self.empezar_vocabulario(); }
        else if let Some(i) = elegida { self.elegir_significado(i); }
        else if let Some(e) = escrita {
            let Pantalla::Vocabulario(p) = &self.pantalla else { return };
            let bien = p.palabra().is_some_and(|w| coincide(w.en, &e));
            self.contestar_palabra(e, bien);
        }
        else if siguiente { self.siguiente_palabra(); }
        else if let Some(t) = decir { self.pedir(Orden::Decir(t)); }
    }
}
