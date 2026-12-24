//! Lecciones: explicación en español, ejemplos con voz, ejercicios hablados y una charla
//! para usar lo aprendido.
use crate::{lecciones_mas::MAS, situaciones::Situacion, texto::coincide};

pub enum Ejercicio {
    /// Oír la frase y repetirla.
    Repetir(&'static str),
    /// Decir en inglés lo que pide el texto en español. La primera respuesta es la modelo.
    Decir(&'static str, &'static [&'static str]),
}

impl Ejercicio {
    pub fn modelo(&self) -> &'static str {
        match self {
            Self::Repetir(f) => f,
            Self::Decir(_, r) => r[0],
        }
    }

    /// La respuesta aceptada que coincide con lo dicho.
    pub fn acierto(&self, dicho: &str) -> Option<&'static str> {
        let igual = |f: &&&'static str| coincide(f, dicho);
        match self {
            Self::Repetir(f) => Some(f).filter(igual).copied(),
            Self::Decir(_, r) => r.iter().find(igual).copied(),
        }
    }
}

pub struct Leccion {
    /// Se guarda en la base de datos: no cambiarla.
    pub clave: &'static str,
    /// Posición en `NIVELES`.
    pub nivel: usize,
    /// El objetivo, para leerlo detrás de «Puedo…».
    pub puedo: &'static str,
    pub tema: &'static str,
    pub explicacion: &'static [&'static str],
    /// Inglés y español.
    pub ejemplos: &'static [(&'static str, &'static str)],
    pub ejercicios: &'static [Ejercicio],
    pub charla: Situacion,
}

pub(crate) const fn charla(clave: &'static str, nombre: &'static str, papel: &'static str, temas: &'static [&'static str]) -> Situacion {
    Situacion { clave, nombre, descripcion: "", niveles: (0, 0), papel, temas }
}

pub fn del_nivel(n: usize) -> impl Iterator<Item = &'static Leccion> {
    todas().filter(move |l| l.nivel == n)
}

pub fn todas() -> impl Iterator<Item = &'static Leccion> {
    LECCIONES.iter().chain(&MAS)
}

use Ejercicio::{Decir, Repetir};

