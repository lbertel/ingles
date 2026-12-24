//! Preparar el texto del profesor para que Kokoro lo diga entero.
//! Kokoro se salta sin avisar las palabras que no están en su léxico.
use std::collections::{HashMap, HashSet};

const ABREVIATURAS: [&str; 7] = ["Mr.", "Mrs.", "Ms.", "Dr.", "e.g.", "i.e.", "vs."];

/// Saca de `pendiente` la primera frase completa, si ya la hay.
pub fn sacar_frase(pendiente: &mut String) -> Option<String> {
    let mut previo = 0;
    for (i, c) in pendiente.char_indices() {
        if c.is_whitespace() {
            let palabra = &pendiente[previo..i];
            let fin = palabra.trim_end_matches(['"', '\'', ')', '*']).ends_with(['.', '!', '?'])
                && !ABREVIATURAS.contains(&palabra);
            if fin || (c == '\n' && !pendiente[..i].trim().is_empty()) {
                let resto = pendiente.split_off(i);
                let frase = std::mem::replace(pendiente, resto.trim_start().to_owned());
                return Some(frase.trim().to_owned());
            }
            previo = i + c.len_utf8();
        }
    }
    // Sin esperar al espacio, que llega con el token siguiente (~0,1 s). Un punto solo vale
    // tras una palabra de tres letras o más: podría ser «3.5», «e.g.» o puntos suspensivos.
    let ultima = &pendiente[previo..];
    let fin = ultima.ends_with(['!', '?'])
        || ultima.strip_suffix('.').is_some_and(|p| p.len() > 2 && p.chars().all(char::is_alphabetic))
            && !ABREVIATURAS.contains(&ultima);
    fin.then(|| std::mem::take(pendiente).trim().to_owned())
}

fn numero(n: u64) -> String {
    const U: [&str; 20] = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen",
        "nineteen",
    ];
    const D: [&str; 10] = [
        "", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
    ];
    let con_resto = |cabeza: String, r: u64| {
        if r == 0 { cabeza } else { format!("{cabeza} {}", numero(r)) }
    };
    match n {
        0..=19 => U[n as usize].into(),
        20..=99 => con_resto(D[(n / 10) as usize].into(), n % 10),
        100..=999 => con_resto(format!("{} hundred", numero(n / 100)), n % 100),
        1000..=999_999 => con_resto(format!("{} thousand", numero(n / 1000)), n % 1000),
        _ => n.to_string().bytes().map(|b| U[(b - b'0') as usize]).collect::<Vec<_>>().join(" "),
    }
}

/// `dicho` es la misma frase que `esperado`, aunque el transcriptor escriba la hora
/// en cifras: «630», «6.30» o «6:30» por «six thirty», «8:00» por «eight».
pub fn coincide(esperado: &str, dicho: &str) -> bool {
    let e = comparable(esperado).concat();
    let hora = |p: &str| {
        let n = p.trim_matches(|c: char| !c.is_alphanumeric());
        let cifras = n.replacen([':', '.'], "", 1);
        if (3..=4).contains(&cifras.len()) && cifras.bytes().all(|b| b.is_ascii_digit()) {
            match cifras.split_at(cifras.len() - 2) {
                (h, "00") => h.to_owned(),
                (h, m) => format!("{h} {m}"),
            }
        } else { p.to_owned() }
    };
    e == comparable(dicho).concat()
        || e == comparable(&dicho.split_whitespace().map(hora).collect::<Vec<_>>().join(" ")).concat()
}

/// Todas las frases de un texto.
pub fn frases(texto: &str) -> Vec<String> {
    let mut resto = format!("{} ", texto.trim());
    let mut v = Vec::new();
    while let Some(f) = sacar_frase(&mut resto) { v.push(f); }
    if !resto.trim().is_empty() { v.push(resto.trim().to_owned()); }
    v
}

