# Estado del trabajo

Actualizado: 2026-12-24. Mantenerlo corto: qué hay, qué se midió y qué sigue.

## Equipo

i7-8700 (6 núcleos, 12 hilos, AVX2), 31 GB de RAM, sin tarjeta gráfica dedicada. Lectura de memoria medida: ~33 GiB/s. Micrófono: webcam C270. Usar auriculares (DAC CX31993) para que no se oiga a sí misma; la salida por defecto del sistema es el HDMI.

## Hecho

- [x] Carpeta, reglas, especificación en borrador y pruebas.
- [x] Instalado `llama-cpp` 1.2.0 con pacman (trae `ggml`).
- [x] Gemma 4 E4B descargado, verificado y medido.
- [x] `agy` con sesión iniciada; medido como profesor.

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

1. Prototipo de terminal. Antes, proponer al usuario los modelos de voz con tamaño y dependencias. Candidatos: Moonshine, Parakeet o `whisper-cpp` (en los repos) para entender; Kokoro 82M para hablar. Medir con la voz del usuario: no hay datos publicados con acento no nativo.
2. Medir cuánta cuota de `agy` gasta una sesión de 30 minutos (`agy usage` antes y después).

## Sin confirmar

- Licencia de las listas CEFR-J.
- Lo marcado como propuesta en `FUNCIONALIDADES.md`.
- Gemma 4 E4B publica un `mmproj` aparte; podría admitir audio directo y ahorrar el transcriptor. Sin comprobar.
