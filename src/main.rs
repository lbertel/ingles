//! Prototipo de terminal: micrófono, transcripción, profesor y voz.
//! Uso: ingles                       conversar
//!      ingles --wav a.wav b.wav     usar grabaciones en vez del micrófono (para medir)
//!      --mudo                       no suena, pero mide igual
//! Los datos van en ~/.local/share/ingles/ingles.db; INGLES_DATOS indica otro archivo.
use ingles::{
    Res,
    audio::{Altavoz, Microfono},
    datos::Datos,
    profesor::{Local, Mensaje, Profesor},
    situaciones::{Paso, REPETIR, SITUACIONES, Situacion, pide_repetir},
    texto::{comparable, frases, sacar_frase},
    voz::{Habla, Kokoro, Oido, VOCES},
};
use std::{
    collections::VecDeque,
    io::{Write, stdin, stdout},
    path::PathBuf,
    time::{Duration, Instant},
};

const CORREGIR: &str = "You correct sentences from a Spanish-speaking English learner. Do not use \
tools. Fix only real grammar mistakes with minimal changes. If the sentence is already correct, \
return it unchanged. Answer with one corrected sentence per line, same order, no numbers, no \
comments.\n\n";

struct Sesion {
    profesor: Local,
    habla: Habla,
    altavoz: Altavoz,
    situacion: &'static Situacion,
    charla: Vec<Mensaje>,
    /// Segundos entre que el usuario termina y se oye la respuesta.
    esperas: Vec<f32>,
}

impl Sesion {
    /// El profesor responde a la charla y lo dice en voz alta mientras lo escribe.
    /// `oido` es cuándo calló el usuario y cuánto tardó la transcripción.
    fn turno(&mut self, oido: Option<(Instant, f32)>) -> Res<()> {
        self.habla.callar();
        let inicio = oido.map_or_else(Instant::now, |o| o.0);
        let (mut pendiente, mut sin_decir) = (String::new(), Vec::new());
        let (mut texto1, mut frase1) = (None, None);
        print!("\nProfesor: ");
        let habla = &self.habla;
        let r = self.profesor.responder(&self.charla, 0.7, &mut |t| {
            texto1.get_or_insert_with(|| inicio.elapsed().as_secs_f32());
            print!("{t}");
            let _ = stdout().flush();
            pendiente.push_str(t);
            while let Some(f) = sacar_frase(&mut pendiente) {
                frase1.get_or_insert_with(|| inicio.elapsed().as_secs_f32());
                sin_decir.extend(habla.decir(&f));
            }
        })?;
        println!();
        if r.is_empty() { return Err("el profesor no contestó nada".into()); }
        if !pendiente.trim().is_empty() {
            frase1.get_or_insert_with(|| inicio.elapsed().as_secs_f32());
            sin_decir.extend(habla.decir(pendiente.trim()));
        }
        self.charla.push(Mensaje::nuevo("assistant", r));
        if !sin_decir.is_empty() {
            println!("  (no sé pronunciar: {}; añádelas a datos/lexico-extra.txt)", sin_decir.join(", "));
        }
        while self.altavoz.primer_sonido().is_none() && !self.habla.terminado() {
            std::thread::sleep(Duration::from_millis(10));
        }
        if let (Some((_, asr)), Some(s)) = (oido, self.altavoz.primer_sonido()) {
            let total = (s - inicio).as_secs_f32();
            println!(
                "  [transcripción {asr:.2} | 1er texto {:.2} | 1a frase {:.2} | se oye {total:.2} s]",
                texto1.unwrap_or(0.0), frase1.unwrap_or(0.0),
            );
            self.esperas.push(total);
        }
        Ok(())
    }

