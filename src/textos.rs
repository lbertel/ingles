//! Contenido para escuchar, leer y escribir, por nivel.

pub struct Pregunta {
    pub texto: &'static str,
    pub opciones: [&'static str; 3],
    pub correcta: usize,
}

pub struct Texto {
    /// Se guarda en la base de datos: no cambiarla. Empieza por «oir-» o «leer-».
    pub clave: &'static str,
    /// Posición en `NIVELES`.
    pub nivel: usize,
    pub titulo: &'static str,
    /// Quién habla (0 o 1, para darle una voz) y qué dice. Al leer, cada línea es un párrafo.
    pub lineas: &'static [(usize, &'static str)],
    pub preguntas: [Pregunta; 3],
    /// Palabras difíciles, en inglés y español.
    pub vocabulario: &'static [(&'static str, &'static str)],
    /// Solo al escuchar: una frase del texto para escribirla de oído.
    pub dictado: Option<&'static str>,
}

pub struct Tarea {
    /// Empieza por «escribir-».
    pub clave: &'static str,
    pub nivel: usize,
    pub titulo: &'static str,
    pub encargo: &'static str,
    /// Mínimo y máximo de palabras, orientativo.
    pub palabras: (usize, usize),
    /// Comienzos o expresiones que ayudan.
    pub ayudas: &'static [&'static str],
}

const fn p(texto: &'static str, opciones: [&'static str; 3], correcta: usize) -> Pregunta {
    Pregunta { texto, opciones, correcta }
}

