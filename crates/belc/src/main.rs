//! The command-line interface of the Belcantok compiler.

mod build;
mod cli;

use std::{env, ffi::OsString, process::ExitCode};

use belc_diag::{Diagnostic, Lang, Translator, render};

/// The environment variable selecting the language of messages.
const LANG_VARIABLE: &str = "BELC_LANG";

fn main() -> ExitCode {
    let args: Vec<OsString> = env::args_os().collect();
    let locales_dir = env::current_exe()
        .ok()
        .and_then(|path| Some(path.parent()?.join("locales")));
    let make_translator = |lang| Translator::new(lang, locales_dir.as_deref());

    let variable_lang = env::var(LANG_VARIABLE)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(Lang::En);
    let lang = match cli::lang_option(&args).map(|value| value.parse::<Lang>().map_err(|_| value)) {
        None => variable_lang,
        Some(Ok(lang)) => lang,
        Some(Err(value)) => {
            let diagnostic = Diagnostic::error("cli-unknown-lang").with_arg("lang", value);
            eprint!(
                "{}",
                render(&diagnostic, None, &make_translator(variable_lang))
            );
            return ExitCode::from(cli::USAGE_ERROR);
        }
    };

    let translator = make_translator(lang);
    match cli::parse(args, &translator) {
        Ok(options) => {
            let runtime_translator = make_translator(options.runtime_lang);
            build::run(&options, &translator, &runtime_translator)
        }
        Err(code) => code,
    }
}