    /// Responde al usuario; si falla, su mensaje no se queda en la charla.
    fn contestar(&mut self, texto: String, oido: Option<(Instant, f32)>, datos: Option<&Datos>) -> Res<()> {
        let mut m = Mensaje::nuevo("user", texto);
        // El primer mensaje del usuario es la orden de empezar: por eso sale contado desde 1.
        let turno = self.charla.iter().filter(|m| m.rol == "user" && m.nota.as_deref() != Some(REPETIR)).count();
        let mut fin = false;
        m.nota = if pide_repetir(&m.texto) { Some(REPETIR.into()) } else { match self.situacion.paso(turno) {
            Paso::Nota(n) => Some(n),
            Paso::Despedida(n) => { fin = true; Some(n) }
            Paso::Nada => None,
        } };
        self.charla.push(m);
        if let Err(e) = self.turno(oido) {
            println!("\n  Error: {e}. Inténtalo otra vez.");
            self.charla.pop();
            return Ok(());
        }
        if let (Some(d), [.., tu, profesor]) = (datos, &self.charla[..]) {
            // Turno a turno: si algo se cierra de golpe, la conversación no se pierde.
            d.guardar_turno(self.situacion.clave, &tu.texto, &profesor.texto)?;
        }
        if fin {
            println!("\n  Situación completada: {}. s: ver tus correcciones. También puedes seguir hablando.", self.situacion.nombre);
        }
        Ok(())
    }

    /// Corrige lo dicho y guarda en `datos` los errores que el usuario confirme.
    /// Sin `datos` (medición) solo los muestra.
    fn correcciones(&mut self, datos: Option<&Datos>) -> Res<()> {
        // El primer mensaje del usuario es la orden de empezar.
        let dichas: Vec<String> = self.charla.iter().filter(|m| m.rol == "user").skip(1)
            .flat_map(|m| frases(&m.texto)).filter(|f| comparable(f).len() > 1).collect();
        if dichas.is_empty() { return Ok(()); }
        println!("\nRevisando lo que dijiste (frases: {})...", dichas.len());
        let (mut n, mut guardados, mut sin_revisar) = (0, 0, 0);
        // En grupos pequeños el modelo no se salta líneas y las primeras salen antes.
        for grupo in dichas.chunks(10) {
            let pide = [Mensaje::nuevo("user", format!("{CORREGIR}{}", grupo.join("\n")))];
            let r = self.profesor.responder(&pide, 0.0, &mut |_| {})?;
            let lineas: Vec<&str> = r.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
            if lineas.len() != grupo.len() {
                sin_revisar += grupo.len();
                continue;
            }
            for (d, c) in grupo.iter().zip(lineas) {
                // Sin espacios: «web page» y «webpage» son lo mismo.
                if comparable(d).concat() == comparable(c).concat() { continue; }
                n += 1;
                println!("\n  Dijiste: {d}\n  Mejor:   {c}");
                let Some(datos) = datos else { continue };
                match leer("  Enter: guardar para repasar. d: descartar (no lo dije así). ").as_deref() {
                    Some("d" | "n") => {}
                    Some(_) => {
                        datos.guardar_error(d, c)?;
                        guardados += 1;
                    }
                    None => return Ok(()),
                }
            }
        }
        if sin_revisar > 0 { println!("\nFrases sin revisar: {sin_revisar}; el profesor no contestó línea por línea."); }
        else if n == 0 { println!("Sin errores de gramática que corregir."); }
        if guardados > 0 { println!("\nGuardadas para repasar la próxima vez: {guardados}."); }
        Ok(())
    }

    fn decir_todo(&self, texto: &str) {
        self.habla.callar();
        for f in frases(texto) { self.habla.decir(&f); }
    }

