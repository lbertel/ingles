//! Conversación sin ventana, para medir y probar.
//! Uso: terminal [--mudo] [--situacion clave] --wav a.wav b.wav   con grabaciones
//!      terminal [--mudo] [--situacion clave] < frases.txt       una frase escrita por línea
//!      --redaccion                 el texto de la entrada es una redacción: solo lo corrige
//!      --explicar                  traduce y explica el texto de la entrada, frase por frase
//!      --nivel A1|A2|B1|B2|C1     por defecto, A1
//!      --nube                      conversa el modelo de la nube (gasta cuota de Antigravity)
//! Nunca guarda nada, salvo que INGLES_DATOS indique un archivo.
use ingles::{
    explicar::partir,
    nucleo::{Evento, Nucleo, Opciones, Orden},
    niveles::{INICIAL, NIVELES, posicion},
    situaciones::{SITUACIONES, situacion as buscar},
};
use std::{io::Write, path::PathBuf};

fn main() {
    let (mut mudo, mut con_wav, mut situacion, mut ordenes) = (false, false, &SITUACIONES[0], Vec::new());
    let (mut redaccion, mut explicar, mut nube) = (false, false, false);
    let mut nivel = &NIVELES[INICIAL];
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match &*a {
            "--mudo" => mudo = true,
            "--wav" => con_wav = true,
            "--nube" => nube = true,
            "--explicar" => explicar = true,
            "--redaccion" => redaccion = true,
            "--situacion" => {
                let clave = args.next().unwrap_or_default();
                situacion = buscar(&clave).unwrap_or_else(|| {
                    let claves: Vec<_> = SITUACIONES.iter().map(|s| s.clave).collect();
                    salir(&format!("situaciones: {}", claves.join(", ")))
                });
            }
            "--nivel" => {
                nivel = posicion(&args.next().unwrap_or_default()).map(|i| &NIVELES[i])
                    .unwrap_or_else(|| salir("niveles: A1, A2, B1, B2, C1"));
            }
            _ if con_wav && !a.starts_with('-') => ordenes.push(Orden::Wav(a.into())),
            _ => salir(&format!("no entiendo «{a}»; el uso está al principio de src/bin/terminal.rs")),
        }
    }
    let mut por_explicar = Vec::new();
    if explicar {
        por_explicar = partir(&std::io::read_to_string(std::io::stdin()).unwrap_or_else(|e| salir(&e.to_string())));
        if por_explicar.is_empty() { salir("no hay texto"); }
    } else if !con_wav {
        ordenes.extend(std::io::stdin().lines().map_while(Result::ok).filter(|l| !l.trim().is_empty()).map(Orden::Escribir));
    }

    let casa = PathBuf::from(std::env::var("HOME").expect("falta HOME"));
    let (nucleo, eventos) = Nucleo::lanzar(
        Opciones {
            modelos: casa.join(".local/share/ingles/modelos"),
            datos: std::env::var_os("INGLES_DATOS").map(PathBuf::from),
            mudo,
        },
        || {},
    );
    nucleo.pedir(Orden::Nivel(nivel));
    nucleo.pedir(Orden::Nube(nube));
    if explicar {
        let texto: std::sync::Arc<str> = por_explicar.join("\n").into();
        for (vez, frase) in por_explicar.iter().cloned().enumerate() {
            nucleo.pedir(Orden::Explicar { vez, texto: texto.clone(), frase });
        }
    } else if redaccion {
        let lineas: Vec<String> = ordenes.into_iter().filter_map(|o| if let Orden::Escribir(l) = o { Some(l) } else { None }).collect();
        nucleo.pedir(Orden::CorregirTexto(lineas.join("\n")));
    } else {
        nucleo.pedir(Orden::Conversar(situacion));
        ordenes.into_iter().for_each(|o| nucleo.pedir(o));
        nucleo.pedir(Orden::Corregir);
    }

    let mut reloj = std::time::Instant::now();
    let (mut esperas, mut en_linea, mut fallo) = (Vec::new(), false, false);
    for e in eventos {
        if !matches!(e, Evento::Trozo(_)) && std::mem::take(&mut en_linea) { println!(); }
        match e {
            Evento::Trozo(t) => {
                print!("{}{t}", if en_linea { "" } else { "Profesor: " });
                let _ = std::io::stdout().flush();
                en_linea = true;
            }
            Evento::Listo(s) => {
                println!("Listo en {s:.1} s.");
                reloj = std::time::Instant::now();
            }
            Evento::Explicada { vez, r } => {
                println!("\n{}  [{:.1} s]", por_explicar[vez], reloj.elapsed().as_secs_f32());
                reloj = std::time::Instant::now();
                match r {
                    Ok(e) => println!("  {}\n  - {}", e.traduccion, e.motivos.join("\n  - ")),
                    Err(e) => println!("  Error: {e}"),
                }
                if vez + 1 == por_explicar.len() { break; }
            }
            Evento::Tu(t, dudas) => println!("\nTú: {t}{}", if dudas.is_empty() { String::new() } else { format!("  {dudas:?}") }),
            Evento::Tiempos { transcripcion, texto, frase, sonido } => {
                println!("  [transcripción {transcripcion:.2} | 1er texto {texto:.2} | 1a frase {frase:.2} | se oye {sonido:.2} s]");
                esperas.push(sonido);
            }
            Evento::Correccion { dicho, correcto } => println!("\n  Dijiste: {dicho}\n  Mejor:   {correcto}"),
            Evento::FinCorrecciones { sin_revisar } => {
                println!("Frases sin revisar: {sin_revisar}");
                break;
            }
            Evento::Fallo(e) => {
                eprintln!("Error: {e}");
                fallo = true;
                break;
            }
            Evento::Estado(_) | Evento::Conversacion | Evento::FinRespuesta => {}
            otro => println!("  {otro:?}"),
        }
    }
    drop(nucleo);
    if !esperas.is_empty() {
        esperas.sort_by(f32::total_cmp);
        println!("\nEspera hasta oír la respuesta: mediana {:.2} s, peor {:.2} s ({} turnos).",
            esperas[esperas.len() / 2], esperas[esperas.len() - 1], esperas.len());
    }
    std::process::exit(fallo as i32);
}

fn salir(aviso: &str) -> ! {
    eprintln!("{aviso}");
    std::process::exit(2);
}
