//! Graba al usuario leyendo pruebas/lectura.txt; los audios quedan en pruebas/resultados/lectura.
//! Uso: grabar            graba todas las frases que falten
//!      grabar 3          repite la frase 3
//!      grabar probar     abre el micrófono un segundo y muestra el nivel, sin guardar nada
use cpal::{SampleFormat, traits::{DeviceTrait, HostTrait, StreamTrait}};
use std::{io::{Write, stdin, stdout}, path::Path, sync::{Arc, Mutex}, time::{Duration, Instant}};

type Muestras = Arc<Mutex<Vec<f32>>>;

/// Abre el micrófono por defecto; mezcla los canales a mono.
fn abrir(destino: Muestras) -> (cpal::Stream, u32) {
    let copia = destino.clone();
    let mic = cpal::default_host().default_input_device().expect("no hay micrófono");
    let conf = mic.default_input_config().expect("el micrófono no da su configuración");
    let (hz, canales) = (conf.sample_rate(), conf.channels() as usize);
    let error = |e: cpal::Error| eprintln!("micrófono: {e}");
    let formato = conf.sample_format();
    let flujo = match formato {
        SampleFormat::F32 => mic.build_input_stream(
            conf.into(),
            move |d: &[f32], _: &_| destino.lock().unwrap()
                .extend(d.chunks(canales).map(|c| c.iter().sum::<f32>() / canales as f32)),
            error, None),
        SampleFormat::I16 => mic.build_input_stream(
            conf.into(),
            move |d: &[i16], _: &_| destino.lock().unwrap()
                .extend(d.chunks(canales).map(|c| c.iter().map(|&x| x as f32 / 32768.0).sum::<f32>() / canales as f32)),
            error, None),
        otro => panic!("formato de micrófono no contemplado: {otro}"),
    }.expect("no se pudo abrir el micrófono");
    flujo.play().expect("no se pudo iniciar el micrófono");
    // La webcam C270 tarda en despertar: sin esta espera se pierden las primeras palabras.
    let inicio = Instant::now();
    while copia.lock().unwrap().is_empty() {
        assert!(inicio.elapsed() < Duration::from_secs(8), "el micrófono no entrega audio");
        std::thread::sleep(Duration::from_millis(20));
    }
    copia.lock().unwrap().clear();
    (flujo, hz)
}

fn pausa(texto: &str) {
    print!("{texto}");
    stdout().flush().unwrap();
    if stdin().read_line(&mut String::new()).unwrap() == 0 {
        println!();
        std::process::exit(1);
    }
}

fn main() {
    let arg = std::env::args().nth(1);
    if arg.as_deref() == Some("probar") {
        let m = Muestras::default();
        let (_flujo, hz) = abrir(m.clone());
        std::thread::sleep(Duration::from_secs(1));
        let m = m.lock().unwrap();
        println!("{hz} Hz, {} muestras, pico {:.3}", m.len(), m.iter().fold(0f32, |a, x| a.max(x.abs())));
        return;
    }
    let una: Option<usize> = arg.map(|a| a.parse().expect("indica un número de frase"));
    let texto = std::fs::read_to_string("pruebas/lectura.txt").expect("ejecútalo desde la carpeta del proyecto");
    let dir = Path::new("pruebas/resultados/lectura");
    std::fs::create_dir_all(dir).unwrap();
    println!("Lee cada frase tal como está escrita, aunque tenga errores, con tu ritmo normal.\n");
    for (i, frase) in texto.lines().enumerate().map(|(i, f)| (i + 1, f)) {
        let archivo = dir.join(format!("{i:02}.wav"));
        if una.map_or(archivo.exists(), |n| n != i) { continue; }
        println!("{i}. {frase}");
        pausa("   Enter para empezar... ");
        let m = Muestras::default();
        let (flujo, hz) = abrir(m.clone());
        pausa("   GRABANDO. Enter al terminar... ");
        drop(flujo);
        let m = m.lock().unwrap();
        if m.len() < hz as usize {
            println!("   demasiado corta, no se guarda. Repítela con: target/release/grabar {i}\n");
            continue;
        }
        let pico = m.iter().fold(0f32, |a, x| a.max(x.abs()));
        assert!(sherpa_onnx::write(&archivo.to_string_lossy(), &m, hz as i32), "no se pudo guardar");
        let aviso = if pico < 0.05 { "  <- muy bajo: acércate y repítela" } else if pico > 0.99 { "  <- saturado: aléjate y repítela" } else { "" };
        println!("   guardada, {:.1} s, pico {pico:.2}{aviso}\n", m.len() as f32 / hz as f32);
    }
    println!("Listo. Para repetir una: target/release/grabar <número>");
}