    /// Frases falladas otros días, para decirlas bien en voz alta.
    fn repasar(&self, datos: &Datos, mic: &Microfono, oido: &Oido) -> Res<()> {
        let errores = datos.pendientes(5)?;
        if errores.is_empty() { return Ok(()); }
        println!("\nRepaso: di bien estas frases ({}). Enter: hablar. s: saltar el repaso. b: borrar la frase.", errores.len());
        for (i, e) in errores.iter().enumerate() {
            println!("\n{}/{}  Dijiste: {}", i + 1, errores.len(), e.dicho);
            let dicho = loop {
                match leer("> ").as_deref() {
                    None | Some("s") => return Ok(()),
                    Some("b") => { datos.borrar_error(e.id)?; break None; }
                    Some("") => {
                        self.habla.callar();
                        let Some(o) = escuchar(mic, oido)? else { return Ok(()) };
                        if let Some(o) = o { break Some(o.0); }
                    }
                    Some(t) => break Some(t.to_owned()),
                }
            };
            let Some(dicho) = dicho else { println!("  Borrada."); continue };
            let mut bien = comparable(&dicho) == comparable(&e.correcto);
            println!("  {} {}", if bien { "¡Bien!" } else { "Era:  " }, e.correcto);
            self.decir_todo(&e.correcto);
            if !bien {
                match leer("  Enter: seguir. b: lo dije bien (otra forma válida o mala transcripción). ").as_deref() {
                    None => return Ok(()),
                    Some(r) => bien = r == "b",
                }
            }
            let dias = datos.repasado(e, bien)?;
            println!("  Vuelve en {dias} {}.", if dias == 1 { "día" } else { "días" });
        }
        println!("\nFin del repaso.");
        Ok(())
    }
}

/// Lo dicho, cuándo calló el usuario y cuánto tardó la transcripción.
type Oido1 = (String, Instant, f32);

/// Graba hasta el siguiente Enter. `None`: se cerró la entrada; `Some(None)`: no se entendió.
fn escuchar(mic: &Microfono, oido: &Oido) -> Res<Option<Option<Oido1>>> {
    mic.empezar();
    let fin = leer("  GRABANDO. Enter al terminar... ");
    let m = mic.terminar();
    if fin.is_none() { return Ok(None); }
    entender(oido, &m, mic.hz).map(Some)
}

fn entender(oido: &Oido, muestras: &[f32], hz: u32) -> Res<Option<Oido1>> {
    let fin = Instant::now();
    if muestras.len() < hz as usize / 2 {
        println!("  Muy corto, no lo envío.");
        return Ok(None);
    }
    let t = oido.transcribir(muestras, hz)?;
    let asr = fin.elapsed().as_secs_f32();
    if t.texto.is_empty() {
        println!("  No te entendí. Acércate al micrófono y repite.");
        return Ok(None);
    }
    println!("Tú: {}", t.texto);
    if !t.dudas.is_empty() {
        let d: Vec<_> = t.dudas.iter().map(|(p, c)| format!("{p} {c:.2}")).collect();
        println!("  [dudas: {}]", d.join(", "));
    }
    Ok(Some((t.texto, fin, asr)))
}

fn leer(aviso: &str) -> Option<String> {
    print!("{aviso}");
    let _ = stdout().flush();
    let mut l = String::new();
    match stdin().read_line(&mut l) {
        Ok(n) if n > 0 => Some(l.trim().to_owned()),
        _ => None,
    }
}

/// `None`: se cerró la entrada.
fn elegir(datos: &Datos) -> Res<Option<&'static Situacion>> {
    println!("\n¿Qué quieres practicar?");
    for (i, s) in SITUACIONES.iter().enumerate() {
        match datos.veces(s.clave)? {
            0 => println!("  {}. {}", i + 1, s.nombre),
            n => println!("  {}. {} (sesiones: {n})", i + 1, s.nombre),
        }
    }
    loop {
        let Some(r) = leer("Número (Enter: 1): ") else { return Ok(None) };
        let n = if r.is_empty() { Some(1) } else { r.parse::<usize>().ok() };
        if let Some(s) = n.and_then(|n| n.checked_sub(1)).and_then(|i| SITUACIONES.get(i)) {
            println!();
            return Ok(Some(s));
        }
        println!("Escribe un número del 1 al {}.", SITUACIONES.len());
    }
}

