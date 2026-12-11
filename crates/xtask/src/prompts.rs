//! `cargo run -p xtask -- prompts pull|push [--label <labels>]` (TS `game/src/play/prompts.ts`,
//! AGT-152): the prompt files in `game/prompts/` and their Langfuse text prompts of the same name.
//! Push saves each file that differs from what the label holds as a new version with that label
//! (default `staging`; `--label staging,production` gives a new version both). Pull writes the
//! label's versions (default `production`) back to the files, with the version in the front
//! matter (push writes its new version there too), so the tuned text lands in the repo by a PR.
//! Stas's Mac only: it needs the `LANGFUSE_*` keys (shell or `.env`). `prompts parts` prints the
//! files as read, for the parity test.

use nat20_table::langfuse::{LangfuseKeys, langfuse_env, process_env};
use nat20_table::prompts::{
    PromptName, fetch_prompt, prompt_file, prompt_parts, prompts_dir, push_prompt, read_prompt_file,
};

const USAGE: &str = "usage: cargo run -p xtask -- prompts pull [--label production] | prompts push [--label staging]";

/// Runs `prompts <pull|push> [--label <labels>]`.
pub fn run(args: &[&str]) {
    if args == ["parts"] {
        return parts();
    }
    let (pull, rest) = match args {
        ["pull", rest @ ..] => (true, rest),
        ["push", rest @ ..] => (false, rest),
        _ => fail(USAGE, 2),
    };
    let labels = match rest {
        [] => if pull { "production" } else { "staging" }.to_string(),
        ["--label", value] => value.to_string(),
        [flag] if flag.starts_with("--label=") => flag["--label=".len()..].to_string(),
        _ => fail(USAGE, 2),
    };
    let labels: Vec<String> = labels.split(',').map(String::from).collect();
    if pull && labels.len() > 1 {
        fail(
            "prompts pull: one label at a time; a file holds one version",
            2,
        );
    }
    // The keys and the files come from one checkout: `$NAT20_REPO`, else the build's.
    let Some(keys) = langfuse_env(&process_env(), &nat20_table::pack::repo().join(".env")) else {
        fail(
            "prompts: the LANGFUSE_* keys are not set (shell or .env)",
            2,
        )
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a tokio runtime");
    if let Err(e) = runtime.block_on(sync(pull, &labels, &keys)) {
        fail(&e, 1);
    }
}

// DEPRECATED(CON-56): drop; `parts` serves the TS prompt test only. `pull`/`push` (F19) wait for
// their own triage.
/// Prints each prompt file as the Rust table reads it, for `game/test/prompts-parity.test.ts`:
/// its version and label, and its parts in order.
fn parts() {
    let mut out = serde_json::Map::new();
    for name in PromptName::ALL {
        let prompt = read_prompt_file(name, &prompts_dir()).unwrap_or_else(|e| fail(&e, 1));
        let parts = prompt_parts(&prompt.text).unwrap_or_else(|e| fail(&e, 1));
        out.insert(
            name.as_str().into(),
            serde_json::json!({
                "version": prompt.version,
                "label": prompt.label,
                "parts": parts.into_iter().collect::<Vec<_>>(),
            }),
        );
    }
    println!("{}", serde_json::Value::Object(out));
}

fn fail(message: &str, code: i32) -> ! {
    eprintln!("{message}");
    std::process::exit(code)
}

async fn sync(pull: bool, labels: &[String], keys: &LangfuseKeys) -> Result<(), String> {
    let client = nat20_table::http::client()?;
    let dir = prompts_dir();
    let label = &labels[0];
    for name in PromptName::ALL {
        let n = name.as_str();
        let file = read_prompt_file(name, &dir)?;
        let path = dir.join(format!("{n}.md"));
        let write = |text: &str, version: u64| {
            std::fs::write(&path, prompt_file(text, version, label))
                .map_err(|e| format!("{}: {e}", path.display()))
        };
        if pull {
            let pulled = fetch_prompt(&client, name, label, keys).await?;
            let version = pulled.version.unwrap_or_default();
            write(&pulled.text, version)?;
            let same = if pulled.text == file.text {
                ", text unchanged"
            } else {
                ""
            };
            println!("{n}: v{version} @{label}{same}");
            continue;
        }
        // Push when any label holds other text; a label no version has yet (404) counts as other.
        let mut held = Vec::new();
        for l in labels {
            match fetch_prompt(&client, name, l, keys).await {
                Ok(prompt) => held.push(Some(prompt)),
                Err(e) if e.status == Some(404) => held.push(None),
                Err(e) => return Err(e.into()),
            }
        }
        if held
            .iter()
            .all(|h| h.as_ref().is_some_and(|h| h.text == file.text))
        {
            let version = held[0].as_ref().and_then(|h| h.version).unwrap_or_default();
            println!("{n}: unchanged, v{version} @{}", labels.join(", @"));
            continue;
        }
        let version = push_prompt(&client, name, &file.text, labels, keys).await?;
        // The file records the version it now is, so a run from the files links it.
        write(&file.text, version)?;
        println!("{n}: v{version} @{}", labels.join(", @"));
    }
    Ok(())
}
