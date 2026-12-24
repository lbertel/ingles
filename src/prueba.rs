//! Prueba de nivel orientativa, una por habilidad. Todo se puntúa sin que opine el modelo.
use crate::{niveles::NIVELES, texto::{cambios, coincide, comparable}, textos::Pregunta};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Habilidad {
    Escuchar,
    Leer,
    Escribir,
    Hablar,
}

pub const HABILIDADES: [Habilidad; 4] = [Habilidad::Escuchar, Habilidad::Leer, Habilidad::Escribir, Habilidad::Hablar];

impl Habilidad {
    /// Se guarda en la base de datos: no cambiarla.
    pub fn clave(self) -> &'static str {
        ["escuchar", "leer", "escribir", "hablar"][self as usize]
    }

    pub fn nombre(self) -> &'static str {
        ["Escuchar", "Leer", "Escribir", "Hablar"][self as usize]
    }

    pub fn instrucciones(self) -> &'static str {
        ["Oyes una frase o un diálogo corto, dos veces como mucho, y eliges la respuesta.",
            "Lees un texto muy corto y eliges la respuesta.",
            "Completas la frase con la palabra que falta, en la forma correcta.",
            "Oyes una frase una sola vez y la repites igual, de memoria."][self as usize]
    }
}

pub enum Item {
    Oir(&'static [(usize, &'static str)], Pregunta),
    Leer(&'static str, Pregunta),
    /// La frase con «___» y lo que se acepta en el hueco.
    Hueco(&'static str, &'static [&'static str]),
    /// Repetir de memoria: solo se puede si se entiende la frase y se domina su gramática.
    Repetir(&'static [(usize, &'static str)]),
}

impl Item {
    pub fn eleccion(&self) -> Option<&Pregunta> {
        match self { Item::Oir(_, p) | Item::Leer(_, p) => Some(p), _ => None }
    }

    pub fn audio(&self) -> Option<&'static [(usize, &'static str)]> {
        match self { Item::Oir(l, _) | Item::Repetir(l) => Some(l), _ => None }
    }

    /// Lo escrito en el hueco, o la frase repetida.
    pub fn bien(&self, dicho: &str) -> bool {
        match self {
            // También vale escribir la frase entera.
            Item::Hueco(frase, acepta) => acepta.iter()
                .any(|a| coincide(a, dicho) || coincide(&sin_pista(frase).replace("___", a), dicho)),
            Item::Repetir(l) => {
                let esperado = comparable(l[0].1).join(" ");
                let v = cambios(&comparable(dicho).join(" "), &esperado).iter().map(|c| c.1).collect::<Vec<_>>();
                // Cuatro de cada cinco palabras, en orden: deja margen a la transcripción.
                v.iter().filter(|falta| !**falta).count() * 5 >= v.len() * 4
            }
            _ => false,
        }
    }
}

/// «I ___ (go)» sin la pista del final.
fn sin_pista(frase: &str) -> &str {
    frase.rsplit_once(" (").map_or(frase, |x| x.0)
}

pub const POR_NIVEL: usize = 5;
/// Con tres opciones, acertar 4 de 5 al azar pasa menos de 1 vez de cada 20.
const PARA_PASAR: usize = 4;

/// Sube de nivel mientras se acierta y para en el primero que no se supera.
pub struct Examen {
    pub habilidad: Habilidad,
    pub nivel: usize,
    pub i: usize,
    fallos: usize,
}

impl Examen {
    pub fn nuevo(habilidad: Habilidad) -> Self {
        Self { habilidad, nivel: 0, i: 0, fallos: 0 }
    }

    pub fn item(&self) -> &'static Item {
        &ITEMS[self.habilidad as usize][self.nivel][self.i]
    }

    /// Al acabar, cuántos niveles ha superado: 0 es ninguno.
    pub fn responder(&mut self, bien: bool) -> Option<usize> {
        self.i += 1;
        self.fallos += !bien as usize;
        if self.fallos > POR_NIVEL - PARA_PASAR { return Some(self.nivel); }
        if self.i - self.fallos == PARA_PASAR {
            if self.nivel + 1 == NIVELES.len() { return Some(NIVELES.len()); }
            (self.nivel, self.i, self.fallos) = (self.nivel + 1, 0, 0);
        }
        None
    }
}

