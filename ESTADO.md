# Estado del trabajo

Actualizado: 2026-12-27. Mantenerlo corto: qué hay, qué se midió y qué sigue.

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
- [x] Ventana con egui (`src/gui/`): inicio, conversación, correcciones y repaso (fases 1 y 2 del plan). Probada con teclado simulado, capturas y un recorrido real con micrófono en silencio. **Falta que el usuario la use con su voz.**
- [x] Fase 3: niveles A1 a C1 (`src/niveles.rs`), con selector en el inicio y 15 situaciones repartidas por nivel. Empieza en A1 (`INICIAL`, pedido por el usuario el 2026-12-24); A2 conserva las instrucciones que aprobó. **Falta que los pruebe con su voz.**
- [x] Fase 4: 14 lecciones (`src/lecciones.rs`), 6 de A1 y 8 de A2: explicación en español, ejemplos con voz, 6 ejercicios hablados y charla para aplicarlo. **Falta que el usuario las haga con su voz y opine del contenido.** Ampliadas el 2026-12-24 a **35**: A1 9, A2 11, B1 6, B2 5 y C1 4 (`src/lecciones_mas.rs`).
- [x] Las cuatro habilidades (pedido por el usuario el 2026-12-24), de A1 a C1 (`src/textos.rs`): **escuchar** (17 diálogos con dos voces, preguntas y dictado), **leer** (17 textos con vocabulario y preguntas) y **escribir** (13 tareas que corrige Gemma). Hablar son las conversaciones y las lecciones. **Falta que el usuario las pruebe.**
- [x] Fase 5: prueba de nivel orientativa por habilidad (`src/prueba.rs`, 100 preguntas) y sección «Progreso». Comprobada con pruebas automáticas y un recorrido real con micrófono (una pregunta). **Falta que el usuario la haga; el nivel que da no se ha contrastado con ningún examen.**
- [x] Profesor a elegir en «Conversar» (pedido por el usuario el 2026-12-24): **en este PC** (Gemma, por defecto) o **en la nube** (`agy`, claude-sonnet-5-5-low). Probado con grabaciones y texto escrito; la ventana, con pruebas y capturas. El usuario lo probó el 2026-12-24: **nota la diferencia; la nube es más propositiva y la conversación, más fluida.**
- [x] Sección «Traducir» (pedido por el usuario el 2026-12-27): se pega un texto en inglés (hasta 400 palabras) y Gemma da, frase por frase, la traducción y por qué se dice así, según el nivel (`src/explicar.rs`, `src/gui/traducir.rs`). Medido con texto escrito; la ventana, con pruebas y capturas. **Falta que el usuario la use.**
- [x] Sección «Vocabulario» (pedido el 2026-12-27): 15 listas de 8 palabras, 3 por nivel (`src/vocabulario.rs`, `src/gui/vocabulario.rs`). Primero se reconoce el significado y después se completa el ejemplo por escrito. **Falta que el usuario la use y opine de las palabras.**

## La aplicación

```sh
cargo build --release
target/release/ingles                                   # la ventana
./instalar.sh                                           # añadirla a fuzzel (solo toca ~/.local; instalada el 2026-12-24, repetir tras cada cambio)
target/release/terminal --mudo --wav a.wav b.wav        # medir con grabaciones, sin sonido ni ventana
target/release/terminal --mudo --nivel A2 --explicar < texto.txt   # traducir y explicar
target/release/terminal --mudo --nivel B1 --situacion reunion < frases.txt
cargo test --release                                    # con modelos de voz: -- --include-ignored
cargo run --release --example recorrido [leccion|prueba] # prueba real de la ventana con el micrófono
cargo run --release --example capturas <carpeta> [zoom] # imágenes de cada pantalla con datos ficticios
```

