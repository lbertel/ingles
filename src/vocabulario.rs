//! Palabras por tema y nivel, para los ejercicios de vocabulario.

pub struct Palabra {
    pub en: &'static str,
    pub es: &'static str,
    /// Contiene `en` una sola vez y en la misma forma: de ahí sale el ejercicio de completar.
    pub ejemplo: &'static str,
}

pub struct Lista {
    /// Se guarda en la base de datos: no cambiarla. Empieza por «voc-».
    pub clave: &'static str,
    /// Posición en `NIVELES`.
    pub nivel: usize,
    pub titulo: &'static str,
    pub palabras: [Palabra; 8],
}

impl Palabra {
    /// Dónde está la palabra en el ejemplo, entera y sin mirar las mayúsculas.
    fn sitio(&self) -> Option<usize> {
        let (texto, busca) = (self.ejemplo.to_ascii_lowercase(), self.en.to_ascii_lowercase());
        let borde = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
        texto.match_indices(&busca).map(|(i, _)| i)
            .find(|&i| borde(texto[..i].chars().next_back()) && borde(texto[i + busca.len()..].chars().next()))
    }

    /// El ejemplo con `otra` en lugar de la palabra.
    pub fn con(&self, otra: &str) -> String {
        let Some(i) = self.sitio() else { return self.ejemplo.to_owned() };
        format!("{}{otra}{}", &self.ejemplo[..i], &self.ejemplo[i + self.en.len()..])
    }
}

const fn w(en: &'static str, es: &'static str, ejemplo: &'static str) -> Palabra {
    Palabra { en, es, ejemplo }
}

