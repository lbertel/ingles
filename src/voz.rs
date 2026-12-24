//! Voz a texto (Parakeet) y texto a voz (Kokoro), en local.
use crate::{Res, audio::Altavoz, texto::Lexico};
use sherpa_onnx::{
    GenerationConfig, LinearResampler, OfflineModelConfig, OfflineRecognizer,
    OfflineRecognizerConfig, OfflineTransducerModelConfig, OfflineTts, OfflineTtsConfig,
    OfflineTtsKokoroModelConfig, OfflineTtsModelConfig,
};
use std::{
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering::SeqCst},
        mpsc::{Sender, channel},
    },
    thread::JoinHandle,
};

/// Nombre e identificador en Kokoro v1.0 de las voces elegidas por el usuario: mujer y hombre.
pub const VOCES: [(&str, i32); 2] = [("af_heart", 3), ("am_fenrir", 14)];

const LEXICO_EXTRA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/datos/lexico-extra.txt");

pub struct Oido(OfflineRecognizer);

pub struct Transcripcion {
    pub texto: String,
    /// Fragmentos con confianza menor de 0,8: pueden ser errores que el modelo «arregló».
    pub dudas: Vec<(String, f32)>,
}

impl Oido {
    pub fn cargar(modelos: &Path) -> Res<Self> {
        let dir = modelos.join("sherpa-onnx-nemo-parakeet-tdt-0.6b-v2-int8");
        let ruta = |f: &str| Some(dir.join(f).to_string_lossy().into_owned());
        let rec = OfflineRecognizer::create(&OfflineRecognizerConfig {
            model_config: OfflineModelConfig {
                transducer: OfflineTransducerModelConfig {
                    encoder: ruta("encoder.int8.onnx"),
                    decoder: ruta("decoder.int8.onnx"),
                    joiner: ruta("joiner.int8.onnx"),
                },
                tokens: ruta("tokens.txt"),
                model_type: Some("nemo_transducer".into()),
                num_threads: 4,
                ..Default::default()
            },
            ..Default::default()
        });
        Ok(Self(rec.ok_or_else(|| format!("no se pudo cargar Parakeet de {}", dir.display()))?))
    }

    pub fn transcribir(&self, muestras: &[f32], hz: u32) -> Res<Transcripcion> {
        let r = LinearResampler::create(hz as i32, 16000).ok_or("no se pudo convertir el audio")?;
        let s = self.0.create_stream();
        s.accept_waveform(16000, &r.resample(muestras, true));
        self.0.decode(&s);
        let r = s.get_result().ok_or("la transcripción no dio resultado")?;
        let dudas = r.tokens.iter().zip(&r.ys_log_probs)
            .filter(|(t, p)| p.exp() < 0.8 && t.chars().any(char::is_alphanumeric))
            .map(|(t, p)| (t.trim().to_owned(), p.exp())).collect();
        Ok(Transcripcion { texto: r.text.trim().to_owned(), dudas })
    }
}

struct Pedido {
    texto: String,
    /// Solo si hay palabras que Kokoro no conoce: con fonemas, sherpa-onnx parte la frase
    /// en cada coma y alarga la pausa.
    fonemas: Option<Vec<String>>,
    voz: i32,
    velocidad: f32,
    turno: usize,
}

/// Sintetiza en su propio hilo, para hablar mientras el profesor sigue escribiendo.
pub struct Habla {
    pedidos: Option<Sender<Pedido>>,
    hilo: Option<JoinHandle<()>>,
    turno: Arc<AtomicUsize>,
    faltan: Arc<AtomicUsize>,
    lexico: Lexico,
    altavoz: Altavoz,
    pub voz: usize,
    /// 1 es la normal.
    pub velocidad: f32,
}

/// Kokoro cargado, antes de tener altavoz: así se puede cargar en paralelo con lo demás.
pub struct Kokoro(OfflineTts, Lexico);

impl Kokoro {
    pub fn cargar(modelos: &Path) -> Res<Self> {
        let dir = modelos.join("kokoro-multi-lang-v1_0");
        let ruta = |f: &str| Some(dir.join(f).to_string_lossy().into_owned());
        let lexico = ruta("lexicon-us-en.txt").unwrap();
        let palabras = Lexico::nuevo([
            &*std::fs::read_to_string(&lexico).map_err(|e| format!("{lexico}: {e}"))?,
            &*std::fs::read_to_string(LEXICO_EXTRA).map_err(|e| format!("{LEXICO_EXTRA}: {e}"))?,
        ]);
        let tts = OfflineTts::create(&OfflineTtsConfig {
            model: OfflineTtsModelConfig {
                kokoro: OfflineTtsKokoroModelConfig {
                    model: ruta("model.onnx"),
                    voices: ruta("voices.bin"),
                    tokens: ruta("tokens.txt"),
                    lexicon: Some(format!("{lexico},{LEXICO_EXTRA}")),
                    length_scale: 1.0,
                    ..Default::default()
                },
                num_threads: 4,
                ..Default::default()
            },
            ..Default::default()
        });
        Ok(Self(tts.ok_or_else(|| format!("no se pudo cargar Kokoro de {}", dir.display()))?, palabras))
    }

