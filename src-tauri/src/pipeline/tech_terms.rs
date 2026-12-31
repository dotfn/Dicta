//! Technical terms TinyASR hears "by ear": Qwen as "Queen", merge as "merch".
//!
//! Every possible fix needs evidence, and how much depends on how risky it is. A spelling
//! that isn't a word in Spanish or English ("hithub") is always fixed. One that merely sounds
//! like a term needs technical words around it. A real word ("queen", "merch") needs more,
//! and is never touched next to words that point to its ordinary meaning. With too little
//! evidence the text stays as it was heard.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

struct Term {
    /// The right spelling.
    name: &'static str,
    /// The term is also an everyday word ("rust", "token"), so finding it proves little and
    /// its capitals are left alone.
    everyday: bool,
    /// Spellings that mean nothing else, separated by `|`.
    heard: &'static str,
    /// Real words it gets confused with, separated by `|`.
    doubtful: &'static str,
}

const fn t(name: &'static str, heard: &'static str, doubtful: &'static str) -> Term {
    Term {
        name,
        everyday: false,
        heard,
        doubtful,
    }
}

const fn w(name: &'static str, heard: &'static str, doubtful: &'static str) -> Term {
    Term {
        name,
        everyday: true,
        heard,
        doubtful,
    }
}

#[rustfmt::skip]
const TERMS: &[Term] = &[
    // Models and AI
    t("Qwen", "quwen|qwen|kuwen", "queen|quen|cuen|quin|kwen|kuen|coen"),
    t("Hugging Face", "huggin face|hugginface|uging face|ugging face|haguin feis|jagin feis|jaguin feis|hagin face|un jinface|jinface|hugging fase|haging face", "hacking face|hugging feis"),
    t("Whisper", "wisper|güisper|guisper|huisper", "bisper|visper|whisper"),
    t("Claude Code", "claude coud|cloud colde|clod code|claud code|clode code", "cloud code|cloudcode|cloud coat|clau code|claude cod"),
    t("Claude", "", "claud|clod|clode"),
    t("Ollama", "olama", "o llama|polama|oh llama|oh lama|hola ma"),
    t("Llama", "", ""),
    t("ChatGPT", "chat gpt|chatgepete|chat gepete|chat ge pe te|chat jpt|chat gbt", ""),
    t("OpenAI", "open ai|openai|open ei ai|openei", ""),
    t("Anthropic", "antropic|anthropik|antropik", "entropic"),
    t("Gemini", "", ""),
    t("Mistral", "", ""),
    t("PyTorch", "pytorch|pai torch|paitorch|py torch|pie torch", ""),
    t("TensorFlow", "tensorflow|tensor flow|tensor flou", ""),
    t("fine-tuning", "finetuning|fain tuning|faintuning|fine tunning|fintuning|fain tiuning|faintyuning|fine tuning|fine tiuning|fantuning", "fin de tuning|fin tuning|cine tuning|fine turning"),
    t("embeddings", "embedings|embeding|embedins", ""),
    t("embedding", "", ""),
    t("benchmark", "bench mark|benchmarc|benchmar|benmark", ""),
    t("LLM", "l l m|ele ele eme|eleleme", ""),
    w("prompt", "", "pront|promt|promp"),
    w("token", "", "touken|toquen"),
    w("tokens", "", "toquens|toukens"),
    w("weights", "", "weigs|weits|weig|gueits"),
    // Git
    t("GitHub", "hithub|git hub|guithub|gitjab|jitjab|git jab|guit hub|gitab hub|hit hub|jithub|githab", "kit hub|get hub"),
    t("GitLab", "git lab|guitlab|hitlab|jitlab", "kit lab|get lab"),
    t("Git", "", ""),
    t("pull request", "pul request|pulrequest|pullrequest|pul riquest|pool riquest|pull ricuest|pul ricuest|pool request", "bull request"),
    t("merge request", "merch request", ""),
    w("merge", "", "merch|merchs|merg|mersh"),
    w("branch", "", "branche|branchi|bransh|branchs|blanche"),
    w("commit", "", "comit|comet"),
    t("rebase", "ribeis|rebeis|ribase|rebeish", ""),
    t("rollback", "rolback|rol back|rolbac", ""),
    w("issue", "", "isu|ishu|isiu|isyu|ijiu|isus|isue"),
    t("feature flag", "ficher flag|feacher flag|fichur flag|ficherflag|featureflag|fitcher flag|feature flak|fischer flag", ""),
    w("feature", "", "feacher|ficher|fichur|fitcher"),
    // Web and apps
    t("frontend", "front end|frontend|fronten|frontent", ""),
    t("backend", "back end|backend|bakend|baquend|bacend|backen", "bacan"),
    t("TypeScript", "type script|tipescript|taip script|taipscript|typescrip|tyscript", ""),
    t("JavaScript", "java script|yavascript|javascrip|llavascript", ""),
    t("React", "", "riact|reac|reacty|reacta"),
    t("Next.js", "nextjs|next js|next jota ese|nex js", ""),
    t("Node.js", "nodejs|node js|nod js|node jota ese", ""),
    t("Vite", "", ""),
    t("Tailwind", "teilwind|tailwin|teilwin|tail wind", ""),
    t("Tauri", "", "tauris|taurius|sauri|tabri|taury|towri|tawri|tauriz|touri"),
    w("Rust", "", "rost|rast|rush|ruse"),
    t("Python", "paiton|paithon|pyton", ""),
    t("Swift", "", "suift"),
    t("Xcode", "x code|equis code|ex code|eks code", ""),
    t("webhook", "web hook|webjuk|webhuk|webjook|webhok|webhood|uebjuk|wephook|web huk", "bebook|web hood|web book"),
    t("endpoint", "end point|enpoint|endpoin|sendpoint|endpoind", ""),
    t("dashboard", "dash board|dashbord|dasbord|dashbor|dachboard|dash bord", ""),
    t("login", "loguin", ""),
    w("bug", "", "bog"),
    w("bugs", "", "bogs"),
    w("log", "", ""),
    w("logs", "", ""),
    w("cache", "", "cach|cachi"),
    w("latency", "", "leitency|latenci|etency|leitensi"),
    t("uptime", "aptaim|uptaim", "up time|uptima|uptain|optime"),
    w("pipeline", "paiplain|pipelain|paip lain|pipe line|paipelain|pipilain", "pepelina"),
    w("API", "", "apii"),
    t("OAuth", "o auth|oauth|ouauth|oh auth", ""),
    t("GraphQL", "graph ql|grafql|graf ql|graph cuele", ""),
    t("JSON", "", ""),
    w("framework", "freimwork|fraimwork|frame work|freimwor", ""),
    w("refactor", "ri factor|rifactor", ""),
    w("script", "", "escript|scrip"),
    w("string", "", "estring"),
    // Infrastructure
    t("Docker", "", "doquer|docer|daker"),
    t("Kubernetes", "cubernetes|cubernetis|kubernetis|cuvernetes|kuberneris", ""),
    t("Postgres", "posgres|postgre|posgre|pos gres|posgress|post gres|postgress|pogres|posgrés", ""),
    t("PostgreSQL", "posgresql|postgre sql|posgre sql|postgres ql|postgress ql", ""),
    t("SQLite", "sq lite|ese cu lite|sqlight|sq light|esculait|sequel lite", ""),
    t("Redis", "", "reddis|rediz|redys"),
    t("Supabase", "supa base|supabeis|supa beis|subabase|supabeys", "super base"),
    t("Firebase", "fire base|fairbase|firebeis|faierbeis|faier base", ""),
    t("MongoDB", "mongo db|mongo de be|mongodebe", ""),
    t("Vercel", "bercel|versel|bersel|verselle|vercell", "bercén|vercell|ver cel"),
    t("Cloudflare", "cloud flare|claudflare|cloudfler|cloud fler|claud flare|cloudfare|cloud fare", "cloud flair"),
    t("AWS", "a w s|a doble ve ese|a doble u ese", ""),
    t("Linux", "", "linax"),
    t("localhost", "local host|localjost|local jost|localjoust", ""),
    w("deploy", "diploi|deploi|diploy|diplois|de ploy", ""),
    w("staging", "steiging|steijing|esteiging", ""),
    w("backup", "bakup|bacap", ""),
    w("build", "", "bild|bilt|vild"),
    w("release", "", "rilis|reliz|relis|rilise"),
    w("sprint", "", "esprint"),
    t("Figma", "", "figna|fichma"),
    t("VS Code", "vs code|v s code|ve ese code|bs code", ""),
    t("npm", "n p m|ene pe eme|enepeeme", ""),
    t("Homebrew", "joumbru|hombrew", "home brew|homebrew"),
];

