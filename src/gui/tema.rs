//! Fuente, tamaños y colores. Adaptado de ~/Proyectos/ajedrez.
use super::paleta::Palette;
use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, FontId, Rgba, RichText, Stroke, TextStyle,
    ThemePreference, Ui, Visuals, vec2,
};
use std::sync::Arc;

/// Contraste mínimo del texto (WCAG AA).
const CONTRASTE: f32 = 4.5;

/// Colores con significado propio; siempre acompañan a un texto o un icono.
#[derive(Clone, Copy)]
pub struct Tonos {
    pub acento: Color32,
    /// Texto o icono sobre el acento.
    pub sobre_acento: Color32,
    /// Fondo del botón mientras graba.
    pub grabando: Color32,
    pub sobre_grabando: Color32,
    /// Texto de lo correcto y de lo incorrecto, legible sobre el fondo de las tarjetas.
    pub bien: Color32,
    pub mal: Color32,
    pub tarjeta: Color32,
    pub burbuja: Color32,
}

impl Tonos {
    pub fn de(ui: &Ui) -> Self {
        ui.data(|d| d.get_temp(egui::Id::NULL)).expect("el tema se aplica al abrir la ventana")
    }
}

/// Sin tema del escritorio: los mismos nombres de color, en claro u oscuro.
fn propia(oscuro: bool) -> Palette {
    let c = |x: u32| Color32::from_rgb((x >> 16) as u8, (x >> 8) as u8, x as u8);
    let [base, surface0, surface1, surface2, text, blue, red, yellow, green] = if oscuro {
        [0x1f2329, 0x2a2f37, 0x363c46, 0x4a515d, 0xe3e6ea, 0x7db4e6, 0xf08a8a, 0xe8c574, 0x97cf95]
    } else {
        [0xf7f8fa, 0xeaedf1, 0xdde1e7, 0xb9c0ca, 0x22272e, 0x1f62a8, 0xb3261e, 0x7a5600, 0x1f6b34]
    }.map(c);
    Palette { base, surface0, surface1, surface2, text, blue, red, yellow, green }
}

pub fn preparar(ctx: &egui::Context) {
    ctx.set_fonts(fuentes());
    ctx.all_styles_mut(|e| {
        for (texto, tam) in [
            (TextStyle::Small, 13.0),
            (TextStyle::Body, 16.0),
            (TextStyle::Button, 16.0),
            (TextStyle::Monospace, 16.0),
            (TextStyle::Heading, 25.0),
        ] {
            e.text_styles.insert(texto, FontId::proportional(tam));
        }
        e.spacing.item_spacing = vec2(10.0, 8.0);
        e.spacing.button_padding = vec2(16.0, 8.0);
        e.spacing.interact_size.y = 38.0;
        e.interaction.selectable_labels = false;
    });
}

pub fn colores(ctx: &egui::Context, escritorio: Option<Palette>) {
    for (hueco, oscuro) in [(egui::Theme::Dark, true), (egui::Theme::Light, false)] {
        let p = escritorio.unwrap_or_else(|| propia(oscuro));
        ctx.style_mut_of(hueco, |e| {
            e.visuals = visuales(&p);
            for w in [&mut e.visuals.widgets.noninteractive, &mut e.visuals.widgets.inactive,
                &mut e.visuals.widgets.hovered, &mut e.visuals.widgets.active, &mut e.visuals.widgets.open] {
                w.corner_radius = 8.into();
            }
        });
    }
    let oscuro = escritorio.map_or_else(|| ctx.system_theme() != Some(egui::Theme::Light), |p| es_oscura(&p));
    ctx.set_theme(if oscuro { ThemePreference::Dark } else { ThemePreference::Light });
    let p = escritorio.unwrap_or_else(|| propia(oscuro));
    ctx.data_mut(|d| d.insert_temp(egui::Id::NULL, tonos(&p)));
}

fn tonos(p: &Palette) -> Tonos {
    let grabando = p.red.lerp_to_gamma(Color32::from_rgb(0xc0, 0x20, 0x20), 0.4);
    Tonos {
        acento: p.blue,
        sobre_acento: encima(p.blue),
        grabando,
        sobre_grabando: encima(grabando),
        bien: legible(p.green, p.surface0, p.text),
        mal: legible(p.red, p.surface0, p.text),
        tarjeta: p.surface0,
        burbuja: p.surface0.lerp_to_gamma(p.blue, 0.22),
    }
}

