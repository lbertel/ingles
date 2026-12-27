//! Piezas de la conversación por voz.
pub mod audio;
pub mod datos;
pub mod explicar;
pub mod gui;
pub mod lecciones;
mod lecciones_mas;
pub mod niveles;
pub mod nucleo;
pub mod profesor;
pub mod prueba;
pub mod situaciones;
pub mod texto;
pub mod textos;
pub mod vocabulario;
pub mod voz;

pub type Res<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;
