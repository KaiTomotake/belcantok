//! Command-line argument parsing.

use std::{env, ffi::OsString, path::PathBuf, process::ExitCode};

use belc_diag::{Diagnostic, Lang, Translator, render};
use clap::{
    Arg,
    ArgAction,
    Command,
    builder::PathBufValueParser,
    error::{ContextKind, ErrorKind},
};

use crate::build::{BuildOptions, Emit, OptLevel};

/// The exit code for an invalid command line.
pub const USAGE_ERROR: u8 = 2;

/// The environment variable selecting the language of the errors compiled
/// programs report while they run.
const RUNTIME_LANG_VARIABLE: &str = "BELC_RUNTIME_LANG";

/// The position in the help of the options shared by all commands, chosen so
/// that they are listed after the options of each command.
const GLOBAL_OPTIONS_ORDER: usize = 1000;

/// Returns the value of the `--lang` option in `args`, if it is given.
///
/// The language must be known before the arguments are parsed, because the
/// help and the error messages of the parser are displayed in it.
pub fn lang_option(args: &[OsString]) -> Option<String> {
    let mut args = args.iter().skip(1).map(|arg| arg.to_string_lossy());
    while let Some(arg) = args.next() {
        if arg == "--lang" {
            return args.next().map(|value| value.into_owned());
        }
        if let Some(value) = arg.strip_prefix("--lang=") {
            return Some(value.to_owned());
        }
    }
    None
}

/// Parses `args` into the options of a build.
///
/// When the arguments ask for help or are invalid, the help or an error is
/// printed and the exit code of the process is returned as an error.
pub fn parse(args: Vec<OsString>, translator: &Translator) -> Result<BuildOptions, ExitCode> {
    let matches = match command(translator).try_get_matches_from(args) {
        Ok(matches) => matches,
        Err(error) => return Err(report(&error, translator)),
    };
    let (_, build) = matches.subcommand().expect("a subcommand is required");

    // An unknown language is an error in the option, and ignored in the
    // environment variable.
    let runtime_lang = match build.get_one::<String>("runtime-lang") {
        Some(value) => value.parse::<Lang>().map_err(|_| {
            let diagnostic = Diagnostic::error("cli-unknown-lang").with_arg("lang", value);
            eprint!("{}", render(&diagnostic, None, translator));
            ExitCode::from(USAGE_ERROR)
        })?,
        None => env::var(RUNTIME_LANG_VARIABLE)
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(Lang::En),
    };
    let level = if build.get_flag("release") {
        OptLevel::RELEASE
    } else {
        match build.get_one::<String>("opt-level") {
            Some(level) => level.parse().expect("the parser only accepts valid levels"),
            None => OptLevel::default(),
        }
    };
    Ok(BuildOptions {
        file: build
            .get_one::<PathBuf>("file")
            .expect("`file` is required")
            .clone(),
        emit: match build.get_one::<String>("emit").map(String::as_str) {
            Some("c") => Emit::C,
            _ => Emit::Exe,
        },
        level,
        clang: build
            .get_one::<PathBuf>("clang")
            .expect("`clang` has a default")
            .clone(),
        runtime_lang,
    })
}

