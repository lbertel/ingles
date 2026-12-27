# Funcionalidades

Borrador del 2026-12-24. Lo marcado como **propuesta** no lo ha confirmado el usuario.

## Usuario y objetivo

- Hispanohablante; se sitúa por encima de A1, con algo de A2.
- Objetivo principal: hablar con fluidez, para **trabajo y entrevistas**.
- Acento americano.

## Conversación por voz

1. El usuario habla: pulsa el botón del micrófono (o la barra espaciadora) para empezar y otra vez para terminar.
2. Voz a texto en local.
3. El modelo responde con frases cortas adaptadas al nivel, y termina con una pregunta.
4. Texto a voz en local, empezando por la primera frase sin esperar al resto.

- Situaciones: presentarse, contar la experiencia, explicar un problema técnico, reuniones, entrevista completa, y charla libre (primera versión el 2026-12-24; los temas de cada una son una propuesta).
- **Voces:** `af_heart` (mujer, la inicial) y `am_fenrir` (hombre), ambas elegidas por el usuario el 2026-12-24. Se puede cambiar de una a otra en los ajustes; en las entrevistas cada una puede ser un personaje (propuesta).
- No corregir en cada frase: las correcciones se muestran al terminar, para no cortar la fluidez.
- Espera: la del prototipo (mediana de 1,93 s desde el segundo Enter) le parece adecuada al usuario (2026-12-24). No empeorarla.
- Nivel del profesor: A1, A2, B1, B2 o C1, a elección del usuario; empieza en A1, a petición suya; el de A2 le pareció adecuado (2026-12-24).

## Las cuatro habilidades

Requisito del usuario (2026-12-24): escuchar, leer, escribir y hablar, para aprender el idioma completo.

- **Escuchar:** diálogos con dos voces, sin ver el texto; preguntas y dictado. Se puede oír más despacio.
- **Leer:** textos por nivel con vocabulario en español y preguntas.
- **Escribir:** tareas con ayudas y tamaño orientativo; el profesor corrige frase por frase y los errores van al repaso.
- **Hablar:** conversaciones por situaciones y ejercicios de las lecciones.

## Traducir y vocabulario

Pedido por el usuario (2026-12-27).

- **Traducir:** pegar un texto en inglés y ver cada frase en español y por qué se dice así, según el nivel. En local; el texto no se envía ni se guarda.
- **Vocabulario:** listas por tema y nivel, con voz; elegir el significado y completar el ejemplo por escrito.
- Practicar las palabras de los textos pegados (propuesta).

## Aprendizaje (propuesta)

- **Prueba inicial** corta para situarse entre A1 y A2. Primera meta: un A2 sólido.
- **Objetivos por nivel** del tipo «puedo…», de A1 a C1.
- **Gramática y vocabulario**: ejercicios y repaso espaciado creados a partir de los errores del propio usuario.
- **Progreso**: palabras por minuto, pausas y errores repetidos.
- **Listas de palabras por nivel**: CEFR-J (https://github.com/openlanguageprofiles/olp-en-cefrj). Falta comprobar su licencia.

## Arquitectura

| Pieza | Opción | Estado |
|---|---|---|
| Conversación | Gemma 4 E4B con `llama-server` (llama.cpp) | Medido: válido |
| Conversación en la nube, opcional | `agy` (Antigravity) con claude-sonnet-5-5-low | Medido: válido |
| Revisión al terminar | Gemma 4 E4B | Medido: válido |
| Voz a texto | Parakeet TDT 0.6B v2 int8 con `sherpa-onnx` | Medido con el usuario: válido, con reservas (ver `ESTADO.md`) |
| Texto a voz | Kokoro v1.0 completo con `sherpa-onnx`, 4 hilos | Medido: válido |
| Interfaz | egui | Primera versión el 2026-12-24 |

El usuario elige el profesor: en este PC (por defecto) o en la nube (pedido el 2026-12-24). A la nube solo va texto, nunca audio; si falla, sigue el local.

## Fuera de la primera versión

- Evaluar la pronunciación por fonemas: el transcriptor tiende a «arreglar» lo mal dicho.

## Orden de trabajo

1. ~~Medir el modelo local frente a `agy`~~ (hecho el 2026-12-24, ver `ESTADO.md`).
2. Prototipo de terminal: micrófono, texto, respuesta y voz (hecho, medido y aprobado por el usuario el 2026-12-24).
3. Completar esta especificación con lo aprendido.
4. Núcleo: sesiones, errores y repaso espaciado con SQLite (primera versión el 2026-12-24).
5. Interfaz egui (primera versión el 2026-12-24).
6. Niveles de A1 a C1 (primera versión el 2026-12-24).
7. Lecciones por nivel (A1 y A2, primera versión el 2026-12-24).
8. Escuchar, leer y escribir (primera versión el 2026-12-24).
9. Prueba de nivel y progreso, por habilidad (primera versión el 2026-12-24).
