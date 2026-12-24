# ingles — aprender inglés hablando con la máquina (Rust)

Aplicación nativa para aprender inglés siguiendo los niveles del MCER (A1, A2, B1…), centrada en **conversar por voz**. Responder al usuario siempre en español; el contenido de las lecciones va en inglés.

`AGENTS.md` es un enlace a este archivo: lo leen Claude Code, opencode y Antigravity. Editar siempre `CLAUDE.md`.

## Al empezar una sesión (cualquier IA)

1. Leer `ESTADO.md`: dónde quedó el trabajo y cuál es el paso siguiente.
2. Leer `FUNCIONALIDADES.md` antes de programar.
3. Mirar `git log --oneline -10` y `git status`.

## Al terminar, o antes de agotar la cuota

- Actualizar `ESTADO.md`: qué se hizo, qué se comprobó (con cifras), qué falta y qué falló.
- Hacer commit en cada paso que funcione; no dejar trabajo sin guardar.
- Las decisiones van en estos archivos, **no en la memoria propia de cada agente**, porque los demás no la ven.
- Distinguir siempre lo medido de lo estimado.

## Reglas no negociables (CachyOS + niri, Wayland)

- Las reglas generales están en `~/.config/ai/AGENTS.md`.
- **Prohibido en todo el árbol de dependencias:** GTK, Qt, X11/XWayland, Electron, Node. Comprobar con `cargo tree`.
- **Interfaz:** `eframe`/`egui` con `default-features = false` y solo `glow` y `wayland`. `~/Proyectos/ajedrez` ya resuelve el portapapeles de Wayland, Fluent, el tema del escritorio y el control de un proceso externo: consultarlo antes de reinventar.
- **Memoria:** el modelo se carga al empezar la sesión y se cierra al terminar; nada residente en segundo plano.
- **Voz siempre en local:** el audio del usuario no sale del PC.
- **Sin gasto adicional:** no usar API de pago. Solo modelos locales y las suscripciones que ya tiene el usuario.
- **Antigravity:** solo mediante el CLI oficial `agy` como proceso. No extraer ni reutilizar sus credenciales, ni usarlo como proxy de modelo: lo prohíben sus condiciones.
- Pedir confirmación antes de instalar paquetes o descargar modelos, indicando tamaño y dependencias.
- Los modelos van en `~/.local/share/ingles/modelos`, nunca en git.