pub static ESCUCHAR: [Texto; 17] = [
    Texto {
        clave: "oir-a1-cafe", nivel: 0, titulo: "En la cafetería",
        lineas: &[
            (0, "Hello! What would you like?"),
            (1, "Hi. I would like a tea, please."),
            (0, "Big or small?"),
            (1, "Small, please. And a cookie."),
            (0, "That is five dollars."),
            (1, "Here you are. Thank you!"),
        ],
        preguntas: [
            p("What does the man want to drink?", ["Coffee", "Tea", "Water"], 1),
            p("What size does he want?", ["Small", "Big", "He does not say"], 0),
            p("How much is it?", ["Three dollars", "Four dollars", "Five dollars"], 2),
        ],
        vocabulario: &[("cookie", "galleta"), ("here you are", "aquí tiene")],
        dictado: Some("I would like a tea, please."),
    },
    Texto {
        clave: "oir-a1-familia", nivel: 0, titulo: "Una foto de familia",
        lineas: &[
            (0, "Is this your family?"),
            (1, "Yes. This is my wife, Anna, and these are my two sons."),
            (0, "How old are they?"),
            (1, "David is ten and Mark is seven."),
            (0, "And who is this woman?"),
            (1, "She is my mother. She lives with us."),
        ],
        preguntas: [
            p("How many sons does the man have?", ["Two", "Three", "Seven"], 0),
            p("How old is David?", ["Seven", "Two", "Ten"], 2),
            p("Who lives with the family?", ["His brother", "His mother", "His friend"], 1),
        ],
        vocabulario: &[("wife", "esposa"), ("son", "hijo")],
        dictado: Some("She lives with us."),
    },
    Texto {
        clave: "oir-a1-reunion", nivel: 0, titulo: "¿A qué hora es la reunión?",
        lineas: &[
            (0, "Good morning, Tom. When is the meeting?"),
            (1, "It is on Tuesday at ten o'clock."),
            (0, "Is it in the big room?"),
            (1, "No, it is in room four."),
            (0, "Do I need my computer?"),
            (1, "Yes, you do. See you on Tuesday!"),
        ],
        preguntas: [
            p("What day is the meeting?", ["Monday", "Thursday", "Tuesday"], 2),
            p("Where is the meeting?", ["In room four", "In the big room", "In room ten"], 0),
            p("What does the woman need?", ["A book", "Her computer", "A pen"], 1),
        ],
        vocabulario: &[("meeting", "reunión"), ("room", "sala, habitación")],
        dictado: Some("It is on Tuesday at ten o'clock."),
    },
    Texto {
        clave: "oir-a2-fin", nivel: 1, titulo: "El fin de semana",
        lineas: &[
            (0, "How was your weekend, John?"),
            (1, "It was great. I went to the beach with my family."),
            (0, "Nice! Was it hot?"),
            (1, "On Saturday it was, but on Sunday it rained, so we came back early."),
            (0, "What a pity. I stayed at home and cleaned the house."),
            (1, "Next time you should come with us!"),
        ],
        preguntas: [
            p("Where did John go?", ["To the beach", "To the mountains", "To a party"], 0),
            p("Why did they come back early?", ["They were tired", "It rained", "The car had a problem"], 1),
            p("What did the woman do?", ["She worked", "She went shopping", "She cleaned her house"], 2),
        ],
        vocabulario: &[("to come back", "volver"), ("what a pity", "qué lástima")],
        dictado: Some("I went to the beach with my family."),
    },
    Texto {
        clave: "oir-a2-telefono", nivel: 1, titulo: "Una llamada de trabajo",
        lineas: &[
            (0, "Good afternoon, this is Laura from the bank. Can I speak to Mr. Brown?"),
            (1, "I am sorry, he is not in the office today. Can I take a message?"),
            (0, "Yes, please. I need the documents before Friday."),
            (1, "Of course. Can you give me your phone number?"),
            (0, "He has it. Please tell him to call me tomorrow morning."),
            (1, "No problem. I will tell him."),
        ],
        preguntas: [
            p("Where does Laura work?", ["In a school", "In a hotel", "In a bank"], 2),
            p("What does Laura need?", ["Some documents", "Some money", "A new phone"], 0),
            p("When should Mr. Brown call her?", ["On Friday", "Tomorrow morning", "This afternoon"], 1),
        ],
        vocabulario: &[("to take a message", "tomar un recado"), ("before", "antes de")],
        dictado: Some("Please tell him to call me tomorrow morning."),
    },
    Texto {
        clave: "oir-a2-servidor", nivel: 1, titulo: "El sitio web no funciona",
        lineas: &[
            (0, "Hi Peter. The website is not working. Do you know why?"),
            (1, "Yes, the server stopped last night. I am fixing it now."),
            (0, "How long will it take?"),
            (1, "About one hour. I have to check the database first."),
            (0, "Okay. I will write to the customers."),
            (1, "Thanks. I will call you when it is ready."),
        ],
        preguntas: [
            p("When did the server stop?", ["This morning", "Last night", "One hour ago"], 1),
            p("What does Peter have to check first?", ["The database", "The email", "The phone"], 0),
            p("What will the woman do?", ["Call the boss", "Fix the server", "Write to the customers"], 2),
        ],
        vocabulario: &[("to fix", "arreglar"), ("to take (time)", "tardar"), ("customer", "cliente")],
        dictado: Some("I will call you when it is ready."),
    },
    Texto {
        clave: "oir-b1-entrevista", nivel: 2, titulo: "Un momento de una entrevista",
        lineas: &[
            (0, "Can you tell me about a time when something went wrong at work?"),
            (1, "Sure. Last year we launched a new version of our app, and it crashed on the first day."),
            (0, "What did you do?"),
            (1, "I suggested going back to the old version while we looked for the mistake. It took us two days to find it."),
            (0, "And what did you learn from that?"),
            (1, "That we should test with real users before a launch. Since then, we have never had the same problem."),
        ],
        preguntas: [
            p("What happened on the first day?", ["The app crashed", "The team was late", "Nobody used the app"], 0),
            p("What did he suggest?", ["Hiring more people", "Waiting two days", "Going back to the old version"], 2),
            p("What do they do now before a launch?", ["They ask the boss", "They test with real users", "They write a report"], 1),
        ],
        vocabulario: &[("to launch", "lanzar"), ("to crash", "fallar, colgarse"), ("to suggest", "sugerir")],
        dictado: Some("It took us two days to find it."),
    },
    Texto {
        clave: "oir-b1-mudanza", nivel: 2, titulo: "Cambiar de ciudad",
        lineas: &[
            (0, "I heard you are thinking about moving to another city."),
            (1, "Yes, I have been offered a job in Chicago, but I haven't decided yet."),
            (0, "What is stopping you?"),
            (1, "The salary is better, but rent is much more expensive there. And my parents are getting older."),
            (0, "Have you asked if you could work from home some days?"),
            (1, "That is a good idea, actually. If they agree, I will probably say yes."),
        ],
        preguntas: [
            p("What has the man been offered?", ["A house", "A job", "A trip"], 1),
            p("What is more expensive in Chicago?", ["Food", "Transport", "Rent"], 2),
            p("When will he probably say yes?", ["If he can work from home some days", "If his parents move too", "If they pay his rent"], 0),
        ],
        vocabulario: &[("to move", "mudarse"), ("rent", "alquiler"), ("salary", "salario")],
        dictado: Some("I haven't decided yet."),
    },
    Texto {
        clave: "oir-b2-reuniones", nivel: 3, titulo: "¿Demasiadas reuniones?",
        lineas: &[
            (0, "I have been looking at our calendar, and we spend almost a third of the week in meetings."),
            (1, "I know it sounds like a lot, but without them people would end up working on the same thing twice."),
            (0, "Fair enough, but most updates could be written down. We could keep one weekly meeting for decisions."),
            (1, "My concern is that nobody reads long messages. We tried that two years ago and it fell apart."),
            (0, "What if we try it for a month and measure how it goes?"),
            (1, "All right, as long as we can go back if it doesn't work out."),
        ],
        preguntas: [
            p("What does the woman want to change?", ["The number of meetings", "The working hours", "The team members"], 0),
            p("Why is the man worried?", ["It is too expensive", "The boss will say no", "People do not read long messages"], 2),
            p("What do they agree to do?", ["Cancel every meeting", "Try it for a month", "Ask the rest of the team"], 1),
        ],
        vocabulario: &[("to end up", "acabar"), ("to fall apart", "venirse abajo"), ("as long as", "siempre que")],
        dictado: Some("My concern is that nobody reads long messages."),
    },
    Texto {
        clave: "oir-b2-cliente", nivel: 3, titulo: "Un cliente molesto",
        lineas: &[
            (1, "I was told the update would be ready last week, and we are still waiting."),
            (0, "You are right, and I apologize. We ran into a security issue that we couldn't ignore."),
            (1, "I understand that, but somebody should have let us know."),
            (0, "Absolutely. From now on, you will get a short report every Friday, even if there is no news."),
            (1, "That would help. And when can we expect the update?"),
            (0, "By Wednesday at the latest. If anything changes, I will call you myself."),
        ],
        preguntas: [
            p("Why was the update late?", ["Someone was ill", "There was a security issue", "The client changed the plan"], 1),
            p("What is the client's main complaint?", ["The price is too high", "The update is slow", "Nobody told them about the delay"], 2),
            p("What will the client get every Friday?", ["A short report", "A phone call", "A new version"], 0),
        ],
        vocabulario: &[("to run into", "toparse con"), ("to let someone know", "avisar a alguien"), ("at the latest", "a más tardar")],
        dictado: Some("Somebody should have let us know."),
    },
    Texto {
        clave: "oir-c1-automatizar", nivel: 4, titulo: "Automatizar o no",
        lineas: &[
            (0, "Everyone assumes that automating the process will save us money, but I am not convinced the figures hold up."),
            (1, "They do if you look beyond the first year. The upfront cost is steep, granted, but it pays for itself."),
            (0, "Only if nothing changes in the meantime, and in this business something always does."),
            (1, "That is precisely why we should start small. Had we done so with the last project, we would have spotted the flaws much sooner."),
            (0, "I will give you that. Still, I would rather not commit until we have heard from the people who actually do the work."),
            (1, "Then let us bring them in from the outset, rather than asking for their blessing at the end."),
        ],
        preguntas: [
            p("What does the woman doubt?", ["The quality of the team", "The financial figures", "The need for a new office"], 1),
            p("What does the man say about the last project?", ["Starting small would have revealed the problems earlier", "It was a complete success", "It cost less than expected"], 0),
            p("What do they agree on in the end?", ["Cancelling the plan", "Waiting for another year", "Involving the workers from the beginning"], 2),
        ],
        vocabulario: &[("to hold up", "sostenerse"), ("steep", "elevado"), ("flaw", "defecto"), ("from the outset", "desde el principio")],
        dictado: Some("The upfront cost is steep, granted, but it pays for itself."),
    },
    Texto {
        clave: "oir-c1-liderar", nivel: 4, titulo: "Qué hace bueno a un jefe",
        lineas: &[
            (1, "You have argued that good managers should be almost invisible. Isn't that a convenient excuse for doing nothing?"),
            (0, "Not at all. Clearing obstacles out of the way takes far more effort than giving orders. It just doesn't draw attention."),
            (1, "But surely there are moments when someone has to take charge."),
            (0, "Of course. In a crisis, nobody wants a debate. The trouble starts when a leader treats every single day as a crisis."),
            (1, "So how would you tell whether a manager is doing a good job?"),
            (0, "Look at what happens when they go on vacation. If everything grinds to a halt, they have built dependence, not a team."),
        ],
        preguntas: [
            p("According to the woman, what do good managers mainly do?", ["Give clear orders", "Attract attention to the team", "Remove obstacles"], 2),
            p("When is it right to take charge?", ["In a crisis", "Every day", "Never"], 0),
            p("What shows that a manager has failed?", ["The team argues a lot", "Work stops when the manager is away", "People take long vacations"], 1),
        ],
        vocabulario: &[("to take charge", "tomar el mando"), ("to grind to a halt", "paralizarse"), ("dependence", "dependencia")],
        dictado: Some("The trouble starts when a leader treats every single day as a crisis."),
    },
    Texto {
        clave: "oir-a1-telefono", nivel: 0, titulo: "Dame tu número",
        lineas: &[
            (0, "Hi, Mark. What is your phone number?"),
            (1, "It is five, five, five, three, two, one."),
            (0, "Thank you. Can I call you in the morning?"),
            (1, "No, I work in the morning. Call me at six in the evening."),
            (0, "Okay. Do you have email?"),
            (1, "Yes, but I like the phone."),
        ],
        preguntas: [
            p("What does the woman ask for first?", ["His address", "His name", "His phone number"], 2),
            p("When can she call him?", ["In the evening", "In the morning", "At night"], 0),
            p("Why can't he talk in the morning?", ["He sleeps", "He works", "He has no phone"], 1),
        ],
        vocabulario: &[("phone number", "número de teléfono"), ("evening", "tarde, desde las seis")],
        dictado: Some("I work in the morning."),
    },
    Texto {
        clave: "oir-a2-medico", nivel: 1, titulo: "En el médico",
        lineas: &[
            (0, "Good morning. What is the problem?"),
            (1, "I have a headache and I feel tired all the time."),
            (0, "When did it start?"),
            (1, "About two weeks ago, when I changed my job."),
            (0, "How many hours do you sleep?"),
            (1, "Only five. I work on the computer until midnight."),
            (0, "You should turn it off earlier and drink more water. Come back in ten days."),
        ],
        preguntas: [
            p("When did the problem start?", ["Two weeks ago", "Ten days ago", "Five hours ago"], 0),
            p("What does the man do until midnight?", ["He watches movies", "He works on the computer", "He reads"], 1),
            p("What does the doctor say?", ["Take a pill", "Change your job", "Turn off the computer earlier"], 2),
        ],
        vocabulario: &[("headache", "dolor de cabeza"), ("tired", "cansado"), ("midnight", "medianoche")],
        dictado: Some("I feel tired all the time."),
    },
    Texto {
        clave: "oir-b1-queja", nivel: 2, titulo: "Devolver una compra",
        lineas: &[
            (1, "Hello. I bought these headphones last week, and they have already stopped working."),
            (0, "I am sorry to hear that. Have you tried charging them with a different cable?"),
            (1, "Yes, I tried two, but nothing changed. I would like my money back."),
            (0, "Without the receipt I can only offer you a new pair. Do you have it with you?"),
            (1, "I left it at home. If I bring it tomorrow, can you return the money?"),
            (0, "Of course. You have thirty days, so there is no need to hurry."),
        ],
        preguntas: [
            p("What is wrong with the headphones?", ["They are the wrong color", "They don't work", "They are too big"], 1),
            p("What does the man want?", ["His money back", "A new cable", "A new pair"], 0),
            p("What does he need to bring?", ["The box", "His passport", "The receipt"], 2),
        ],
        vocabulario: &[("headphones", "auriculares"), ("receipt", "recibo, tique"), ("to charge", "cargar")],
        dictado: Some("I would like my money back."),
    },
    Texto {
        clave: "oir-b2-carrera", nivel: 3, titulo: "¿Ascender o no?",
        lineas: &[
            (0, "I heard you turned down the promotion. I must admit I was surprised."),
            (1, "So was my manager. But I would have spent my days in meetings instead of doing what I am good at."),
            (0, "Don't you worry that you will regret it, though? These chances don't come up often."),
            (1, "I thought about that a lot. In the end, I asked whether I could lead a project without managing people."),
            (0, "And they went for it?"),
            (1, "They did, on the condition that I train two junior colleagues. It turned out better than I expected."),
        ],
        preguntas: [
            p("Why did the man say no to the promotion?", ["The salary was too low", "He would have had to move", "He would have spent his time in meetings"], 2),
            p("What did he ask for instead?", ["To lead a project", "To work fewer hours", "To change departments"], 0),
            p("What was the company's condition?", ["Staying for two years", "Training two colleagues", "Working on weekends"], 1),
        ],
        vocabulario: &[("to turn down", "rechazar"), ("promotion", "ascenso"), ("to regret", "arrepentirse")],
        dictado: Some("It turned out better than I expected."),
    },
    Texto {
        clave: "oir-c1-remoto", nivel: 4, titulo: "Lo que se pierde a distancia",
        lineas: &[
            (0, "Output has not dropped since everyone went remote, so I fail to see what the fuss is about."),
            (1, "Output is the easy part to measure. What has quietly vanished is the way juniors used to pick things up by overhearing us."),
            (0, "Isn't that a rather romantic view of the office? Most of what I overheard was gossip."),
            (1, "Perhaps, but the few useful bits were the ones nobody would have thought to write down."),
            (0, "Then the answer is to teach on purpose, not to drag everybody back and hope for the best."),
            (1, "I could live with that, provided someone is actually given the time to do it."),
        ],
        preguntas: [
            p("What does the man say has been lost?", ["The speed of the work", "The informal learning of younger workers", "The trust between managers"], 1),
            p("What does the woman think of returning to the office?", ["It is not the right solution", "It is urgent", "It would raise output"], 0),
            p("Under what condition does the man agree?", ["If salaries go up", "If everybody returns", "If someone gets time to teach"], 2),
        ],
        vocabulario: &[("fuss", "alboroto"), ("to overhear", "oír por casualidad"), ("gossip", "cotilleo"), ("provided", "siempre que")],
        dictado: Some("I could live with that, provided someone is actually given the time to do it."),
    },
];

