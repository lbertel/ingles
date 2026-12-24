//! Prototipo de terminal: micrófono, transcripción, profesor y voz.
//! Uso: ingles                       conversar
//!      ingles --wav a.wav b.wav     usar grabaciones en vez del micrófono (para medir)
//!      --mudo                       no suena, pero mide igual
use ingles::{
    Res,
    audio::{Altavoz, Microfono},
    profesor::{Local, Mensaje, Profesor},
    texto::sacar_frase,
    voz::{Habla, Kokoro, Oido, VOCES},
};
use std::{
    collections::VecDeque,
    io::{Write, stdin, stdout},
    path::PathBuf,
    time::{Duration, Instant},
};

const SISTEMA: &str = "You are a friendly American job interviewer talking by voice with an A2 \
English learner whose native language is Spanish. Always start with a very short reaction of two to \
five words. Then say at most two short, simple sentences, and end with one question. Do not correct \
mistakes. Your words are read aloud: no lists, no symbols, no emojis, and write numbers as words. \
What the learner says comes from speech recognition and may contain wrong words; if it makes no \
sense, ask them to repeat it.";
const EMPEZAR: &str = "(The learner has just joined. Greet them and ask your first question.)";
const CORREGIR: &str = "You correct sentences from a Spanish-speaking English learner. Do not use \
tools. Fix only real grammar mistakes with minimal changes. If the sentence is already correct, \
return it unchanged. Answer with one corrected sentence per line, same order, no numbers, no \
comments.\n\n";

struct Sesion {
    profesor: Local,
    habla: Habla,
    altavoz: Altavoz,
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
    fn contestar(&mut self, texto: String, oido: Option<(Instant, f32)>) {
        self.charla.push(Mensaje::nuevo("user", texto));
        if let Err(e) = self.turno(oido) {
            println!("\n  Error: {e}. Inténtalo otra vez.");
            self.charla.pop();
        }
    }

    fn correcciones(&mut self) -> Res<()> {
        // El primer mensaje del usuario es la orden de empezar.
        let dichas: Vec<&str> =
            self.charla.iter().filter(|m| m.rol == "user").skip(1).map(|m| &*m.texto).collect();
        if dichas.is_empty() { return Ok(()); }
        println!("\nRevisando lo que dijiste...");
        let pide = [Mensaje::nuevo("user", format!("{CORREGIR}{}", dichas.join("\n")))];
        let r = self.profesor.responder(&pide, 0.0, &mut |_| {})?;
        let lineas: Vec<&str> = r.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        if lineas.len() != dichas.len() {
            println!("No pude emparejar las correcciones; esto respondió el profesor:\n{r}");
            return Ok(());
        }
        // Abrir una contracción no es corregir.
        let limpio = |s: &str| {
            let mut s = s.to_lowercase().replace('’', "'");
            for (a, b) in [("won't", "will not"), ("can't", "cannot"), ("n't", " not"), ("'m", " am"),
                ("'re", " are"), ("'ve", " have"), ("'ll", " will"), ("it's", "it is")] {
                s = s.replace(a, b);
            }
            s.split_whitespace()
                .map(|p| p.trim_matches(|c: char| !c.is_alphanumeric()).to_owned())
                .filter(|p| !p.is_empty()).collect::<Vec<_>>()
        };
        let mut n = 0;
        for (d, c) in dichas.iter().zip(&lineas).filter(|(d, c)| limpio(d) != limpio(c)) {
            println!("\n  Dijiste: {d}\n  Mejor:   {c}");
            n += 1;
        }
        if n == 0 { println!("Sin errores de gramática que corregir."); }
        println!("\n(La transcripción a veces arregla o cambia palabras: puede faltar o sobrar algún error.)");
        Ok(())
    }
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

    let modelos = PathBuf::from(std::env::var("HOME")?).join(".local/share/ingles/modelos");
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
    let (altavoz, _flujo) = Altavoz::abrir(kokoro.hz(), mudo)?;
    let mut s = Sesion {
        profesor,
        habla: Habla::nueva(kokoro, altavoz.clone()),
        altavoz,
        charla: vec![Mensaje::nuevo("system", SISTEMA), Mensaje::nuevo("user", EMPEZAR)],
        esperas: Vec::new(),
    };
    println!("Listo en {:.1} s.", t.elapsed().as_secs_f32());
    if mic.is_some() {
        println!("Enter: hablar y Enter al terminar (también corta al profesor). \
                  r: repetir. v: cambiar de voz. s: salir y ver correcciones.\n\
                  Si escribes una frase, se envía como si la dijeras. Usa auriculares.");
    }
    // El saludo, además, deja las instrucciones leídas en la caché del modelo.
    s.turno(None)?;

    loop {
        let (muestras, hz) = if let Some(mic) = &mic {
            let Some(orden) = leer("\n> ") else { break };
            match &*orden {
                "s" => break,
                "r" | "v" => {
                    s.habla.callar();
                    if orden == "v" {
                        s.habla.voz = (s.habla.voz + 1) % VOCES.len();
                        println!("  voz: {}", VOCES[s.habla.voz].0);
                    }
                    if let Some(m) = s.charla.iter().rfind(|m| m.rol == "assistant") {
                        let mut t = format!("{} ", m.texto);
                        while let Some(f) = sacar_frase(&mut t) { s.habla.decir(&f); }
                        if !t.trim().is_empty() { s.habla.decir(t.trim()); }
                    }
                    continue;
                }
                "" => {}
                _ => { s.contestar(orden, None); continue; }
            }
            s.habla.callar();
            mic.empezar();
            let fin = leer("  GRABANDO. Enter al terminar... ");
            let m = mic.terminar();
            if fin.is_none() { break; }
            (m, mic.hz)
        } else {
            // Sin sonido no hay que esperar a que acabe de sonar, solo a que quede sintetizado.
            while !(s.habla.terminado() || mudo && s.habla.sintetizado()) { std::thread::sleep(Duration::from_millis(20)); }
            let Some(a) = wavs.pop_front() else { break };
            let w = sherpa_onnx::Wave::read(&a).ok_or_else(|| format!("no se pudo leer {a}"))?;
            (w.samples().to_vec(), w.sample_rate() as u32)
        };
        let fin = Instant::now();
        if muestras.len() < hz as usize / 2 {
            println!("  Muy corto, no lo envío.");
            continue;
        }
        let t = oido.transcribir(&muestras, hz)?;
        let asr = fin.elapsed().as_secs_f32();
        if t.texto.is_empty() {
            println!("  No te entendí. Acércate al micrófono y repite.");
            continue;
        }
        println!("Tú: {}", t.texto);
        if !t.dudas.is_empty() {
            let d: Vec<_> = t.dudas.iter().map(|(p, c)| format!("{p} {c:.2}")).collect();
            println!("  [dudas: {}]", d.join(", "));
        }
        s.contestar(t.texto, Some((fin, asr)));
    }

    s.habla.callar();
    s.correcciones()?;
    if !s.esperas.is_empty() {
        s.esperas.sort_by(f32::total_cmp);
        println!("\nEspera hasta oír la respuesta: mediana {:.2} s, peor {:.2} s ({} turnos).",
            s.esperas[s.esperas.len() / 2], s.esperas[s.esperas.len() - 1], s.esperas.len());
    }
    Ok(())
}
