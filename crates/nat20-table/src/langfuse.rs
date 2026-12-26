//! The Langfuse keys (TS `langfuseEnv` in `game/src/tracing.ts`; AGT-16, AGT-152): the three
//! `LANGFUSE_*` variables, all from `.env` at the repository root when it has them, else all from
//! the shell, so a key is never paired with another project's. Only these three are taken from the
//! file. Prompts ([`crate::prompts`]) and traces (CON-51) read Langfuse with them.

use std::collections::HashMap;
use std::path::Path;

use base64::Engine as _;

/// The three variables, in the order the TS names them.
pub const KEYS: [&str; 3] = [
    "LANGFUSE_PUBLIC_KEY",
    "LANGFUSE_SECRET_KEY",
    "LANGFUSE_BASE_URL",
];

/// The Langfuse keys a call needs.
#[derive(Clone, PartialEq, Eq)]
pub struct LangfuseKeys {
    /// `pk-lf-…`.
    pub public_key: String,
    /// `sk-lf-…`; never printed.
    pub secret_key: String,
    /// The host, such as `https://cloud.langfuse.com`.
    pub base_url: String,
}

impl std::fmt::Debug for LangfuseKeys {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LangfuseKeys")
            .field("public_key", &self.public_key)
            .field("base_url", &self.base_url)
            .finish_non_exhaustive()
    }
}

impl LangfuseKeys {
    /// The `authorization` header's value: Basic, public key and secret, as the TS SDK sends.
    pub fn authorization(&self) -> String {
        format!(
            "Basic {}",
            base64::engine::general_purpose::STANDARD
                .encode(format!("{}:{}", self.public_key, self.secret_key))
        )
    }

    /// `path` under the base URL, with no doubled slash.
    pub fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base_url.trim_end_matches('/'))
    }
}

/// The keys from the `.env` file when it sets all three, else from `env` (the shell) when that
/// does; none otherwise. The file is the checkout's own, so it wins: a shell's keys may be another
/// project's.
pub fn langfuse_env(env: &HashMap<String, String>, file: &Path) -> Option<LangfuseKeys> {
    let from_file = std::fs::read_to_string(file)
        .map(|t| parse_env(&t))
        .unwrap_or_default();
    all_three(&from_file).or_else(|| all_three(env))
}

/// The keys when `source` sets all three; an empty one is not set.
fn all_three(source: &HashMap<String, String>) -> Option<LangfuseKeys> {
    let value = |key: &str| source.get(key).filter(|v| !v.is_empty()).cloned();
    Some(LangfuseKeys {
        public_key: value(KEYS[0])?,
        secret_key: value(KEYS[1])?,
        base_url: value(KEYS[2])?,
    })
}

/// The shell's word against tracing, as Langfuse's own SDKs name it: `false` turns it off with the
/// keys left in place.
const ENABLED: &str = "LANGFUSE_TRACING_ENABLED";

/// The keys a server on the checkout `repo` traces its games with, and the line it says of that as
/// it starts. Off is said too, so a server that sends nothing never looks like one that does.
pub fn trace_keys(env: &HashMap<String, String>, repo: &Path) -> (Option<LangfuseKeys>, String) {
    if env.get(ENABLED).is_some_and(|v| v == "false") {
        return (None, format!("tracing: off ({ENABLED}=false)"));
    }
    let file = repo.join(".env");
    let keys = langfuse_env(env, &file);
    let line = match &keys {
        Some(keys) => format!("tracing: on, to {} as {}", keys.base_url, keys.public_key),
        None => format!(
            "tracing: off, neither {} nor the shell sets all of {}",
            file.display(),
            KEYS.join(", ")
        ),
    };
    (keys, line)
}

/// The process's environment as a map.
pub fn process_env() -> HashMap<String, String> {
    std::env::vars().collect()
}