pub static LEER: [Texto; 17] = [
    Texto {
        clave: "leer-a1-kate", nivel: 0, titulo: "Un día de Kate",
        lineas: &[
            (0, "Kate is a nurse. She works in a big hospital in Boston. She gets up at five o'clock and drinks coffee."),
            (0, "She goes to work by bus. She starts at seven and finishes at three. In the afternoon she walks with her dog."),
            (0, "Kate does not work on Sunday. On Sunday she has lunch with her parents."),
        ],
        preguntas: [
            p("What is Kate's job?", ["Teacher", "Nurse", "Driver"], 1),
            p("How does she go to work?", ["By bus", "By car", "On foot"], 0),
            p("What does she do on Sunday?", ["She works", "She sleeps all day", "She has lunch with her parents"], 2),
        ],
        vocabulario: &[("nurse", "enfermera"), ("to get up", "levantarse"), ("lunch", "almuerzo")],
        dictado: None,
    },
    Texto {
        clave: "leer-a1-mensaje", nivel: 0, titulo: "Un mensaje de un compañero",
        lineas: &[
            (0, "Hi Maria! Welcome to the team. My name is Peter and my desk is next to the window."),
            (0, "The office opens at eight. There is free coffee in the kitchen. The bathroom is on the left."),
            (0, "We eat together at twelve thirty. Do you want to come? See you tomorrow!"),
        ],
        preguntas: [
            p("Where is Peter's desk?", ["Next to the door", "In the kitchen", "Next to the window"], 2),
            p("What is free in the office?", ["The coffee", "The lunch", "The bus"], 0),
            p("What time do they eat?", ["At eight", "At twelve thirty", "At two"], 1),
        ],
        vocabulario: &[("desk", "escritorio"), ("next to", "al lado de"), ("left", "izquierda")],
        dictado: None,
    },
    Texto {
        clave: "leer-a1-casa", nivel: 0, titulo: "Se alquila apartamento",
        lineas: &[
            (0, "Apartment for rent. It has two bedrooms, one bathroom and a small kitchen. It is on the third floor."),
            (0, "There is a supermarket near the building and a park across the street. The train station is ten minutes away."),
            (0, "The price is nine hundred dollars a month. No pets, please. Call Anna in the evening."),
        ],
        preguntas: [
            p("How many bedrooms are there?", ["Two", "One", "Three"], 0),
            p("What is across the street?", ["A supermarket", "A park", "A train station"], 1),
            p("Can you have a dog there?", ["Yes", "Only a small dog", "No"], 2),
        ],
        vocabulario: &[("rent", "alquiler"), ("floor", "piso, planta"), ("pet", "mascota"), ("across the street", "al otro lado de la calle")],
        dictado: None,
    },
    Texto {
        clave: "leer-a2-trabajo", nivel: 1, titulo: "El primer trabajo de David",
        lineas: &[
            (0, "When David was twenty, he got his first job in a small computer shop. He didn't know much, but he liked learning."),
            (0, "At first he only cleaned the shop and answered the phone. After three months, his boss taught him how to repair computers."),
            (0, "Now David is thirty and has his own company. He still remembers his first boss and calls him every Christmas."),
        ],
        preguntas: [
            p("What did David do at first?", ["He repaired computers", "He sold phones", "He cleaned and answered the phone"], 2),
            p("Who taught him to repair computers?", ["His boss", "His father", "A teacher"], 0),
            p("What does he have now?", ["Two shops", "His own company", "A new boss"], 1),
        ],
        vocabulario: &[("shop", "tienda"), ("to teach, taught", "enseñar, enseñó"), ("own", "propio")],
        dictado: None,
    },
    Texto {
        clave: "leer-a2-correo", nivel: 1, titulo: "Un correo de una empresa",
        lineas: &[
            (0, "Dear Mr. Garcia, thank you for your interest in our company. We read your application and we would like to meet you."),
            (0, "The interview will be next Wednesday at eleven. It will take about forty minutes. Please bring your passport and two photos."),
            (0, "If you can't come that day, please write to us before Monday. We look forward to meeting you. Sarah Miller."),
        ],
        preguntas: [
            p("Why is Sarah writing?", ["To invite him to an interview", "To give him the job", "To sell him something"], 0),
            p("What should he bring?", ["His computer", "His passport and two photos", "A letter from his boss"], 1),
            p("What should he do if he can't come?", ["Call on Wednesday", "Nothing", "Write before Monday"], 2),
        ],
        vocabulario: &[("application", "solicitud"), ("to bring", "traer"), ("to look forward to", "esperar con ganas")],
        dictado: None,
    },
    Texto {
        clave: "leer-a2-casa", nivel: 1, titulo: "Trabajar desde casa",
        lineas: &[
            (0, "More people work from home now than ten years ago. Many of them say they are happier because they don't have to travel every day."),
            (0, "But it is not always easy. Some people feel alone, and others work more hours than before."),
            (0, "Experts say you should have a fixed place to work, take short breaks and turn off your computer at the same time every day."),
        ],
        preguntas: [
            p("Why are many people happier?", ["They earn more money", "They don't have to travel every day", "They work with friends"], 1),
            p("What problem do some people have?", ["They feel alone", "They sleep too much", "They lose their job"], 0),
            p("What do experts say?", ["Work in bed", "Never take breaks", "Turn off the computer at the same time every day"], 2),
        ],
        vocabulario: &[("alone", "solo"), ("break", "descanso"), ("to turn off", "apagar")],
        dictado: None,
    },
    Texto {
        clave: "leer-b1-habito", nivel: 2, titulo: "Cómo crear un hábito",
        lineas: &[
            (0, "Most people fail to build new habits because they start too big. They decide to run every morning, and after a week they give up."),
            (0, "A better idea is to begin with something so small that it feels almost silly, such as putting on your running shoes. Once you have done it, you will often keep going."),
            (0, "It also helps to connect the new habit to something you already do. If you always make coffee at seven, study five words while the water is getting hot."),
        ],
        preguntas: [
            p("Why do most people fail?", ["They have no time", "They need a teacher", "They start too big"], 2),
            p("What does the writer recommend?", ["Beginning with something very small", "Running every morning", "Buying good shoes"], 0),
            p("Why does the writer mention coffee?", ["Because it gives you energy", "As an example of something you already do", "Because it is a bad habit"], 1),
        ],
        vocabulario: &[("to give up", "rendirse"), ("silly", "tonto"), ("to keep going", "seguir")],
        dictado: None,
    },
    Texto {
        clave: "leer-b1-error", nivel: 2, titulo: "El error que salvó un producto",
        lineas: &[
            (0, "A scientist was trying to make a very strong glue, but the one he created was so weak that it came off easily. Nobody in the company was interested in it."),
            (0, "Years later, a colleague who sang in a choir was tired of losing the pages in his book. He remembered the weak glue and put some on small pieces of paper."),
            (0, "The paper stayed in place and could be removed without damage. That failure became one of the most popular office products in the world."),
        ],
        preguntas: [
            p("What was wrong with the glue?", ["It was too weak", "It was too expensive", "It smelled bad"], 0),
            p("What problem did the colleague have?", ["He could not sing", "He lost the pages in his book", "He had no paper"], 1),
            p("What is the main idea?", ["Scientists work alone", "Paper is better than glue", "A failure can become a success"], 2),
        ],
        vocabulario: &[("glue", "pegamento"), ("choir", "coro"), ("weak", "débil"), ("to remove", "quitar")],
        dictado: None,
    },
    Texto {
        clave: "leer-b2-atencion", nivel: 3, titulo: "El precio de las interrupciones",
        lineas: &[
            (0, "We tend to think of an interruption as something that costs only the time it takes. In practice, the real cost comes afterwards, when we try to remember where we were."),
            (0, "This is particularly true of work that requires holding several ideas in mind at once, such as writing or programming. A quick question can undo half an hour of concentration."),
            (0, "Some companies have responded by setting aside quiet hours. The results are mixed: although people get more done, those who depend on quick answers may feel ignored."),
        ],
        preguntas: [
            p("According to the text, what is the real cost of an interruption?", ["The time the conversation takes", "The effort of getting back to where we were", "The money the company loses"], 1),
            p("What kind of work suffers most?", ["Work that needs several ideas in mind", "Physical work", "Work done in teams"], 0),
            p("What is a disadvantage of quiet hours?", ["People work less", "They are expensive", "Some people may feel ignored"], 2),
        ],
        vocabulario: &[("to tend to", "soler"), ("to undo", "deshacer"), ("to set aside", "reservar")],
        dictado: None,
    },
    Texto {
        clave: "leer-b2-experiencia", nivel: 3, titulo: "¿Experiencia o potencial?",
        lineas: &[
            (0, "Job advertisements often ask for five years of experience, even for positions that could be learned in six months. This keeps out talented candidates and makes vacancies harder to fill."),
            (0, "Employers argue that experience reduces risk. However, years on a résumé say little about how well someone solves problems. A person may simply have repeated the same year five times."),
            (0, "A growing number of firms are replacing this requirement with short practical tests. While not perfect, they show what candidates can actually do."),
        ],
        preguntas: [
            p("What is the writer's opinion of asking for five years of experience?", ["It is always necessary", "It is a legal requirement", "It often keeps out good candidates"], 2),
            p("What does \"repeated the same year five times\" suggest?", ["The person learned little new", "The person changed jobs often", "The person studied for five years"], 0),
            p("What are some firms doing instead?", ["Hiring only friends", "Using practical tests", "Paying lower salaries"], 1),
        ],
        vocabulario: &[("vacancy", "puesto vacante"), ("requirement", "requisito"), ("actually", "en realidad (no «actualmente»)")],
        dictado: None,
    },
    Texto {
        clave: "leer-c1-datos", nivel: 4, titulo: "Lo que los datos no dicen",
        lineas: &[
            (0, "It has become fashionable to claim that decisions should be driven by data alone. The appeal is obvious: numbers seem neutral, whereas judgment is notoriously prone to bias."),
            (0, "Yet data never speaks for itself. Someone chose what to measure and, just as importantly, what to leave out. A dashboard that tracks only sales will quietly teach a company to neglect everything else."),
            (0, "None of this is an argument for relying on instinct. It is, rather, a reminder that figures sharpen a question; they seldom settle it."),
        ],
        preguntas: [
            p("What does the writer criticize?", ["The belief that data alone should decide", "The use of numbers in business", "People who trust their instinct"], 0),
            p("Why is the dashboard mentioned?", ["To show that sales matter most", "To show that what we measure shapes what we care about", "To recommend a tool"], 1),
            p("What is the writer's conclusion?", ["Instinct is better than data", "Data is useless", "Figures help, but rarely give the final answer"], 2),
        ],
        vocabulario: &[("prone to", "propenso a"), ("bias", "sesgo"), ("to neglect", "descuidar"), ("seldom", "rara vez")],
        dictado: None,
    },
    Texto {
        clave: "leer-c1-comodidad", nivel: 4, titulo: "La trampa de la comodidad",
        lineas: &[
            (0, "Convenience is rarely presented as a trade, but it almost always is one. Every task we hand over to a machine spares us some effort and, in the process, erodes a skill."),
            (0, "In most cases the bargain is worth striking. Few people lament that they can no longer make their own candles. The difficulty lies in noticing which abilities we would miss only once they had vanished."),
            (0, "Reading a map, writing a difficult letter, sitting with a problem before searching for the answer: none of these is indispensable, and yet something is lost when no one can do them anymore."),
        ],
        preguntas: [
            p("What does the writer say about convenience?", ["It is always harmful", "It is free", "It usually involves giving something up"], 2),
            p("Why are candles mentioned?", ["As a skill few people miss", "As a skill we should recover", "As a dangerous product"], 0),
            p("What worries the writer?", ["Machines are too expensive", "Losing abilities without noticing in time", "People write too many letters"], 1),
        ],
        vocabulario: &[("to spare", "ahorrar"), ("to erode", "desgastar"), ("to lament", "lamentar"), ("to vanish", "desaparecer")],
        dictado: None,
    },
    Texto {
        clave: "leer-a1-restaurante", nivel: 0, titulo: "Un restaurante pequeño",
        lineas: &[
            (0, "The Green Table is a small restaurant near the river. It is open every day, but it is closed on Monday."),
            (0, "They have soup, fish, rice and salad. The fish is very good. A lunch is twelve dollars, and water is free."),
            (0, "The owner is Rosa. She is from Mexico and she speaks Spanish and English."),
        ],
        preguntas: [
            p("When is the restaurant closed?", ["On Monday", "On Sunday", "On Friday"], 0),
            p("How much is a lunch?", ["Two dollars", "Ten dollars", "Twelve dollars"], 2),
            p("Where is Rosa from?", ["Spain", "Mexico", "The United States"], 1),
        ],
        vocabulario: &[("near", "cerca de"), ("owner", "propietaria"), ("free", "gratis")],
        dictado: None,
    },
    Texto {
        clave: "leer-a2-viaje", nivel: 1, titulo: "Un viaje con sorpresa",
        lineas: &[
            (0, "Last summer Emma flew to Italy. When she arrived in Rome, her suitcase was not there. The airline had sent it to Paris."),
            (0, "She only had her passport, her phone and a book. She bought a T-shirt and a toothbrush and decided to enjoy the city."),
            (0, "The suitcase arrived three days later. Now Emma always travels with one small bag, and she says it is much easier."),
        ],
        preguntas: [
            p("Where was Emma's suitcase?", ["In Rome", "In Paris", "At home"], 1),
            p("What did Emma do without her suitcase?", ["She went back home", "She stayed in the airport", "She enjoyed the city"], 2),
            p("How does she travel now?", ["With one small bag", "With two suitcases", "By train"], 0),
        ],
        vocabulario: &[("suitcase", "maleta"), ("airline", "aerolínea"), ("toothbrush", "cepillo de dientes")],
        dictado: None,
    },
    Texto {
        clave: "leer-b1-idiomas", nivel: 2, titulo: "Aprender un idioma de adulto",
        lineas: &[
            (0, "Many adults believe they are too old to learn a language. It is true that children usually end up with a better accent, but adults have advantages too."),
            (0, "They already know how to study, they understand grammar more quickly, and they can choose topics that matter to them. What they often lack is time, and the courage to make mistakes in public."),
            (0, "Teachers recommend short sessions every day instead of one long class a week. Speaking from the beginning, even badly, helps you notice what you still need to learn."),
        ],
        preguntas: [
            p("What do children usually do better?", ["Pronunciation", "Grammar", "Studying"], 0),
            p("What do adults often lack?", ["Interesting topics", "Good teachers", "Time and courage"], 2),
            p("What do teachers recommend?", ["One long class a week", "Short sessions every day", "Waiting before you speak"], 1),
        ],
        vocabulario: &[("to lack", "carecer de"), ("courage", "valor"), ("to notice", "darse cuenta de")],
        dictado: None,
    },
    Texto {
        clave: "leer-b2-ciudades", nivel: 3, titulo: "Ciudades sin coches",
        lineas: &[
            (0, "When a city closes its center to cars, shop owners are usually the first to protest. They fear that customers who cannot park nearby will simply go elsewhere."),
            (0, "In many cases the opposite happens. People on foot spend less per visit, but they come back more often, and streets that were once noisy become places where they want to stay."),
            (0, "That said, the benefits are not shared equally. Rents tend to rise, and those who live on the outskirts with poor public transport may find the center harder to reach than before."),
        ],
        preguntas: [
            p("Why do shop owners protest at first?", ["They dislike noise", "They are afraid of losing customers", "They have to pay more taxes"], 1),
            p("How do people on foot behave?", ["They spend more each time", "They never return", "They return more often"], 2),
            p("Who may be worse off?", ["People who live far from the center", "Tourists", "Shop owners in the center"], 0),
        ],
        vocabulario: &[("elsewhere", "a otra parte"), ("outskirts", "afueras"), ("that said", "dicho esto")],
        dictado: None,
    },
    Texto {
        clave: "leer-c1-expertos", nivel: 4, titulo: "Por qué fallan los expertos",
        lineas: &[
            (0, "Experts who appear on television make predictions that are, on the whole, barely better than chance. This is less an indictment of expertise than of the medium, which rewards certainty and has little patience for caveats."),
            (0, "Those who do predict well share an unglamorous habit: they revise their views in small steps as evidence comes in, and they keep score. Few of them would make compelling guests."),
            (0, "We might therefore be wise to distrust not the expert who hesitates, but the one who never does."),
        ],
        preguntas: [
            p("According to the writer, what does television reward?", ["Accuracy", "Modesty", "Certainty"], 2),
            p("What do good predictors do?", ["They change their views gradually", "They never change their minds", "They avoid evidence"], 0),
            p("Whom should we distrust?", ["Experts who hesitate", "Experts who never doubt", "All experts"], 1),
        ],
        vocabulario: &[("indictment", "acusación, crítica"), ("caveat", "salvedad"), ("compelling", "cautivador"), ("to hesitate", "dudar")],
        dictado: None,
    },
];

