//! "Check for a new version": the only thing in the game that uses the network, and only when the
//! player types `turbocursa check-update`. It asks GitHub for the list of releases (the tags if
//! there is no release), compares version numbers and says what it found. It never downloads or
//! installs anything. The request is made by the system `curl`, so there is no new dependency.

use crate::i18n::Lang;
use std::cmp::Ordering;
use std::process::Command;

pub const HOST: &str = "api.github.com";
pub const RELEASES_PAGE: &str = "https://github.com/chiuta/TurboCursa/releases";
const RELEASES_URL: &str = "https://api.github.com/repos/chiuta/TurboCursa/releases?per_page=20";
const TAGS_URL: &str = "https://api.github.com/repos/chiuta/TurboCursa/tags?per_page=30";

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing newer is published.
    Latest,
    /// A newer version, without the leading `v`.
    Newer(String),
    /// `curl` is not installed.
    NoCurl,
    /// The server was not reached; `curl`'s own message.
    Offline(String),
    /// The server answered with this HTTP status.
    Http(u16),
    BadAnswer,
}

/// Why a request gave no answer: `None` = no `curl`, `Some(message)` = it failed.
type FetchError = Option<String>;

/// HTTP status and body of a request.
type Answer = Result<(u16, String), FetchError>;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    // the order of the variants is the semver order: numbers sort before words
    Num(u64),
    Text(String),
}

/// `1.2`, `v1.3.0-alpha.10`; build metadata (`+...`) is ignored.
#[derive(Debug)]
struct Version {
    core: [u64; 4],
    pre: Vec<Part>,
}

impl Version {
    fn parse(s: &str) -> Option<Version> {
        let s = s.strip_prefix(['v', 'V']).unwrap_or(s);
        let s = s.split('+').next()?;
        let (numbers, pre) = match s.split_once('-') {
            Some((a, b)) => (a, Some(b)),
            None => (s, None),
        };
        let digits =
            |p: &str| (!p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())).then_some(());
        let mut core = [0; 4];
        for (i, p) in numbers.split('.').enumerate() {
            digits(p)?;
            *core.get_mut(i)? = p.parse().ok()?;
        }
        let mut parts = Vec::new();
        for p in pre.into_iter().flat_map(|p| p.split('.')) {
            if p.is_empty() {
                return None;
            }
            parts.push(match digits(p).and_then(|()| p.parse().ok()) {
                Some(n) => Part::Num(n),
                None => Part::Text(p.to_string()),
            });
        }
        Some(Version { core, pre: parts })
    }

    fn order(&self, other: &Version) -> Ordering {
        self.core.cmp(&other.core).then_with(|| {
            // a release is newer than its pre-releases
            match (self.pre.is_empty(), other.pre.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => self.pre.cmp(&other.pre),
            }
        })
    }
}

// ---------------------------------------------------------------- a small JSON reader

#[derive(Debug)]
enum Json {
    Null,
    Bool(bool),
    Number,
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(o) => o.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
}

struct Reader<'a> {
    s: &'a str,
    at: usize,
}

