//! Pegar un texto en inglés y verlo traducido y explicado, frase por frase.
use super::*;
use crate::explicar::{Explicacion, MAX_PALABRAS, partir};
use std::sync::Arc;

#[derive(Default)]
pub(super) struct Analisis {
    escrito: String,
    /// El texto que se está explicando: el cuadro puede haber cambiado.
    texto: Arc<str>,
    frases: Vec<String>,
    pub hechas: Vec<Explicacion>,
    /// Número del texto: lo que llega de otro se descarta.
    vez: usize,
    /// Hay una frase pedida y sin contestar.
    pedida: bool,
    /// Falló o lo paró el usuario.
    parado: bool,
}

impl App {
    pub fn explicar(&mut self, texto: &str) {
        let a = &mut self.analisis;
        *a = Analisis { escrito: texto.into(), texto: texto.into(), frases: partir(texto), vez: a.vez + 1, ..Default::default() };
        self.aviso = None;
        self.seguir_explicando();
    }

    /// Pide la frase siguiente. Solo desde el inicio: en otra pantalla haría esperar al profesor.
    pub(super) fn seguir_explicando(&mut self) {
        let a = &mut self.analisis;
        if a.pedida || a.parado || !matches!(self.pantalla, Pantalla::Inicio) { return; }
        let Some(f) = a.frases.get(a.hechas.len()) else { return };
        a.pedida = true;
        let o = Orden::Explicar { vez: a.vez, texto: a.texto.clone(), frase: f.clone() };
        self.pedir(o);
    }

    pub(super) fn reanudar(&mut self) {
        self.analisis.parado = false;
        self.aviso = None;
        self.seguir_explicando();
    }

    pub(super) fn explicada(&mut self, vez: usize, r: Result<Explicacion, String>) {
        let a = &mut self.analisis;
        if vez != a.vez { return; }
        a.pedida = false;
        match r {
            Ok(e) => a.hechas.push(e),
            Err(e) => {
                a.parado = true;
                self.aviso = Some(format!("No pude explicar una frase: {e}"));
            }
        }
        self.seguir_explicando();
    }

    pub(super) fn traducir(&mut self, ui: &mut Ui) {
        let (mut empezar, mut reanudar, mut decir) = (false, false, None);
        let listo = self.listo;
        let a = &mut self.analisis;
        ui.label(suave(ui, "Pega un texto en inglés (Ctrl+V). Verás cada frase en español y por qué se dice así, según tu nivel."));
        // Con altura fija: un texto largo no empuja las respuestas fuera de la vista.
        ScrollArea::vertical().id_salt("texto").max_height(150.0).show(ui, |ui| {
            ui.add(TextEdit::multiline(&mut a.escrito).hint_text("Pega o escribe aquí el texto en inglés").font(FontId::proportional(17.0))
                .desired_rows(5).desired_width(f32::INFINITY).margin(12.0));
        });
        let n = a.escrito.split_whitespace().count();
        let (hechas, total) = (a.hechas.len(), a.frases.len());
        let falta = hechas < total;
        ui.horizontal_wrapped(|ui| {
            if falta && !a.parado {
                ui.spinner();
                ui.label(format!("Explicando la frase {} de {total}…", hechas + 1));
                if ui.button("Parar").clicked() { a.parado = true; }
            } else {
                let nuevo = *a.escrito != *a.texto || total == 0;
                let puede = listo && nuevo && n > 0 && n <= MAX_PALABRAS;
                if falta && !nuevo { reanudar = ui.add(principal(ui, "Seguir")).clicked(); }
                else { empezar = ui.add_enabled(puede, principal(ui, "Traducir y explicar")).clicked(); }
                ui.label(suave(ui, match n {
                    _ if !listo => "Preparando al profesor…".to_owned(),
                    n if n > MAX_PALABRAS => format!("{n} palabras. El máximo es {MAX_PALABRAS}: pega solo una parte"),
                    _ if falta => format!("Explicadas {hechas} de {total} frases"),
                    1 => "1 palabra".to_owned(),
                    n => format!("{n} palabras"),
                }));
            }
        });
        ui.label(suave(ui, "Se traduce en este ordenador: el texto no se envía a internet ni se guarda. El profesor puede equivocarse.").small());
        ui.add_space(8.0);

        for (f, e) in a.frases.iter().zip(&a.hechas) {
            tarjeta(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                        if ui.button("Escuchar").clicked() { decir = Some(f.clone()); }
                        ui.with_layout(Layout::top_down(Align::Min), |ui| {
                            ui.add(egui::Label::new(RichText::new(f).size(18.0)).wrap());
                            ui.add(egui::Label::new(suave(ui, &e.traduccion).size(17.0)).wrap());
                        });
                    });
                });
                if !e.motivos.is_empty() {
                    ui.add_space(4.0);
                    ui.label(suave(ui, "Por qué se dice así").small());
                    for m in &e.motivos { ui.add(egui::Label::new(format!("•  {m}")).wrap()); }
                }
            });
            ui.add_space(4.0);
        }
        ui.add_space(12.0);

        if empezar {
            let t = a.escrito.clone();
            self.explicar(&t);
        } else if reanudar { self.reanudar(); }
        if let Some(t) = decir { self.pedir(Orden::Decir(t)); }
    }
}