const fn t(clave: &'static str, nivel: usize, titulo: &'static str, encargo: &'static str, palabras: (usize, usize), ayudas: &'static [&'static str]) -> Tarea {
    Tarea { clave, nivel, titulo, encargo, palabras, ayudas }
}

pub static ESCRIBIR: [Tarea; 13] = [
    t("escribir-a1-yo", 0, "Preséntate", "Escribe quién eres: tu nombre, tu país, tu trabajo y qué te gusta.", (20, 40), &["My name is…", "I am from…", "I work…", "I like…"]),
    t("escribir-a1-dia", 0, "Tu día", "Cuenta un día normal: a qué hora te levantas, qué comes y qué haces por la noche.", (20, 40), &["I get up at…", "In the morning…", "At night…"]),
    t("escribir-a1-casa", 0, "Tu casa", "Describe tu casa: cuántas habitaciones tiene, con quién vives y qué hay cerca.", (20, 40), &["My house has…", "I live with…", "There is… near my house."]),
    t("escribir-a2-ayer", 1, "Tu último fin de semana", "Cuenta qué hiciste el último fin de semana, con quién y cómo lo pasaste.", (40, 70), &["Last weekend…", "I went to…", "It was…"]),
    t("escribir-a2-mensaje", 1, "Un mensaje al jefe", "Hoy no puedes ir a trabajar. Escribe a tu jefe: explica por qué y di cuándo vuelves.", (30, 60), &["I am sorry, but…", "I can't come because…", "I will be back on…"]),
    t("escribir-a2-planes", 1, "Tus planes", "Escribe qué vas a hacer este año para mejorar tu inglés y tu trabajo.", (40, 70), &["I am going to…", "I want to…", "First… Then…"]),
    t("escribir-b1-presentacion", 2, "Carta de presentación", "Te interesa un puesto. Presenta tu experiencia, un logro y por qué te gustaría trabajar allí.", (80, 130), &["I am writing to apply for…", "I have worked as… for…", "I would be happy to…"]),
    t("escribir-b1-problema", 2, "Un problema que resolviste", "Explica un problema difícil en el trabajo: qué pasó, qué hiciste y qué aprendiste.", (80, 130), &["At that time…", "The main problem was…", "In the end…"]),
    t("escribir-b1-opinion", 2, "¿Casa u oficina?", "¿Es mejor trabajar en casa o en la oficina? Da tu opinión con dos razones y un ejemplo.", (80, 130), &["In my opinion…", "On the one hand…", "For example…"]),
    t("escribir-b2-propuesta", 3, "Una propuesta", "Propón un cambio en tu equipo: el problema, la solución, lo que cuesta y cómo sabrías si funciona.", (120, 180), &["I would like to propose…", "This would allow us to…", "Although…"]),
    t("escribir-b2-queja", 3, "Responder a una queja", "Un cliente se queja de un retraso. Discúlpate, explica la causa y ofrece una solución.", (100, 160), &["I apologize for…", "This was due to…", "To make up for it…"]),
    t("escribir-c1-ensayo", 4, "Tecnología y empleo", "¿La inteligencia artificial mejora o empeora el trabajo? Defiende tu postura y responde a la objeción más fuerte.", (180, 260), &["It is often argued that…", "While there is some truth in this…", "What this overlooks is…"]),
    t("escribir-c1-informe", 4, "Recomendación a la dirección", "Resume las ventajas y los riesgos de una decisión importante y recomienda qué hacer.", (180, 260), &["The key issue is…", "On balance…", "I would therefore recommend…"]),
];

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::niveles::NIVELES;
    use std::collections::HashSet;

    #[test]
    fn bien_formados() {
        let mut claves = HashSet::new();
        let mut posiciones = [0; 3];
        for (prefijo, lista) in [("oir", &ESCUCHAR), ("leer", &LEER)] {
            for x in lista {
                assert!(claves.insert(x.clave) && x.clave.starts_with(&format!("{prefijo}-{}-", NIVELES[x.nivel].clave.to_lowercase())), "{}", x.clave);
                assert_eq!(x.dictado.is_some(), prefijo == "oir", "{}", x.clave);
                if let Some(d) = x.dictado {
                    // Sin mirar la mayúscula: puede ir tras una coma en el diálogo.
                    assert!(x.lineas.iter().any(|l| l.1.to_lowercase().contains(&d.trim_end_matches('.').to_lowercase())), "{d}");
                }
                for q in &x.preguntas {
                    posiciones[q.correcta] += 1;
                    assert_eq!(q.opciones.iter().collect::<HashSet<_>>().len(), 3, "{}", q.texto);
                }
            }
        }
        for x in &ESCRIBIR {
            assert!(claves.insert(x.clave) && x.clave.starts_with(&format!("escribir-{}-", NIVELES[x.nivel].clave.to_lowercase())));
            assert!(x.palabras.0 < x.palabras.1 && !x.ayudas.is_empty());
        }
        for n in 0..NIVELES.len() {
            assert!(ESCUCHAR.iter().any(|x| x.nivel == n) && LEER.iter().any(|x| x.nivel == n) && ESCRIBIR.iter().any(|x| x.nivel == n));
        }
        // La respuesta correcta no está siempre en el mismo sitio.
        assert!(posiciones.iter().all(|n| (25..=43).contains(n)), "{posiciones:?}");
    }

    /// Necesita el léxico del modelo: cargo test --release -- --ignored
    #[test]
    #[ignore]
    fn kokoro_puede_decirlo_todo() {
        let dir = std::path::PathBuf::from(std::env::var("HOME").unwrap()).join(".local/share/ingles/modelos/kokoro-multi-lang-v1_0");
        let leer = |r: std::path::PathBuf| std::fs::read_to_string(r).unwrap();
        let (a, b) = (leer(dir.join("lexicon-us-en.txt")), leer(concat!(env!("CARGO_MANIFEST_DIR"), "/datos/lexico-extra.txt").into()));
        let l = crate::texto::Lexico::nuevo([&*a, &*b]);
        let faltan: HashSet<String> = ESCUCHAR.iter().chain(&LEER).flat_map(|x| x.lineas).flat_map(|x| l.preparar(x.1).1).collect();
        assert!(faltan.is_empty(), "{faltan:?}");
    }
}
