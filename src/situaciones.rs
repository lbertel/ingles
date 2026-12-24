//! Situaciones para practicar. La aplicación lleva el guion y se lo va dando al profesor
//! en notas, porque un modelo pequeño se pierde en una charla larga.

use crate::{lecciones::LECCIONES, niveles::Nivel, texto::comparable};

pub struct Situacion {
    /// Se guarda en la base de datos: no cambiarla.
    pub clave: &'static str,
    pub nombre: &'static str,
    pub descripcion: &'static str,
    /// Primer y último nivel en que se ofrece, como posición en `NIVELES`.
    pub(crate) niveles: (usize, usize),
    /// Quién es el profesor.
    pub(crate) papel: &'static str,
    /// Un tema cada dos turnos: el primero lo abre y el segundo pregunta algo más sobre él.
    pub(crate) temas: &'static [&'static str],
}

const VOZ: &str = "Do not correct mistakes. Your words are read aloud: no lists, no symbols, no \
emojis, and write numbers as words. What the learner says comes from speech recognition and may \
contain wrong words; if it makes no sense, ask them to repeat it. Text in brackets is a private \
note from the app: follow it and never mention it.";

pub const SITUACIONES: [Situacion; 15] = [
    Situacion {
        clave: "libre",
        nombre: "Charla libre",
        descripcion: "Habla de lo que quieras: trabajo, familia, planes.",
        niveles: (0, 4),
        papel: "You are a friendly American coworker who likes to chat about work and daily life.",
        temas: &[],
    },
    Situacion {
        clave: "saludar",
        nombre: "Saludar",
        descripcion: "Decir hola, tu nombre y de dónde eres.",
        niveles: (0, 0),
        papel: "You are a friendly American neighbor. You meet the learner for the first time.",
        temas: &[
            "their name",
            "how they are today",
            "the country they are from",
            "their job",
        ],
    },
    Situacion {
        clave: "familia",
        nombre: "Tu familia",
        descripcion: "Quiénes son, cómo son y dónde viven.",
        niveles: (0, 1),
        papel: "You are a friendly American neighbor who is curious about the learner's family.",
        temas: &[
            "how many people are in their family",
            "the name of one person in their family",
            "where their family lives",
            "what they do together",
        ],
    },
    Situacion {
        clave: "rutina",
        nombre: "Tu día y la hora",
        descripcion: "A qué hora haces cada cosa.",
        niveles: (0, 1),
        papel: "You are a friendly American neighbor talking about daily life.",
        temas: &[
            "what time they wake up",
            "what they eat for breakfast",
            "what time they start work",
            "what they do at night",
        ],
    },
    Situacion {
        clave: "cafe",
        nombre: "Pedir en una cafetería",
        descripcion: "Bebida, comida, tamaño y pagar.",
        niveles: (0, 1),
        papel: "You are a friendly server in an American coffee shop. The learner is your customer.",
        temas: &[
            "what they want to drink",
            "what size they want",
            "if they want something to eat",
            "how they want to pay",
        ],
    },
    Situacion {
        clave: "presentarse",
        nombre: "Presentarte",
        descripcion: "Quién eres, tu trabajo, tu día y tu tiempo libre.",
        niveles: (1, 2),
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
        niveles: (1, 4),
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
        niveles: (1, 4),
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
        niveles: (1, 4),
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
        niveles: (1, 4),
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
    Situacion {
        clave: "historia",
        nombre: "Contar una historia",
        descripcion: "Algo que te pasó, con detalles y en pasado.",
        niveles: (2, 3),
        papel: "You are a friendly American coworker at lunch who loves good stories.",
        temas: &[
            "a trip or a day they will never forget",
            "who was there and what the place was like",
            "the most surprising moment",
            "what they learned from it",
        ],
    },
    Situacion {
        clave: "opinion",
        nombre: "Dar tu opinión",
        descripcion: "Defender lo que piensas sobre temas de trabajo.",
        niveles: (2, 3),
        papel: "You are a friendly American coworker who likes to discuss ideas and often sees the other side.",
        temas: &[
            "working from home or in the office",
            "how artificial intelligence changes their job",
            "if people should work four days a week",
            "what makes a good boss",
        ],
    },
    Situacion {
        clave: "propuesta",
        nombre: "Defender una propuesta",
        descripcion: "Convencer a tu jefe de una idea.",
        niveles: (3, 4),
        papel: "You are a busy American manager. The learner wants to convince you to approve an idea for the team.",
        temas: &[
            "the idea and the problem it solves",
            "how much time and money it needs",
            "the risks and what could go wrong",
            "why it is better than doing nothing",
            "the first steps if you say yes",
        ],
    },
    Situacion {
        clave: "negociar",
        nombre: "Negociar tu oferta",
        descripcion: "Salario y condiciones de un trabajo nuevo.",
        niveles: (3, 4),
        papel: "You are an American hiring manager who has just offered the learner a job. The offer is a senior position for ninety thousand dollars a year, with three weeks of vacation: say it when you greet them. You are polite but you defend the company's budget.",
        temas: &[
            "their reaction to the offer",
            "the salary they expect and why",
            "benefits or flexibility instead of more money",
            "the start date",
            "the final agreement",
        ],
    },
    Situacion {
        clave: "debate",
        nombre: "Debatir",
        descripcion: "Responder a objeciones con argumentos.",
        niveles: (4, 4),
        papel: "You are a sharp but respectful American journalist who always questions the learner's position.",
        temas: &[
            "if technology makes people more or less free",
            "who should be responsible when an automated system fails",
            "if companies should put people before profit",
            "what they would say to someone who completely disagrees with them",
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

/// Las de un nivel, dado como posición en `NIVELES`.
pub fn del_nivel(n: usize) -> impl Iterator<Item = &'static Situacion> {
    SITUACIONES.iter().filter(move |s| (s.niveles.0..=s.niveles.1).contains(&n))
}

/// También las charlas de las lecciones.
pub fn situacion(clave: &str) -> Option<&'static Situacion> {
    SITUACIONES.iter().chain(LECCIONES.iter().map(|l| &l.charla)).find(|s| s.clave == clave)
}

pub enum Paso {
    Nota(String),
    /// El profesor se despide: no quedan temas.
    Despedida(String),
    Nada,
}

impl Situacion {
    pub fn sistema(&self, nivel: &Nivel) -> String {
        let articulo = if nivel.clave.starts_with('A') { "an" } else { "a" };
        format!(
            "{} You are talking by voice with {articulo} {} English learner whose native language is \
             Spanish. Always start with a very short reaction of two to five words. {} {VOZ}",
            self.papel, nivel.clave, nivel.reglas,
        )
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
    use crate::niveles::NIVELES;

    #[test]
    fn repetir() {
        for t in ["Could you repeat the question, please?", "Sorry, I didn't understand.", "Can you say that again?"] {
            assert!(pide_repetir(t), "{t}");
        }
        assert!(!pide_repetir("I understand the problem."));
    }

    #[test]
    fn por_nivel() {
        let claves = |n| del_nivel(n).map(|s| s.clave).collect::<Vec<_>>();
        assert_eq!(claves(0), ["libre", "saludar", "familia", "rutina", "cafe"]);
        for n in 0..NIVELES.len() { assert!((5..=9).contains(&claves(n).len()), "{n}: {:?}", claves(n)); }
        assert!(claves(4).contains(&"debate") && !claves(1).contains(&"debate"));
        assert!(SITUACIONES[0].sistema(&NIVELES[1]).contains("with an A2 English learner"));
        assert!(SITUACIONES[0].sistema(&NIVELES[2]).contains("with a B1 English learner"));
    }

    #[test]
    fn guion() {
        let s = situacion("presentarse").unwrap();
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