- `nucleo.rs`: toda la sesión en su hilo; recibe `Orden` y emite `Evento`. La ventana y la terminal solo hablan con él y nunca esperan a los modelos.
- `gui/`: `mod.rs` (pantallas), `tema.rs` (tamaños, contraste mínimo 4,5) y `paleta.rs` (tema del escritorio, de `ajedrez`).
- `audio.rs` (el micrófono se abre al conversar o repasar y se suelta al terminar), `voz.rs` (Parakeet y Kokoro, este en su hilo), `texto.rs` (frases, comparación y pronunciación), `profesor.rs` (trait `Profesor`: `Local` y `Nube`).
- `niveles.rs`: instrucciones y velocidad de la voz de cada nivel (A1 0,85; A2 y B1 1; B2 1,05; C1 1,1). El nivel elegido va en `ajustes` y cada sesión guarda el suyo.
- `lecciones.rs`: el contenido va en el código. Cada ejercicio es `Repetir` o `Decir` (con todas las respuestas aceptadas; la primera es la modelo). Las falladas se guardan para el repaso salvo que el usuario desmarque la casilla; en las de repetir empieza desmarcada. Al añadir ejercicios, pasar las pruebas con `--include-ignored`: Kokoro dice cada respuesta y Parakeet la escucha (~1 min, las dos partes a la vez).
- `textos.rs`: contenido de escuchar, leer y escribir. En los diálogos la voz 0 es siempre mujer y la 1 hombre, porque las preguntas los nombran. El texto del diálogo se enseña después del dictado. Al añadir contenido, pasar las pruebas con `--include-ignored`: comprueban que Kokoro conoce todas las palabras.
- Los resultados de lecciones, escuchar, leer y escribir van en la tabla `lecciones`, con el prefijo de la clave (`a1-`, `oir-`, `leer-`, `escribir-`). Los borradores de redacción, en `ajustes` (`borrador-…`). Los errores de las redacciones van al mismo repaso que los de hablar.
- `prueba.rs`: 5 preguntas por nivel y habilidad; con 4 aciertos se pasa y con 2 fallos termina. No opina el modelo: escuchar y leer son de elegir, escribir es completar huecos y hablar es repetir de memoria una frase oída una vez (vale con 4 de cada 5 palabras en orden). El audio va siempre a velocidad normal. Las preguntas son fijas y no se enseñan las respuestas, para poder repetirla. Cada resultado va en la tabla `pruebas` (nivel vacío: no superó A1).
- `explicar.rs`: la ventana pide las frases de una en una (`Orden::Explicar`), y solo desde el inicio: así se puede parar y no retrasa otra actividad más de una frase. El texto va antes que la frase en el mensaje para aprovechar la caché. Siempre en local, y no se guarda. No dejar que Gemma nombre tiempos verbales del español: se equivocaba.
- `vocabulario.rs`: el ejemplo contiene la palabra una sola vez y en la misma forma; de ahí sale el hueco. Lo fallado vuelve al final y no puntúa; lo mal escrito va al repaso de siempre, como frase. Resultados en `lecciones`, con el prefijo `voc-`. Al añadir listas, pasar las pruebas con `--include-ignored`.
- En los ejercicios hablados, evitar frases en las que el tiempo verbal no se oye: «missed my» se transcribe a veces «miss my».
- Corregir una redacción desde la terminal: `terminal --redaccion < texto.txt`.
- `datos/lexico-extra.txt` también corrige palabras que Kokoro dice mal: «live» sonaba «laiv».
- `situaciones.rs`: cada situación indica en qué niveles se ofrece. Cada tema dura dos turnos (pregunta y seguimiento). La aplicación añade al mensaje del usuario una nota entre corchetes con el paso siguiente; no se muestra, no se guarda y no se corrige. Las notas viejas se conservan en la charla para no invalidar la caché del modelo. Pedir que repita no hace avanzar el guion (se detecta por palabras clave).
- Nube: `agy` recuerda la charla, así que cada conversación usa un proceso nuevo, abierto por adelantado. Trabaja en `~/.local/share/ingles/agente` con un agente propio, sin herramientas y con los permisos denegados. Al cerrar borra del historial de `agy` solo su charla. Si falla, avisa y sigue Gemma hasta el final de esa charla; por eso Gemma se carga siempre. Las correcciones y redacciones las hace siempre Gemma.
- `datos.rs`: `~/.local/share/ingles/ingles.db` (SQLite del sistema, versión 6, se actualiza sola). Solo texto, nunca audio. `INGLES_DATOS=otro.db` para probar sin tocar los datos del usuario; la terminal no guarda nada sin esa variable.
- Las correcciones van en grupos de 10 frases y el usuario desmarca las que no dijo así. Repaso de hasta 5: si acierta vuelven a los 3, 7, 14, 30 y 60 días; si falla, al día siguiente.
- `llama-server` se lanza en un puerto libre y se cierra al salir; el sistema lo termina también si la app muere.

### Decisiones de diseño (UX)

- Una acción principal por pantalla. El estado se dice siempre con texto, no solo con color; los errores van tachados y lo correcto subrayado.
- Micrófono: pulsar para empezar y pulsar para terminar, o la barra espaciadora; Escape cancela. Mientras graba, un anillo crece con la voz.
- Se puede elegir situación mientras cargan los modelos.
- Si el profesor falla, lo dicho vuelve al cuadro de texto para reenviarlo.
- Quitar una frase del repaso pide confirmación.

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

**Nube frente a local dentro de la app** (2026-12-24, B1, las mismas 5 grabaciones, `--mudo`): mediana 1,81 s y peor 2,09 s en la nube; 2,23 s y 2,47 s en local. Son 5 turnos y depende de la red.

