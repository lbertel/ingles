//! Quien conversa con el usuario. Intercambiable: hoy, Gemma en local.
use crate::Res;
use serde_json::{Value, json};
use std::{
    fs::File,
    io::{BufRead, BufReader},
    net::TcpListener,
    os::unix::process::CommandExt,
    path::Path,
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

pub struct Mensaje {
    pub rol: &'static str,
    pub texto: String,
    /// Indicación para el profesor; no forma parte de lo que se dijo.
    pub nota: Option<String>,
}

impl Mensaje {
    pub fn nuevo(rol: &'static str, texto: impl Into<String>) -> Self {
        Self { rol, texto: texto.into(), nota: None }
    }
}

pub trait Profesor {
    /// Entrega el texto a trozos según llega y devuelve la respuesta completa.
    fn responder(&mut self, charla: &[Mensaje], temperatura: f32, trozo: &mut dyn FnMut(&str)) -> Res<String>;
}

/// `llama-server` como proceso propio: nace y muere con la sesión.
pub struct Local {
    proceso: Child,
    url: String,
}

impl Local {
    /// Llamar desde el hilo principal: el servidor muere con el hilo que lo lanzó.
    pub fn lanzar(modelos: &Path) -> Res<Self> {
        let puerto = TcpListener::bind("127.0.0.1:0")?.local_addr()?.port().to_string();
        let modelo = modelos.join("gemma-4-E4B_q4_0-it.gguf");
        if !modelo.exists() { return Err(format!("falta el modelo {}", modelo.display()).into()); }
        let registro = std::env::temp_dir().join(format!("ingles-llama-{}.log", std::process::id()));
        let salida = File::create(&registro)?;
        let mut c = Command::new("llama-server");
        c.arg("-m").arg(modelo)
            .args(["--host", "127.0.0.1", "--port", &puerto, "-t", "6", "-c", "8192", "-np", "1"])
            .stdin(Stdio::null()).stdout(salida.try_clone()?).stderr(salida);
        // SAFETY: prctl se puede llamar entre fork y exec.
        unsafe {
            c.pre_exec(|| {
                if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) != 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let proceso = c.spawn().map_err(|e| format!("no se pudo lanzar llama-server: {e}"))?;
        let mut yo = Self { proceso, url: format!("http://127.0.0.1:{puerto}") };
        let inicio = Instant::now();
        while ureq::get(format!("{}/health", yo.url)).call().is_err() {
            if let Some(s) = yo.proceso.try_wait()? {
                return Err(format!("llama-server terminó ({s}); ver {}", registro.display()).into());
            }
            if inicio.elapsed() > Duration::from_secs(120) {
                return Err(format!("llama-server no responde; ver {}", registro.display()).into());
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let _ = std::fs::remove_file(registro);
        Ok(yo)
    }
}

impl Drop for Local {
    fn drop(&mut self) {
        let _ = self.proceso.kill();
        let _ = self.proceso.wait();
    }
}

impl Profesor for Local {
    fn responder(&mut self, charla: &[Mensaje], temperatura: f32, trozo: &mut dyn FnMut(&str)) -> Res<String> {
        let mensajes: Vec<Value> =
            charla.iter().map(|m| {
                // La nota se conserva en los turnos viejos: quitarla invalidaría la caché del modelo.
                let nota = m.nota.as_ref().map(|n| format!("\n{n}")).unwrap_or_default();
                json!({"role": m.rol, "content": format!("{}{nota}", m.texto)})
            }).collect();
        let cuerpo = json!({
            "messages": mensajes, "stream": true, "max_tokens": 600, "temperature": temperatura,
            "chat_template_kwargs": {"enable_thinking": false},
        });
        let r = ureq::post(format!("{}/v1/chat/completions", self.url))
            .header("Content-Type", "application/json")
            .send(cuerpo.to_string())?;
        let mut todo = String::new();
        for linea in BufReader::new(r.into_body().into_reader()).lines() {
            let linea = linea?;
            let Some(datos) = linea.strip_prefix("data: ") else { continue };
            if datos == "[DONE]" { break; }
            let v: Value = serde_json::from_str(datos)?;
            if let Some(e) = v.get("error") { return Err(format!("llama-server: {e}").into()); }
            if let Some(t) = v["choices"][0]["delta"]["content"].as_str() {
                todo.push_str(t);
                trozo(t);
            }
        }
        Ok(todo.trim().to_owned())
    }
}
