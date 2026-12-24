//! Preparar el texto del profesor para que Kokoro lo diga entero.
//! Kokoro se salta sin avisar las palabras que no están en su léxico.
use std::collections::HashSet;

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

pub struct Lexico(HashSet<String>);

impl Lexico {
    /// Cada línea es una palabra seguida de sus fonemas.
    pub fn nuevo<'a>(archivos: impl IntoIterator<Item = &'a str>) -> Self {
        Self(
            archivos.into_iter().flat_map(str::lines)
                .filter_map(|l| l.split_whitespace().next()).map(str::to_lowercase).collect(),
        )
    }

    fn tiene(&self, p: &str) -> bool {
        self.0.contains(&p.to_lowercase())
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
        if let Some(base) = p.strip_suffix("'s") {
            let b = base.to_lowercase();
            if ["what", "who", "where", "when", "how", "why", "there", "here", "that"].contains(&&*b) {
                return Some(format!("{base} is"));
            }
            // El posesivo suena igual que el plural.
            let plurales = [
                format!("{b}s"), format!("{b}es"),
                b.strip_suffix('y').map(|r| format!("{r}ies")).unwrap_or_default(),
            ];
            return plurales.into_iter().find(|x| self.tiene(x));
        }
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
    fn pronunciable() {
        let l = Lexico::nuevo(["what w\nis i\nit i\nthe t\ncompanies c\nwell w\nknown k\ntype t\nscript s\ngithub g\nin i"]);
        let di = |t: &str| l.preparar(t);
        assert_eq!(di("What’s the AWS?").0, "What is the A W S?");
        assert_eq!(di("the company's IT, it").0, "the companies I T, it");
        assert_eq!(di("well-known TypeScript in 2024").0,
            "well known type script in two thousand twenty four".replace("type script", "Type Script"));
        assert_eq!(di("**GitHub** - 1,500 APIs").0, "GitHub- one thousand five hundred A P I");
        assert_eq!(di("the Terraform.").1, ["Terraform"]);
        assert_eq!(numero(100), "one hundred");
    }
}
