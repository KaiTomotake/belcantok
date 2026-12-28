//! The `build` command.

use std::{
    env::consts::EXE_SUFFIX,
    fmt,
    fs,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
    str::FromStr,
};

use belc_codegen::RuntimeMessages;
use belc_diag::{Diagnostic, Lang, SourceFile, Translator, render};

/// The extension of Belcantok source files.
const SOURCE_EXTENSION: &str = "belc";

/// The directory, relative to the current directory, that receives the
/// output of builds.
const OUTPUT_DIR: &str = "build";

/// What a build produces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Emit {
    /// The generated C source only.
    C,
    /// The generated C source and the executable compiled from it.
    Exe,
}

/// An optimization level passed to Clang.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OptLevel(&'static str);

impl OptLevel {
    /// The names of all levels. The first one is the default.
    pub const NAMES: [&'static str; 6] = ["0", "1", "2", "3", "s", "z"];
    /// The level selected by `--release`.
    pub const RELEASE: Self = Self("2");

    /// Returns whether the level enables any optimization.
    fn is_optimized(self) -> bool {
        self != Self::default()
    }
}

impl Default for OptLevel {
    fn default() -> Self {
        Self(Self::NAMES[0])
    }
}

impl FromStr for OptLevel {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::NAMES
            .into_iter()
            .find(|name| *name == s)
            .map(Self)
            .ok_or(())
    }
}

impl fmt::Display for OptLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

/// The options of a build.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildOptions {
    /// The source file to compile.
    pub file: PathBuf,
    /// What to produce.
    pub emit: Emit,
    /// The optimization level.
    pub level: OptLevel,
    /// The Clang executable to run.
    pub clang: PathBuf,
    /// The language of the errors the compiled program reports while it
    /// runs.
    pub runtime_lang: Lang,
}

/// Runs a build, prints the errors it finds and returns the exit code of the
/// process.
///
/// The errors of the build are displayed with `translator`. The errors the
/// compiled program reports while it runs are taken from
/// `runtime_translator`.
pub fn run(
    options: &BuildOptions,
    translator: &Translator,
    runtime_translator: &Translator,
) -> ExitCode {
    let text = |id| runtime_translator.translate(id, &[]);
    let messages = RuntimeMessages {
        error_label: text("label-error"),
        overflow: text("runtime-overflow"),
        division_by_zero: text("runtime-division-by-zero"),
        conversion: text("runtime-conversion"),
    };
    let (diagnostics, source) = match build(options, &messages) {
        Ok(()) => return ExitCode::SUCCESS,
        Err(failure) => failure,
    };
    let rendered: Vec<String> = diagnostics
        .iter()
        .map(|diagnostic| render(diagnostic, source.as_ref(), translator))
        .collect();
    eprint!("{}", rendered.join("\n"));
    ExitCode::FAILURE
}

/// The errors that made a build fail, and the source file they point into
/// once it has been read.
type Failure = (Vec<Diagnostic>, Option<SourceFile>);

fn build(options: &BuildOptions, messages: &RuntimeMessages) -> Result<(), Failure> {
    let file = &options.file;
    let stem = file
        .file_stem()
        .filter(|_| {
            file.extension()
                .is_some_and(|extension| extension == SOURCE_EXTENSION)
        })
        .ok_or_else(|| failure(Diagnostic::error("cli-invalid-extension"), file))?;
    let bytes = fs::read(file).map_err(|error| {
        failure(
            Diagnostic::error("cli-read-failed").with_arg("reason", error.to_string()),
            file,
        )
    })?;
    let text = String::from_utf8(bytes)
        .map_err(|_| failure(Diagnostic::error("cli-invalid-utf8"), file))?;
    let source = SourceFile::new(file.display().to_string(), text);

    let parsed = belc_parser::parse(&source.text);
    let checked = belc_sema::check(&parsed.program);
    let mut diagnostics = parsed.diagnostics;
    diagnostics.extend(checked.diagnostics);
    let program = match checked.program {
        Some(program) if diagnostics.is_empty() => program,
        _ => {
            // Each stage reports its errors separately. Show them in the
            // order of the source text.
            diagnostics.sort_by_key(|diagnostic| diagnostic.span.map(|span| span.start));
            return Err((diagnostics, Some(source)));
        }
    };
    // Debug builds check for errors while the program runs, release builds
    // do not.
    let code = belc_codegen::generate(
        &program,
        &belc_codegen::Options {
            checks: !options.level.is_optimized(),
            source_name: &source.name,
            source_text: &source.text,
            messages,
        },
    );

    let profile = if options.level.is_optimized() {
        "release"
    } else {
        "debug"
    };
    let out_dir = Path::new(OUTPUT_DIR).join(profile);
    let write_failed = |path: &Path, error: std::io::Error| {
        failure(
            Diagnostic::error("cli-write-failed").with_arg("reason", error.to_string()),
            path,
        )
    };
    fs::create_dir_all(&out_dir).map_err(|error| write_failed(&out_dir, error))?;
    let c_path = out_dir.join(stem).with_extension("c");
    fs::write(&c_path, code).map_err(|error| write_failed(&c_path, error))?;
    if options.emit == Emit::C {
        return Ok(());
    }

    let mut exe_name = stem.to_owned();
    exe_name.push(EXE_SUFFIX);
    let status = Command::new(&options.clang)
        .arg("-std=c23")
        // The generated code is not meant to be read as hand-written code,
        // so the warnings of Clang about its style are of no use.
        .arg("-w")
        .arg(format!("-O{}", options.level))
        .arg("-o")
        .arg(out_dir.join(exe_name))
        .arg(&c_path)
        .status()
        .map_err(|error| {
            let diagnostic = Diagnostic::error("cli-clang-not-found")
                .with_arg("clang", options.clang.display().to_string())
                .with_arg("reason", error.to_string());
            (vec![diagnostic], None)
        })?;
    if status.success() {
        Ok(())
    } else {
        Err(failure(Diagnostic::error("cli-clang-failed"), &c_path))
    }
}

/// Creates the failure of a build from an error about the file at `path`.
fn failure(diagnostic: Diagnostic, path: &Path) -> Failure {
    (
        vec![diagnostic.with_arg("path", path.display().to_string())],
        None,
    )
}