const fn o(lineas: &'static [(usize, &'static str)], texto: &'static str, opciones: [&'static str; 3], correcta: usize) -> Item {
    Item::Oir(lineas, Pregunta { texto, opciones, correcta })
}
const fn l(leido: &'static str, texto: &'static str, opciones: [&'static str; 3], correcta: usize) -> Item {
    Item::Leer(leido, Pregunta { texto, opciones, correcta })
}
const fn h(frase: &'static str, acepta: &'static [&'static str]) -> Item {
    Item::Hueco(frase, acepta)
}
const fn r(frase: &'static [(usize, &'static str)]) -> Item {
    Item::Repetir(frase)
}

static ITEMS: [[[Item; POR_NIVEL]; 5]; 4] = [
    // --- Escuchar ---
    [
        [
            o(&[(0, "Hello, my name is Julia. I am a teacher.")], "What is Julia's job?", ["Teacher", "Doctor", "Driver"], 0),
            o(&[(1, "The bus is at nine o'clock.")], "When is the bus?", ["At five", "At nine", "At ten"], 1),
            o(&[(0, "Is your car red?"), (1, "No, my car is blue.")], "What color is his car?", ["Red", "Black", "Blue"], 2),
            o(&[(0, "Where is my book?"), (1, "It is on the table.")], "Where is the book?", ["On the table", "In the bag", "On the chair"], 0),
            o(&[(1, "I have one sister and two brothers.")], "How many brothers does he have?", ["One", "Two", "Three"], 1),
        ],
        [
            o(&[(0, "Are we going to the cinema tonight?"), (1, "I can't, I have to work. What about Saturday?")], "When does the man want to go?", ["Tonight", "Tomorrow", "On Saturday"], 2),
            o(&[(1, "I usually drive to work, but today I took the train because my car has a problem.")], "How did he go to work today?", ["By train", "By car", "By bus"], 0),
            o(&[(0, "This shirt is nice, but it is too big."), (1, "We have a smaller one, but only in green.")], "What is the problem with the shirt?", ["The color", "The size", "The price"], 1),
            o(&[(0, "We stayed at a cheap hotel. The room was small, but the people were very friendly.")], "What did she like about the hotel?", ["The room", "The food", "The people"], 2),
            o(&[(0, "Turn left at the bank. The hospital is in front of the school.")], "Where is the hospital?", ["In front of the school", "Next to the bank", "Behind the school"], 0),
        ],
        [
            o(&[(0, "Did you manage to talk to the boss?"), (1, "I tried, but she had already left when I got there.")], "What happened?", ["They had a long talk", "The boss was not there", "He forgot to go"], 1),
            o(&[(1, "I used to play football every weekend, but I gave it up when my daughter was born.")], "What does he say about football?", ["He plays every weekend", "He wants to start", "He stopped playing"], 2),
            o(&[(0, "If the weather is good, we will eat outside. Otherwise, we will book a table at the Italian restaurant.")], "When will they go to the restaurant?", ["If the weather is bad", "If it is sunny", "In any case"], 0),
            o(&[(0, "The phone I ordered was supposed to arrive on Monday, but it turned up two days later.")], "When did the phone arrive?", ["On Monday", "On Wednesday", "On Friday"], 1),
            o(&[(0, "Shall I send you the report now?"), (1, "There is no hurry. As long as I have it by Thursday, that is fine.")], "What does the man mean?", ["He needs it now", "He does not want it", "He can wait until Thursday"], 2),
        ],
        [
            o(&[(0, "How was the presentation?"), (1, "Well, it could have been worse, I suppose, but I wouldn't want to go through it again.")], "How does the man feel about it?", ["Not very happy", "Very proud", "Bored"], 0),
            o(&[(0, "I was about to turn down the job when they agreed to let me work from home.")], "What did she probably do?", ["Refuse the job", "Accept the job", "Ask for more money"], 1),
            o(&[(1, "Sales have gone up, but that has more to do with our competitor closing than with anything we did.")], "Why have sales gone up?", ["They improved the product", "They lowered the price", "Another company closed"], 2),
            o(&[(0, "You should have seen his face when they announced the winner. He had been convinced it would be him.")], "What do we learn about the man she describes?", ["He did not win", "He won", "He was not there"], 0),
            o(&[(0, "Do you think we should go ahead?"), (1, "I have my doubts, but I won't stand in your way.")], "What does the man mean?", ["He will stop the plan", "He is not sure, but he will allow it", "He fully agrees"], 1),
        ],
        [
            o(&[(1, "Far be it from me to criticize, but a plan with no budget is hardly a plan at all.")], "What is the man doing?", ["Praising the plan", "Asking for money", "Criticizing the plan"], 2),
            o(&[(0, "Her speech was polished, I will grant you, but once you take away the jokes, there is precious little left.")], "What does the woman think of the speech?", ["It had little content", "It was too serious", "It was excellent"], 0),
            o(&[(0, "Are you going to take him up on his offer?"), (1, "Given his record, I would sooner do it all myself.")], "What does the man mean?", ["He will accept the offer", "He does not trust the other man", "He never received an offer"], 1),
            o(&[(1, "The board didn't so much reject the idea as kick it into the long grass.")], "What did the board do?", ["It approved the idea", "It firmly said no", "It delayed the idea without deciding"], 2),
            o(&[(0, "It is not that the figures are wrong. It is that they have been chosen to tell a rather flattering story.")], "What does she say about the figures?", ["They were selected to look good", "They are incorrect", "They are hard to understand"], 0),
        ],
    ],
    // --- Leer ---
    [
        [
            l("OPEN: Monday to Friday, 9 to 5. CLOSED: Saturday and Sunday.", "When is it closed?", ["On Monday", "On Friday", "On Sunday"], 2),
            l("Hi Ben, I am at the supermarket. Do we need milk? Sara", "Where is Sara?", ["At the supermarket", "At home", "At work"], 0),
            l("My father is a cook. He works at night and sleeps in the morning.", "When does he sleep?", ["At night", "In the morning", "In the afternoon"], 1),
            l("Please do not eat or drink in this room.", "What can't you do here?", ["Talk", "Sit", "Eat"], 2),
            l("Lucy has a cat and a dog. The cat is old. The dog is young.", "Who is old?", ["The cat", "The dog", "Lucy"], 0),
        ],
        [
            l("The 8:15 train to London is cancelled. Please take the 9:00 train from platform 2.", "What should passengers do?", ["Wait for the 8:15 train", "Take a later train", "Take a bus"], 1),
            l("I loved the film, but my husband fell asleep after twenty minutes.", "What did her husband probably think of the film?", ["It was great", "It was sad", "It was boring"], 2),
            l("You can return clothes within thirty days if you have the receipt.", "What do you need to return clothes?", ["The receipt", "The bag", "Thirty dollars"], 0),
            l("Tom was hungry, but there was nothing in the fridge, so he ordered a pizza.", "Why did Tom order a pizza?", ["His friends came", "There was no food at home", "It was cheap"], 1),
            l("Sam is taller than Ana, and Leo is the tallest of the three.", "Who is the shortest?", ["Sam", "Leo", "Ana"], 2),
        ],
        [
            l("We regret to tell you that the concert has been put off until May. Your tickets will still be valid.", "What should people with tickets do?", ["Use them in May", "Buy new ones", "Ask for their money back"], 0),
            l("Although Nina had never cooked for so many people, there was nothing left on the plates.", "What do we understand?", ["She cooked too much", "People liked the food", "Nobody came"], 1),
            l("I would have more energy if I didn't stay up so late.", "What does the writer do?", ["Gets up very early", "Sleeps very well", "Goes to bed late"], 2),
            l("Staff must not leave the building unless the manager has given permission.", "When can staff leave?", ["When the manager says yes", "Whenever they want", "Never"], 0),
            l("It took me a while to get used to driving on the left, but now I don't even think about it.", "How is driving on the left for the writer now?", ["Impossible", "Easy", "Frightening"], 1),
        ],
        [
            l("Far from solving the traffic problem, the new road has merely moved it somewhere else.", "What does the text say about the road?", ["It solved the problem", "It was never built", "It did not solve the problem"], 2),
            l("The author makes a strong case, yet she overlooks those who cannot afford the technology.", "What is the criticism?", ["She forgets poorer people", "Her argument is badly written", "She dislikes technology"], 0),
            l("Hardly anyone turned up, which is a shame given how much effort had gone into the event.", "What happened at the event?", ["It was full of people", "Very few people came", "It was cancelled"], 1),
            l("Applicants are expected to hold a degree, though relevant experience may be accepted instead.", "What about someone without a degree?", ["They cannot apply", "They must study first", "They may apply if they have experience"], 2),
            l("The company claims the product is safe, but it has yet to publish its tests.", "What do we know about the tests?", ["They have not been published", "They show it is safe", "They were never done"], 0),
        ],
        [
            l("The minister's apology, such as it was, did little to placate the victims.", "How was the apology?", ["Sincere and well received", "Weak and not very effective", "It never happened"], 1),
            l("Were it not for its translators, much of this literature would have sunk without trace.", "What did the translators do?", ["They lost many books", "They criticized the books", "They saved many works from being forgotten"], 2),
            l("His modesty is so carefully displayed that one begins to suspect it.", "What does the writer think?", ["He may not be modest at all", "He is truly modest", "He is too shy"], 0),
            l("The reforms were introduced piecemeal, leaving officials to reconcile rules that flatly contradicted one another.", "What was the problem?", ["Everything changed at once", "The rules did not fit together", "Officials refused to work"], 1),
            l("That the theory is elegant is beyond dispute; whether it is true is another matter entirely.", "What is the writer's view of the theory?", ["It is certainly true", "It is badly expressed", "It may not be true"], 2),
        ],
    ],
    // --- Escribir ---
    [
        [
            h("My name ___ Carlos. (be)", &["is"]),
            h("She ___ in a bank. (work)", &["works"]),
            h("I have two ___. (child)", &["children"]),
            h("___ you like coffee? Yes, I do.", &["Do"]),
            h("They ___ not from Spain. They are from Peru. (be)", &["are"]),
        ],
        [
            h("Yesterday I ___ to the beach. (go)", &["went"]),
            h("This car is ___ than my old one. (cheap)", &["cheaper"]),
            h("Where ___ you live when you were a child?", &["did"]),
            h("Look! It ___ now. (rain)", &["is raining", "'s raining"]),
            h("We are going ___ a new house next year. (buy)", &["to buy"]),
        ],
        [
            h("I have lived here ___ 2015.", &["since"]),
            h("If I had more money, I ___ a bigger house. (buy)", &["would buy", "could buy", "might buy"]),
            h("This bridge ___ in 1950. (build)", &["was built"]),
            h("I enjoy ___ with new people. (work)", &["working"]),
            h("She has never ___ sushi before. (eat)", &["eaten"]),
        ],
        [
            h("If you had told me yesterday, I ___ you. (help)", &["would have helped", "could have helped", "might have helped"]),
            h("___ the rain, we went out and had a great time. (una sola palabra)", &["Despite", "Notwithstanding"]),
            h("He asked me where I ___. (live)", &["lived", "was living", "live"]),
            h("You should ___ me before you left. (tell)", &["have told"]),
            h("I am not used to ___ up so early. (get)", &["getting"]),
        ],
        [
            h("Not only ___ late, but he also forgot the documents. (he / arrive)", &["did he arrive", "had he arrived"]),
            h("Had I ___ about the risk, I would have said no. (know)", &["known"]),
            h("It is high time we ___ a decision. (make)", &["made"]),
            h("I would rather you ___ anyone about this. (not tell)", &["didn't tell"]),
            h("The plan was rejected on the ___ that it was too expensive. (una sola palabra)", &["grounds", "basis", "ground"]),
        ],
    ],
    // --- Hablar: cada nivel, frases más largas y con su gramática ---
    [
        [
            r(&[(0, "I live in a small house.")]),
            r(&[(0, "My brother works in a bank.")]),
            r(&[(0, "Do you like black coffee?")]),
            r(&[(0, "She has two young children.")]),
            r(&[(0, "We eat lunch at home.")]),
        ],
        [
            r(&[(0, "I went to the market with my sister yesterday.")]),
            r(&[(0, "Can you tell me where the train station is?")]),
            r(&[(0, "My new phone is much better than the old one.")]),
            r(&[(0, "We are going to visit our parents next weekend.")]),
            r(&[(0, "You have to finish this work before Friday.")]),
        ],
        [
            r(&[(0, "I have been working for this company since I finished school.")]),
            r(&[(0, "If I had more free time, I would learn to play the guitar.")]),
            r(&[(0, "The woman who called you this morning wants to change the meeting.")]),
            r(&[(0, "While we were having dinner, somebody knocked on the door twice.")]),
            r(&[(0, "They told us that the road was closed because of the snow.")]),
        ],
        [
            r(&[(0, "If they had listened to our advice, they would have avoided most of these problems.")]),
            r(&[(0, "Although the project was expensive, nobody in the company regretted spending the money on it.")]),
            r(&[(0, "I would rather work with a small team that I trust than manage a large department.")]),
            r(&[(0, "By the time we got to the airport, the last flight had already taken off without us.")]),
            r(&[(0, "The report should have been checked by somebody else before it was sent to the client.")]),
        ],
        [
            r(&[(0, "What worries me is not the cost itself, but the fact that nobody seems willing to take responsibility for it.")]),
            r(&[(0, "Had we known how complicated the process would become, we would never have agreed to such a tight deadline.")]),
            r(&[(0, "However convincing the figures may look, they tell us very little about what customers will actually want next year.")]),
            r(&[(0, "Not only did the new manager win the team over, but she also turned the whole department around within months.")]),
            r(&[(0, "There is little point in hiring talented people if you are then going to ignore every suggestion they make.")]),
        ],
    ],
];