/// Words that show the talk is technical, besides the terms themselves.
const TECHNICAL: &str = "servidor|server|servers|repo|repositorio|repository|deployar|deployment|software|programa|compilar|\
compila|compile|parser|query|queries|frontend|backend|app|apps|modelos|cuantizado|quantized|gguf|ram|gpu|cpu|base de datos|\
database|terminal|libreria|library|testear|tests|test|debug|debuggear|pushear|mergear|commitear|deployamos|hacer push|push|\
rama|main|master|schema|migration|migracion|container|contenedor|css|html|sql|url|http|admin|plugin|sdk|cli|kernel|thread|\
código fuente|open source|usuario|codebase|developer|desarrollador|programador|compilador|compiler|function|variable|array|\
typescript|javascript|hook|hooks|componente|component|props|fix|hotfix|configurar|instalar|install|dependencias|dependencies";

/// Words that only suggest it.
const SUGGESTIVE: &str = "modelo|model|models|codigo|code|maquina|machine|local|internet|produccion|production|carpeta|folder|\
version|error|errores|errors|archivo|archivos|file|files|segundo|segundos|datos|data|base|corre|corren|correr|run|runs|running|\
subi|subilo|subir|subimos|descarga|descargar|bajate|levanta|levantar|usa|usar|usamos|use|uses|proba|probar|comparar|compare|\
abri|abrir|cerra|cerrar|cierra|open|close|pagina|page|web|sistema|system|agente|agent|cuenta|token|viejo|vieja|poner|hacer|hace";

