# Estado del trabajo

Actualizado: 2026-12-24. Mantenerlo corto: qué hay, qué se midió y qué sigue.

## Equipo

i7-8700 (6 núcleos, 12 hilos, AVX2), 31 GB de RAM, sin tarjeta gráfica dedicada. Lectura de memoria medida: ~33 GiB/s. Micrófono: webcam C270. Usar auriculares (DAC CX31993) para que no se oiga a sí misma; la salida por defecto del sistema es el HDMI.

## Hecho

- [x] Carpeta, reglas, especificación en borrador y pruebas.
- [x] Instalado `llama-cpp` 1.2.0 con pacman (trae `ggml`).
- [x] Gemma 4 E4B descargado, verificado y medido.
- [x] `agy` con sesión iniciada; medido como profesor.
- [x] Kokoro medido (modelo completo, 4 hilos) y voces elegidas; léxico propio en `datos/lexico-extra.txt`.
- [x] Grabador (`grabar`) y comparador de transcripción (`medir_oido`); las 10 frases del usuario, grabadas.
- [x] Parakeet elegido como transcriptor con la voz del usuario.

- [x] Prototipo de terminal (`src/main.rs`): micrófono, Parakeet, Gemma, Kokoro y correcciones al salir. El usuario lo probó el 2026-12-24: **rapidez y nivel de inglés adecuados.**
- [x] Sesiones, errores y repaso espaciado en SQLite (`src/datos.rs`), probado con datos simulados; **falta que el usuario use el repaso con su voz.**
- [x] Seis situaciones con guion (`src/situaciones.rs`), probadas con texto escrito: entrevista completa (16 turnos), presentarse y reunión. Sin probar: experiencia y problema técnico. **Falta que el usuario las use con su voz.**

## Prototipo

```sh
cargo build --release
target/release/ingles                                   # conversar
target/release/ingles --mudo --wav a.wav b.wav          # medir con grabaciones, sin sonido
```

- `audio.rs` (micrófono y altavoz abiertos toda la sesión), `voz.rs` (Parakeet y Kokoro, este en su hilo), `texto.rs` (cortar frases y volver pronunciable el texto), `profesor.rs` (trait `Profesor`; solo existe `Local`, falta `agy`).
- `datos.rs`: `~/.local/share/ingles/ingles.db` (SQLite del sistema, `rusqlite` sin `bundled`). Solo texto, nunca audio. `INGLES_DATOS=otro.db` para probar sin tocar los datos del usuario; `--wav` no guarda nada.
- `situaciones.rs`: cada tema dura dos turnos (pregunta y seguimiento). La aplicación añade al mensaje del usuario una nota entre corchetes con el paso siguiente; no se muestra, no se guarda y no se corrige. Las notas viejas se conservan en la charla para no invalidar la caché del modelo. Pedir que repita no hace avanzar el guion (se detecta por palabras clave).
- La base está en la versión 2 (`sesiones.situacion`); se actualiza sola desde la 1.
- Al salir se corrige frase a frase, en grupos de 10, y el usuario guarda o descarta cada corrección (puede ser un fallo de la transcripción). Al empezar se repasan hasta 5: si acierta vuelven a los 3, 7, 14, 30 y 60 días; si falla, al día siguiente.
- Pruebas: `cargo test --release`; con los modelos de voz, `cargo test --release -- --include-ignored`.
- Lanza `llama-server` en un puerto libre y lo cierra al salir; el sistema lo termina también si la app muere.

## Mediciones (reales)

**`agy`, charla de 4 turnos en una sesión continua** (`--input-format stream-json --output-format stream-json`, un evento `{"event":"user","message":{"content":"…"}}` por línea):

| Modelo | Primer turno, 1er texto | Siguientes |
|---|---|---|
| claude-sonnet-5-5-low | 2,9 s | 0,9-1,1 s |
| gemini-helium-low | 3,9 s | 1,6-1,9 s |
| gemini-4-hydrogen-low | 4,0 s | 1,5-2,4 s |
| gemini-4-neon-low | 6,0 s | 3,2-3,5 s |

**Gramática** (`pruebas/gramatica.py`): `agy` con claude-sonnet-5-5-low, 15/15 errores corregidos y 0/5 frases correctas alteradas, 4,3 s.

**opencode Go**: 4-7 s por turno arrancando el proceso cada vez. Su plan está pensado para agentes de programación; queda como reserva.