pub static LISTAS: [Lista; 15] = [
    // --- A1 ---
    Lista { clave: "voc-a1-rutina", nivel: 0, titulo: "Tu rutina", palabras: [
        w("wake up", "despertarse", "I wake up at six every day."),
        w("breakfast", "desayuno", "I have breakfast with my family."),
        w("shower", "ducha", "I take a shower in the morning."),
        w("early", "temprano", "I go to bed early on Sunday."),
        w("late", "tarde", "I am late for work today."),
        w("lunch", "almuerzo", "We eat lunch at one."),
        w("dinner", "cena", "My mother cooks dinner at night."),
        w("sleep", "dormir", "I sleep eight hours every night."),
    ] },
    Lista { clave: "voc-a1-trabajo", nivel: 0, titulo: "En el trabajo", palabras: [
        w("boss", "jefe", "My boss is very nice."),
        w("office", "oficina", "My office is near my house."),
        w("meeting", "reunión", "The meeting is at ten."),
        w("computer", "computador", "I use a computer at work."),
        w("busy", "ocupado", "I am very busy today."),
        w("company", "empresa", "I work for a big company."),
        w("help", "ayudar", "Can you help me, please?"),
        w("question", "pregunta", "I have a question for you."),
    ] },
    Lista { clave: "voc-a1-ciudad", nivel: 0, titulo: "En la ciudad", palabras: [
        w("street", "calle", "I live on this street."),
        w("store", "tienda", "The store opens at nine."),
        w("bank", "banco", "The bank is closed on Sunday."),
        w("near", "cerca", "The school is near the park."),
        w("far", "lejos", "The airport is far from here."),
        w("left", "izquierda", "The hotel is on the left."),
        w("right", "derecha", "Turn right at the corner."),
        w("ticket", "boleto", "I need a ticket for the bus."),
    ] },
    // --- A2 ---
    Lista { clave: "voc-a2-entrevista", nivel: 1, titulo: "La entrevista de trabajo", palabras: [
        w("experience", "experiencia", "Do you have experience with computers?"),
        w("skill", "habilidad", "Speaking English is a useful skill."),
        w("hire", "contratar", "The company wants to hire two people."),
        w("salary", "sueldo", "The salary is good, but the work is hard."),
        w("strength", "punto fuerte", "My biggest strength is that I learn fast."),
        w("weakness", "punto débil", "My biggest weakness is that I am shy."),
        w("team", "equipo", "I like working in a team."),
        w("degree", "título universitario", "She has a degree in computer science."),
    ] },
    Lista { clave: "voc-a2-viajes", nivel: 1, titulo: "De viaje", palabras: [
        w("luggage", "equipaje", "My luggage is very heavy."),
        w("flight", "vuelo", "Our flight to Miami was long."),
        w("delay", "retraso", "There was a delay of two hours."),
        w("boarding pass", "tarjeta de embarque", "Please show me your boarding pass and passport."),
        w("book", "reservar", "I want to book a room for two nights."),
        w("arrive", "llegar", "What time does the train arrive?"),
        w("abroad", "en el extranjero", "My brother lives abroad, in Canada."),
        w("cheap", "barato", "We found a cheap hotel near the beach."),
    ] },
    Lista { clave: "voc-a2-salud", nivel: 1, titulo: "La salud", palabras: [
        w("headache", "dolor de cabeza", "I have a headache because I slept badly."),
        w("medicine", "medicamento", "Take this medicine after lunch."),
        w("hurt", "doler", "My legs hurt after the long walk."),
        w("sick", "enfermo", "He was sick, so he stayed in bed."),
        w("appointment", "cita", "I have an appointment with the doctor on Monday."),
        w("tired", "cansado", "She was tired after work."),
        w("rest", "descansar", "You need to rest for a few days."),
        w("healthy", "sano", "Fruit and vegetables are healthy food."),
    ] },
    // --- B1 ---
    Lista { clave: "voc-b1-proyectos", nivel: 2, titulo: "Proyectos", palabras: [
        w("deadline", "fecha límite", "We have to finish before the deadline on Friday."),
        w("goal", "objetivo", "Our main goal is to reduce the waiting time."),
        w("achieve", "lograr", "With a good plan, you can achieve a lot in one year."),
        w("improve", "mejorar", "We changed the design to improve the user experience."),
        w("schedule", "calendario", "The project is two weeks behind schedule."),
        w("feedback", "comentarios", "My manager gave me useful feedback on my presentation."),
        w("task", "tarea", "Each person is responsible for one task."),
        w("issue", "problema", "We found an issue in the payment system."),
    ] },
    Lista { clave: "voc-b1-verbos", nivel: 2, titulo: "Verbos con partícula", palabras: [
        w("find out", "averiguar", "I called the office to find out what had happened."),
        w("give up", "rendirse", "It was difficult, but she didn't give up."),
        w("look for", "buscar", "I decided to look for a better job."),
        w("carry on", "continuar", "Let's take a break and carry on after lunch."),
        w("set up", "configurar", "It took me an hour to set up the new computer."),
        w("turn down", "rechazar", "He had to turn down the offer because the salary was too low."),
        w("run out of", "quedarse sin", "If we run out of time, we will finish tomorrow."),
        w("look after", "cuidar", "Who will look after the children tonight?"),
    ] },
    Lista { clave: "voc-b1-dinero", nivel: 2, titulo: "El dinero", palabras: [
        w("afford", "permitirse", "We can't afford a new car this year."),
        w("savings", "ahorros", "They used their savings to start a business."),
        w("loan", "préstamo", "The bank gave us a loan to buy the house."),
        w("bill", "factura", "The electricity bill was higher than usual."),
        w("spend", "gastar", "How much do you spend on food every month?"),
        w("earn", "ganar", "Doctors usually earn more than teachers."),
        w("owe", "deber", "I still owe my sister fifty dollars."),
        w("lend", "prestar", "Could you lend me some money until Friday?"),
    ] },
    // --- B2 ---
    Lista { clave: "voc-b2-negocios", nivel: 3, titulo: "Negocios", palabras: [
        w("budget", "presupuesto", "The project went over budget because of unexpected costs."),
        w("revenue", "ingresos", "The company doubled its revenue without hiring more staff."),
        w("trade-off", "equilibrio entre ventajas e inconvenientes", "There is always a trade-off between speed and quality."),
        w("bottleneck", "cuello de botella", "Manual testing was the bottleneck that slowed down every release."),
        w("outcome", "resultado", "Nobody could predict the outcome of the negotiations."),
        w("shortage", "escasez", "A shortage of skilled workers is holding the industry back."),
        w("outsource", "subcontratar", "They decided to outsource customer support to another firm."),
        w("workload", "carga de trabajo", "My workload has increased since two colleagues left."),
    ] },
    Lista { clave: "voc-b2-conectores", nivel: 3, titulo: "Conectar ideas", palabras: [
        w("although", "aunque", "We hired him although he had little experience."),
        w("despite", "a pesar de", "The event was a success despite the bad weather."),
        w("therefore", "por lo tanto", "Demand has fallen, and therefore prices are lower."),
        w("unless", "a menos que", "We will miss the deadline unless we get more help."),
        w("whereas", "mientras que", "She prefers working alone, whereas I enjoy teamwork."),
        w("otherwise", "de lo contrario", "Save your work often; otherwise, you could lose it."),
        w("furthermore", "además", "The plan is expensive; furthermore, it is risky."),
        w("as long as", "siempre que", "You can work from home as long as you attend the weekly meeting."),
    ] },
    Lista { clave: "voc-b2-opinar", nivel: 3, titulo: "Analizar y opinar", palabras: [
        w("reliable", "fiable", "We need a reliable source before we publish these numbers."),
        w("misleading", "engañoso", "The headline was misleading, so many readers got the wrong idea."),
        w("concern", "preocupación", "My main concern is the security of our data."),
        w("assume", "dar por hecho", "Don't assume that everyone agrees with you."),
        w("emphasize", "recalcar", "I would like to emphasize how important this decision is."),
        w("overcome", "superar", "They had to overcome several obstacles to launch the product."),
        w("likely", "probable", "It is likely that prices will rise next year."),
        w("challenging", "exigente", "The job is challenging, but I learn something every day."),
    ] },
    // --- C1 ---
    Lista { clave: "voc-c1-negociar", nivel: 4, titulo: "Negociar", palabras: [
        w("leeway", "margen de maniobra", "The contract gives us some leeway on delivery dates."),
        w("concession", "concesión", "Lowering the price was a concession we had not planned to make."),
        w("stalemate", "punto muerto", "After ten hours of talks, the two sides had reached a stalemate."),
        w("reluctant", "reacio", "The board was reluctant to approve such a radical change."),
        w("undermine", "socavar", "Constant delays could undermine the client's trust in us."),
        w("leverage", "poder de negociación", "Having a second offer gave her considerable leverage in the talks."),
        w("binding", "vinculante", "A verbal agreement may be legally binding in some countries."),
        w("settle for", "conformarse con", "We wanted a full refund and refused to settle for less."),
    ] },
    Lista { clave: "voc-c1-matices", nivel: 4, titulo: "Matices", palabras: [
        w("arguably", "posiblemente, según se mire", "This is arguably the most important decision of her career."),
        w("albeit", "si bien", "Sales are growing, albeit more slowly than expected."),
        w("thereby", "de ese modo", "We automated the reports, thereby saving hours of work."),
        w("seemingly", "aparentemente", "A seemingly minor mistake brought down the whole system."),
        w("compelling", "convincente", "She made a compelling case for changing the strategy."),
        w("flawed", "defectuoso", "The conclusion is wrong because the method was flawed from the start."),
        w("overlook", "pasar por alto", "It is easy to overlook the human cost of these policies."),
        w("inherent", "inherente", "There is an inherent risk in any investment."),
    ] },
    Lista { clave: "voc-c1-expresiones", nivel: 4, titulo: "Expresiones habituales", palabras: [
        w("cut corners", "hacer las cosas a medias para ahorrar", "If we cut corners on safety, someone will get hurt."),
        w("on the fence", "indeciso", "I am still on the fence about accepting the promotion."),
        w("the last straw", "la gota que colmó el vaso", "The broken promise was the last straw, and he resigned."),
        w("bite the bullet", "hacer de tripas corazón", "We should bite the bullet and replace the old system."),
        w("a blessing in disguise", "no hay mal que por bien no venga", "Losing that client turned out to be a blessing in disguise."),
        w("in the long run", "a la larga", "Good tools are expensive but save money in the long run."),
        w("get the ball rolling", "poner algo en marcha", "Let's schedule a first call to get the ball rolling."),
        w("on the same page", "de acuerdo", "Before we start, let's make sure we are all on the same page."),
    ] },
];

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::niveles::NIVELES;
    use std::collections::HashSet;

    #[test]
    fn bien_formadas() {
        let (mut claves, mut palabras) = (HashSet::new(), HashSet::new());
        for l in &LISTAS {
            assert!(claves.insert(l.clave) && l.clave.starts_with(&format!("voc-{}-", NIVELES[l.nivel].clave.to_lowercase())), "{}", l.clave);
            // Las otras traducciones de la lista son las opciones falsas.
            assert_eq!(l.palabras.iter().map(|p| p.es).collect::<HashSet<_>>().len(), 8, "{}", l.clave);
            for p in &l.palabras {
                assert!(palabras.insert(p.en), "repetida: {}", p.en);
                assert!(p.ejemplo.is_ascii() && p.sitio().is_some(), "{}", p.ejemplo);
                let hueco = Palabra { en: p.en, es: p.es, ejemplo: Box::leak(p.con("___").into_boxed_str()) };
                assert!(hueco.sitio().is_none(), "sale dos veces: {}", p.ejemplo);
            }
        }
        for n in 0..NIVELES.len() { assert!(LISTAS.iter().any(|l| l.nivel == n)); }
    }

    #[test]
    fn completar() {
        let p = w("late", "tarde", "Latest news: late again.");
        assert_eq!(p.con("___"), "Latest news: ___ again.");
    }

    /// Necesita el léxico del modelo: cargo test --release -- --ignored
    #[test]
    #[ignore]
    fn kokoro_puede_decirlo_todo() {
        let dir = std::path::PathBuf::from(std::env::var("HOME").unwrap()).join(".local/share/ingles/modelos/kokoro-multi-lang-v1_0");
        let leer = |r: std::path::PathBuf| std::fs::read_to_string(r).unwrap();
        let (a, b) = (leer(dir.join("lexicon-us-en.txt")), leer(concat!(env!("CARGO_MANIFEST_DIR"), "/datos/lexico-extra.txt").into()));
        let l = crate::texto::Lexico::nuevo([&*a, &*b]);
        let faltan: HashSet<String> = LISTAS.iter().flat_map(|x| &x.palabras).flat_map(|p| [p.en, p.ejemplo])
            .flat_map(|t| l.preparar(t).1).collect();
        assert!(faltan.is_empty(), "{faltan:?}");
    }
}