/// Words that point to the ordinary meaning of queen, merch and the rest.
const ORDINARY: &str = "banda|band|bandas|recital|concierto|concert|show|shows|remera|remeras|camiseta|camisetas|shirt|shirts|\
tour|gira|disco|discos|album|cancion|canciones|song|songs|musica|music|reina|rey|king|princess|princesa|palace|palacio|crown|\
corona|freddie|bowie|cantante|singer|fans|fan|tienda|vender|vendian|vendieron|vendemos|sell|sold|selling|royal|london|\
chess|ajedrez|drag|bohemian|rhapsody|elizabeth|isabel|carrera|coffee|cafe|lunch|almuerzo|desayuno|comida|food|sky|rain|cielo|\
lluvia|month|mes|april|abril";

/// Everyday words that sound like a term, found by running the dictionary over word lists
/// and two and a half million ordinary sentences. Never changed on sound alone.
const LEAVE_ALONE: &str = "quien|quienes|redes|logic|logged|logging|links|clause|coin|coins|theory|claudio|patience|\
privacy|baking|backing|backhand|openly|swift|verses|versed|claudia|cohen|jesper|geminis|opinas|opinan|opinar|\
oyster|revise|postres|rechace|rebate|whimper|washboard|llevase|fronting|fronted|debase|rebasa|oprime|mistrial|\
crevasse|wester|impeding|claudique|fullback";

/// Endings that make a correct plural or verb form of a term, in English and in the Spanish
/// of a software team ("endpoints", "rebased", "mergeamos"). No "a" or "y": those are
/// usually the next word glued on ("backenda producción").
const ENDINGS: &[&str] = &[
    "s", "es", "d", "ed", "r", "er", "ers", "ing", "ings", "ized", "izing", "ize", "able", "less",
    "ar", "ear", "eo", "ea", "eas", "ean", "eamos", "eando", "eado", "eada", "eados", "eadas",
    "easte", "earon", "eaba", "earlo", "earla", "amos", "ando", "ado", "ada", "ados", "adas",
    "aste", "aron", "izar", "izado", "izada",
];

