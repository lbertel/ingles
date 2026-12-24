//! Situaciones para practicar. La aplicación lleva el guion y se lo va dando al profesor
//! en notas, porque un modelo pequeño se pierde en una charla larga.

use crate::texto::comparable;

pub struct Situacion {
    /// Se guarda en la base de datos: no cambiarla.
    pub clave: &'static str,
    pub nombre: &'static str,
    pub descripcion: &'static str,
    /// Quién es el profesor.
    papel: &'static str,
    /// Un tema cada dos turnos: el primero lo abre y el segundo pregunta algo más sobre él.
    temas: &'static [&'static str],
}

const REGLAS: &str = " You are talking by voice with an A2 English learner whose native language \
is Spanish. Always start with a very short reaction of two to five words. Then say at most two \
short, simple sentences, and end with one question. Do not correct mistakes. Your words are read \
aloud: no lists, no symbols, no emojis, and write numbers as words. What the learner says comes \
from speech recognition and may contain wrong words; if it makes no sense, ask them to repeat it. \
Text in brackets is a private note from the app: follow it and never mention it.";

pub const SITUACIONES: [Situacion; 6] = [
    Situacion {
        clave: "libre",
        nombre: "Charla libre",
        descripcion: "Habla de lo que quieras: trabajo, familia, planes.",
        papel: "You are a friendly American coworker who likes to chat about work and daily life.",
        temas: &[],
    },
    Situacion {
        clave: "presentarse",
        nombre: "Presentarte",
        descripcion: "Quién eres, tu trabajo, tu día y tu tiempo libre.",
        papel: "You are a friendly American coworker. It is the learner's first day in your team.",
        temas: &[
            "their name and where they are from",
            "what their job is",
            "a normal day in their life",
            "what they like to do in their free time",
        ],
    },
    Situacion {
        clave: "experiencia",
        nombre: "Contar tu experiencia",
        descripcion: "Primera llamada con una persona de selección.",
        papel: "You are a friendly American recruiter on a first call with a candidate.",
        temas: &[
            "their current or last job",
            "how long they have worked in this field",
            "a project they are proud of",
            "the tools they use at work",
            "what they want to do next in their career",
        ],
    },
    Situacion {
        clave: "problema",
        nombre: "Explicar un problema técnico",
        descripcion: "Qué pasó, por qué, y cómo lo arreglaste.",
        papel: "You are a friendly American team lead. The learner is telling you about a technical \
problem at work.",
        temas: &[
            "what happened and when",
            "who or what was affected by the problem",
            "how they found the cause",
            "how they fixed it",
            "how to stop it from happening again",
        ],
    },
    Situacion {
        clave: "reunion",
        nombre: "Reunión de equipo",
        descripcion: "Qué hiciste, qué harás y qué te frena.",
        papel: "You are a friendly American team lead in a short daily meeting with the learner.",
        temas: &[
            "what they did yesterday",
            "what they will do today",
            "if something is blocking their work",
            "when their current task will be ready",
            "their opinion about a new idea: having fewer meetings",
        ],
    },
    Situacion {
        clave: "entrevista",
        nombre: "Entrevista completa",
        descripcion: "De presentarte a hacer tus propias preguntas.",
        papel: "You are a friendly but professional American job interviewer.",
        temas: &[
            "a short introduction about themselves",
            "their work experience",
            "a difficult problem they solved at work",
            "a time they worked with other people in a team",
            "their strengths",
            "something they want to improve about themselves",
            "why they want a new job",
            "the questions they have for you about the company",
        ],
    },
];

pub const REPETIR: &str =
    "[The learner did not understand you. Say your last question again with easier words. Do not change the topic.]";

/// El usuario pide que le repitan la pregunta: ese turno no hace avanzar el guion.
pub fn pide_repetir(texto: &str) -> bool {
    let p = comparable(texto);
    let t = p.join(" ");
    p.len() <= 12 && ["repeat", "say that again", "say it again", "not understand", "pardon", "what do you mean"]
        .iter().any(|x| t.contains(x))
}

pub enum Paso {
    Nota(String),
    /// El profesor se despide: no quedan temas.
    Despedida(String),
    Nada,
}

impl Situacion {
    pub fn sistema(&self) -> String {
        format!("{}{REGLAS}", self.papel)
    }

    pub fn inicio(&self) -> String {
        match self.temas.first() {
            Some(t) => format!("[The learner has just joined. Greet them and ask about {t}.]"),
            None => "[The learner has just joined. Greet them and ask your first question.]".into(),
        }
    }

    /// Turnos del guion; 0 si no tiene fin.
    pub fn turnos(&self) -> usize {
        self.temas.len() * 2
    }

    /// Qué indicar al profesor tras lo que dice el usuario en su turno `n`, contando desde 1.
    pub fn paso(&self, n: usize) -> Paso {
        let total = self.turnos();
        if self.temas.is_empty() || n > total { return Paso::Nada; }
        if n == total {
            return Paso::Despedida("[This is the end. If the learner asked you something, answer it first in one sentence. Then thank them and say goodbye. Do not ask a question.]".into());
        }
        let tema = self.temas[n / 2];
        Paso::Nota(if n % 2 == 1 {
            format!("[Ask one more simple question about what the learner just said. The topic is still {tema}.]")
        } else {
            format!("[If the learner asked you something, answer it first. Then ask about {tema}.]")
        })
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn repetir() {
        for t in ["Could you repeat the question, please?", "Sorry, I didn't understand.", "Can you say that again?"] {
            assert!(pide_repetir(t), "{t}");
        }
        assert!(!pide_repetir("I understand the problem."));
    }

    #[test]
    fn guion() {
        let s = &SITUACIONES[1];
        assert!(s.inicio().contains(s.temas[0]));
        for n in 1..8 {
            let Paso::Nota(t) = s.paso(n) else { panic!("turno {n}") };
            assert!(t.contains(s.temas[n / 2]), "turno {n}: {t}");
        }
        assert!(matches!(s.paso(8), Paso::Despedida(_)));
        assert!(matches!(s.paso(9), Paso::Nada));
        assert!(matches!(SITUACIONES[0].paso(1), Paso::Nada));
        let claves: std::collections::HashSet<_> = SITUACIONES.iter().map(|s| s.clave).collect();
        assert_eq!(claves.len(), SITUACIONES.len());
    }
}
