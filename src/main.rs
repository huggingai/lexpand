use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use lexpand::{Result, model::Model};

fn run() -> Result<()> {
    let mut args = std::env::args().skip(1).collect::<Vec<_>>();
    let mut lang = "en".to_owned();
    let mut lines = false;
    loop {
        match args.first().map(String::as_str) {
            Some("--lang") => {
                if args.len() < 2 {
                    return Err("--lang needs a language code".into());
                }
                lang = args.remove(1).to_ascii_lowercase();
                args.remove(0);
            }
            Some("--lines") => {
                lines = true;
                args.remove(0);
            }
            _ => break,
        }
    }
    if args.len() != 1 {
        return Err("usage: le [--lang LANG] [--lines] QUERY".into());
    }
    if lang.is_empty()
        || !lang
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
    {
        return Err("invalid language code".into());
    }
    let query = args.remove(0);
    match query.as_str() {
        "--help" => println!(
            "Usage: le [--lang LANG] [--lines] QUERY\n\n\
             Expand a query into related terms for command-line search.\n\
             Output: one line of space-separated terms, original query first.\n\
             No trusted neighbor: return the original query only.\n\n\
             --lang LANG  restrict query lookup and results to this language (default: en).\n\
             --lines      output one complete term per line for rg -F -f.\n\
             Model: LEXPAND_MODEL, or lexpand.lxp beside this executable."
        ),
        "--version" => println!("le {}", env!("CARGO_PKG_VERSION")),
        _ if query.trim().is_empty() || query.contains(['\n', '\r', '\t']) => {
            return Err("query must be nonempty and contain no line breaks or tabs".into());
        }
        _ => {
            let path = match std::env::var_os("LEXPAND_MODEL") {
                Some(path) => PathBuf::from(path),
                None => std::env::current_exe()?.with_file_name("lexpand.lxp"),
            };
            let model = Model::read(&path)?;
            let mut output = query.clone();
            for (term, _) in model.neighbors(&query, &lang) {
                output.push(if lines { '\n' } else { ' ' });
                output.push_str(term);
            }
            let mut stdout = io::stdout().lock();
            writeln!(stdout, "{output}")?;
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("le: {message}");
            ExitCode::from(2)
        }
    }
}