/// Evidence needed for each kind of fix.
const SOUNDS_ALIKE: u32 = 2;
const ALMOST_ALIKE: u32 = 3;
const REAL_WORD: u32 = 2;
/// How far around a word to look for evidence, in words.
const NEARBY: usize = 14;

#[derive(Clone, Copy)]
struct Fix {
    name: &'static str,
    needs: u32,
    plural: bool,
}

struct Dictionary {
    /// Plain spelling (words separated by spaces) to fix.
    spelled: HashMap<String, Fix>,
    /// Sound of each term worth matching by ear.
    sounds: Vec<(Vec<u8>, &'static str)>,
    /// Every term as one plain word, to recognize its plurals and verb forms.
    names: HashSet<String>,
    evidence: HashMap<String, u32>,
    ordinary: HashSet<String>,
    leave_alone: HashSet<String>,
}

fn dictionary() -> &'static Dictionary {
    static DICTIONARY: OnceLock<Dictionary> = OnceLock::new();
    DICTIONARY.get_or_init(|| {
        let list = |s: &'static str| s.split('|').map(plain).filter(|s| !s.is_empty());
        let mut spelled = HashMap::new();
        let mut sounds = Vec::new();
        let mut names = HashSet::new();
        let mut evidence: HashMap<String, u32> = HashMap::new();
        evidence.extend(list(SUGGESTIVE).map(|s| (s, 1)));
        evidence.extend(list(TECHNICAL).map(|s| (s, 2)));
        for term in TERMS {
            for s in list(term.doubtful) {
                spelled.insert(
                    s,
                    Fix {
                        name: term.name,
                        needs: REAL_WORD,
                        plural: false,
                    },
                );
            }
            for s in list(term.heard) {
                spelled.insert(
                    s,
                    Fix {
                        name: term.name,
                        needs: 0,
                        plural: false,
                    },
                );
            }
        }
        for term in TERMS {
            let own = plain(term.name);
            let sound = sound(&own);
            names.insert(own.replace(' ', ""));
            // Short or everyday terms sound like too many other words.
            if !term.everyday && (sound.len() >= 5 || term.name == "Qwen") {
                sounds.push((sound, term.name));
            }
            for word in own.split(' ') {
                evidence.entry(word.to_string()).or_insert(2);
            }
            // The right spelling is never "fixed" into something else.
            if term.everyday {
                spelled.remove(&own);
            } else {
                spelled.entry(own).or_insert(Fix {
                    name: term.name,
                    needs: 0,
                    plural: false,
                });
            }
        }
        for everyday in [
            "face", "flag", "request", "vs", "js", "git", "next", "node", "swift", "llama",
        ] {
            evidence.remove(everyday);
        }
        for name in [
            "React", "Swift", "Gemini", "Mistral", "Git", "Vite", "Llama", "Redis", "Python",
        ] {
            spelled.remove(&plain(name));
        }
        Dictionary {
            spelled,
            sounds,
            names,
            evidence,
            ordinary: list(ORDINARY).collect(),
            leave_alone: list(LEAVE_ALONE).collect(),
        }
    })
}