**Modelo local, Gemma 4 E4B QAT Q4_0** (`llama-server`, 6 hilos, contexto 8192):

- Turnos 2 a 4: 1er texto 0,5-0,6 s; primera frase completa 1,1-1,8 s; ~10 tokens/s generando.
- Primer turno: 27 s con el modelo sin leer del disco; 0,69 s si ya está en la caché de memoria. Precargarlo al abrir la app.
- Gramática: 14/15 según el programa, 15/15 leído a mano (la restante era una alternativa válida); 0/5 frases correctas alteradas; 20,3 s.
- Memoria: 7,7 GB residentes (2,6 GB propios y 5 GB del archivo, que el sistema puede liberar).

**Conclusión:** sirve como profesor por defecto y también corrige bien en esta prueba, que es pequeña (20 frases sueltas y escritas). `agy` queda para revisiones más finas.

**Voz con Kokoro v1.0** (`sherpa-onnx` 2.0.4, `medir_kokoro`, voz af_heart):

| Modelo | Hilos | RTF | Frase corta (1,4 s de audio) | RAM máx. |
|---|---|---|---|---|
| **completo** | **4** | **0,29-0,32** | **0,43 s** | 570 MB |
| completo | 5 | 0,27-0,29 | 0,41 s | 570 MB |
| completo | 6 | 0,37-0,40 | 0,55 s | 570 MB |
| int8 | 6 | 0,88-1,07 | 1,56 s | 390 MB |

- Se queda el completo con 4 hilos. El int8 es más lento en esta CPU: borrado. Carga en ~1,3 s.
- **Kokoro se salta sin avisar al usuario las palabras que no están en su léxico** (Kubernetes, GitHub, API, AWS, backend, Luis…). `sherpa-onnx` 2 ya no usa espeak-ng (así que tampoco su licencia GPL). Solución probada: `datos/lexico-extra.txt`, una palabra por línea con los fonemas de `tokens.txt`. La app debe detectar las palabras desconocidas antes de hablar y, como mínimo, deletrear las siglas.
- Espera total prevista, sin medir: primera frase de Gemma (0,9-1,8 s) + Kokoro (0,4-0,8 s) + transcripción. La meta de 2 s es difícil; reducir la primera frase ayuda.

- Voces elegidas por el usuario: `af_heart` (identificador 3) y `am_fenrir` (14).

**Voz a texto, prueba preliminar** (4 hilos, voces sintéticas de Kokoro; falta la voz real): ambos modelos transcriben todo bien, incluidos Kubernetes y GitHub. Para ~5 s de audio, Parakeet tarda 0,30 s y Moonshine 0,15 s.

**Voz a texto con la voz del usuario** (2026-12-24, 10 frases leídas, webcam C270):

| Modelo | Fallos según `medir_oido` | Leído a mano | Tiempo por frase |
|---|---|---|---|
| **Parakeet** | 20/83 | **7/83 palabras (8 %)** | 0,2-0,7 s |
| Moonshine | 54/83 | 2 frases largas en blanco y varias mal | 0,1-0,2 s |