/// Las palabras de `b`, cada una con `true` si no estaba en `a` (subsecuencia común más larga).
pub fn cambios<'a>(a: &str, b: &'a str) -> Vec<(&'a str, bool)> {
    let limpia = |p: &str| p.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase().replace('’', "'");
    let (x, y): (Vec<_>, Vec<_>) = (a.split_whitespace().map(limpia).collect(), b.split_whitespace().collect());
    let z: Vec<_> = y.iter().map(|p| limpia(p)).collect();
    let mut t = vec![vec![0u16; y.len() + 1]; x.len() + 1];
    for i in (0..x.len()).rev() {
        for j in (0..y.len()).rev() {
            t[i][j] = if x[i] == z[j] { t[i + 1][j + 1] + 1 } else { t[i + 1][j].max(t[i][j + 1]) };
        }
    }
    let (mut i, mut j, mut v) = (0, 0, Vec::new());
    while j < y.len() {
        if i < x.len() && x[i] == z[j] {
            v.push((y[j], false));
            (i, j) = (i + 1, j + 1);
        } else if i < x.len() && t[i + 1][j] >= t[i][j + 1] {
            i += 1;
        } else {
            v.push((y[j], true));
            j += 1;
        }
    }
    v
}

/// Las palabras sin mayúsculas ni signos, con contracciones abiertas y números en letra:
/// dos frases que solo difieren en eso son la misma.
pub fn comparable(texto: &str) -> Vec<String> {
    let mut s = texto.to_lowercase().replace('’', "'").replace(['-', ':'], " ");
    for (a, b) in [("won't", "will not"), ("can't", "cannot"), ("n't", " not"), ("'m", " am"),
        ("'re", " are"), ("'ve", " have"), ("'ll", " will"), ("'d", " would"),
        ("it's", "it is"), ("he's", "he is"), ("what's", "what is"), ("that's", "that is"), ("there's", "there is"),
        ("where's", "where is"), ("who's", "who is"), ("how's", "how is")] {
        s = s.replace(a, b);
    }
    s.split_whitespace()
        .map(|p| p.trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|p| !p.is_empty())
        .flat_map(|p| match p.replace(',', "").parse() {
            Ok(n) => numero(n).split(' ').map(String::from).collect(),
            // Suenan igual y el transcriptor escribe la primera.
            Err(_) if p == "columbia" => vec!["colombia".into()],
            Err(_) => vec![p.to_owned()],
        })
        .collect()
}

/// Palabra en minúsculas y sus fonemas separados por espacios; y las palabras que un archivo
/// posterior corrigió, que Kokoro por sí solo diría mal (como «live»).
pub struct Lexico(HashMap<Box<str>, Box<str>>, HashSet<Box<str>>);