    /// Muestras, frecuencia y palabras que no se pueden decir. Para las pruebas de contenido.
    pub fn sintetizar(&self, frase: &str, sid: i32) -> (Vec<f32>, u32, Vec<String>) {
        let (texto, faltan) = self.1.preparar(frase);
        let tokens = (!self.1.completo(&texto)).then(|| vec![self.1.fonemas(&texto)]);
        let c = GenerationConfig { sid, speed: 1.0, tokens, ..Default::default() };
        let audio = self.0.generate_with_config(&texto, &c, None::<fn(&[f32], f32) -> bool>);
        (audio.map(|a| a.samples().to_vec()).unwrap_or_default(), self.hz(), faltan)
    }

    pub fn hz(&self) -> u32 {
        self.0.sample_rate() as u32
    }
}

impl Habla {
    pub fn nueva(Kokoro(tts, lexico): Kokoro, altavoz: Altavoz) -> Self {
        let (pedidos, cola) = channel::<Pedido>();
        let (turno, faltan) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
        let (t, f, a) = (turno.clone(), faltan.clone(), altavoz.clone());
        let hilo = std::thread::spawn(move || {
            for p in cola {
                let vigente = t.clone();
                if t.load(SeqCst) == p.turno {
                    let audio = tts.generate_with_config(
                        &p.texto,
                        &GenerationConfig {
                            sid: p.voz,
                            speed: p.velocidad,
                            tokens: p.fonemas.map(|f| vec![f]),
                            ..Default::default()
                        },
                        Some(move |_: &[f32], _: f32| vigente.load(SeqCst) == p.turno),
                    );
                    match audio {
                        Some(x) if t.load(SeqCst) == p.turno => a.encolar(x.samples()),
                        Some(_) => {}
                        None => eprintln!("Kokoro no pudo decir: {}", p.texto),
                    }
                }
                f.fetch_sub(1, SeqCst);
            }
        });
        Self { pedidos: Some(pedidos), hilo: Some(hilo), turno, faltan, lexico, altavoz, voz: 0, velocidad: 1.0 }
    }

    /// Pone una frase en cola; devuelve las palabras que no se podrán pronunciar.
    pub fn decir(&self, frase: &str) -> Vec<String> {
        let (texto, faltan) = self.lexico.preparar(frase);
        if !texto.is_empty() {
            self.faltan.fetch_add(1, SeqCst);
            let fonemas = (!self.lexico.completo(&texto)).then(|| self.lexico.fonemas(&texto));
            let p = Pedido { texto, fonemas, voz: VOCES[self.voz].1, velocidad: self.velocidad, turno: self.turno.load(SeqCst) };
            let _ = self.pedidos.as_ref().unwrap().send(p);
        }
        faltan
    }

    pub fn callar(&self) {
        self.turno.fetch_add(1, SeqCst);
        self.altavoz.callar();
    }

    /// No queda nada por sintetizar ni por sonar.
    pub fn terminado(&self) -> bool {
        self.sintetizado() && self.altavoz.vacio()
    }

    pub fn esperar(&self) {
        while !self.terminado() { std::thread::sleep(std::time::Duration::from_millis(20)); }
    }

    pub fn sintetizado(&self) -> bool {
        self.faltan.load(SeqCst) == 0
    }
}

impl Drop for Habla {
    fn drop(&mut self) {
        self.callar();
        self.pedidos.take();
        if let Some(h) = self.hilo.take() { let _ = h.join(); }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Necesita el modelo: cargo test --release -- --ignored
    #[test]
    #[ignore]
    fn con_fonemas_dura_lo_mismo() {
        let m = std::path::PathBuf::from(std::env::var("HOME").unwrap()).join(".local/share/ingles/modelos");
        let Kokoro(tts, lexico) = Kokoro::cargar(&m).unwrap();
        for t in ["What kind of computer work do you do?", "I use GitHub at work!"] {
            let di = |tokens| {
                let c = GenerationConfig { sid: 3, speed: 1.0, tokens, ..Default::default() };
                tts.generate_with_config(t, &c, None::<fn(&[f32], f32) -> bool>).unwrap().samples().to_vec()
            };
            let (a, b) = (di(None), di(Some(vec![lexico.fonemas(t)])));
            // No son idénticos: con fonemas, sherpa-onnx añade una marca al principio y al final.
            assert!(a.len().abs_diff(b.len()) * 50 < a.len(), "{t}: {} y {} muestras", a.len(), b.len());
        }
    }

    /// Parakeet escucha a Kokoro decir palabras que no están en su léxico.
    #[test]
    #[ignore]
    fn se_entienden_las_formas_calculadas() {
        let m = std::path::PathBuf::from(std::env::var("HOME").unwrap()).join(".local/share/ingles/modelos");
        let (Kokoro(tts, lexico), oido) = (Kokoro::cargar(&m).unwrap(), Oido::cargar(&m).unwrap());
        for t in ["The developers wanted to ask two questions.", "They deployed the server and talked about hobbies.", "What's your dog's name?"] {
            assert!(!lexico.completo(t));
            for (_, sid) in VOCES {
                let c = GenerationConfig { sid, speed: 1.0, tokens: Some(vec![lexico.fonemas(t)]), ..Default::default() };
                let a = tts.generate_with_config(t, &c, None::<fn(&[f32], f32) -> bool>).unwrap();
                let r = oido.transcribir(a.samples(), a.sample_rate() as u32).unwrap().texto;
                assert_eq!(crate::texto::comparable(&r), crate::texto::comparable(t));
            }
        }
    }
}
