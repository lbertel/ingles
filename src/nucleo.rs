//! La sesión completa en un hilo propio: recibe órdenes y emite eventos.
//! Quien la usa (ventana o terminal) nunca espera a los modelos.
use crate::{
    Res,
    audio::{Altavoz, Microfono, Volumen},
    datos::Datos,
    explicar::{self, Explicacion},
    niveles::{INICIAL, NIVELES, Nivel},
    profesor::{Local, Mensaje, Nube, Profesor},
    situaciones::{Paso, REPETIR, Situacion, pide_repetir},
    texto::{comparable, frases, sacar_frase},
    voz::{Habla, Kokoro, Oido},
};
use std::{
    path::PathBuf,
    sync::{Arc, mpsc::{Receiver, RecvTimeoutError, Sender, channel}},
    thread::JoinHandle,
    time::{Duration, Instant},
};

const CORREGIR: &str = "You correct sentences from a Spanish-speaking English learner. Do not use \
tools. Fix only real grammar mistakes with minimal changes. If the sentence is already correct, \
return it unchanged. Answer with one corrected sentence per line, same order, no numbers, no \
comments.\n\n";

pub enum Orden {
    /// Empieza una conversación nueva: el profesor saluda.
    Conversar(&'static Situacion),
    /// Abre el micrófono sin conversación.
    Repasar,
    Grabar,
    /// Transcribe lo grabado: en una conversación el profesor contesta; en un repaso solo
    /// se emite `Evento::Tu`.
    Terminar,
    CancelarGrabacion,
    Escribir(String),
    /// Usa una grabación en lugar del micrófono, para medir.
    Wav(PathBuf),
    Decir(String),
    /// Un texto a esta velocidad respecto a la del nivel. En un diálogo, 0 es mujer y 1 hombre,
    /// porque las preguntas los nombran; si solo habla 0, es la voz elegida.
    Leer(&'static [(usize, &'static str)], f32),
    Callar,
    Voz(usize),
    /// Vale desde la conversación siguiente; la velocidad de la voz, desde ya.
    Nivel(&'static Nivel),
    /// Quién conversa desde la próxima vez: un modelo en la nube (solo recibe texto) o el de este PC.
    /// Las correcciones las hace siempre el de este PC.
    Nube(bool),
    /// Termina la conversación y revisa lo que dijo el usuario.
    Corregir,
    /// Revisa un texto escrito por el usuario.
    CorregirTexto(String),
    GuardarErrores(Vec<(String, String)>),
    /// Traduce y explica una frase de un texto. Va de una en una para que quien pide pueda parar.
    /// `vez` vuelve en la respuesta: distingue los textos.
    Explicar { vez: usize, texto: Arc<str>, frase: String },
    /// Vuelve al inicio: suelta el micrófono.
    Dejar,
    Salir,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Estado {
    /// Esperando al usuario.
    Libre,
    Hablando,
    Grabando,
    Transcribiendo,
    Pensando,
    Corrigiendo,
}

#[derive(Debug)]
pub enum Evento {
    /// Modelos cargados, en estos segundos.
    Listo(f32),
    /// No se puede seguir: fallaron los modelos o el altavoz.
    Fallo(String),
    Estado(Estado),
    /// Empieza la conversación pedida: lo anterior era de otra.
    Conversacion,
    /// Los errores ya están en la base de datos.
    Guardados,
    /// Lo que dijo el usuario y sus fragmentos dudosos.
    Tu(String, Vec<(String, f32)>),
    /// Texto del profesor según llega.
    Trozo(String),
    FinRespuesta,
    /// Quién lleva la conversación: `true`, la nube.
    EnNube(bool),
    /// El profesor no pudo contestar: el último mensaje del usuario no cuenta.
    TurnoFallido(String),
    /// Turnos hechos del guion.
    Progreso(usize),
    SinPronunciar(Vec<String>),
    Tiempos { transcripcion: f32, texto: f32, frase: f32, sonido: f32 },
    Aviso(String),
    /// Frases que se van a revisar.
    Revisando(usize),
    Correccion { dicho: String, correcto: String },
    /// Frases que el profesor no supo revisar.
    FinCorrecciones { sin_revisar: usize },
    Explicada { vez: usize, r: Result<Explicacion, String> },
}

pub struct Opciones {
    pub modelos: PathBuf,
    /// Sin base de datos no se guarda nada.
    pub datos: Option<PathBuf>,
    pub mudo: bool,
}

pub struct Nucleo {
    ordenes: Sender<Orden>,
    hilo: Option<JoinHandle<()>>,
    pub volumen: Volumen,
}

impl Nucleo {
    /// `avisar` se llama después de cada evento, para despertar a la ventana.
    pub fn lanzar(op: Opciones, avisar: impl Fn() + Send + 'static) -> (Self, Receiver<Evento>) {
        let (ordenes, cola) = channel();
        let (tx, eventos) = channel();
        let volumen = Volumen::default();
        let v = volumen.clone();
        let hilo = std::thread::spawn(move || {
            let emitir = move |e| {
                let _ = tx.send(e);
                avisar();
            };
            if let Err(e) = Sesion::cargar(op, v, &emitir).and_then(|mut s| s.atender(&cola)) {
                emitir(Evento::Fallo(e.to_string()));
            }
        });
        (Self { ordenes, hilo: Some(hilo), volumen }, eventos)
    }

    pub fn pedir(&self, o: Orden) {
        let _ = self.ordenes.send(o);
    }
}

impl Drop for Nucleo {
    /// Da un momento para cerrar con orden. Si el hilo está ocupado, el sistema termina
    /// `llama-server` al acabar el proceso.
    fn drop(&mut self) {
        self.pedir(Orden::Salir);
        let Some(h) = self.hilo.take() else { return };
        let inicio = Instant::now();
        while !h.is_finished() && inicio.elapsed() < Duration::from_secs(2) {
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

struct Sesion<'a> {
    emitir: &'a dyn Fn(Evento),
    profesor: Local,
    quiere_nube: bool,
    nube: Option<Nube>,
    /// Donde trabaja `agy`.
    carpeta_nube: PathBuf,
    oido: Oido,
    habla: Habla,
    altavoz: Altavoz,
    _flujo: cpal::Stream,
    mic: Option<Microfono>,
    volumen: Volumen,
    nivel: &'static Nivel,
    datos: Option<Datos>,
    mudo: bool,
    /// `None` en el repaso y en el inicio.
    situacion: Option<&'static Situacion>,
    charla: Vec<Mensaje>,
    estado: Estado,
}

impl<'a> Sesion<'a> {
    fn cargar(op: Opciones, volumen: Volumen, emitir: &'a dyn Fn(Evento)) -> Res<Self> {
        let t = Instant::now();
        let datos = op.datos.as_deref().map(Datos::abrir).transpose()?;
        let (oido, kokoro, profesor) = std::thread::scope(|s| {
            let o = s.spawn(|| Oido::cargar(&op.modelos));
            let k = s.spawn(|| Kokoro::cargar(&op.modelos));
            let p = Local::lanzar(&op.modelos);
            (o.join().unwrap(), k.join().unwrap(), p)
        });
        let (oido, kokoro, profesor) = (oido?, kokoro?, profesor?);
        let (altavoz, _flujo) = Altavoz::abrir(kokoro.hz(), op.mudo)?;
        emitir(Evento::Listo(t.elapsed().as_secs_f32()));
        Ok(Self {
            emitir,
            profesor,
            quiere_nube: false,
            nube: None,
            carpeta_nube: op.modelos.with_file_name("agente"),
            oido,
            habla: Habla::nueva(kokoro, altavoz.clone()),
            altavoz,
            _flujo,
            mic: None,
            volumen,
            nivel: &NIVELES[INICIAL],
            datos,
            mudo: op.mudo,
            situacion: None,
            charla: Vec::new(),
            estado: Estado::Libre,
        })
    }

    fn emitir(&self, e: Evento) {
        (self.emitir)(e);
    }

    fn pasar_a(&mut self, e: Estado) {
        if self.estado != e {
            self.estado = e;
            self.emitir(Evento::Estado(e));
        }
    }

    fn atender(&mut self, cola: &Receiver<Orden>) -> Res<()> {
        loop {
            let orden = if self.estado == Estado::Hablando {
                match cola.recv_timeout(Duration::from_millis(50)) {
                    Err(RecvTimeoutError::Timeout) => {
                        if self.habla.terminado() { self.pasar_a(Estado::Libre); }
                        continue;
                    }
                    r => r.ok(),
                }
            } else {
                cola.recv().ok()
            };
            match orden {
                None | Some(Orden::Salir) => return Ok(()),
                // Un fallo suelto (micrófono, base de datos) no cierra la sesión.
                Some(o) => if let Err(e) = self.cumplir(o) {
                    self.emitir(Evento::Aviso(e.to_string()));
                    self.reposo();
                }
            }
        }
    }

    fn reposo(&mut self) {
        let e = if self.habla.terminado() { Estado::Libre } else { Estado::Hablando };
        self.pasar_a(e);
    }

    fn cumplir(&mut self, o: Orden) -> Res<()> {
        match o {
            Orden::Conversar(s) => {
                self.emitir(Evento::Conversacion);
                if let Err(e) = self.preparar_nube() { self.emitir(Evento::Aviso(format!("{e}. Sigues con el profesor de este PC."))); }
                self.emitir(Evento::EnNube(self.nube.is_some()));
                self.situacion = Some(s);
                self.charla = vec![Mensaje::nuevo("system", s.sistema(self.nivel)), Mensaje::nuevo("user", s.inicio())];
                if let Some(d) = &self.datos { d.nueva_sesion(self.nivel.clave); }
                // El saludo, además, deja las instrucciones leídas en la caché del modelo.
                if let Err(e) = self.responder(None) { self.emitir(Evento::TurnoFallido(e.to_string())); }
                // Sin micrófono aún se puede escribir; Grabar volverá a intentarlo.
                if self.datos.is_some() { self.abrir_mic()?; }
                self.reposo();
            }
            Orden::Repasar => {
                self.situacion = None;
                self.abrir_mic()?;
            }
            Orden::Grabar => {
                self.habla.callar();
                self.abrir_mic()?;
                self.mic.as_ref().unwrap().empezar();
                self.pasar_a(Estado::Grabando);
            }
            Orden::Terminar => {
                if self.estado != Estado::Grabando { return Ok(()); }
                let mic = self.mic.as_ref().unwrap();
                let (m, hz) = (mic.terminar(), mic.hz);
                self.entender(&m, hz)?;
            }
            Orden::CancelarGrabacion => {
                if self.estado == Estado::Grabando {
                    self.mic.as_ref().unwrap().terminar();
                    self.pasar_a(Estado::Libre);
                }
            }
            Orden::Escribir(t) => {
                self.emitir(Evento::Tu(t.clone(), Vec::new()));
                if self.situacion.is_some() { self.contestar(t, None)?; }
            }
            Orden::Wav(a) => {
                // Sin sonido no hay que esperar a que acabe de sonar, solo a que quede sintetizado.
                while !(self.habla.terminado() || self.mudo && self.habla.sintetizado()) {
                    std::thread::sleep(Duration::from_millis(20));
                }
                let w = sherpa_onnx::Wave::read(&a.to_string_lossy())
                    .ok_or_else(|| format!("no se pudo leer {}", a.display()))?;
                self.entender(w.samples(), w.sample_rate() as u32)?;
            }
            Orden::Decir(t) => {
                self.habla.callar();
                let faltan = frases(&t).iter().flat_map(|f| self.habla.decir(f)).collect();
                self.sin_pronunciar(faltan);
                self.reposo();
            }
            Orden::Leer(lineas, ritmo) => {
                self.habla.callar();
                let (voz, velocidad) = (self.habla.voz, self.habla.velocidad);
                self.habla.velocidad = velocidad * ritmo;
                let dialogo = lineas.iter().any(|l| l.0 > 0);
                let mut faltan = Vec::new();
                for (quien, linea) in lineas {
                    if dialogo { self.habla.voz = *quien; }
                    for f in frases(linea) { faltan.extend(self.habla.decir(&f)); }
                }
                (self.habla.voz, self.habla.velocidad) = (voz, velocidad);
                self.sin_pronunciar(faltan);
                self.reposo();
            }
            Orden::Callar => {
                self.habla.callar();
                self.pasar_a(Estado::Libre);
            }
            Orden::Voz(v) => self.habla.voz = v,
            Orden::Nivel(n) => {
                self.nivel = n;
                self.habla.velocidad = n.velocidad;
            }
            Orden::Nube(si) => {
                self.quiere_nube = si;
                self.preparar_nube()?;
            }
            Orden::Corregir => {
                // El primer mensaje del usuario es la orden de empezar.
                let dichas = self.charla.iter().filter(|m| m.rol == "user").skip(1).flat_map(|m| frases(&m.texto)).collect();
                self.corregir(dichas)?;
            }
            Orden::CorregirTexto(t) => {
                // Sus errores no son de la conversación anterior.
                if let Some(d) = &self.datos { d.nueva_sesion(self.nivel.clave); }
                self.corregir(frases(&t))?;
            }
            Orden::GuardarErrores(v) => if let Some(d) = &self.datos {
                for (dicho, correcto) in &v { d.guardar_error(dicho, correcto)?; }
                self.emitir(Evento::Guardados);
            }
            Orden::Explicar { vez, texto, frase } => {
                // No calla la voz: puede estar leyendo una frase ya explicada.
                self.pasar_a(Estado::Pensando);
                let pide = [Mensaje::nuevo("user", explicar::pregunta(self.nivel, &texto, &frase))];
                let r = self.profesor.responder(&pide, 0.0, &mut |_| {}).map_err(|e| e.to_string())
                    .and_then(|r| explicar::leer(&r).ok_or_else(|| "el profesor contestó algo que no se entiende".into()));
                self.emitir(Evento::Explicada { vez, r });
                self.reposo();
            }
            Orden::Dejar => {
                self.habla.callar();
                self.mic = None;
                self.situacion = None;
                self.pasar_a(Estado::Libre);
                // Deja abierto el de la próxima charla: así el saludo tarda menos.
                self.preparar_nube()?;
            }
            Orden::Salir => unreachable!(),
        }
        Ok(())
    }

    /// Un `agy` sin estrenar si se conversa en la nube; ninguno si no.
    fn preparar_nube(&mut self) -> Res<()> {
        if !self.quiere_nube { self.nube = None; }
        else if self.nube.as_ref().is_none_or(Nube::usada) {
            self.nube = None;
            self.nube = Some(Nube::lanzar(&self.carpeta_nube)?);
        }
        Ok(())
    }

    fn abrir_mic(&mut self) -> Res<()> {
        if self.mic.is_none() { self.mic = Some(Microfono::abrir(self.volumen.clone())?); }
        Ok(())
    }

    fn entender(&mut self, muestras: &[f32], hz: u32) -> Res<()> {
        let fin = Instant::now();
        self.pasar_a(Estado::Transcribiendo);
        if muestras.len() < hz as usize / 2 { return Err("Muy corto: habla un poco más antes de terminar.".into()); }
        let t = self.oido.transcribir(muestras, hz)?;
        let asr = fin.elapsed().as_secs_f32();
        if t.texto.is_empty() { return Err("No te entendí. Acércate al micrófono y repite.".into()); }
        self.emitir(Evento::Tu(t.texto.clone(), t.dudas));
        if self.situacion.is_some() { self.contestar(t.texto, Some((fin, asr)))?; }
        else { self.pasar_a(Estado::Libre); }
        Ok(())
    }

    /// El profesor contesta y lo dice en voz alta mientras lo escribe.
    /// `oido`: cuándo calló el usuario y cuánto tardó la transcripción.
    fn responder(&mut self, oido: Option<(Instant, f32)>) -> Res<()> {
        self.habla.callar();
        self.pasar_a(Estado::Pensando);
        let inicio = oido.map_or_else(Instant::now, |o| o.0);
        let (mut pendiente, mut faltan) = (String::new(), Vec::new());
        let (mut texto1, mut frase1) = (None, None);
        let (habla, emitir) = (&self.habla, self.emitir);
        let mut al_llegar = |t: &str| {
            texto1.get_or_insert_with(|| inicio.elapsed().as_secs_f32());
            emitir(Evento::Trozo(t.to_owned()));
            pendiente.push_str(t);
            while let Some(f) = sacar_frase(&mut pendiente) {
                frase1.get_or_insert_with(|| inicio.elapsed().as_secs_f32());
                faltan.extend(habla.decir(&f));
            }
        };
        let mut empezo = false;
        let de_la_nube = self.nube.as_mut().map(|n| n.responder(&self.charla, 0.7, &mut |t| {
            empezo = true;
            al_llegar(t);
        }));
        let r = match de_la_nube {
            Some(Ok(r)) => r,
            otro => {
                if let Some(Err(e)) = otro {
                    // El resto de la charla sigue aquí: `agy` ya no la conoce entera.
                    self.nube = None;
                    emitir(Evento::EnNube(false));
                    // Con la respuesta a medias, otra encima no se entendería.
                    if empezo { return Err(format!("se cortó la nube ({e}); reenvíalo y sigue el profesor de este PC").into()); }
                    emitir(Evento::Aviso(format!("La nube falla: {e}. Sigue el profesor de este PC.")));
                }
                self.profesor.responder(&self.charla, 0.7, &mut al_llegar)?
            }
        };
        if r.is_empty() { return Err("el profesor no contestó nada".into()); }
        if !pendiente.trim().is_empty() {
            frase1.get_or_insert_with(|| inicio.elapsed().as_secs_f32());
            faltan.extend(habla.decir(pendiente.trim()));
        }
        self.charla.push(Mensaje::nuevo("assistant", r));
        self.emitir(Evento::FinRespuesta);
        self.sin_pronunciar(faltan);
        while self.altavoz.primer_sonido().is_none() && !self.habla.terminado() {
            std::thread::sleep(Duration::from_millis(10));
        }
        if let (Some((_, transcripcion)), Some(s)) = (oido, self.altavoz.primer_sonido()) {
            self.emitir(Evento::Tiempos {
                transcripcion,
                texto: texto1.unwrap_or(0.0),
                frase: frase1.unwrap_or(0.0),
                sonido: (s - inicio).as_secs_f32(),
            });
        }
        Ok(())
    }

    fn sin_pronunciar(&self, faltan: Vec<String>) {
        if !faltan.is_empty() { self.emitir(Evento::SinPronunciar(faltan)); }
    }

    /// Contesta al usuario; si falla, su mensaje no se queda en la charla.
    fn contestar(&mut self, texto: String, oido: Option<(Instant, f32)>) -> Res<()> {
        let Some(situacion) = self.situacion else { return Ok(()) };
        let mut m = Mensaje::nuevo("user", texto);
        // El primer mensaje del usuario es la orden de empezar: por eso sale contado desde 1.
        let turno = self.charla.iter().filter(|m| m.rol == "user" && m.nota.as_deref() != Some(REPETIR)).count();
        let repetir = pide_repetir(&m.texto);
        m.nota = if repetir { Some(REPETIR.into()) } else {
            match situacion.paso(turno) {
                Paso::Nota(n) | Paso::Despedida(n) => Some(n),
                Paso::Nada => None,
            }
        };
        self.charla.push(m);
        if let Err(e) = self.responder(oido) {
            self.charla.pop();
            self.habla.callar();
            self.emitir(Evento::TurnoFallido(e.to_string()));
            self.pasar_a(Estado::Libre);
            return Ok(());
        }
        if !repetir { self.emitir(Evento::Progreso(turno)); }
        self.reposo();
        if let (Some(d), [.., tu, profesor]) = (&self.datos, &self.charla[..]) {
            // Turno a turno: si algo se cierra de golpe, la conversación no se pierde.
            d.guardar_turno(situacion.clave, &tu.texto, &profesor.texto)?;
        }
        Ok(())
    }

    fn corregir(&mut self, mut dichas: Vec<String>) -> Res<()> {
        dichas.retain(|f| comparable(f).len() > 1);
        self.habla.callar();
        self.mic = None;
        self.situacion = None;
        self.pasar_a(Estado::Corrigiendo);
        let r = self.revisar(&dichas);
        // Si algo falla a medias, no se dice que está todo bien.
        if r.is_err() { self.emitir(Evento::FinCorrecciones { sin_revisar: dichas.len() }); }
        self.pasar_a(Estado::Libre);
        r
    }

    fn revisar(&mut self, dichas: &[String]) -> Res<()> {
        self.emitir(Evento::Revisando(dichas.len()));
        let mut sin_revisar = 0;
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
                if comparable(d).concat() != comparable(c).concat() {
                    self.emitir(Evento::Correccion { dicho: d.clone(), correcto: c.to_owned() });
                }
            }
        }
        self.emitir(Evento::FinCorrecciones { sin_revisar });
        Ok(())
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::textos::ESCUCHAR;

    /// Necesita los modelos: cargo test --release -- --ignored
    #[test]
    #[ignore]
    fn lee_un_dialogo_y_se_puede_callar() {
        let modelos = PathBuf::from(std::env::var("HOME").unwrap()).join(".local/share/ingles/modelos");
        let (n, eventos) = Nucleo::lanzar(Opciones { modelos, datos: None, mudo: true }, || {});
        n.pedir(Orden::Leer(ESCUCHAR[0].lineas, 0.8));
        let mut desde = Instant::now();
        let mut hablo = false;
        for e in eventos {
            match e {
                Evento::Listo(_) => desde = Instant::now(),
                Evento::Estado(Estado::Hablando) => {
                    hablo = true;
                    std::thread::sleep(Duration::from_secs(2));
                    n.pedir(Orden::Callar);
                }
                Evento::Estado(Estado::Libre) => break,
                otro => panic!("{otro:?}"),
            }
        }
        // El diálogo dura más de 10 s: si paró antes, es que calló.
        assert!(hablo && desde.elapsed() < Duration::from_secs(6), "{:?}", desde.elapsed());
    }
}