/// Fixes technical terms that were written the way they sound. The user's own words
/// (`keep`) are never touched.
pub fn fix(text: &str, keep: &[String]) -> String {
    let dict = dictionary();
    let keep: HashSet<String> = keep
        .iter()
        .flat_map(|k| k.split_whitespace())
        .map(plain)
        .collect();
    let words: Vec<&str> = text.split_whitespace().collect();
    let plain_words: Vec<String> = words.iter().map(|w| plain(w)).collect();

    // Fixes that need no evidence are evidence for the rest.
    let mut found: Vec<Option<(usize, Fix)>> = vec![None; words.len()];
    let mut evidence: Vec<u32> = plain_words
        .iter()
        .map(|w| match dict.evidence.get(w) {
            Some(proof) => *proof,
            // "endpoints" is as telling as "endpoint". "Building" says nothing.
            None => match w.strip_suffix('s').and_then(|one| dict.spelled.get(one)) {
                Some(fix) if plain(fix.name) == w[..w.len() - 1] => 2,
                _ => 0,
            },
        })
        .collect();
    let mut at = 0;
    while at < words.len() {
        match candidate(dict, &words, &plain_words, at) {
            Some((len, fix))
                if !plain_words[at..at + len].iter().any(|w| keep.contains(w))
                    && !(len == 1 && is_accented_verb(words[at])) =>
            {
                found[at] = Some((len, fix));
                evidence[at..at + len].fill(0);
                evidence[at] = if fix.needs == 0 { 2 } else { 1 };
                at += len;
            }
            _ => at += 1,
        }
    }

    let mut out: Vec<String> = Vec::with_capacity(words.len());
    let mut at = 0;
    while at < words.len() {
        if let Some((len, fix)) = found[at] {
            let around = at.saturating_sub(NEARBY)..(at + len + NEARBY).min(words.len());
            let outside = |i: &usize| *i < at || *i >= at + len;
            let proof: u32 = around.clone().filter(outside).map(|i| evidence[i]).sum();
            let ordinary = fix.needs > 0
                && around
                    .filter(outside)
                    .any(|i| dict.ordinary.contains(&plain_words[i]));
            if proof >= fix.needs && !ordinary {
                let starts_sentence = out.last().is_none_or(|w| w.ends_with(['.', '?', '!']));
                let name = format!("{}{}", fix.name, if fix.plural { "s" } else { "" });
                let mut fixed = dressed(&name, words[at], words[at + len - 1], starts_sentence);
                if len == 1 {
                    fixed.push_str(glued(fix.name, &plain_words[at]));
                }
                out.push(fixed);
                at += len;
                continue;
            }
        }
        out.push(words[at].to_string());
        at += 1;
    }
    out.join(" ")
}

/// "Rebasé" is something someone did, not a badly written "rebase".
fn is_accented_verb(word: &str) -> bool {
    word.trim_end_matches(|c: char| !c.is_alphanumeric())
        .ends_with(['á', 'é', 'í', 'ó'])
}

/// The best fix for the words starting at `at`, longest first.
fn candidate(
    dict: &Dictionary,
    words: &[&str],
    plain_words: &[String],
    at: usize,
) -> Option<(usize, Fix)> {
    let mut longest = 1;
    while longest < 4
        && at + longest < words.len()
        && !words[at + longest - 1].ends_with([',', '.', ';', ':', '?', '!', '…', ')', '"'])
    {
        longest += 1;
    }
    for len in (1..=longest).rev() {
        let heard = plain_words[at..at + len].join(" ");
        if len == 1 && is_form_of_a_term(dict, &heard) {
            continue;
        }
        if let Some(fix) = dict.spelled.get(&heard) {
            return Some((len, *fix));
        }
        // "end points": the plural of a common noun written the wrong way.
        let one = heard
            .strip_suffix('s')
            .and_then(|one| dict.spelled.get(one));
        if let Some(fix) = one.filter(|f| f.needs == 0 && f.name.starts_with(char::is_lowercase)) {
            return Some((
                len,
                Fix {
                    plural: !fix.name.ends_with('s'),
                    ..*fix
                },
            ));
        }
    }
    let word = &plain_words[at];
    if dict.evidence.contains_key(word)
        || dict.leave_alone.contains(word)
        || is_form_of_a_term(dict, word)
    {
        return None;
    }
    by_ear(dict, word).map(|fix| (1, fix))
}

/// The term a single word sounds like. The final "s" is a plural unless the term has it too.
fn by_ear(dict: &Dictionary, word: &str) -> Option<Fix> {
    let heard = sound(word);
    let (distance, name) = dict
        .sounds
        .iter()
        // One sound off is only telling in a long word: Claudia is not Claude.
        .filter(|(sound, _)| *sound == heard || sound.len().min(heard.len()) >= 6)
        .filter(|(sound, _)| heard.last() != Some(&b's') || sound.last() == Some(&b's'))
        .map(|(sound, name)| (distance(sound, &heard), *name))
        .min_by_key(|(d, _)| *d)?;
    let needs = match distance {
        0 => SOUNDS_ALIKE,
        1 => ALMOST_ALIKE,
        _ => return None,
    };
    Some(Fix {
        name,
        needs,
        plural: false,
    })
}

