//! Micrófono y altavoz. Los dos quedan abiertos toda la sesión.
use crate::Res;
use cpal::{
    BufferSize, SampleFormat, Stream, StreamConfig,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex, atomic::{AtomicU32, Ordering::Relaxed}},
    time::{Duration, Instant},
};

/// Volumen del micrófono (pico de 0 a 1), para que la ventana lo dibuje.
#[derive(Clone, Default)]
pub struct Volumen(Arc<AtomicU32>);

impl Volumen {
    pub fn leer(&self) -> f32 {
        f32::from_bits(self.0.load(Relaxed))
    }
}

#[derive(Default)]
struct Cinta {
    muestras: Vec<f32>,
    grabando: bool,
    viva: bool,
}

/// La webcam C270 tarda en despertar, por eso no se cierra entre turnos.
/// Solo se guarda audio mientras se graba, más un instante previo.
pub struct Microfono {
    cinta: Arc<Mutex<Cinta>>,
    pub hz: u32,
    _flujo: Stream,
}

impl Microfono {
    pub fn abrir(volumen: Volumen) -> Res<Self> {
        let mic = cpal::default_host().default_input_device().ok_or("no hay micrófono")?;
        let conf = mic.default_input_config()?;
        let (hz, canales) = (conf.sample_rate(), conf.channels() as usize);
        let previo = hz as usize / 4;
        let cinta = Arc::new(Mutex::new(Cinta::default()));
        let c = cinta.clone();
        let guardar = move |nuevas: &mut dyn Iterator<Item = f32>| {
            let mut c = c.lock().unwrap();
            c.viva = true;
            let antes = c.muestras.len();
            c.muestras.extend(nuevas);
            let pico = c.muestras[antes..].iter().fold(0f32, |a, x| a.max(x.abs()));
            volumen.0.store(pico.to_bits(), Relaxed);
            if !c.grabando && c.muestras.len() > previo {
                let sobra = c.muestras.len() - previo;
                c.muestras.drain(..sobra);
            }
        };
        let error = |e: cpal::Error| eprintln!("micrófono: {e}");
        let formato = conf.sample_format();
        let flujo = match formato {
            SampleFormat::F32 => mic.build_input_stream(
                conf.into(),
                move |d: &[f32], _: &_| {
                    guardar(&mut d.chunks(canales).map(|c| c.iter().sum::<f32>() / canales as f32))
                },
                error,
                None,
            )?,
            SampleFormat::I16 => mic.build_input_stream(
                conf.into(),
                move |d: &[i16], _: &_| {
                    guardar(&mut d.chunks(canales).map(|c| {
                        c.iter().map(|&x| x as f32 / 32768.0).sum::<f32>() / canales as f32
                    }))
                },
                error,
                None,
            )?,
            otro => return Err(format!("formato de micrófono no contemplado: {otro}").into()),
        };
        flujo.play()?;
        let inicio = Instant::now();
        while !cinta.lock().unwrap().viva {
            if inicio.elapsed() > Duration::from_secs(8) {
                return Err("el micrófono no entrega audio".into());
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        Ok(Self { cinta, hz, _flujo: flujo })
    }

    pub fn empezar(&self) {
        self.cinta.lock().unwrap().grabando = true;
    }

    pub fn terminar(&self) -> Vec<f32> {
        let mut c = self.cinta.lock().unwrap();
        c.grabando = false;
        std::mem::take(&mut c.muestras)
    }
}

#[derive(Default)]
struct Cola {
    muestras: VecDeque<f32>,
    primer_sonido: Option<Instant>,
}

#[derive(Clone)]
pub struct Altavoz {
    cola: Arc<Mutex<Cola>>,
}

impl Altavoz {
    /// `mudo` consume el audio a su ritmo pero no suena: sirve para medir.
    /// El `Stream` devuelto debe seguir vivo mientras se use el altavoz.
    pub fn abrir(hz: u32, mudo: bool) -> Res<(Self, Stream)> {
        let disp = cpal::default_host().default_output_device().ok_or("no hay salida de audio")?;
        let cola = Arc::new(Mutex::new(Cola::default()));
        let c = cola.clone();
        let flujo = disp.build_output_stream(
            StreamConfig { channels: 2, sample_rate: hz, buffer_size: BufferSize::Default },
            move |d: &mut [f32], _: &_| {
                let mut c = c.lock().unwrap();
                if !c.muestras.is_empty() && c.primer_sonido.is_none() {
                    c.primer_sonido = Some(Instant::now());
                }
                for par in d.chunks_mut(2) {
                    let x = c.muestras.pop_front().unwrap_or(0.0);
                    par.fill(if mudo { 0.0 } else { x });
                }
            },
            |e: cpal::Error| eprintln!("altavoz: {e}"),
            None,
        )?;
        flujo.play()?;
        Ok((Self { cola }, flujo))
    }

    pub fn encolar(&self, muestras: &[f32]) {
        self.cola.lock().unwrap().muestras.extend(muestras);
    }

    /// Corta lo que suena y prepara la medida del turno siguiente.
    pub fn callar(&self) {
        *self.cola.lock().unwrap() = Cola::default();
    }

    pub fn primer_sonido(&self) -> Option<Instant> {
        self.cola.lock().unwrap().primer_sonido
    }

    pub fn vacio(&self) -> bool {
        self.cola.lock().unwrap().muestras.is_empty()
    }
}