impl Lexico {
    /// Cada línea es una palabra seguida de sus fonemas. Si se repite, vale la última.
    pub fn nuevo<'a>(archivos: impl IntoIterator<Item = &'a str>) -> Self {
        let (mut lexico, mut corregidas) = (HashMap::new(), HashSet::new());
        for (p, f) in archivos.into_iter().flat_map(str::lines).filter_map(|l| l.trim().split_once(' ')) {
            let p: Box<str> = p.to_lowercase().into();
            if lexico.insert(p.clone(), f.trim().into()).is_some() { corregidas.insert(p); }
        }
        Self(lexico, corregidas)
    }

    fn tiene(&self, p: &str) -> bool {
        self.fonemas_de(p).is_some()
    }

    /// Del léxico o, si es una forma regular (-s, 's, -ed, -ing), a partir de su base:
    /// a Kokoro le faltan muchas corrientes, como «dogs», «wanted» o «lived».
    fn fonemas_de(&self, p: &str) -> Option<String> {
        let p = p.to_lowercase();
        if let Some(f) = self.0.get(&*p) { return Some(f.to_string()); }
        // La base más probable va primero: «hoped» viene de «hope», no de «hop».
        let base = |raiz: &str, finales: &[&str]| {
            let doble = {
                let mut c = raiz.chars().rev();
                c.next().filter(|x| c.next() == Some(*x)).map(|x| raiz[..raiz.len() - x.len_utf8()].to_owned())
            };
            finales.iter().map(|f| format!("{raiz}{f}")).chain(doble)
                .filter(|b| b.len() > 1).find_map(|b| self.0.get(&*b))
        };
        let ultimo = |f: &str| f.rsplit(' ').next().unwrap_or("").to_owned();
        let silbante = |x: &str| ["s", "z", "ʃ", "ʒ", "ʧ", "ʤ"].contains(&x);
        let sorda = |x: &str| ["p", "t", "k", "f", "θ", "s", "ʃ", "ʧ"].contains(&x);
        let con_s = |f: &str| {
            let u = ultimo(f);
            format!("{f} {}", if silbante(&u) { "ᵻ z" } else if sorda(&u) { "s" } else { "z" })
        };
        if let Some(b) = p.strip_suffix("'s") { return self.fonemas_de(b).map(|f| con_s(&f)); }
        if let Some(b) = p.strip_suffix('\'') { return self.fonemas_de(b); }
        if let Some(f) = p.strip_suffix("ies").and_then(|b| base(b, &["y"]))
            .or_else(|| p.strip_suffix('s').filter(|b| !b.ends_with('s')).and_then(|b| self.0.get(b)))
            .or_else(|| p.strip_suffix("es").and_then(|b| self.0.get(b)))
        {
            return Some(con_s(f));
        }
        if let Some(f) = p.strip_suffix("ied").and_then(|b| base(b, &["y"]))
            .or_else(|| p.strip_suffix("ed").and_then(|b| base(b, &["e", ""])))
        {
            let u = ultimo(f);
            let fin = if u == "t" || u == "d" { "ᵻ d" } else if sorda(&u) { "t" } else { "d" };
            return Some(format!("{f} {fin}"));
        }
        p.strip_suffix("ing").and_then(|b| base(b, &["e", ""])).map(|f| format!("{f} ɪ ŋ"))
    }

    /// Kokoro sabe decir por sí mismo todas las palabras del texto que da `preparar`.
    pub fn completo(&self, preparado: &str) -> bool {
        preparado.split_whitespace()
            .map(|t| t.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase())
            .all(|p| p.is_empty() || self.0.contains_key(&*p) && !self.1.contains(&*p))
    }

    /// Los símbolos que Kokoro espera, a partir del texto que da `preparar`.
    pub fn fonemas(&self, preparado: &str) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        for trozo in preparado.split_whitespace() {
            let nucleo = trozo.trim_matches(|c: char| !c.is_alphanumeric());
            let (ini, fin) = match trozo.find(nucleo) {
                Some(i) if !nucleo.is_empty() => (&trozo[..i], &trozo[i + nucleo.len()..]),
                _ => ("", trozo),
            };
            let signos = |s: &str| s.chars().filter(|c| ",.!?:;\"()".contains(*c)).map(String::from).collect::<Vec<_>>();
            if !v.is_empty() { v.push(" ".into()); }
            v.extend(signos(ini));
            if let Some(f) = self.fonemas_de(nucleo) { v.extend(f.split(' ').map(String::from)); }
            v.extend(signos(fin));
        }
        v
    }

    /// Devuelve el texto pronunciable y las palabras que no se podrán decir.
    pub fn preparar(&self, texto: &str) -> (String, Vec<String>) {
        let texto = texto.replace('’', "'").replace(['—', '–'], ", ").replace('%', " percent")
            .replace('&', " and ").replace(['*', '`', '_', '#', '/'], " ");
        let (mut salida, mut faltan) = (Vec::new(), Vec::new());
        for trozo in texto.split_whitespace() {
            let nucleo = trozo.trim_matches(|c: char| !c.is_alphanumeric());
            if nucleo.is_empty() {
                // Un signo suelto se une a la palabra anterior para conservar la pausa.
                if let Some(u) = salida.last_mut() { *u = format!("{u}{trozo}"); }
                continue;
            }
            let ini = trozo.find(nucleo).unwrap();
            let dicho = self.palabra(nucleo).unwrap_or_else(|| {
                faltan.push(nucleo.to_owned());
                nucleo.to_owned()
            });
            salida.push(format!("{}{dicho}{}", &trozo[..ini], &trozo[ini + nucleo.len()..]));
        }
        (salida.join(" "), faltan)
    }

    fn palabra(&self, p: &str) -> Option<String> {
        let siglas = p.strip_suffix('s').unwrap_or(p);
        let es_sigla = (2..=5).contains(&siglas.len())
            && siglas.chars().all(|c| c.is_ascii_uppercase());
        if es_sigla && (!self.tiene(p) || ["IT", "US"].contains(&p)) {
            return Some(siglas.chars().map(String::from).collect::<Vec<_>>().join(" "));
        }
        if self.tiene(p) { return Some(p.to_owned()); }
        if let Ok(n) = p.replace(',', "").parse() { return Some(numero(n)); }
        // well-known, 24/7, TypeScript, Python3
        let mut partes = vec![String::new()];
        let mut antes = ' ';
        for c in p.chars() {
            let corte = !c.is_alphanumeric() && c != '\''
                || antes.is_lowercase() && c.is_uppercase()
                || antes.is_alphanumeric() && antes.is_ascii_digit() != c.is_ascii_digit();
            if corte { partes.push(String::new()); }
            if c.is_alphanumeric() || c == '\'' { partes.last_mut().unwrap().push(c); }
            antes = c;
        }
        partes.retain(|x| !x.is_empty());
        if partes.len() < 2 { return None; }
        partes.iter().map(|x| self.palabra(x)).collect::<Option<Vec<_>>>().map(|v| v.join(" "))
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn frases() {
        let mut p = String::from("Nice! I met Mr. Smith at 3.5 km. And y");
        assert_eq!(sacar_frase(&mut p).unwrap(), "Nice!");
        assert_eq!(sacar_frase(&mut p).unwrap(), "I met Mr. Smith at 3.5 km.");
        assert_eq!(sacar_frase(&mut p), None);
        assert_eq!(p, "And y");
        for (t, corta) in [("Very good.", true), ("Really?", true), ("Hi Mrs.", false), ("It is 3.", false), ("I use e.", false)] {
            assert_eq!(sacar_frase(&mut t.to_owned()).is_some(), corta, "{t}");
        }
    }

    #[test]
    fn diferencias() {
        let nuevas = |a: &str, b: &str| cambios(a, b).into_iter().filter(|p| p.1).map(|p| p.0.to_owned()).collect::<Vec<_>>();
        assert_eq!(nuevas("I has two brothers.", "I have two brothers."), ["have"]);
        assert_eq!(nuevas("I work here five years", "I have worked here for five years."), ["have", "worked", "for"]);
        assert_eq!(nuevas("She likes the the dog", "She likes the dog"), [""; 0]);
        assert_eq!(nuevas("a b c", "c a b"), ["c"]);
    }

    #[test]
    fn comparar() {
        assert_eq!(comparable("It's 8, isn’t it?"), comparable("it is eight is not it"));
        assert_eq!(comparable("She's home at 7:30, I'd say"), comparable("she is home at seven thirty i would say"));
        assert!(coincide("I wake up at six thirty.", "I wake up at 630.") && coincide("in 2019", "in 2019."));
        assert!(coincide("at six thirty", "at 6.30.") && coincide("It is eight", "it's 8:00"));
        assert!(coincide("I am from Colombia", "I'm from Columbia.") && !coincide("at six", "at 7"));
        assert_ne!(comparable("I have worked"), comparable("I worked"));
        assert_eq!(super::frases("Yes. I am Luis"), ["Yes.", "I am Luis"]);
    }

    #[test]
    fn formas_regulares() {
        let l = Lexico::nuevo(["dog d ɡ\nhope h p\nhop h ɑ p\nwant w t\nbox b s\nstudy s i\nlive l v\nwhat w t\nclass k s\nstop s p"]);
        for (p, f) in [("dogs", "d ɡ z"), ("Dog's", "d ɡ z"), ("hoped", "h p t"), ("hopped", "h ɑ p t"),
            ("wanted", "w t ᵻ d"), ("boxes", "b s ᵻ z"), ("studies", "s i z"), ("studied", "s i d"),
            ("lived", "l v d"), ("living", "l v ɪ ŋ"), ("what's", "w t s"), ("stopping", "s p ɪ ŋ"),
            ("classes", "k s ᵻ z")] {
            assert_eq!(l.fonemas_de(p).as_deref(), Some(f), "{p}");
        }
        let corregido = Lexico::nuevo(["live l I v", "live l ɪ v"]);
        assert!(!corregido.completo("live") && corregido.fonemas("live").concat() == "lɪv");
        assert!(l.completo("Live, dog!") && !l.completo("live dogs"));
        assert_eq!(l.fonemas_de("zings"), None);
        assert_eq!(l.fonemas("Dogs, live!").join("|"), "d|ɡ|z|,| |l|v|!");
    }

    #[test]
    fn pronunciable() {
        let l = Lexico::nuevo(["what w\nis i\nit i\nthe t\ncompany c\nwell w\nknown k\ntype t\nscript s\ngithub g\nin i"]);
        let di = |t: &str| l.preparar(t);
        assert_eq!(di("What’s the AWS?").0, "What's the A W S?");
        assert_eq!(di("the company's IT, it").0, "the company's I T, it");
        assert_eq!(di("well-known TypeScript in 2024").0,
            "well known type script in two thousand twenty four".replace("type script", "Type Script"));
        assert_eq!(di("**GitHub** - 1,500 APIs").0, "GitHub- one thousand five hundred A P I");
        assert_eq!(di("the Terraform.").1, ["Terraform"]);
        assert_eq!(numero(100), "one hundred");
    }
}