impl Reader<'_> {
    fn peek(&mut self) -> Option<u8> {
        let b = self.s.as_bytes();
        while b.get(self.at).is_some_and(u8::is_ascii_whitespace) {
            self.at += 1;
        }
        b.get(self.at).copied()
    }

    fn eat(&mut self, c: u8) -> Option<()> {
        (self.peek()? == c).then(|| self.at += 1)
    }

    fn value(&mut self, depth: u8) -> Option<Json> {
        if depth > 32 {
            return None;
        }
        match self.peek()? {
            b'"' => self.string().map(Json::Str),
            b'[' => {
                self.at += 1;
                let mut v = Vec::new();
                while self.peek()? != b']' {
                    if !v.is_empty() {
                        self.eat(b',')?;
                    }
                    v.push(self.value(depth + 1)?);
                }
                self.at += 1;
                Some(Json::Arr(v))
            }
            b'{' => {
                self.at += 1;
                let mut o = Vec::new();
                while self.peek()? != b'}' {
                    if !o.is_empty() {
                        self.eat(b',')?;
                    }
                    self.peek()?;
                    let k = self.string()?;
                    self.eat(b':')?;
                    o.push((k, self.value(depth + 1)?));
                }
                self.at += 1;
                Some(Json::Obj(o))
            }
            _ => {
                let rest = &self.s[self.at..];
                let n = rest
                    .find(|c: char| !(c.is_ascii_alphanumeric() || "+-.".contains(c)))
                    .unwrap_or(rest.len());
                self.at += n;
                match &rest[..n] {
                    "null" => Some(Json::Null),
                    "true" => Some(Json::Bool(true)),
                    "false" => Some(Json::Bool(false)),
                    w => w.parse::<f64>().ok().map(|_| Json::Number),
                }
            }
        }
    }

    fn string(&mut self) -> Option<String> {
        if self.s.as_bytes().get(self.at) != Some(&b'"') {
            return None;
        }
        self.at += 1;
        let mut out = String::new();
        let mut chars = self.s[self.at..].char_indices();
        while let Some((i, c)) = chars.next() {
            match c {
                '"' => {
                    self.at += i + 1;
                    return Some(out);
                }
                '\\' => out.push(match chars.next()?.1 {
                    'n' => '\n',
                    't' => '\t',
                    'r' => '\r',
                    'b' => '\u{8}',
                    'f' => '\u{c}',
                    'u' => {
                        let mut code = 0;
                        for _ in 0..4 {
                            code = code * 16 + chars.next()?.1.to_digit(16)?;
                        }
                        // surrogate halves only matter inside release notes, which are not used
                        char::from_u32(code).unwrap_or('\u{fffd}')
                    }
                    other => other,
                }),
                c => out.push(c),
            }
        }
        None
    }
}

fn json(s: &str) -> Option<Json> {
    let mut r = Reader { s, at: 0 };
    let v = r.value(0)?;
    r.peek().is_none().then_some(v)
}

// ---------------------------------------------------------------- the check

/// The newest version named by `key` in a releases or tags answer; drafts and names that are not
/// versions (`engine-v1`) are skipped. `Err` = not the expected JSON.
fn newest(body: &str, key: &str) -> Result<Option<(Version, String)>, ()> {
    let Some(Json::Arr(items)) = json(body) else {
        return Err(());
    };
    let mut best: Option<(Version, String)> = None;
    for it in &items {
        if matches!(it.get("draft"), Some(Json::Bool(true))) {
            continue;
        }
        let Some(Json::Str(name)) = it.get(key) else {
            return Err(());
        };
        let Some(v) = Version::parse(name) else {
            continue;
        };
        if best.as_ref().is_none_or(|(b, _)| v.order(b).is_gt()) {
            let shown = name.strip_prefix(['v', 'V']).unwrap_or(name);
            best = Some((v, shown.to_string()));
        }
    }
    Ok(best)
}

/// `current` against what GitHub lists; `fetch` returns (HTTP status, body).
fn check_with(current: &str, fetch: &mut dyn FnMut(&str) -> Answer) -> Outcome {
    let Some(current) = Version::parse(current) else {
        return Outcome::BadAnswer;
    };
    for (url, key) in [(RELEASES_URL, "tag_name"), (TAGS_URL, "name")] {
        let (status, body) = match fetch(url) {
            Ok(answer) => answer,
            Err(None) => return Outcome::NoCurl,
            Err(Some(e)) => return Outcome::Offline(e),
        };
        if status != 200 {
            return Outcome::Http(status);
        }
        match newest(&body, key) {
            Err(()) => return Outcome::BadAnswer,
            Ok(None) => {} // no release: look at the tags
            Ok(Some((v, name))) if v.order(&current).is_gt() => return Outcome::Newer(name),
            Ok(Some(_)) => return Outcome::Latest,
        }
    }
    Outcome::Latest
}