/// Builds the command-line parser with its help in the language of
/// `translator`.
fn command(translator: &Translator) -> Command {
    let text = |id: &str| translator.translate(id, &[]);
    let template = format!(
        "{{about}}\n\n{} {{usage}}\n\n{{all-args}}",
        text("cli-usage-heading")
    );
    let options = text("cli-options-heading");

    let lang = Arg::new("lang")
        .long("lang")
        .global(true)
        .display_order(GLOBAL_OPTIONS_ORDER)
        .value_name(text("cli-value-lang"))
        .help(text("cli-opt-lang"))
        .help_heading(options.clone());
    let help = Arg::new("help")
        .short('h')
        .long("help")
        .global(true)
        .display_order(GLOBAL_OPTIONS_ORDER + 1)
        .action(ArgAction::Help)
        .help(text("cli-opt-help"))
        .help_heading(options.clone());

    let build = Command::new("build")
        .about(text("cli-build-about"))
        .override_usage(text("cli-build-usage"))
        .help_template(template.clone())
        .arg(
            Arg::new("file")
                .required(true)
                .value_parser(PathBufValueParser::new())
                .value_name(text("cli-value-file"))
                .help(text("cli-arg-file"))
                .help_heading(text("cli-arguments-heading")),
        )
        .arg(
            Arg::new("emit")
                .long("emit")
                .value_parser(["c", "exe"])
                .hide_possible_values(true)
                .value_name(text("cli-value-kind"))
                .help(text("cli-opt-emit"))
                .help_heading(options.clone()),
        )
        .arg(
            Arg::new("release")
                .long("release")
                .action(ArgAction::SetTrue)
                .help(text("cli-opt-release"))
                .help_heading(options.clone()),
        )
        .arg(
            Arg::new("opt-level")
                .short('O')
                .long("opt-level")
                .value_parser(OptLevel::NAMES)
                .hide_possible_values(true)
                .conflicts_with("release")
                .value_name(text("cli-value-level"))
                .help(text("cli-opt-opt-level"))
                .help_heading(options.clone()),
        )
        .arg(
            Arg::new("clang")
                .long("clang")
                .value_parser(PathBufValueParser::new())
                .default_value("clang")
                .hide_default_value(true)
                .value_name(text("cli-value-path"))
                .help(text("cli-opt-clang"))
                .help_heading(options.clone()),
        )
        .arg(
            Arg::new("runtime-lang")
                .long("runtime-lang")
                .value_name(text("cli-value-lang"))
                .help(text("cli-opt-runtime-lang"))
                .help_heading(options.clone()),
        );

    Command::new("belc")
        .about(text("cli-about"))
        .override_usage(text("cli-usage"))
        .help_template(template)
        .disable_help_flag(true)
        .disable_help_subcommand(true)
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand_help_heading(text("cli-commands-heading"))
        .arg(lang)
        .arg(help)
        .subcommand(build)
}

/// Prints the help requested by the user or an error about the arguments,
/// and returns the exit code of the process.
fn report(error: &clap::Error, translator: &Translator) -> ExitCode {
    let context = |kind| error.get(kind).map(ToString::to_string).unwrap_or_default();
    let arg = context(ContextKind::InvalidArg);
    let value = context(ContextKind::InvalidValue);

    let diagnostic = match error.kind() {
        ErrorKind::DisplayHelp => {
            print!("{}", error.render());
            return ExitCode::SUCCESS;
        }
        ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand => {
            eprint!("{}", error.render());
            return ExitCode::from(USAGE_ERROR);
        }
        ErrorKind::UnknownArgument => Diagnostic::error("cli-arg-unknown").with_arg("arg", arg),
        ErrorKind::InvalidSubcommand => Diagnostic::error("cli-arg-unknown-command")
            .with_arg("command", context(ContextKind::InvalidSubcommand)),
        ErrorKind::InvalidValue if value.is_empty() => {
            Diagnostic::error("cli-arg-missing-value").with_arg("arg", arg)
        }
        ErrorKind::InvalidValue => Diagnostic::error("cli-arg-invalid-value")
            .with_arg("value", value)
            .with_arg("arg", arg),
        ErrorKind::ArgumentConflict => {
            let prior = context(ContextKind::PriorArg);
            if prior == arg {
                Diagnostic::error("cli-arg-repeated").with_arg("arg", arg)
            } else {
                Diagnostic::error("cli-arg-conflict")
                    .with_arg("arg", arg)
                    .with_arg("other", prior)
            }
        }
        ErrorKind::MissingRequiredArgument => {
            Diagnostic::error("cli-arg-missing").with_arg("arg", arg)
        }
        ErrorKind::MissingSubcommand => Diagnostic::error("cli-arg-missing-command"),
        _ => Diagnostic::error("cli-arg-invalid"),
    };
    eprint!("{}", render(&diagnostic, None, translator));
    eprintln!("{}", translator.translate("cli-arg-hint", &[]));
    ExitCode::from(USAGE_ERROR)
}
