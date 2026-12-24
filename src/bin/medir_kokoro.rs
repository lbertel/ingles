//! Mide Kokoro: carga, y tiempo de síntesis de frases como las del profesor.
//! Uso: medir_kokoro <carpeta del modelo> <hilos> [carpeta de salida] [voz,voz,...]
use sherpa_onnx::{
    GenerationConfig, OfflineTts, OfflineTtsConfig, OfflineTtsKokoroModelConfig,
    OfflineTtsModelConfig,
};
use std::{path::Path, time::Instant};

/// Voces americanas de Kokoro v1.0; la posición es su identificador.
const VOCES: [&str; 20] = [
    "af_alloy", "af_aoede", "af_bella", "af_heart", "af_jessica", "af_kore", "af_nicole",
    "af_nova", "af_river", "af_sarah", "af_sky", "am_adam", "am_echo", "am_eric", "am_fenrir",
    "am_liam", "am_michael", "am_onyx", "am_puck", "am_santa",
];

const FRASES: [&str; 6] = [
    "That is great experience.",
    "What kind of computer work do you do?",
    "Hi there! It's nice to meet you. What is your name?",
    "That sounds like a challenging task. Can you tell me more about the problem?",
    // Palabras técnicas que pueden faltar en el diccionario.
    "I use Kubernetes, PostgreSQL and GitHub.",
    "I use and.",
];

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("Uso: medir_kokoro <carpeta> <hilos> [salida] [voz,voz,...]");
        std::process::exit(2);
    }
    let dir = Path::new(&args[1]);
    let hilos: i32 = args[2].parse().expect("hilos debe ser un número");
    let ruta = |n: &str| Some(dir.join(n).to_string_lossy().into_owned());
    let modelo = if dir.join("model.int8.onnx").exists() { "model.int8.onnx" } else { "model.onnx" };

    let t = Instant::now();
    let tts = OfflineTts::create(&OfflineTtsConfig {
        model: OfflineTtsModelConfig {
            kokoro: OfflineTtsKokoroModelConfig {
                model: ruta(modelo),
                voices: ruta("voices.bin"),
                tokens: ruta("tokens.txt"),
                // Kokoro omite las palabras que no están en el léxico: el nuestro las añade.
                lexicon: Some(format!(
                    "{},datos/lexico-extra.txt",
                    dir.join("lexicon-us-en.txt").display()
                )),
                length_scale: 1.0,
                ..Default::default()
            },
            num_threads: hilos,
            ..Default::default()
        },
        ..Default::default()
    })
    .expect("no se pudo cargar Kokoro");
    println!("carga {:.2} s, {modelo}, {hilos} hilos", t.elapsed().as_secs_f32());

    let decir = |texto: &str, sid: usize| {
        let t = Instant::now();
        let audio = tts
            .generate_with_config(
                texto,
                &GenerationConfig { sid: sid as i32, speed: 1.0, ..Default::default() },
                None::<fn(&[f32], f32) -> bool>,
            )
            .expect("fallo la síntesis");
        let dur = audio.samples().len() as f32 / audio.sample_rate() as f32;
        (t.elapsed().as_secs_f32(), dur, audio)
    };

    for f in FRASES {
        let (s, d, _) = decir(f, 3);
        println!("{s:.2} s para {d:.2} s de audio (RTF {:.2})  {f}", s / d);
    }

    if let Some(salida) = args.get(3) {
        std::fs::create_dir_all(salida).expect("no se pudo crear la carpeta de salida");
        let voces = args.get(4).map(String::as_str).unwrap_or("af_heart,af_bella,am_michael,am_fenrir");
        for v in voces.split(',') {
            let sid = VOCES.iter().position(|x| *x == v).unwrap_or_else(|| panic!("voz desconocida: {v}"));
            let (_, _, a) = decir("Hi there! It's nice to meet you. I use Kubernetes and GitHub at work. What kind of job are you looking for?", sid);
            let f = Path::new(salida).join(format!("{v}.wav"));
            assert!(a.save(&f.to_string_lossy()), "no se pudo guardar {}", f.display());
            println!("guardado {}", f.display());
        }
    }
    if let Ok(s) = std::fs::read_to_string("/proc/self/status") {
        for l in s.lines().filter(|l| l.starts_with("VmHWM")) { println!("{l}"); }
    }
}