#[cfg(test)]
mod pruebas {
    use super::*;

    fn hacer(respuestas: &[bool]) -> (usize, Option<usize>) {
        let mut e = Examen::nuevo(Habilidad::Leer);
        for (n, bien) in respuestas.iter().enumerate() {
            if let Some(r) = e.responder(*bien) { return (n + 1, Some(r)); }
        }
        (respuestas.len(), None)
    }

    #[test]
    fn sube_y_para() {
        assert_eq!(hacer(&[false, false]), (2, Some(0)));
        // Un fallo por nivel no impide pasar.
        assert_eq!(hacer(&[true, false, true, true, true, true, false, false]), (8, Some(1)));
        assert_eq!(hacer(&[true; 25]), (20, Some(5)));
        assert_eq!(hacer(&[false, true, true, true, true].repeat(5)), (25, Some(5)));
    }

    #[test]
    fn bien_formados() {
        let mut posiciones = [0; 3];
        for hab in HABILIDADES {
            for i in ITEMS[hab as usize].iter().flatten() {
                assert!(match i {
                    Item::Oir(..) => hab == Habilidad::Escuchar,
                    Item::Leer(..) => hab == Habilidad::Leer,
                    Item::Hueco(f, a) => hab == Habilidad::Escribir && f.matches("___").count() == 1 && i.bien(a[0]),
                    Item::Repetir(l) => hab == Habilidad::Hablar && l.len() == 1 && i.bien(l[0].1),
                });
                if let Some(p) = i.eleccion() { posiciones[p.correcta] += 1; }
            }
        }
        assert!(posiciones.iter().all(|n| (14..=20).contains(n)), "{posiciones:?}");
    }