/// A `.env` file's variables, as Node's `util.parseEnv` reads them: `KEY=value` lines, an
/// optional `export `, `#` comments, a value in `"`, `'` or `` ` `` quotes (a double-quoted one
/// may span lines and turns `\n` into a newline), an unquoted one cut at `#` and trimmed.
pub fn parse_env(text: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let text = text.replace("\r\n", "\n");
    let mut rest = text.as_str();
    while !rest.is_empty() {
        let (line, after) = rest.split_once('\n').unwrap_or((rest, ""));
        rest = after;
        let line = line.trim_start();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line = line.strip_prefix("export ").unwrap_or(line);
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        if key.is_empty() {
            continue;
        }
        let value = value.trim_start();
        let quote = value
            .chars()
            .next()
            .filter(|c| matches!(c, '"' | '\'' | '`'));
        let value = match quote {
            Some(q) => {
                // The value runs to its closing quote, over line ends when it has to.
                let mut whole = value[1..].to_string();
                let mut tail = rest;
                loop {
                    if let Some(end) = whole.find(q) {
                        whole.truncate(end);
                        rest = tail;
                        break;
                    }
                    let Some((next, after)) = tail
                        .split_once('\n')
                        .or_else(|| (!tail.is_empty()).then_some((tail, "")))
                    else {
                        // No closing quote: the value is the line as written.
                        whole = value.trim_end().to_string();
                        break;
                    };
                    whole.push('\n');
                    whole.push_str(next);
                    tail = after;
                }
                if q == '"' {
                    whole.replace("\\n", "\n")
                } else {
                    whole
                }
            }
            None => value
                .split('#')
                .next()
                .unwrap_or_default()
                .trim()
                .to_string(),
        };
        out.insert(key.to_string(), value);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn a_dotenv_file_reads_as_node_reads_it() {
        let read = parse_env(
            "# keys\nexport LANGFUSE_PUBLIC_KEY=pk-lf-1 # mine\nLANGFUSE_SECRET_KEY = 'sk-lf-2'\n\
             LANGFUSE_BASE_URL=\"https://cloud.langfuse.com\"\nMULTI=\"a\nb\"\nESC=\"x\\ny\"\nnot a line\n",
        );
        assert_eq!(read["LANGFUSE_PUBLIC_KEY"], "pk-lf-1");
        assert_eq!(read["LANGFUSE_SECRET_KEY"], "sk-lf-2");
        assert_eq!(read["LANGFUSE_BASE_URL"], "https://cloud.langfuse.com");
        assert_eq!(read["MULTI"], "a\nb");
        assert_eq!(read["ESC"], "x\ny");
        assert!(!read.contains_key("not a line"));
    }

    /// Asks `check` of a checkout with this `.env`.
    fn with_env_file(name: &str, file: &str, check: impl FnOnce(&Path)) {
        let dir = std::env::temp_dir().join(format!("langfuse-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(".env"), file).unwrap();
        check(&dir);
        std::fs::remove_dir_all(dir).unwrap();
    }

    const OURS: &str =
        "LANGFUSE_PUBLIC_KEY=pk\nLANGFUSE_SECRET_KEY=sk\nLANGFUSE_BASE_URL=https://h/\n";

    fn another_project() -> HashMap<String, String> {
        env(&[
            ("LANGFUSE_PUBLIC_KEY", "pk2"),
            ("LANGFUSE_SECRET_KEY", "sk2"),
            ("LANGFUSE_BASE_URL", "https://other"),
        ])
    }

    #[test]
    fn the_checkouts_own_keys_win_over_the_shells() {
        with_env_file("ours", OURS, |repo| {
            let keys = langfuse_env(&another_project(), &repo.join(".env")).unwrap();
            assert_eq!(keys.url("/api/x"), "https://h/api/x");
            assert_eq!(keys.authorization(), "Basic cGs6c2s=");
            assert!(
                !format!("{keys:?}").contains("sk"),
                "Debug never shows the secret"
            );
        });
    }

    #[test]
    fn keys_of_two_places_are_never_mixed() {
        with_env_file("half", "LANGFUSE_PUBLIC_KEY=pk\n", |repo| {
            let file = repo.join(".env");
            let keys = langfuse_env(&another_project(), &file).unwrap();
            assert_eq!(keys.public_key, "pk2");
            let mut rest = another_project();
            rest.remove("LANGFUSE_PUBLIC_KEY");
            assert!(langfuse_env(&rest, &file).is_none());
        });
    }

    #[test]
    fn a_server_says_whether_it_traces_and_where() {
        with_env_file("said", OURS, |repo| {
            let (keys, line) = trace_keys(&env(&[]), repo);
            assert!(keys.is_some());
            assert_eq!(line, "tracing: on, to https://h/ as pk");
            let (keys, line) = trace_keys(&env(&[(ENABLED, "false")]), repo);
            assert!(keys.is_none() && line.contains("off"), "{line}");
            let (keys, line) = trace_keys(&env(&[]), &repo.join("nowhere"));
            assert!(keys.is_none() && line.contains("off"), "{line}");
        });
    }
}
