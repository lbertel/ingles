//! Colores del tema del escritorio (Nord, Catppuccin…). Tomado de ~/Proyectos/ajedrez.
//!
//! Se leen de los archivos del comando `tema`: el nombre del tema activo y una tabla con
//! una fila por color y una columna por tema, con los nombres de color de Catppuccin.

use std::{collections::HashMap, env, fs, path::PathBuf, sync::mpsc, thread, time::Duration};

use eframe::egui::{Color32, Context};

const ACTIVE: &str = ".local/state/tema";
const TABLE: &str = ".local/share/temas/paleta";
const INTERVAL: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub base: Color32,
    pub surface0: Color32,
    pub surface1: Color32,
    pub surface2: Color32,
    pub text: Color32,
    pub blue: Color32,
    pub red: Color32,
    pub yellow: Color32,
    pub green: Color32,
}

impl Palette {
    /// `None` si no hay tema del escritorio o sus archivos están a medio escribir.
    pub fn load() -> Option<Self> {
        let home = PathBuf::from(env::var_os("HOME")?);
        let name = fs::read_to_string(home.join(ACTIVE)).ok()?;
        let table = fs::read_to_string(home.join(TABLE)).ok()?;
        Self::parse(&table, name.trim())
    }

    fn parse(table: &str, theme: &str) -> Option<Self> {
        if theme.is_empty() {
            return None;
        }
        // La cabecera es un comentario: `# nombre  frappe  nord`.
        let column = table
            .lines()
            .filter_map(|line| line.strip_prefix('#'))
            .find(|line| line.split_whitespace().next() == Some("nombre"))?
            .split_whitespace()
            .skip(1)
            .position(|name| name == theme)?;
        let colors: HashMap<&str, Color32> = table
            .lines()
            .filter(|line| !line.starts_with('#'))
            .filter_map(|line| {
                let mut fields = line.split_whitespace();
                let name = fields.next()?;
                let hex = fields.nth(column)?.trim_start_matches('#');
                Some((name, Color32::from_hex(&format!("#{hex}")).ok()?))
            })
            .collect();
        let color = |name| colors.get(name).copied();
        Some(Self {
            base: color("base")?,
            surface0: color("surface0")?,
            surface1: color("surface1")?,
            surface2: color("surface2")?,
            text: color("text")?,
            blue: color("blue")?,
            red: color("red")?,
            yellow: color("yellow")?,
            green: color("green")?,
        })
    }
}

/// Avisa de cada cambio de tema posterior a `current`. Lo comprueba un hilo aparte para no
/// tener que redibujar la ventana mientras no cambie nada.
pub fn watch(ctx: &Context, mut current: Option<Palette>) -> mpsc::Receiver<Palette> {
    let (sender, receiver) = mpsc::channel();
    let ctx = ctx.clone();
    thread::spawn(move || {
        loop {
            thread::sleep(INTERVAL);
            let palette = Palette::load();
            if let Some(new) = palette.filter(|_| palette != current) {
                current = palette;
                if sender.send(new).is_err() {
                    return;
                }
                ctx.request_repaint();
            }
        }
    });
    receiver
}