- El recuento automático exagera: la frase 2 se leyó dos veces, la 1 tiene voz extra al final y «8» equivale a «eight».
- La frase 8 (sonidos «th» y «v») se repitió porque había quedado cortada: Parakeet la transcribe sin fallos. Moonshine añade delante una frase que no está en el texto; no se ha escuchado el audio para saber si es ruido o invención.
- **Se elige Parakeet.** Moonshine sigue en disco solo hasta terminar el prototipo.
- **Riesgo confirmado en parte:** en la frase 10 Parakeet escribió «doesn't» y Moonshine oyó «don't»: probablemente lo arregló. También «since five years» pasó a «science five years».
- **Pista útil:** Parakeet da la confianza de cada fragmento (`ys_log_probs`). En los cambios dudosos bajó («doesn» 0,59; «used» 0,61), pero no en todos («it's», «science»). Idea: marcar lo que baje de ~0,8 y preguntar «¿dijiste X o Y?» en vez de corregir a ciegas. Son muy pocos datos para fijar el umbral.

**Prototipo completo** (2026-12-24, `--mudo` con grabaciones del usuario, 5 turnos):

- Desde que se pulsa Enter hasta que se oye: **mediana 1,93 s, peor 2,19 s**. Transcripción 0,2-0,45 s; primera frase de Gemma a los 0,9-1,4 s; Kokoro añade 0,6-0,8 s. No incluye lo que se tarda en pulsar Enter ni la latencia del DAC. Son pocos turnos.
- Cambiar los hilos (Gemma 4-6, Kokoro 2-6; 4 turnos cada uno) no dio diferencias claras: medianas de 2,08 a 2,26 s. Se quedan 6 y 4.
- Arranque: 2-4 s con los modelos en la caché de memoria; en frío, sin medir. Memoria máxima: 7,8 GB `llama-server` y 1,7 GB la app.
- A Kokoro le faltan los números y muchas formas corrientes: «dogs», «wanted», «lived», «questions», «developers», «what's», posesivos. `texto.rs` escribe los números en letra, deletrea las siglas, calcula los fonemas de -s, 's, -ed e -ing a partir de la base, y avisa en pantalla de lo demás. Parakeet entiende bien las palabras calculadas, con las dos voces (3 frases).
- Los fonemas se pasan solo cuando hacen falta: así, `sherpa-onnx` parte la frase en cada coma y alarga la pausa (~0,35 s medidos en una frase).
- El léxico dice siempre «the» como «thee» y «a» como «ei». Sin tratar: decidirlo escuchando.
- Con las situaciones ya puestas (charla libre, mismas 5 grabaciones): mediana 2,14 s, peor 2,30 s; antes de ellas, 1,82 s y 2,41 s. Con tan pocos turnos no se distingue de la variación normal; vigilarlo.
- Fallos vistos en Gemma: alguna pregunta mal construida («What else you do at work?») y alguna corrección de estilo que no es un error («every day at night» por «every night»).
- Fallo visto: a «She doesn't like the meeting…», fuera de contexto, el profesor pidió repetir. Y las correcciones a veces cambian lo mal transcrito, no lo mal dicho («computer science five years»).

**Micrófono:** la webcam C270 se duerme y puede tardar más de 1 s en entregar audio; hay que esperar a la primera muestra antes de avisar al usuario. Conviene mantenerla abierta durante la sesión.

## Modelos de voz descargados

En `~/.local/share/ingles/modelos`, sumas SHA-256 verificadas; origen: https://github.com/k2-fsa/sherpa-onnx/releases (etiquetas `tts-models` y `asr-models`):
`kokoro-multi-lang-v1_0`, `sherpa-onnx-nemo-parakeet-tdt-0.6b-v2-int8`, `sherpa-onnx-moonshine-base-en-quantized-2026-02-27`, `silero_vad.onnx`.

## Modelo local: volver a descargarlo

Ya está descargado y verificado en `~/.local/share/ingles/modelos` (`google/gemma-4-E4B-it-qat-q4_0-gguf`, 5,15 GB, Apache 2.0).

```sh
cd ~/.local/share/ingles/modelos
F=gemma-4-E4B_q4_0-it.gguf
curl -fL -C - -o $F.parte https://huggingface.co/google/gemma-4-E4B-it-qat-q4_0-gguf/resolve/main/$F
echo "676c35070db6dbe52f93e9c864ee0fba4eddea94b9c875d9cb10daff453fbaee  $F.parte" | sha256sum -c && mv $F.parte $F
```

## Cómo probar el modelo local

```sh
llama-server -m ~/.local/share/ingles/modelos/gemma-4-E4B_q4_0-it.gguf --host 127.0.0.1 --port 8089 -t 6 -c 8192 -np 1
pruebas/charla.py local        # en otra terminal
pruebas/gramatica.py local
```

Cerrar `llama-server` al terminar (Ctrl+C).

## Siguiente

1. Que el usuario use las situaciones, el guardado y el repaso un par de días. Después: prueba de nivel e interfaz egui.
2. Preguntar si el micrófono corta el principio o el final de las frases (no lo ha comentado).
3. Ampliar `datos/lexico-extra.txt` con lo que avise el prototipo.
4. Implementar `Profesor` con `agy`.
5. Medir cuánta cuota de `agy` gasta una sesión de 30 minutos (`agy usage` antes y después).

## Sin confirmar

- Licencia de las listas CEFR-J.
- Lo marcado como propuesta en `FUNCIONALIDADES.md`.
- Gemma 4 E4B publica un `mmproj` aparte; podría admitir audio directo y ahorrar el transcriptor. Sin comprobar.
