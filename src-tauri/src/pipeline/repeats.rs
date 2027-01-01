//! Removes words repeated by accident while speaking: "quiero que que el botón" and
//! "en la en la casa". No model involved.
//!
//! A repeat is kept when it can be deliberate or correct: "muy muy", "no, no", "had had",
//! numbers, codes and idioms such as "paso a paso a". The lists come from the repeats found
//! in two and a half million ordinary Spanish and English sentences.

/// Words people repeat on purpose, or that can correctly appear twice in a row.
const KEEP: &str = "no sí si ya muy mucho mucha muchos muchas tan tanto tanta casi bien mal todo toda todos todas \
nada nunca luego pronto rápido lento despacio lejos cerca tarde temprano solo sólo poco poca chico grande lindo feo hola \
chau dale gracias bueno vamos ja je ji ha punto point pan vino café claro igual fuerte alto bajo largo igualito \
yes yeah very really so that had her is do will was long far many much hey hi bye hello never please now well hot big \
good more too haha wow ok okay go wait right";

/// Number words: a repeated figure is a code, not a stutter. Kept in phrases too.
const NUMBERS: &str = "cero uno una un dos tres cuatro cinco seis siete ocho nueve diez once doce trece catorce quince \
dieciséis dieciseis diecisiete dieciocho diecinueve veintiuno veintiuna veintiún veintiun veintidós veintidos \
veintitrés veintitres veinticuatro veinticinco veintiséis veintiseis veintisiete veintiocho veintinueve \
veinte treinta cuarenta cincuenta sesenta setenta ochenta noventa cien ciento \
doscientos doscientas trescientos trescientas cuatrocientos cuatrocientas quinientos quinientas seiscientos \
seiscientas setecientos setecientas ochocientos ochocientas novecientos novecientas mil miles millón millon millones \
zero oh one two three four five six \
seven eight nine ten eleven twelve \
thirteen fourteen fifteen sixteen seventeen eighteen nineteen twenty thirty forty fifty sixty seventy eighty ninety hundred hundreds thousand \
thousands million millions billion billions";

/// Names of letters that are not everyday words. A word spelled out loud is data.
const LETTERS: &str = "be ce efe ge hache jota ka ele eme ene eñe pe cu erre uve equis ye zeta \
bee cee dee gee jay kay tee vee ex zee zed";

/// Names of letters that are also everyday words: only data next to another letter.
const MAYBE_LETTERS: &str = "a de e i o ese te u ve doble";

/// Sounds, which come in twos and threes.
const SOUNDS: &str = "blah bla knock toc tic tac tick tock";

/// Words that leave a phrase unfinished. Repeating one is a restart even across a comma.
const LINKS: &str = "el la los las unos unas de del en que y a al con por para se me te lo le les mi tu su como cuando \
pero porque o esta este ese esa the an of to in on and we they my your his for at with but because when if from or";

/// Links that idioms and lists are built with: "cara a cara a", "over and over and".
const JOINERS: &str = "a al y e o de por en con tras and by to in on of after or for";

/// Openings where a joiner does mean a restart: "voy a voy a", "want to want to".
const RESTARTS: &str =
    "voy vas va vamos van iba tengo tiene tenemos hay want need have has going like";

fn has(list: &str, word: &str) -> bool {
    list.split_whitespace().any(|w| w == word)
}

/// Words that are data wherever they appear.
fn is_data(word: &str) -> bool {
    let consonant = || {
        let mut letters = word.chars();
        letters.next().is_some_and(|c| !"aeiouy".contains(c)) && letters.next().is_none()
    };
    has(NUMBERS, word) || has(LETTERS, word) || has(SOUNDS, word) || consonant()
}

#[derive(Clone)]
struct Word {
    text: String,
    /// Lowercase, without the punctuation around it.
    plain: String,
    /// Only letters and apostrophes: no punctuation attached, no digits.
    bare: bool,
    /// Like `bare`, but may end in a comma or an ellipsis.
    paused: bool,
    capital: bool,
    /// Part of one of the user's own words or taught corrections.
    own: bool,
}

