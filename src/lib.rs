//! Piezas de la conversación por voz.
pub mod audio;
pub mod datos;
pub mod profesor;
pub mod situaciones;
pub mod texto;
pub mod voz;

pub type Res<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;