/// A correctly written plural or verb form of a term: "endpoints", "committed", "mergeamos".
fn is_form_of_a_term(dict: &Dictionary, word: &str) -> bool {
    ENDINGS.iter().any(|ending| {
        let Some(stem) = word.strip_suffix(ending).filter(|s| s.len() >= 3) else {
            return false;
        };
        // "committed" doubles the last letter and "merging" drops the final "e".
        let undoubled = stem
            .strip_suffix(|c: char| stem[..stem.len() - 1].ends_with(c))
            .unwrap_or(stem);
        dict.names.contains(stem)
            || dict.names.contains(undoubled)
            || dict.names.contains(&format!("{stem}e"))
    })
}

/// "backenda" is "backend a" and "reacty" is "React y": the short word that got glued on.
fn glued(term: &str, heard: &str) -> &'static str {
    match heard.strip_prefix(&plain(term)) {
        Some("a") => " a",
        Some("y") => " y",
        _ => "",
    }
}

/// Keeps the punctuation around the replaced words, and the capital that opens a sentence.
fn dressed(name: &str, first: &str, last: &str, starts_sentence: bool) -> String {
    let before: String = first.chars().take_while(|c| !c.is_alphanumeric()).collect();
    let after = &last[last.trim_end_matches(|c: char| !c.is_alphanumeric()).len()..];
    let mut letters = name.chars();
    let name = match letters.next() {
        Some(c) if starts_sentence && first.chars().any(char::is_uppercase) => {
            c.to_uppercase().chain(letters).collect()
        }
        _ => name.to_string(),
    };
    format!("{before}{name}{after}")
}

/// Lowercase ASCII letters and digits; hyphens and other signs inside become nothing.
fn plain(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .filter_map(|c| match c {
            'á' | 'à' => Some('a'),
            'é' | 'è' => Some('e'),
            'í' => Some('i'),
            'ó' => Some('o'),
            'ú' | 'ü' => Some('u'),
            'ñ' => Some('n'),
            c if c.is_ascii_alphanumeric() || c == ' ' => Some(c),
            _ => None,
        })
        .collect()
}

/// A rough sound of a word, the same for spellings a Spanish or English ear confuses:
/// b/v, s/z/soft c, k/c/qu, silent h, and the vowel pairs e/i and o/u.
fn sound(word: &str) -> Vec<u8> {
    let w: Vec<u8> = word.bytes().filter(|b| *b != b' ').collect();
    let mut out: Vec<u8> = Vec::with_capacity(w.len());
    let mut i = 0;
    while i < w.len() {
        let next = w.get(i + 1).copied().unwrap_or(0);
        let (code, used): (&[u8], usize) = match (w[i], next) {
            (b's' | b'c', b'h') => (b"x", 2),
            (b'p', b'h') => (b"f", 2),
            (b't', b'h') => (b"t", 2),
            (b'c', b'k') => (b"k", 2),
            (b'c', b'e' | b'i' | b'y') => (b"s", 1),
            (b'c' | b'q' | b'k', _) => (b"k", 1),
            (b'x', _) => (b"ks", 1),
            (b'z', _) => (b"s", 1),
            (b'v', _) => (b"b", 1),
            (b'h', _) => (b"", 1),
            (b'e' | b'i' | b'y', _) => (b"e", 1),
            (b'o' | b'u' | b'w', _) => (b"o", 1),
            _ => (&w[i..=i], 1),
        };
        for c in code {
            if out.last() != Some(c) {
                out.push(*c);
            }
        }
        i += used;
    }
    out
}