fn main() {
    if let Err(e) = conversar() {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}

fn conversar() -> Res<()> {
    let (mut mudo, mut con_wav, mut wavs) = (false, false, VecDeque::new());
    for a in std::env::args().skip(1) {
        match &*a {
            "--mudo" => mudo = true,
            "--wav" => con_wav = true,
            _ if con_wav && !a.starts_with('-') => wavs.push_back(a),
            _ => return Err(format!("no entiendo «{a}». Uso: ingles [--mudo] [--wav a.wav ...]").into()),
        }
    }
    if con_wav && wavs.is_empty() { return Err("--wav necesita al menos un archivo".into()); }

    let casa = PathBuf::from(std::env::var("HOME")?).join(".local/share/ingles");
    let modelos = casa.join("modelos");
    println!("Cargando modelos...");
    let t = Instant::now();
    let (oido, kokoro, profesor) = std::thread::scope(|s| {
        let o = s.spawn(|| Oido::cargar(&modelos));
        let k = s.spawn(|| Kokoro::cargar(&modelos));
        let p = Local::lanzar(&modelos);
        (o.join().unwrap(), k.join().unwrap(), p)
    });
    let (oido, kokoro, profesor) = (oido?, kokoro?, profesor?);
    let mic = if con_wav { None } else { Some(Microfono::abrir()?) };
    // Las mediciones con grabaciones no cuentan como sesiones.
    let datos = if con_wav { None } else {
        let ruta = std::env::var_os("INGLES_DATOS").map_or(casa.join("ingles.db"), PathBuf::from);
        Some(Datos::abrir(&ruta)?)
    };
    let (altavoz, _flujo) = Altavoz::abrir(kokoro.hz(), mudo)?;
    let mut s = Sesion {
        profesor,
        habla: Habla::nueva(kokoro, altavoz.clone()),
        altavoz,
        situacion: &SITUACIONES[0],
        charla: Vec::new(),
        esperas: Vec::new(),
    };
    println!("Listo en {:.1} s.", t.elapsed().as_secs_f32());
    if let (Some(d), Some(m)) = (&datos, &mic) {
        s.repasar(d, m, &oido)?;
        let Some(elegida) = elegir(d)? else { return Ok(()) };
        s.situacion = elegida;
        s.habla.esperar();
        println!("Enter: hablar y Enter al terminar (también corta al profesor). \
                  r: repetir. v: cambiar de voz. s: salir y ver correcciones.\n\
                  Si escribes una frase, se envía como si la dijeras. Usa auriculares.");
    }
    s.charla = vec![Mensaje::nuevo("system", s.situacion.sistema()), Mensaje::nuevo("user", s.situacion.inicio())];
    // El saludo, además, deja las instrucciones leídas en la caché del modelo.
    s.turno(None)?;

    loop {
        if let Some(mic) = &mic {
            let Some(orden) = leer("\n> ") else { break };
            match &*orden {
                "s" => break,
                "r" | "v" => {
                    if orden == "v" {
                        s.habla.voz = (s.habla.voz + 1) % VOCES.len();
                        println!("  voz: {}", VOCES[s.habla.voz].0);
                    }
                    if let Some(m) = s.charla.iter().rfind(|m| m.rol == "assistant") {
                        s.decir_todo(&m.texto);
                    }
                }
                "" => {
                    s.habla.callar();
                    let Some(o) = escuchar(mic, &oido)? else { break };
                    if let Some((texto, fin, asr)) = o { s.contestar(texto, Some((fin, asr)), datos.as_ref())?; }
                }
                _ => s.contestar(orden, None, datos.as_ref())?,
            }
        } else {
            // Sin sonido no hay que esperar a que acabe de sonar, solo a que quede sintetizado.
            while !(s.habla.terminado() || mudo && s.habla.sintetizado()) {
                std::thread::sleep(Duration::from_millis(20));
            }
            let Some(a) = wavs.pop_front() else { break };
            let w = sherpa_onnx::Wave::read(&a).ok_or_else(|| format!("no se pudo leer {a}"))?;
            if let Some((texto, fin, asr)) = entender(&oido, w.samples(), w.sample_rate() as u32)? {
                s.contestar(texto, Some((fin, asr)), None)?;
            }
        }
    }

    s.habla.callar();
    s.correcciones(datos.as_ref())?;
    if !s.esperas.is_empty() {
        s.esperas.sort_by(f32::total_cmp);
        println!("\nEspera hasta oír la respuesta: mediana {:.2} s, peor {:.2} s ({} turnos).",
            s.esperas[s.esperas.len() / 2], s.esperas[s.esperas.len() - 1], s.esperas.len());
    }
    Ok(())
}