- Con el agente propio, ~460 tokens de entrada en el primer turno en vez de ~8800. Sin él, `agy` lee `~/.config/ai/AGENTS.md` y llegó a contestar en español.
- Calidad, leída a mano: la nube hace preguntas más ricas y ligadas a lo dicho. En C1 se alargaba (~70 palabras) y una vez se salió del papel; con el límite de 50 palabras, ~47 y 0 casos en 9 respuestas.
- Cuota: 20 respuestas (una charla de A1 y una entrevista de C1) bajaron un 1 % la semanal y un 2 % la de cinco horas. El contador viene redondeado.
- Corte simulado de `agy` a mitad de charla: Gemma contestó ese mismo turno.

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

**Niveles con Gemma** (2026-12-24, mismas 4 grabaciones, charla libre, saludo incluido en las palabras):

| Nivel | Palabras por respuesta | Por frase (máx.) | Palabras de más de 7 letras | Espera mediana |
|---|---|---|---|---|
| A1 | 7 | 3,3 (5) | 3 % | 2,24 s |
| A2 | 11 | 4,5 (8) | 6 % | 2,11 s |
| B1 | 14 | 5,8 (11) | 6 % | 2,38 s |
| B2 | 22 | 7,4 (13) | 14 % | 2,20 s |
| C1 | 21 | 7,4 (16) | 15 % | 2,28 s |

- Se distinguen, pero B2 y C1 se parecen en estas cifras: cambia sobre todo el vocabulario («remuneration», «acumen»). B1 no suele llegar a las dos frases que se le piden.
- A1 sin instrucciones estrictas preguntaba mal («You like work?»); corregido, 0 casos en 13 respuestas leídas.
- En A1 el guion a veces pregunta algo ya contestado («Where does your family live?»).
- Pedir que la reacción sea una frase aparte bajó la espera de B1 y B2 de ~3 s a ~2,3 s.

**Lecciones** (2026-12-24): las 84 respuestas modelo se aceptan cuando las dice Kokoro y las oye Parakeet. Para ello se igualan «Columbia» y «Colombia», y las horas en cifras («630», «6.30»). Con la voz del usuario, sin medir.

- En A1, Gemma también rompía las reacciones («A cat nice»); corregido en las instrucciones, 0 casos en las 17 respuestas leídas después. Siguen saliendo preguntas sosas o fuera de lugar («Are you young?»).

**Redacción** (2026-12-24, un solo texto de A1 a A2 con 6 frases): Gemma corrigió los 5 errores y no tocó la frase correcta (la mayúscula de «sunday» no se marca, porque se ignoran). Sin medir en B1 o más.

**Traducir y explicar** (2026-12-27, nivel A2, frases sueltas escritas): 7,8 a 12 s por frase (4 frases) con las instrucciones actuales; con las primeras, 11 a 16 s (6 frases). Leído a mano: las 6 traducciones, bien; en la primera versión llamó «imperfecto de subjuntivo» a «hubiera sabido»; en la actual, 0 errores en 9 explicaciones. Es una muestra pequeña y no se ha medido con un texto largo.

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

**Retomar aquí cuando el usuario escriba «continuemos»** (acordado el 2026-12-24): resumen al terminar cada charla, hecho por la nube.

- Contenido: por qué estaba mal cada frase, en español; el error que más se repite; dos o tres expresiones más naturales para lo que quiso decir.
- Solo si la charla fue en la nube; con Gemma siguen las correcciones de ahora. Un único envío más por charla.
- A tener en cuenta: el agente de `agy` (`AGENTE` en `src/profesor.rs`) obliga a hablar siempre en inglés, a no corregir y a 50 palabras; el resumen necesita otro agente u otro proceso.
- Después, propuesto y sin confirmar: entrevistas a medida, con el puesto y la experiencia del usuario o una oferta pegada (ese texto iría a Google).

Plan acordado con el usuario el 2026-12-24 (las fases 1 a 4 ya están: ventana, repaso, niveles y lecciones de A1 y A2):

1. Que el usuario use la ventana con su voz: cortes del micrófono, claridad y correcciones.
2. Que haga las cuatro pruebas de nivel y diga si el resultado le parece justo; ajustar las preguntas con eso.
3. Más material en el nivel que salga, sobre todo en B1 o más, donde hay menos.
4. Pendientes menores: ampliar `datos/lexico-extra.txt` (faltan nombres como «Ana» o «Medellin»).

## Condiciones de Antigravity (leídas el 2026-12-24)

https://antigravity.google/terms, cláusula 6: permite el CLI oficial sin ventana («using the Antigravity CLI in headless mode»); prohíbe usar sus credenciales fuera de él y convertirlo en proxy de modelo para un agente externo. Cláusula 5: Google puede leer las conversaciones y usarlas para mejorar sus modelos, salvo que se desactive en los ajustes; algunos modelos de Anthropic exigen tenerlo activado.

## Sin confirmar

- Licencia de las listas CEFR-J.
- Lo marcado como propuesta en `FUNCIONALIDADES.md`.
- Gemma 4 E4B publica un `mmproj` aparte; podría admitir audio directo y ahorrar el transcriptor. Sin comprobar.