/// Edits between two sounds, giving up (returning 2) past one.
fn distance(a: &[u8], b: &[u8]) -> usize {
    let same_start = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let (a, b) = (&a[same_start..], &b[same_start..]);
    let same_end = a
        .iter()
        .rev()
        .zip(b.iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    (a.len() - same_end).max(b.len() - same_end).min(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixes_terms_written_the_way_they_sound() {
        for (heard, right) in [
            (
                "Subí el fine tuning de Queen al servidor.",
                "Subí el fine-tuning de Qwen al servidor.",
            ),
            (
                "Bajate el modelo de un jinface, dale.",
                "Bajate el modelo de Hugging Face, dale.",
            ),
            (
                "Hacé un merch de ese branche en HitHub.",
                "Hacé un merge de ese branch en GitHub.",
            ),
            (
                "We did the merch of the pull request.",
                "We did the merge of the pull request.",
            ),
            (
                "Quiero comparar Quen con Bisper en la misma máquina.",
                "Quiero comparar Qwen con Whisper en la misma máquina.",
            ),
            (
                "Hay deploy del backenda producción",
                "Hay deploy del backend a producción",
            ),
            ("Merch del pool request.", "Merge del pull request."),
        ] {
            assert_eq!(fix(heard, &[]), right);
        }
    }

    #[test]
    fn leaves_ordinary_text_alone() {
        for text in [
            "La banda vende merch después del show.",
            "The Queen waved from the palace.",
            "Queen es mi banda favorita y Freddie era el mejor modelo de cantante.",
            "I bought some merch and a shirt at the concert.",
            "¿Quién llama o llama después? Las redes del comité.",
            "Claudia y Jason suben el código al servidor con Linus.",
            "I went back to the server and it was better.",
            "This building is on the verge of collapsing.",
            "The court whispered as the queen entered the room.",
            "The cloud covered the sun and the rust ate the car.",
            "",
        ] {
            assert_eq!(fix(text, &[]), text);
        }
    }

    #[test]
    fn a_term_already_right_stays_as_it_is() {
        let text = "Hacé merge de la branch en GitHub, revisá el token de la API y corré Qwen con Whisper.";
        assert_eq!(fix(text, &[]), text);
    }

    #[test]
    fn the_users_own_words_win() {
        let text = "Corré el modelo Queen en Ollama con el server.";
        assert!(fix(text, &[]).contains("Qwen"));
        assert_eq!(fix(text, &["Queen".to_string()]), text);
    }

    #[test]
    fn keeps_plurals_and_verb_forms() {
        for text in [
            "I opened three pull requests on the server.",
            "Revisá los endpoints del servidor",
            "Corrí los benchmarks en el server y mirá los dashboards.",
            "We have two backends and three frontends in the repo.",
            "Los commits de ayer ya están en main y los deploys salieron bien.",
            "She merged both branches, rebased mine and committed the fix to GitHub.",
            "Los tokens que gastan los prompts del modelo salen en los logs.",
            "Mergeamos la rama, deployamos el backend y commiteé el fix.",
            "Rebasé la branch y mergeé el pull request.",
            "The webhooks failed, so we are debugging the pipelines and the caches.",
            "Los embeddings y los rollbacks usan Docker.",
            "Docker's containers and GitHub's issues are on the dashboard.",
        ] {
            assert_eq!(fix(text, &[]), text);
        }
    }

    #[test]
    fn every_term_keeps_its_plural_and_verb_forms() {
        for term in TERMS
            .iter()
            .filter(|t| t.name.chars().all(char::is_alphabetic))
        {
            for ending in ["s", "ed", "ing", "eamos", "eando", "eado"] {
                let text = format!("El servidor del backend {}{ending} en el repo", term.name);
                assert_eq!(fix(&text, &[]), text);
            }
        }
    }

    #[test]
    fn keeps_correct_phrases_that_look_like_terms() {
        for text in [
            "Subí la app a la Play Store desde el servidor.",
            "El back en producción y el front en React usan la misma base de datos.",
            "The database locks the table and the server logs the full request.",
            "We need to roll back the deploy on the server.",
        ] {
            assert_eq!(fix(text, &[]), text);
        }
    }

    #[test]
    fn plurals_written_by_ear_stay_plural() {
        assert_eq!(
            fix("Los end points del servidor", &[]),
            "Los endpoints del servidor"
        );
        assert_eq!(
            fix("Two pool requests in HitHub.", &[]),
            "Two pull requests in GitHub."
        );
        assert_eq!(
            fix("El merch request del repo", &[]),
            "El merge request del repo"
        );
    }
}
