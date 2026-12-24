//! Compara Parakeet y Moonshine con las grabaciones del usuario.
//! Uso: medir_oido [archivo.wav ...]   sin archivos usa pruebas/resultados/lectura
use sherpa_onnx::{
    OfflineModelConfig, OfflineMoonshineModelConfig, OfflineRecognizer, OfflineRecognizerConfig,
    OfflineTransducerModelConfig, Wave,
};
use std::{path::PathBuf, time::Instant};

fn palabras(s: &str) -> Vec<String> {
    s.to_lowercase().replace('’', "'").split_whitespace()
        .map(|p| p.chars().filter(|c| c.is_alphanumeric() || *c == '\'').collect::<String>())
        .filter(|p| !p.is_empty()).collect()
}

/// Palabras cambiadas, omitidas o añadidas (distancia de edición).
fn fallos(a: &[String], b: &[String]) -> usize {
    let mut fila: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut diag = fila[0];
        fila[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let v = (diag + (x != y) as usize).min(fila[j] + 1).min(fila[j + 1] + 1);
            diag = fila[j + 1];
            fila[j + 1] = v;
        }
    }
    fila[b.len()]
}

fn main() {
    let base = PathBuf::from(std::env::var("HOME").unwrap()).join(".local/share/ingles/modelos");
    let ruta = |d: &str, f: &str| Some(base.join(d).join(f).to_string_lossy().into_owned());
    let pk = "sherpa-onnx-nemo-parakeet-tdt-0.6b-v2-int8";
    let ms = "sherpa-onnx-moonshine-base-en-quantized-2026-02-27";
    let modelos = [
        ("Parakeet", OfflineModelConfig {
            transducer: OfflineTransducerModelConfig {
                encoder: ruta(pk, "encoder.int8.onnx"),
                decoder: ruta(pk, "decoder.int8.onnx"),
                joiner: ruta(pk, "joiner.int8.onnx"),
            },
            tokens: ruta(pk, "tokens.txt"),
            model_type: Some("nemo_transducer".into()),
            num_threads: 4,
            ..Default::default()
        }),
        ("Moonshine", OfflineModelConfig {
            moonshine: OfflineMoonshineModelConfig {
                encoder: ruta(ms, "encoder_model.ort"),
                merged_decoder: ruta(ms, "decoder_model_merged.ort"),
                ..Default::default()
            },
            tokens: ruta(ms, "tokens.txt"),
            num_threads: 4,
            ..Default::default()
        }),
    ];

    let args: Vec<String> = std::env::args().skip(1).collect();
    let casos: Vec<(String, Option<String>)> = if args.is_empty() {
        std::fs::read_to_string("pruebas/lectura.txt").expect("ejecútalo desde la carpeta del proyecto")
            .lines().enumerate()
            .map(|(i, f)| (format!("pruebas/resultados/lectura/{:02}.wav", i + 1), Some(f.to_owned())))
            .filter(|(a, _)| std::path::Path::new(a).exists()).collect()
    } else {
        args.into_iter().map(|a| (a, None)).collect()
    };
    if casos.is_empty() {
        eprintln!("No hay grabaciones: ejecuta antes target/release/grabar");
        std::process::exit(1);
    }

    for (nombre, conf) in modelos {
        let t = Instant::now();
        let rec = OfflineRecognizer::create(&OfflineRecognizerConfig { model_config: conf, ..Default::default() })
            .unwrap_or_else(|| panic!("no se pudo cargar {nombre}"));
        println!("== {nombre} (carga {:.2} s)", t.elapsed().as_secs_f32());
        let (mut mal, mut total, mut seg, mut dur) = (0, 0, 0.0, 0.0);
        for (archivo, frase) in &casos {
            let w = Wave::read(archivo).unwrap_or_else(|| panic!("no se pudo leer {archivo}"));
            let t = Instant::now();
            let s = rec.create_stream();
            s.accept_waveform(w.sample_rate(), w.samples());
            rec.decode(&s);
            let r = s.get_result().expect("sin resultado");
            let texto = r.text;
            let e = t.elapsed().as_secs_f32();
            seg += e;
            dur += w.num_samples() as f32 / w.sample_rate() as f32;
            let texto = texto.trim();
            // Confianza por fragmento: las dudas pueden delatar un error que el modelo «arregló».
            let dudas: Vec<String> = r.tokens.iter().zip(&r.ys_log_probs)
                .filter(|(_, p)| p.exp() < 0.8).map(|(t, p)| format!("{t}={:.2}", p.exp())).collect();
            match frase {
                Some(f) => {
                    let (a, b) = (palabras(f), palabras(texto));
                    let n = fallos(&a, &b);
                    mal += n;
                    total += a.len();
                    println!("{e:.2} s  {n} fallos  {texto}");
                    if n > 0 { println!("        leído:   {f}"); }
                    if !dudas.is_empty() { println!("        dudas:   {}", dudas.join(" ")); }
                }
                None => println!("{e:.2} s  {texto}"),
            }
        }
        println!("RTF {:.3}", seg / dur);
        if total > 0 { println!("{mal} fallos en {total} palabras ({:.0} %)", 100.0 * mal as f32 / total as f32); }
    }
}