    #[test]
    fn puntua() {
        let items = &ITEMS[Habilidad::Escribir as usize];
        assert!(items[1][0].bien("went") && items[1][0].bien("Yesterday I went to the beach") && !items[1][0].bien("goed"));
        assert!(items[4][3].bien("did not tell") && !items[4][3].bien("don't tell"));
        assert!(items[1][3].bien("It's raining") || items[1][3].bien("is raining"));
        let frase = &ITEMS[Habilidad::Hablar as usize][1][0];
        assert!(frase.bien("I went to the market with my sister") && !frase.bien("I go to market with sister yesterday"));
        assert!(!frase.bien(""));
    }

    /// Kokoro dice cada frase de hablar y Parakeet la escucha: cargo test --release -- --ignored
    #[test]
    #[ignore]
    fn repetir_se_puede_acertar() {
        let m = std::path::PathBuf::from(std::env::var("HOME").unwrap()).join(".local/share/ingles/modelos");
        let (k, oido) = (crate::voz::Kokoro::cargar(&m).unwrap(), crate::voz::Oido::cargar(&m).unwrap());
        let mut mal = Vec::new();
        for i in ITEMS[Habilidad::Hablar as usize].iter().flatten() {
            let Item::Repetir(l) = i else { unreachable!() };
            let (audio, hz, faltan) = k.sintetizar(l[0].1, 3);
            let oida = oido.transcribir(&audio, hz).unwrap().texto;
            if !faltan.is_empty() || !i.bien(&oida) { mal.push(format!("{} -> {oida} {faltan:?}", l[0].1)); }
        }
        assert!(mal.is_empty(), "{mal:#?}");
    }

    #[test]
    #[ignore]
    fn kokoro_conoce_los_dialogos() {
        let m = std::path::PathBuf::from(std::env::var("HOME").unwrap()).join(".local/share/ingles/modelos/kokoro-multi-lang-v1_0/lexicon-us-en.txt");
        let (a, b) = (std::fs::read_to_string(m).unwrap(), include_str!("../datos/lexico-extra.txt"));
        let l = crate::texto::Lexico::nuevo([&*a, b]);
        let faltan: Vec<_> = ITEMS[0].iter().flatten().flat_map(|i| i.audio().unwrap()).flat_map(|x| l.preparar(x.1).1).collect();
        assert!(faltan.is_empty(), "{faltan:?}");
    }
}
