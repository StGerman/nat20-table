//! The Langfuse keys (TS `langfuseEnv` in `game/src/tracing.ts`; AGT-16, AGT-152): the three
//! `LANGFUSE_*` variables, all from the shell if any is set there, else all from `.env` at the
//! repository root, so a key is never paired with another project's. Only these three are taken
//! from the file. Prompts ([`crate::prompts`]) and traces (CON-51) read Langfuse with them.

use std::collections::HashMap;
use std::path::Path;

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
            base64(format!("{}:{}", self.public_key, self.secret_key).as_bytes())
        )
    }

    /// `path` under the base URL, with no doubled slash.
    pub fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base_url.trim_end_matches('/'))
    }
}

/// The keys from `env` (the shell) when it sets any of the three, else from the `.env` file;
/// none unless all three are there and not empty. An unreadable file is none.
pub fn langfuse_env(env: &HashMap<String, String>, file: &Path) -> Option<LangfuseKeys> {
    let shell = KEYS
        .iter()
        .any(|k| env.get(*k).is_some_and(|v| !v.is_empty()));
    let from_file;
    let source = if shell {
        env
    } else {
        from_file = std::fs::read_to_string(file)
            .map(|t| parse_env(&t))
            .unwrap_or_default();
        &from_file
    };
    let value = |key: &str| source.get(key).filter(|v| !v.is_empty()).cloned();
    Some(LangfuseKeys {
        public_key: value(KEYS[0])?,
        secret_key: value(KEYS[1])?,
        base_url: value(KEYS[2])?,
    })
}

/// The variables the shell sets when it sets some but not all three: the one way tracing goes
/// off unasked. `(set, missing)`.
pub fn half_set_in_shell(
    env: &HashMap<String, String>,
) -> Option<(Vec<&'static str>, Vec<&'static str>)> {
    let (set, missing): (Vec<&str>, Vec<&str>) = KEYS
        .iter()
        .partition(|k| env.get(**k).is_some_and(|v| !v.is_empty()));
    (!set.is_empty() && !missing.is_empty()).then_some((set, missing))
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

/// Standard base64 with padding.
fn base64(bytes: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, b)| n | (u32::from(*b) << (16 - 8 * i)));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(ABC[((n >> (18 - 6 * i)) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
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

    #[test]
    fn the_keys_come_all_from_the_shell_or_all_from_the_file() {
        let dir = std::env::temp_dir().join(format!("langfuse-env-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join(".env");
        std::fs::write(
            &file,
            "LANGFUSE_PUBLIC_KEY=pk\nLANGFUSE_SECRET_KEY=sk\nLANGFUSE_BASE_URL=https://h/\n",
        )
        .unwrap();
        let keys = langfuse_env(&env(&[]), &file).unwrap();
        assert_eq!(keys.url("/api/x"), "https://h/api/x");
        assert_eq!(keys.authorization(), "Basic cGs6c2s=");
        // One key in the shell: the file is not read, and two are missing.
        let half = env(&[("LANGFUSE_PUBLIC_KEY", "pk2")]);
        assert!(langfuse_env(&half, &file).is_none());
        let (set, missing) = half_set_in_shell(&half).unwrap();
        assert_eq!(set, ["LANGFUSE_PUBLIC_KEY"]);
        assert_eq!(missing, ["LANGFUSE_SECRET_KEY", "LANGFUSE_BASE_URL"]);
        assert!(half_set_in_shell(&env(&[])).is_none());
        assert!(
            !format!("{keys:?}").contains("sk"),
            "Debug never shows the secret"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn base64_pads_as_the_standard_says() {
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"pk-lf-1:sk-lf-2"), "cGstbGYtMTpzay1sZi0y");
    }
}
