//! Niveles del MCER: cómo habla el profesor en cada uno.

#[derive(Debug, PartialEq)]
pub struct Nivel {
    /// Se guarda en la base de datos: no cambiarla.
    pub clave: &'static str,
    pub nombre: &'static str,
    pub descripcion: &'static str,
    /// Qué decir después de la reacción corta, que se conserva en todos: acorta la espera.
    pub reglas: &'static str,
    /// Velocidad de la voz; 1 es la normal.
    pub velocidad: f32,
}

pub const NIVELES: [Nivel; 5] = [
    Nivel {
        clave: "A1",
        nombre: "Principiante",
        descripcion: "Frases muy cortas y voz más lenta: saludos, familia, rutina.",
        reglas: "The reaction must be correct English, like \"That is nice.\" or \"Great!\"; \
never drop the verb, as in \"A cat nice\". Then say one very short sentence and ask one very short question. Never use more than \
seven words in a sentence. Use only the present tense and the most basic everyday words, the ones \
taught in the first weeks of an English course. Your grammar must be perfect: \
questions always start with a question word or with do, does, is, are or can, like \"Do you like your \
job?\" and never \"You like your job?\".",
        velocidad: 0.85,
    },
    Nivel {
        clave: "A2",
        nombre: "Básico",
        descripcion: "Frases cortas y sencillas sobre tu vida y tu trabajo.",
        reglas: "Then say at most two short, simple sentences, and end with one question.",
        velocidad: 1.0,
    },
    Nivel {
        clave: "B1",
        nombre: "Intermedio",
        descripcion: "Conversación normal: contar historias, planes y opiniones.",
        reglas: "The reaction must be a separate sentence, like \"Good point.\" or \"That makes sense.\" \
Then say two sentences of ten to fifteen words that add something of your own, and end \
with one open question that starts with how, why or what. Use past, future and conditional forms \
and common phrasal verbs, but no rare words.",
        velocidad: 1.0,
    },
    Nivel {
        clave: "B2",
        nombre: "Intermedio alto",
        descripcion: "Ideas complejas, argumentos y expresiones habituales.",
        reglas: "The reaction must be a separate sentence, like \"Good point.\" or \"That makes sense.\" \
Then say two or three sentences of fifteen to twenty words with a clear opinion or a \
concrete example, and end with one open question that makes them explain or defend their ideas. Use \
varied grammar, precise vocabulary and common idioms, as in a normal conversation between colleagues.",
        velocidad: 1.05,
    },
    Nivel {
        clave: "C1",
        nombre: "Avanzado",
        descripcion: "Como con un hablante nativo: matices, debate y negociación.",
        reglas: "The reaction must be a separate sentence, like \"Good point.\" or \"That makes sense.\" \
Then say two or three rich sentences, as an educated native speaker would to another \
one, with idioms, nuance and precise professional vocabulary. Challenge their ideas politely, point \
out weak points or implications, and end with one demanding question. Never simplify your language.",
        velocidad: 1.1,
    },
];

/// El que se usa mientras el usuario no elija otro.
pub const INICIAL: usize = 0;

pub fn posicion(clave: &str) -> Option<usize> {
    NIVELES.iter().position(|n| n.clave == clave)
}