pub static LECCIONES: [Leccion; 14] = [
    // --- A1 ---
    Leccion {
        clave: "a1-ser",
        nivel: 0,
        puedo: "decir quién soy y de dónde vengo",
        tema: "I am, you are, she is",
        explicacion: &[
            "El verbo «to be» significa ser y estar. Cambia con la persona: I am, you are, he is, she is, it is, we are, they are.",
            "En inglés siempre se dice quién: «Soy de Colombia» es «I am from Colombia», no «Am from Colombia».",
            "Con los trabajos se pone a o an: «Soy ingeniero» es «I am an engineer».",
        ],
        ejemplos: &[
            ("I am from Colombia.", "Soy de Colombia."),
            ("She is a teacher.", "Ella es profesora."),
            ("We are not at home.", "No estamos en casa."),
        ],
        ejercicios: &[
            Repetir("I am from Colombia."),
            Repetir("She is a teacher."),
            Decir("Soy ingeniero.", &["I am an engineer."]),
            Decir("Ellos son mis amigos.", &["They are my friends."]),
            Decir("Él no está en casa.", &["He is not at home.", "He is not home."]),
            Decir("Estoy cansado hoy.", &["I am tired today.", "Today I am tired."]),
        ],
        charla: charla("l-a1-ser", "Quién soy", "You are a friendly American neighbor. You meet the learner for the first time.",
            &["the country they are from", "their job", "if they are happy or tired today"]),
    },
    Leccion {
        clave: "a1-tener",
        nivel: 0,
        puedo: "hablar de mi familia y de mis cosas",
        tema: "I have, she has",
        explicacion: &[
            "«Tener» es have. Con he, she e it cambia a has: «She has a car».",
            "Para la edad no se usa have sino «to be»: «Tengo treinta años» es «I am thirty years old».",
            "Para negar: «I don't have» y «She doesn't have». Después de doesn't se usa have, no has.",
        ],
        ejemplos: &[
            ("I have two brothers.", "Tengo dos hermanos."),
            ("My sister has a dog.", "Mi hermana tiene un perro."),
            ("I am thirty years old.", "Tengo treinta años."),
        ],
        ejercicios: &[
            Repetir("My sister has a dog."),
            Repetir("I am thirty years old."),
            Decir("Tengo dos hermanos (varones).", &["I have two brothers."]),
            Decir("Ella tiene un carro nuevo.", &["She has a new car."]),
            Decir("No tengo hijos.", &["I don't have children.", "I don't have any children.", "I don't have kids.", "I don't have any kids.", "I have no children."]),
            Decir("Mi hermano tiene veinte años.", &["My brother is twenty years old.", "My brother is twenty."]),
        ],
        charla: charla("l-a1-tener", "Mi familia y mis cosas", "You are a friendly American neighbor who is curious about the learner's family.",
            &["if they have brothers or sisters", "how old they are", "if they have a pet or a car"]),
    },
    Leccion {
        clave: "a1-rutina",
        nivel: 0,
        puedo: "contar qué hago cada día",
        tema: "I work, she works",
        explicacion: &[
            "Para hábitos se usa el verbo tal cual: I work, you work, they work.",
            "Con he, she e it se añade una s: «She works», «He watches TV». Es el error más común: no la olvides.",
            "Para negar: «I don't work on Sunday», «He doesn't work on Sunday».",
        ],
        ejemplos: &[
            ("I work in an office.", "Trabajo en una oficina."),
            ("She works at night.", "Ella trabaja de noche."),
            ("He doesn't drink coffee.", "Él no toma café."),
        ],
        ejercicios: &[
            Repetir("She works at night."),
            Repetir("He doesn't drink coffee."),
            Decir("Trabajo en una oficina.", &["I work in an office.", "I work at an office."]),
            Decir("Mi madre vive en Colombia.", &["My mother lives in Colombia.", "My mom lives in Colombia."]),
            Decir("Ellos comen en casa.", &["They eat at home."]),
            Decir("No trabajo los domingos.", &["I don't work on Sundays.", "I don't work on Sunday.", "I don't work Sundays."]),
        ],
        charla: charla("l-a1-rutina", "Cada día", "You are a friendly American neighbor talking about daily life.",
            &["what they do in the morning", "where they work or study", "what a person in their family does every day"]),
    },
    Leccion {
        clave: "a1-preguntas",
        nivel: 0,
        puedo: "hacer preguntas sencillas",
        tema: "Do you…? Is she…?",
        explicacion: &[
            "Con «to be», el verbo pasa delante: «You are tired» se convierte en «Are you tired?».",
            "Con los demás verbos se empieza con do o does: «Do you work here?», «Does she work here?».",
            "What, where, when y why van primero: «Where do you live?». Nunca «Where you live?».",
        ],
        ejemplos: &[
            ("Where do you live?", "¿Dónde vives?"),
            ("Does she speak English?", "¿Ella habla inglés?"),
            ("Are you ready?", "¿Estás listo?"),
        ],
        ejercicios: &[
            Repetir("Where do you live?"),
            Repetir("Does she speak English?"),
            Decir("¿Te gusta el café?", &["Do you like coffee?"]),
            Decir("¿Dónde trabajas?", &["Where do you work?"]),
            Decir("¿Estás cansado?", &["Are you tired?"]),
            Decir("¿Él vive aquí?", &["Does he live here?"]),
        ],
        charla: charla("l-a1-preguntas", "Hacer preguntas", "You are a new American coworker called Kate. You have a cat and you live in Boston. You want the learner to ask you questions, so invite them to ask you something each time.",
            &["what they want to know about where you live", "what they want to know about your job", "what they want to know about your free time"]),
    },
    Leccion {
        clave: "a1-hora",
        nivel: 0,
        puedo: "decir la hora y cuándo hago algo",
        tema: "at, on, in",
        explicacion: &[
            "At para las horas: «at seven o'clock». También «at night».",
            "On para los días: «on Monday». In para meses y partes del día: «in July», «in the morning».",
            "La hora se dice con «it is»: «It is seven thirty» son las siete y media.",
        ],
        ejemplos: &[
            ("I wake up at six thirty.", "Me despierto a las seis y media."),
            ("The meeting is on Monday.", "La reunión es el lunes."),
            ("I study in the morning.", "Estudio por la mañana."),
        ],
        ejercicios: &[
            Repetir("I wake up at six thirty."),
            Repetir("The meeting is on Monday."),
            Decir("Son las ocho.", &["It is eight o'clock.", "It is eight."]),
            Decir("Trabajo por la mañana.", &["I work in the morning.", "I work in the mornings."]),
            Decir("La clase es el viernes.", &["The class is on Friday."]),
            Decir("Ceno a las siete.", &["I have dinner at seven.", "I eat dinner at seven.", "I have dinner at seven o'clock.", "I eat dinner at seven o'clock."]),
        ],
        charla: charla("l-a1-hora", "A qué hora", "You are a friendly American coworker who wants to have lunch with the learner.",
            &["what time they start work", "what day is good for lunch", "what time they want to eat"]),
    },
    Leccion {
        clave: "a1-pedir",
        nivel: 0,
        puedo: "pedir algo con educación",
        tema: "I would like, can I have",
        explicacion: &[
            "«I want» suena brusco al pedir. Mejor «I would like» o su forma corta «I'd like».",
            "También puedes preguntar: «Can I have a coffee, please?».",
            "Para pedir ayuda o que repitan: «Can you help me?», «Can you repeat that, please?».",
        ],
        ejemplos: &[
            ("I would like a coffee, please.", "Quisiera un café, por favor."),
            ("Can I have the menu, please?", "¿Me da el menú, por favor?"),
            ("Can you repeat that, please?", "¿Puede repetir eso, por favor?"),
        ],
        ejercicios: &[
            Repetir("I would like a coffee, please."),
            Repetir("Can you repeat that, please?"),
            Decir("Quisiera un vaso de agua. (I would like…)", &["I would like a glass of water.", "I would like a glass of water please."]),
            Decir("¿Me da la cuenta, por favor? (Can I have…)", &["Can I have the check, please?", "Can I have the bill, please?", "Can I have the check?", "Can I have the bill?"]),
            Decir("¿Puede ayudarme?", &["Can you help me?", "Can you help me please?", "Could you help me?"]),
            Decir("¿Cuánto cuesta?", &["How much is it?", "How much does it cost?", "How much is this?"]),
        ],
        charla: charla("l-a1-pedir", "Pedir en un restaurante", "You are a friendly waiter in an American restaurant. The learner is your customer.",
            &["what they want to drink", "what they want to eat", "how they want to pay"]),
    },
    // --- A2 ---
    Leccion {
        clave: "a2-pasado",
        nivel: 1,
        puedo: "contar lo que hice ayer",
        tema: "Pasado: worked, went, was",
        explicacion: &[
            "Muchos verbos añaden ed en pasado: work, worked. Es igual para todas las personas: «She worked».",
            "Los más usados cambian: go, went; have, had; do, did; make, made; see, saw; be, was o were.",
            "La ed casi nunca suena como una sílaba más: worked suena «workt». Solo suena tras t o d: wanted, needed.",
        ],
        ejemplos: &[
            ("Yesterday I worked from home.", "Ayer trabajé desde casa."),
            ("We went to the beach.", "Fuimos a la playa."),
            ("She was very busy.", "Ella estaba muy ocupada."),
        ],
        ejercicios: &[
            Repetir("Yesterday I worked from home."),
            Repetir("She wanted to see the new office."),
            Decir("Fuimos a la playa.", &["We went to the beach."]),
            Decir("Ella estaba muy ocupada.", &["She was very busy."]),
            Decir("Arreglé el problema ayer. (fix)", &["I fixed the problem yesterday.", "Yesterday I fixed the problem."]),
            Decir("Tuve una reunión por la mañana.", &["I had a meeting in the morning."]),
        ],
        charla: charla("l-a2-pasado", "Qué hiciste ayer", "You are a friendly American coworker on Monday morning.",
            &["what they did yesterday", "a place they went to last month", "a problem they fixed at work last week"]),
    },
    Leccion {
        clave: "a2-pasado-preguntas",
        nivel: 1,
        puedo: "preguntar y negar en pasado",
        tema: "Did you…? I didn't…",
        explicacion: &[
            "Para preguntar en pasado se usa did, y el verbo vuelve a su forma normal: «Did you go?», no «Did you went?».",
            "Para negar, didn't y el verbo normal: «I didn't see it».",
            "Con was y were no hace falta did: «Were you at home?», «I wasn't tired».",
        ],
        ejemplos: &[
            ("Did you finish the report?", "¿Terminaste el informe?"),
            ("I didn't see your message.", "No vi tu mensaje."),
            ("Where were you yesterday?", "¿Dónde estabas ayer?"),
        ],
        ejercicios: &[
            Repetir("Did you finish the report?"),
            Repetir("Where were you yesterday?"),
            Decir("No vi tu mensaje.", &["I didn't see your message."]),
            Decir("¿Hablaste con el cliente?", &["Did you talk to the client?", "Did you speak to the client?", "Did you talk with the client?", "Did you speak with the client?", "Did you talk to the customer?"]),
            Decir("¿Por qué llamaste?", &["Why did you call?"]),
            Decir("Ella no vino a la reunión.", &["She didn't come to the meeting."]),
        ],
        charla: charla("l-a2-pasado-preguntas", "Preguntar por el pasado", "You are an American coworker who was on vacation in Mexico last week. Each time, share one small detail and invite the learner to ask you about it.",
            &["what they want to ask about your trip", "what they did not do last week", "what happened at work last week"]),
    },
    Leccion {
        clave: "a2-ahora",
        nivel: 1,
        puedo: "distinguir lo que hago ahora de lo que hago siempre",
        tema: "I am working, I work",
        explicacion: &[
            "Para algo que pasa ahora o en estos días: am, is o are y el verbo con ing: «I am working on a new project».",
            "Para hábitos: «I work every day».",
            "Know, want, like y need casi nunca llevan ing: «I need help», no «I am needing help».",
        ],
        ejemplos: &[
            ("I am working on a new project.", "Estoy trabajando en un proyecto nuevo."),
            ("She usually works from home.", "Ella normalmente trabaja desde casa."),
            ("What are you doing?", "¿Qué estás haciendo?"),
        ],
        ejercicios: &[
            Repetir("I am working on a new project."),
            Repetir("She usually works from home."),
            Decir("¿Qué estás haciendo?", &["What are you doing?"]),
            Decir("Estoy aprendiendo inglés.", &["I am learning English."]),
            Decir("Ellos están esperando.", &["They are waiting."]),
            Decir("Necesito más tiempo.", &["I need more time."]),
        ],
        charla: charla("l-a2-ahora", "Ahora y siempre", "You are a friendly American coworker.",
            &["what they are working on these days", "what they usually do at work", "something new they are learning"]),
    },
    Leccion {
        clave: "a2-planes",
        nivel: 1,
        puedo: "hablar de mis planes",
        tema: "going to, will",
        explicacion: &[
            "Para un plan que ya tienes: am, is o are, going to y el verbo: «I am going to change jobs».",
            "Para algo que decides en el momento o prometes: will. «I will send it today».",
            "La forma corta de «I will» es «I'll».",
        ],
        ejemplos: &[
            ("I am going to look for a new job.", "Voy a buscar un trabajo nuevo."),
            ("I will call you tomorrow.", "Te llamaré mañana."),
            ("Are you going to travel this year?", "¿Vas a viajar este año?"),
        ],
        ejercicios: &[
            Repetir("I am going to look for a new job."),
            Repetir("Are you going to travel this year?"),
            Decir("Te llamaré mañana. (will)", &["I will call you tomorrow.", "Tomorrow I will call you."]),
            Decir("Ella va a estudiar inglés.", &["She is going to study English."]),
            Decir("No voy a trabajar mañana.", &["I am not going to work tomorrow.", "Tomorrow I am not going to work."]),
            Decir("¿Qué vas a hacer?", &["What are you going to do?"]),
        ],
        charla: charla("l-a2-planes", "Mis planes", "You are a friendly American coworker.",
            &["their plans for the weekend", "what they are going to do at work next month", "where they want to be in two years"]),
    },
    Leccion {
        clave: "a2-comparar",
        nivel: 1,
        puedo: "comparar cosas y personas",
        tema: "faster than, the best",
        explicacion: &[
            "Palabras cortas: se añade er. «This server is faster than the old one». No se dice «more fast».",
            "Palabras largas: more delante. «This is more difficult».",
            "Good pasa a better y the best; bad, a worse y the worst.",
        ],
        ejemplos: &[
            ("This computer is faster than mine.", "Este computador es más rápido que el mío."),
            ("English is easier than German.", "El inglés es más fácil que el alemán."),
            ("It was the best day of my life.", "Fue el mejor día de mi vida."),
        ],
        ejercicios: &[
            Repetir("This computer is faster than mine."),
            Repetir("It was the best day of my life."),
            Decir("Mi casa es más grande que tu casa.", &["My house is bigger than your house.", "My house is bigger than yours."]),
            Decir("Este trabajo es más interesante.", &["This job is more interesting.", "This work is more interesting."]),
            Decir("El problema es peor hoy.", &["The problem is worse today.", "Today the problem is worse."]),
            Decir("Ella es la mejor del equipo.", &["She is the best on the team.", "She is the best in the team.", "She is the best of the team."]),
        ],
        charla: charla("l-a2-comparar", "Comparar", "You are a friendly American coworker who likes to compare things.",
            &["which city is better to live in", "if their job now is better than their last job", "the best tool they use at work and why"]),
    },
    Leccion {
        clave: "a2-desde",
        nivel: 1,
        puedo: "decir cuánto tiempo llevo haciendo algo",
        tema: "I have worked for five years",
        explicacion: &[
            "Algo que empezó antes y sigue hoy: have o has y el participio. «Trabajo aquí desde hace cinco años» es «I have worked here for five years», no «I work here since five years».",
            "For con una duración: for five years. Since con el momento en que empezó: since 2020.",
            "Para preguntar: «How long have you worked here?».",
        ],
        ejemplos: &[
            ("I have worked here for five years.", "Trabajo aquí desde hace cinco años."),
            ("She has lived in Miami since March.", "Ella vive en Miami desde marzo."),
            ("How long have you lived here?", "¿Cuánto hace que vives aquí?"),
        ],
        ejercicios: &[
            Repetir("I have worked here for five years."),
            Repetir("She has lived in Miami since March."),
            Decir("¿Cuánto hace que trabajas aquí?", &["How long have you worked here?", "How long have you been working here?"]),
            Decir("Vivo aquí desde hace diez años.", &["I have lived here for ten years.", "I have been living here for ten years."]),
            Decir("La conozco desde enero. (know, known)", &["I have known her since January."]),
            Decir("Él trabaja con computadores desde hace dos años.", &["He has worked with computers for two years.", "He has been working with computers for two years."]),
        ],
        charla: charla("l-a2-desde", "Cuánto tiempo llevas", "You are a friendly American recruiter on a first call with a candidate.",
            &["how long they have worked in their field", "how long they have lived in their city", "how long they have studied English"]),
    },
    Leccion {
        clave: "a2-deber",
        nivel: 1,
        puedo: "hablar de obligaciones y dar consejos",
        tema: "have to, should, can",
        explicacion: &[
            "Obligación: have to. «I have to finish this today». Con she y he, has to.",
            "Consejo: should. «You should sleep more». Nunca lleva to detrás ni s con he o she.",
            "«You don't have to» significa que no hace falta, no que esté prohibido. Para prohibir: «You can't».",
        ],
        ejemplos: &[
            ("I have to finish this today.", "Tengo que terminar esto hoy."),
            ("You should talk to your boss.", "Deberías hablar con tu jefe."),
            ("We don't have to go.", "No hace falta que vayamos."),
        ],
        ejercicios: &[
            Repetir("I have to finish this today."),
            Repetir("You should talk to your boss."),
            Decir("Deberías descansar.", &["You should rest.", "You should get some rest."]),
            Decir("Ella tiene que trabajar mañana.", &["She has to work tomorrow.", "Tomorrow she has to work."]),
            Decir("No hace falta que esperes.", &["You don't have to wait.", "You don't need to wait."]),
            Decir("¿Tengo que pagar ahora?", &["Do I have to pay now?", "Do I need to pay now?"]),
        ],
        charla: charla("l-a2-deber", "Obligaciones y consejos", "You are a new American coworker who needs advice from the learner.",
            &["what you should do on your first week", "what people have to do every day at their job", "what a good worker should never do"]),
    },
    Leccion {
        clave: "a2-experiencia",
        nivel: 1,
        puedo: "hablar de experiencias de mi vida",
        tema: "Have you ever…?",
        explicacion: &[
            "Para experiencias sin decir cuándo: have y el participio. «I have been to Mexico».",
            "Para preguntar, ever; para «nunca», never: «Have you ever led a team?», «I have never used it».",
            "Si dices cuándo fue, usa el pasado simple: «I went to Mexico in 2019», no «I have been in 2019».",
        ],
        ejemplos: &[
            ("Have you ever worked with a big team?", "¿Alguna vez has trabajado con un equipo grande?"),
            ("I have never used that program.", "Nunca he usado ese programa."),
            ("I went to Mexico last year.", "Fui a México el año pasado."),
        ],
        ejercicios: &[
            Repetir("Have you ever worked with a big team?"),
            Repetir("I have never used that program."),
            Decir("Fui a México el año pasado.", &["I went to Mexico last year.", "Last year I went to Mexico."]),
            Decir("¿Alguna vez has vivido en otro país?", &["Have you ever lived in another country?", "Have you ever lived in a different country?"]),
            Decir("He visto esa película.", &["I have seen that movie.", "I have seen that film.", "I have watched that movie."]),
            Decir("Nunca he tenido este problema.", &["I have never had this problem."]),
        ],
        charla: charla("l-a2-experiencia", "Experiencias", "You are a friendly American job interviewer.",
            &["if they have ever worked with a big team", "if they have ever solved a very difficult problem", "something they have never done and want to do"]),
    },
];

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::niveles::NIVELES;

    #[test]
    fn bien_formadas() {
        let mut claves = std::collections::HashSet::new();
        for l in todas() {
            assert!(claves.insert(l.clave) && l.nivel < NIVELES.len(), "{}", l.clave);
            assert!(l.clave.starts_with(&NIVELES[l.nivel].clave.to_lowercase()));
            assert_eq!(l.charla.clave, format!("l-{}", l.clave));
            assert!(!l.ejemplos.is_empty() && !l.explicacion.is_empty() && l.ejercicios.len() >= 5);
            for e in l.ejercicios { assert!(e.acierto(e.modelo()).is_some()); }
        }
        assert_eq!((0..5).map(|n| del_nivel(n).count()).collect::<Vec<_>>(), [9, 11, 6, 5, 4]);
    }

    #[test]
    fn acepta_otras_formas_correctas() {
        let e = &LECCIONES[0].ejercicios;
        assert_eq!(e[2].acierto("I'm an engineer"), Some("I am an engineer."));
        assert_eq!(e[4].acierto("he isn't at home"), Some("He is not at home."));
        assert_eq!(e[2].acierto("I am engineer"), None);
    }

    /// Kokoro dice cada frase y Parakeet la escucha: si ni así se acepta, el ejercicio es injusto.
    /// Necesita los modelos: cargo test --release -- --ignored
    /// Un nivel por prueba, para que vayan a la vez.
    fn cada_respuesta_se_puede_acertar(nivel: usize) {
        let m = std::path::PathBuf::from(std::env::var("HOME").unwrap()).join(".local/share/ingles/modelos");
        let (k, oido) = (crate::voz::Kokoro::cargar(&m).unwrap(), crate::voz::Oido::cargar(&m).unwrap());
        let mut mal = Vec::new();
        for e in del_nivel(nivel).flat_map(|l| l.ejercicios) {
            let (audio, hz, faltan) = k.sintetizar(e.modelo(), 3);
            let oida = oido.transcribir(&audio, hz).unwrap().texto;
            if !faltan.is_empty() || e.acierto(&oida).is_none() { mal.push(format!("{} -> {oida} {faltan:?}", e.modelo())); }
        }
        assert!(mal.is_empty(), "{mal:#?}");
    }

    #[test]
    #[ignore]
    fn respuestas_a1() {
        cada_respuesta_se_puede_acertar(0);
    }

    #[test]
    #[ignore]
    fn respuestas_a2() {
        cada_respuesta_se_puede_acertar(1);
    }

    #[test]
    #[ignore]
    fn respuestas_b1_a_c1() {
        (2..5).for_each(cada_respuesta_se_puede_acertar);
    }
}