fn curl(url: &str) -> Answer {
    let out = Command::new("curl")
        .args(["--silent", "--show-error", "--location"])
        .args(["--proto", "=https", "--proto-redir", "=https"])
        .args(["--connect-timeout", "8", "--max-time", "20"])
        .args(["--max-filesize", "4000000"])
        .args(["--header", "Accept: application/vnd.github+json"])
        .args(["--user-agent", "turbocursa-update-check"])
        .args(["--write-out", "\n%{http_code}"])
        .arg(url)
        .output()
        .map_err(|e| (e.kind() != std::io::ErrorKind::NotFound).then(|| e.to_string()))?;
    if !out.status.success() {
        return Err(Some(
            String::from_utf8_lossy(&out.stderr).trim().to_string(),
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let (body, status) = text.rsplit_once('\n').unwrap_or(("", &*text));
    Ok((status.trim().parse().unwrap_or(0), body.to_string()))
}

/// Contacts GitHub. Call it only on the player's request, after showing [`notice`].
pub fn check(current: &str) -> Outcome {
    check_with(current, &mut curl)
}

// ---------------------------------------------------------------- the words

/// What is said before anything is sent. Order of the languages: en ro fr it es pt de hu.
pub fn notice(l: Lang) -> String {
    [
        "Checking for a new version: contacting {h}, which will see your IP address.",
        "Caut o versiune nouă: contactez {h}, care îți va vedea adresa IP.",
        "Recherche d’une nouvelle version : connexion à {h}, qui verra votre adresse IP.",
        "Cerco una nuova versione: contatto {h}, che vedrà il tuo indirizzo IP.",
        "Busco una versión nueva: contacto con {h}, que verá tu dirección IP.",
        "A procurar uma versão nova: a contactar {h}, que verá o seu endereço IP.",
        "Suche nach einer neuen Version: {h} wird kontaktiert und sieht deine IP-Adresse.",
        "Új verzió keresése: kapcsolódás ide: {h}, amely látni fogja az IP-címedet.",
    ][l as usize]
        .replace("{h}", HOST)
}

/// The outcome as one line; `current` is this program's version.
pub fn message(o: &Outcome, current: &str, l: Lang) -> String {
    let t: [&str; 8] = match o {
        Outcome::Latest => [
            "You have the newest version ({v}).",
            "Ai cea mai nouă versiune ({v}).",
            "Vous avez la version la plus récente ({v}).",
            "Hai la versione più recente ({v}).",
            "Tienes la versión más reciente ({v}).",
            "Tem a versão mais recente ({v}).",
            "Du hast die neueste Version ({v}).",
            "A legújabb verziód van ({v}).",
        ],
        Outcome::Newer(_) => [
            "Version {n} is available (you have {v}): {url}",
            "Există versiunea {n} (tu ai {v}): {url}",
            "La version {n} est disponible (vous avez la {v}) : {url}",
            "È disponibile la versione {n} (tu hai la {v}): {url}",
            "Hay una versión {n} (tienes la {v}): {url}",
            "Há a versão {n} (tem a {v}): {url}",
            "Version {n} ist verfügbar (du hast {v}): {url}",
            "Elérhető a(z) {n} verzió (nálad: {v}): {url}",
        ],
        Outcome::NoCurl => [
            "The check needs the `curl` program, which was not found. See {url}",
            "Verificarea are nevoie de programul `curl`, care nu a fost găsit. Vezi {url}",
            "La vérification a besoin du programme `curl`, introuvable. Voyez {url}",
            "Il controllo richiede il programma `curl`, che non è stato trovato. Vedi {url}",
            "La comprobación necesita el programa `curl`, que no se encontró. Mira {url}",
            "A verificação precisa do programa `curl`, que não foi encontrado. Veja {url}",
            "Die Prüfung braucht das Programm `curl`, das nicht gefunden wurde. Siehe {url}",
            "Az ellenőrzéshez a `curl` program kell, de nem található. Lásd: {url}",
        ],
        Outcome::Offline(_) => [
            "Could not reach {h}. Are you offline? ({e})",
            "Nu am ajuns la {h}. Ești fără internet? ({e})",
            "Impossible de joindre {h}. Êtes-vous hors ligne ? ({e})",
            "Impossibile raggiungere {h}. Sei offline? ({e})",
            "No se pudo acceder a {h}. ¿Estás sin conexión? ({e})",
            "Não foi possível aceder a {h}. Está sem ligação? ({e})",
            "{h} ist nicht erreichbar. Bist du offline? ({e})",
            "Nem sikerült elérni: {h}. Nincs internetkapcsolat? ({e})",
        ],
        Outcome::Http(_) => [
            "{h} answered with an error (HTTP {c}). Try again later.",
            "{h} a răspuns cu o eroare (HTTP {c}). Încearcă mai târziu.",
            "{h} a répondu par une erreur (HTTP {c}). Réessayez plus tard.",
            "{h} ha risposto con un errore (HTTP {c}). Riprova più tardi.",
            "{h} respondió con un error (HTTP {c}). Inténtalo más tarde.",
            "{h} respondeu com um erro (HTTP {c}). Tente mais tarde.",
            "{h} hat mit einem Fehler geantwortet (HTTP {c}). Versuche es später erneut.",
            "{h} hibával válaszolt (HTTP {c}). Próbáld újra később.",
        ],
        Outcome::BadAnswer => [
            "The answer from {h} could not be read. See {url}",
            "Răspunsul de la {h} nu a putut fi citit. Vezi {url}",
            "La réponse de {h} est illisible. Voyez {url}",
            "La risposta di {h} non è leggibile. Vedi {url}",
            "No se pudo leer la respuesta de {h}. Mira {url}",
            "A resposta de {h} não pôde ser lida. Veja {url}",
            "Die Antwort von {h} war nicht lesbar. Siehe {url}",
            "A(z) {h} válasza nem olvasható. Lásd: {url}",
        ],
    };
    let mut s = t[l as usize]
        .replace("{h}", HOST)
        .replace("{v}", current)
        .replace("{url}", RELEASES_PAGE);
    // last: these come from outside
    match o {
        Outcome::Newer(n) => s = s.replace("{n}", n),
        Outcome::Offline(e) => s = s.replace("{e}", e),
        Outcome::Http(c) => s = s.replace("{c}", &c.to_string()),
        _ => {}
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::LANGS;

    fn v(s: &str) -> Version {
        Version::parse(s).unwrap_or_else(|| panic!("{s} should be a version"))
    }

    #[test]
    fn versions_order_like_semver() {
        let rising = [
            "0.9.9",
            "1.0.0-alpha",
            "1.0.0-alpha.9",
            "1.0.0-alpha.10",
            "1.0.0-alpha.beta",
            "1.0.0-beta",
            "1.0.0-rc.1",
            "1.0.0",
            "v1.9.0",
            "v1.10.0",
            "1.22.1",
            "1.23.0",
            "2.0",
        ];
        for (i, a) in rising.iter().enumerate() {
            for (j, b) in rising.iter().enumerate() {
                assert_eq!(v(a).order(&v(b)), i.cmp(&j), "{a} ? {b}");
            }
        }
        assert!(v("1.2").order(&v("1.2.0")).is_eq());
        assert!(v("1.2.0+build.7").order(&v("v1.2.0")).is_eq());
        for bad in [
            "engine-v1.0",
            "nightly",
            "",
            "v",
            "1.x",
            "1.0-",
            "1.2.3.4.5",
            "1..2",
        ] {
            assert!(Version::parse(bad).is_none(), "{bad}");
        }
    }

    /// A fake server: the releases answer and the tags answer; counts the requests.
    fn run(current: &str, releases: &str, tags: &str) -> (Outcome, usize) {
        let mut asked = 0;
        let o = check_with(current, &mut |url| {
            asked += 1;
            let body = if url.contains("/releases?") {
                releases
            } else {
                tags
            };
            Ok((200, body.to_string()))
        });
        (o, asked)
    }

    // the shape GitHub sends, cut down
    const RELEASES: &str = r#"[
      {"url":"https://api.github.com/repos/o/r/releases/3","id":3,"tag_name":"v9.0.0","draft":true,"prerelease":false,"body":null},
      {"id":2,"tag_name":"engine-v7.0.0","draft":false,"body":"engine \"only\" [x] {y} \\ \u0103 \ud83d\ude97"},
      {"id":1,"tag_name":"v1.23.0","draft":false,"prerelease":false,"author":{"login":"x","site_admin":false},"assets":[{"size":12.5e3}]},
      {"id":0,"tag_name":"v1.22.1","draft":false,"prerelease":false,"body":"old\r\n"}
    ]"#;

    #[test]
    fn newer_release_skipping_drafts_and_other_tags() {
        assert_eq!(
            run("1.22.1", RELEASES, "[]"),
            (Outcome::Newer("1.23.0".into()), 1)
        );
        assert_eq!(run("1.23.0", RELEASES, "[]"), (Outcome::Latest, 1));
        assert_eq!(run("2.0.0", RELEASES, "[]"), (Outcome::Latest, 1));
        let pre = r#"[{"tag_name":"v2.0.0-alpha.10","prerelease":true,"draft":false},{"tag_name":"v2.0.0-alpha.9","draft":false}]"#;
        assert_eq!(
            run("1.23.0", pre, "[]").0,
            Outcome::Newer("2.0.0-alpha.10".into())
        );
    }

    #[test]
    fn tags_when_there_is_no_release() {
        let tags =
            r#"[{"name":"engine-v3","commit":{"sha":"a"}},{"name":"v1.30.0"},{"name":"v1.4.0"}]"#;
        assert_eq!(
            run("1.23.0", "[]", tags),
            (Outcome::Newer("1.30.0".into()), 2)
        );
        assert_eq!(run("1.23.0", "[]", "[]"), (Outcome::Latest, 2));
    }

    #[test]
    fn failures_are_told_apart() {
        let o = |f: Answer| check_with("1.0.0", &mut |_| f.clone());
        assert_eq!(o(Err(None)), Outcome::NoCurl);
        assert_eq!(
            o(Err(Some("no route".into()))),
            Outcome::Offline("no route".into())
        );
        assert_eq!(o(Ok((403, "{}".into()))), Outcome::Http(403));
        for bad in [
            "",
            "<html>",
            "{}",
            "[1]",
            "[{\"tag_name\":1}]",
            "[] x",
            "[\"",
        ] {
            assert_eq!(o(Ok((200, bad.into()))), Outcome::BadAnswer, "{bad}");
        }
        assert_eq!(
            o(Ok((200, "[".repeat(100_000)))),
            Outcome::BadAnswer,
            "deep nesting"
        );
    }

    #[test]
    fn every_language_has_complete_messages() {
        let outcomes = [
            Outcome::Latest,
            Outcome::Newer("9.9.9".into()),
            Outcome::NoCurl,
            Outcome::Offline("detail".into()),
            Outcome::Http(500),
            Outcome::BadAnswer,
        ];
        for (l, code, _) in LANGS {
            assert!(
                notice(l).contains(HOST) && notice(l).contains("IP"),
                "{code}"
            );
            for o in &outcomes {
                let m = message(o, "1.0.0", l);
                assert!(!m.contains('{'), "{code}: {m}");
                match o {
                    Outcome::Newer(n) => {
                        assert!(m.contains(n.as_str()) && m.contains(RELEASES_PAGE), "{m}")
                    }
                    Outcome::Offline(e) => assert!(m.contains(e.as_str()), "{m}"),
                    Outcome::Latest => assert!(m.contains("1.0.0"), "{m}"),
                    _ => {}
                }
            }
        }
    }
}
