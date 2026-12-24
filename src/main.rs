//! ingles: aprender inglés hablando con la máquina.
//! Los datos van en ~/.local/share/ingles/ingles.db; INGLES_DATOS indica otro archivo.
use ingles::{datos::Datos, gui::App, nucleo::{Nucleo, Opciones}};
use std::path::PathBuf;

fn main() -> eframe::Result {
    let casa = PathBuf::from(std::env::var_os("HOME").expect("falta HOME")).join(".local/share/ingles");
    let ruta = std::env::var_os("INGLES_DATOS").map_or(casa.join("ingles.db"), PathBuf::from);
    let opciones = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_app_id("ingles")
            .with_inner_size([900.0, 780.0])
            .with_min_inner_size([460.0, 520.0]),
        ..Default::default()
    };
    eframe::run_native("Inglés", opciones, Box::new(move |cc| {
        // Se abre aquí primero: así la base queda creada antes de que el núcleo la use.
        let datos = Datos::abrir(&ruta)?;
        let ctx = cc.egui_ctx.clone();
        let (nucleo, eventos) = Nucleo::lanzar(
            Opciones { modelos: casa.join("modelos"), datos: Some(ruta), mudo: std::env::args().any(|a| a == "--mudo") },
            move || ctx.request_repaint(),
        );
        Ok(Box::new(App::nueva(&cc.egui_ctx, Some(nucleo), eventos, Some(datos))))
    }))
}