fn visuales(p: &Palette) -> Visuals {
    let oscura = es_oscura(p);
    let fuerte = p.text.lerp_to_gamma(if oscura { Color32::WHITE } else { Color32::BLACK }, 0.5);
    let mut v = if oscura { Visuals::dark() } else { Visuals::light() };
    v.panel_fill = p.base;
    v.window_fill = p.base;
    v.window_stroke.color = p.surface2;
    v.extreme_bg_color = p.surface0;
    v.faint_bg_color = p.surface0;
    v.hyperlink_color = legible(p.blue, p.base, p.text);
    v.warn_fg_color = legible(p.yellow, p.base, p.text);
    v.error_fg_color = legible(p.red, p.base, p.text);
    v.selection.bg_fill = p.blue;
    v.selection.stroke.color = encima(p.blue);
    let w = &mut v.widgets;
    for (w, fondo, borde, color) in [
        (&mut w.noninteractive, p.base, p.surface1, p.text),
        (&mut w.inactive, p.surface1, p.surface1, p.text),
        (&mut w.hovered, p.surface2, p.blue, fuerte),
        (&mut w.active, p.surface2, p.blue, fuerte),
        (&mut w.open, p.surface0, p.surface2, p.text),
    ] {
        w.bg_fill = fondo;
        w.weak_bg_fill = fondo;
        w.bg_stroke = Stroke::new(1.0, borde);
        w.fg_stroke.color = color;
    }
    // El hueco de las casillas: con borde claro para que se vea dentro de una tarjeta.
    w.inactive.bg_fill = p.base;
    w.inactive.bg_stroke.color = p.surface2.lerp_to_gamma(p.text, 0.35);
    v
}

fn es_oscura(p: &Palette) -> bool {
    luz(p.base) < luz(p.text)
}

fn luz(c: Color32) -> f32 {
    let c = Rgba::from(c);
    0.2126 * c.r() + 0.7152 * c.g() + 0.0722 * c.b()
}

fn contraste(a: Color32, b: Color32) -> f32 {
    let (a, b) = (luz(a) + 0.05, luz(b) + 0.05);
    a.max(b) / a.min(b)
}

/// Negro o blanco, lo que mejor se lea encima.
fn encima(fondo: Color32) -> Color32 {
    let negro = Color32::from_gray(20);
    if contraste(negro, fondo) > contraste(Color32::WHITE, fondo) { negro } else { Color32::WHITE }
}

/// Acerca `color` al del texto lo justo para que se lea sobre `fondo`.
fn legible(color: Color32, fondo: Color32, texto: Color32) -> Color32 {
    (0..=10).map(|n| color.lerp_to_gamma(texto, n as f32 / 10.0))
        .find(|&c| contraste(c, fondo) >= CONTRASTE).unwrap_or(texto)
}

fn fuentes() -> FontDefinitions {
    const NOMBRE: &str = "DejaVuSans";
    let mut f = FontDefinitions::empty();
    let datos = FontData::from_static(include_bytes!("../../assets/DejaVuSans.ttf"));
    f.font_data.insert(NOMBRE.to_owned(), Arc::new(datos));
    for familia in [FontFamily::Proportional, FontFamily::Monospace] {
        f.families.insert(familia, vec![NOMBRE.to_owned()]);
    }
    f
}

/// Botón de la acción principal; solo uno a la vista.
pub fn principal(ui: &Ui, texto: impl Into<String>) -> egui::Button<'static> {
    let t = Tonos::de(ui);
    egui::Button::new(RichText::new(texto).color(t.sobre_acento)).fill(t.acento)
}

/// Texto secundario, legible en claro y en oscuro.
pub fn suave(ui: &Ui, texto: impl Into<String>) -> RichText {
    RichText::new(texto).color(color_suave(ui))
}

pub fn color_suave(ui: &Ui) -> Color32 {
    let v = ui.visuals();
    v.text_color().lerp_to_gamma(v.panel_fill, 0.22)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn todo_el_texto_se_lee() {
        for p in [propia(true), propia(false)] {
            let (v, t) = (visuales(&p), tonos(&p));
            for (color, fondo) in [
                (p.text, p.base), (p.text, t.tarjeta), (p.text, t.burbuja), (v.warn_fg_color, p.base),
                (v.error_fg_color, p.base), (t.sobre_acento, t.acento), (t.sobre_grabando, t.grabando),
                (t.bien, t.tarjeta), (t.mal, t.tarjeta), (p.text.lerp_to_gamma(p.base, 0.22), t.tarjeta),
            ] {
                let c = contraste(color, fondo);
                assert!(c >= CONTRASTE, "{color:?} sobre {fondo:?}: {c}");
            }
        }
    }
}