impl Word {
    fn new(text: &str) -> Self {
        let letters = |s: &str| {
            !s.is_empty()
                && s.chars()
                    .all(|c| c.is_alphabetic() || matches!(c, '\'' | '’'))
        };
        let core = text.trim_matches(|c: char| !c.is_alphanumeric());
        let open = text.trim_end_matches([',', '.', '…']);
        let pause = &text[open.len()..];
        Self {
            text: text.to_string(),
            plain: core.to_lowercase(),
            bare: letters(text),
            paused: letters(open) && pause != ".",
            capital: core.chars().next().is_some_and(char::is_uppercase),
            own: false,
        }
    }
}

/// Marks every place where one of the user's own words appears, also when it has several.
fn mark_own(words: &mut [Word], own_words: &[String]) {
    for own in own_words {
        let own: Vec<String> = own.split_whitespace().map(|w| Word::new(w).plain).collect();
        if own.is_empty() || own.len() > words.len() {
            continue;
        }
        for at in 0..=words.len() - own.len() {
            let here = &mut words[at..at + own.len()];
            if here.iter().zip(&own).all(|(w, o)| w.plain == *o) {
                here.iter_mut().for_each(|w| w.own = true);
            }
        }
    }
}

/// Repeats that include one of `own_words` are left alone.
pub fn collapse(text: &str, own_words: &[String]) -> String {
    let mut out: Vec<Word> = Vec::new();
    let mut words: Vec<Word> = text.split_whitespace().map(Word::new).collect();
    mark_own(&mut words, own_words);
    let mut at = 0;
    'next: while at < words.len() {
        for span in (1..=5).rev() {
            if out.len() < span || at + span > words.len() {
                continue;
            }
            let said = &out[out.len() - span..];
            let again = &words[at..at + span];
            let before = out.len().checked_sub(span + 1).map(|i| &out[i]);
            if is_accident(said, again, before, words.get(at + span)) {
                // The second mention stays, with the capital of the first.
                let first = out.len() - span;
                let capital = out[first].capital;
                out.truncate(first);
                out.extend_from_slice(again);
                if capital && !out[first].capital {
                    out[first] = Word::new(&capitalized(&again[0].text));
                }
                at += span;
                continue 'next;
            }
        }
        out.push(words[at].clone());
        at += 1;
    }
    out.iter()
        .map(|w| w.text.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

fn capitalized(word: &str) -> String {
    let mut letters = word.chars();
    letters
        .next()
        .map_or_else(String::new, |c| c.to_uppercase().chain(letters).collect())
}

fn is_accident(said: &[Word], again: &[Word], before: Option<&Word>, next: Option<&Word>) -> bool {
    let span = said.len();
    if !said.iter().zip(again).all(|(a, b)| a.plain == b.plain) {
        return false;
    }
    // Nothing but a pause may come between the two mentions, and nothing inside the first.
    let last = &said[span - 1];
    if !said[..span - 1].iter().all(|w| w.bare)
        || !last.paused
        || !again[..span - 1].iter().all(|w| w.bare)
        || said.iter().chain(again).any(|w| w.own || is_data(&w.plain))
    {
        return false;
    }
    let word = last.plain.as_str();
    let pause = !last.bare;
    if span == 1 {
        let beside_letter =
            [before, next].into_iter().flatten().any(|w| has(LETTERS, &w.plain));
        if has(MAYBE_LETTERS, word) && beside_letter {
            return false;
        }
        // "A A" and "IBM IBM" may be codes; "Duran Duran" is a name.
        let name = last.capital && (again[0].capital || (word.len() == 1 && before.is_some()));
        // "I told you you could", "the call I'd been waiting for for weeks"
        let correct = before.is_some_and(|b| match word {
            "you" => has("told tell tells telling asked thank show if", &b.plain),
            "for" => b.plain.ends_with("ing"),
            _ => false,
        });
        // Unlike "sí sí" and "si, si", "si si podés" can only be a stutter.
        let conditional = last.text == "si" && again[0].text == "si" && before.is_some() && next.is_some();
        return !name
            && !correct
            && (conditional || !has(KEEP, word))
            && (!pause || has(LINKS, word));
    }
    if has("no sí si yes", &said[0].plain) || said.iter().all(|w| w.plain == word) {
        return false;
    }
    let opener = said[0].plain.as_str();
    // "a friend of a friend of a friend", "over and over and over"
    let only_links = said.iter().all(|w| has(LINKS, &w.plain));
    if !only_links
        && (next.is_some_and(|n| n.plain == opener) || before.is_some_and(|b| b.plain == word))
    {
        return false;
    }
    // "paso a paso a", but not "voy a voy a"
    if span == 2 && has(JOINERS, word) && !has(LINKS, opener) && !has(RESTARTS, opener) {
        return false;
    }
    // "of computer science, of computer science": too long to be emphasis.
    !pause || has(LINKS, word) || (span > 2 && has(LINKS, opener))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_accidental_repeats() {
        for (said, meant) in [
            ("quiero que que el botón", "quiero que el botón"),
            ("lo dejé en la en la casa", "lo dejé en la casa"),
            ("quiero que, que el botón", "quiero que el botón"),
            ("en la, en la casa", "en la casa"),
            ("Que que que sea azul", "Que sea azul"),
            (
                "The the file is in the in the folder.",
                "The file is in the folder.",
            ),
            (
                "lo que pasa es que lo que pasa es que llueve",
                "lo que pasa es que llueve",
            ),
            ("voy a voy a salir", "voy a salir"),
            ("I want to I want to go", "I want to go"),
            ("El, el botón", "El botón"),
            ("I don't I don't know", "I don't know"),
            ("pan, leche y y queso", "pan, leche y queso"),
            ("mirá los los, tres", "mirá los, tres"),
            ("está en la en la en la casa", "está en la casa"),
            ("vení vení, mirá", "vení, mirá"),
            ("quedó rojo rojo", "quedó rojo"),
            ("voy a a salir de de acá", "voy a salir de acá"),
            ("el punto es que el punto es que llueve", "el punto es que llueve"),
            ("fijate si si podés", "fijate si podés"),
            ("parte de la computación, de la computación, que", "parte de la computación, que"),
        ] {
            assert_eq!(collapse(said, &[]), meant);
        }
    }

    #[test]
    fn keeps_deliberate_and_correct_repeats() {
        for text in [
            "Estaba muy muy rico",
            "No, no, así no",
            "Sí, sí, ya voy",
            "no no quiero",
            "dijo sí sí claro",
            "muchas gracias, muchas gracias",
            "He had had enough",
            "I think that that is right",
            "She gave her her coat",
            "el código es dos dos cinco cinco",
            "marcá 4477 4477",
            "Vamos paso a paso a la meta",
            "Cara a cara a las ocho",
            "over and over and over",
            "a friend of a friend of a friend",
            "Duran Duran toca hoy",
            "Llegó. Llegó tarde.",
            "no sé, no sé qué hacer",
            "Cómo como depende de la hora",
            "treinta y dos treinta y dos",
            "son veintiuno veintiuno",
            "dieciséis dieciséis y diecinueve diecinueve",
            "mil quinientos quinientos",
            "dos millones millones",
            "three point point five",
            "tres punto punto cinco",
            "seventeen seventeen",
            "two million million",
            "el código es be be efe",
            "equis equis uve",
            "efe a a be",
            "jota de de",
            "the code is b b x",
            "blah blah blah",
            "knock knock",
            "toc toc",
            "tic tac tic tac",
            "very, very good",
            "I told you you could do it",
            "el viaje desde A a B",
            "",
        ] {
            assert_eq!(collapse(text, &[]), text);
        }
    }
    #[test]
    fn leaves_the_users_own_words_alone() {
        let own = ["Bora Bora".to_string(), "sumi".to_string()];
        for text in ["me gusta bora bora", "dijo Sumi sumi", "con sumi con sumi"] {
            assert_eq!(collapse(text, &own), text);
        }
        assert_eq!(collapse("voy a a bora bora", &own), "voy a bora bora");
        assert_eq!(collapse("la bora la bora", &own), "la bora");
    }
}
