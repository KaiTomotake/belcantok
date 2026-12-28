//! End-to-end tests of the `belc` executable.
//!
//! The tests that produce an executable need Clang to be installed.

use std::{
    env::{self, consts::EXE_SUFFIX},
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

/// A temporary directory in which `belc` is run, removed when dropped.
struct Project {
    dir: PathBuf,
}

impl Project {
    fn new() -> Self {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let name = format!(
            "belc-test-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        );
        let dir = env::temp_dir().join(name);
        fs::create_dir_all(&dir).unwrap();
        Self { dir }
    }

    /// Creates a project containing the file `name` with the given content.
    fn with_file(name: &str, content: impl AsRef<[u8]>) -> Self {
        let project = Self::new();
        fs::write(project.dir.join(name), content).unwrap();
        project
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.dir.join(relative)
    }

    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_belc"));
        command.current_dir(&self.dir).env_remove("BELC_LANG");
        command
    }

    fn belc(&self, args: &[&str]) -> Output {
        self.command().args(args).output().unwrap()
    }

    /// Runs the executable `relative`, without its platform suffix, and
    /// returns what it printed.
    fn run(&self, relative: &str) -> String {
        let output = Command::new(self.path(&format!("{relative}{EXE_SUFFIX}")))
            .output()
            .unwrap();
        assert!(output.status.success());
        String::from_utf8(output.stdout).unwrap()
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn stdout(output: &Output) -> &str {
    str::from_utf8(&output.stdout).unwrap()
}

fn stderr(output: &Output) -> &str {
    str::from_utf8(&output.stderr).unwrap()
}

/// Compiles and runs `source`, and returns what the program printed.
fn evaluate(source: &str) -> String {
    let project = Project::with_file("main.belc", source);
    let output = project.belc(&["build", "main.belc"]);
    assert!(output.status.success(), "{}", stderr(&output));
    project.run("target/debug/main")
}

#[test]
fn builds_an_executable_that_prints_the_value() {
    let project = Project::with_file("main.belc", "1 + 2 * 3\n");
    let output = project.belc(&["build", "main.belc"]);
    assert!(output.status.success());
    assert_eq!(stdout(&output), "");
    assert_eq!(stderr(&output), "");
    assert_eq!(project.run("target/debug/main"), "7\n");
    assert!(project.path("target/debug/main.c").is_file());
}

#[test]
fn evaluates_programs_like_the_language_defines() {
    assert_eq!(evaluate("(1 + 2) * 3 / 4"), "2\n");
    assert_eq!(evaluate("-2 + 3 * 4"), "10\n");
    assert_eq!(evaluate("-7 / 2"), "-3\n");
    assert_eq!(evaluate("-7 % 2"), "-1\n");
    assert_eq!(evaluate("7 % -2"), "1\n");
    assert_eq!(evaluate("--5 - -5"), "10\n");
    assert_eq!(evaluate("9223372036854775807"), "9223372036854775807\n");
    assert_eq!(evaluate("-9223372036854775808"), "-9223372036854775808\n");
    assert_eq!(evaluate("-9223372036854775808 / 3 % -7"), "-2\n");
    assert_eq!(evaluate("\u{FEFF}1\u{2028}+\u{0085}1"), "2\n");
}

#[test]
fn names_the_output_after_the_source_file() {
    let project = Project::new();
    fs::create_dir(project.path("src")).unwrap();
    fs::write(project.path("src/answer.belc"), "42").unwrap();
    let output = project.belc(&["build", "src/answer.belc"]);
    assert!(output.status.success());
    assert_eq!(project.run("target/debug/answer"), "42\n");
    assert!(project.path("target/debug/answer.c").is_file());
}

#[test]
fn emits_only_the_c_source_when_asked() {
    let project = Project::with_file("main.belc", "(1 - 2) * -3");
    let output = project.belc(&["build", "main.belc", "--emit", "c"]);
    assert!(output.status.success());
    let code = fs::read_to_string(project.path("target/debug/main.c")).unwrap();
    assert!(code.contains("(INT64_C(1) - INT64_C(2)) * -INT64_C(3)"));
    assert!(
        !project
            .path(&format!("target/debug/main{EXE_SUFFIX}"))
            .exists()
    );
}

#[test]
fn accepts_exe_as_the_explicit_default() {
    let project = Project::with_file("main.belc", "1");
    assert!(
        project
            .belc(&["build", "main.belc", "--emit=exe"])
            .status
            .success()
    );
    assert_eq!(project.run("target/debug/main"), "1\n");
}

#[test]
fn writes_optimized_builds_to_the_release_directory() {
    let cases: [&[&str]; 7] = [
        &["--release"],
        &["-O1"],
        &["-O", "2"],
        &["--opt-level", "3"],
        &["--opt-level=s"],
        &["-Oz"],
        &["--emit", "c", "--release"],
    ];
    for options in cases {
        let project = Project::with_file("main.belc", "6 * 7");
        let output = project
            .command()
            .args(["build", "main.belc"])
            .args(options)
            .output()
            .unwrap();
        assert!(output.status.success(), "{options:?}: {}", stderr(&output));
        assert!(
            project.path("target/release/main.c").is_file(),
            "{options:?}"
        );
        assert!(!project.path("target/debug").exists(), "{options:?}");
        if !options.contains(&"c") {
            assert_eq!(project.run("target/release/main"), "42\n", "{options:?}");
        }
    }
}

#[test]
fn writes_unoptimized_builds_to_the_debug_directory() {
    let project = Project::with_file("main.belc", "6 * 7");
    assert!(
        project
            .belc(&["build", "main.belc", "-O0"])
            .status
            .success()
    );
    assert_eq!(project.run("target/debug/main"), "42\n");
    assert!(!project.path("target/release").exists());
}

#[test]
fn rejects_release_together_with_an_optimization_level() {
    let project = Project::with_file("main.belc", "1");
    let output = project.belc(&["build", "main.belc", "--release", "-O3"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr(&output),
        "error: `--release` cannot be used with `--opt-level <LEVEL>`\n\
         For more information, run `belc --help`.\n"
    );
    assert!(!project.path("target").exists());
}

#[test]
fn reports_all_errors_in_source_order() {
    let project = Project::with_file("main.belc", "1 / 0 + (9223372036854775807 + 1) * $\n");
    let output = project.belc(&["build", "main.belc"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), "");
    let expected = "\
error: division by zero
 --> main.belc:1:1
  |
1 | 1 / 0 + (9223372036854775807 + 1) * $
  | ^^^^^

error: the result of `+` overflows a 64-bit signed integer
 --> main.belc:1:10
  |
1 | 1 / 0 + (9223372036854775807 + 1) * $
  |          ^^^^^^^^^^^^^^^^^^^^^^^

error: unknown token `$`
 --> main.belc:1:37
  |
1 | 1 / 0 + (9223372036854775807 + 1) * $
  |                                     ^

error: expected an expression, found the end of the input
 --> main.belc:1:38
  |
1 | 1 / 0 + (9223372036854775807 + 1) * $
  |                                      ^
";
    assert_eq!(stderr(&output), expected);
    assert!(!project.path("target").exists());
}

#[test]
fn rejects_invalid_programs() {
    let cases = [
        ("", "expected an expression, found the end of the input"),
        (
            "1 2",
            "expected an operator or the end of the input, found `2`",
        ),
        ("(1", "expected `)`, found the end of the input"),
        ("007", "integer literal `007` must not start with `0`"),
        ("1\u{3000}+ 1", "unknown token `\u{3000}`"),
        (
            "9223372036854775808",
            "integer literal `9223372036854775808` is out of range for a 64-bit signed integer",
        ),
        (
            "-(9223372036854775808)",
            "integer literal `9223372036854775808` is out of range for a 64-bit signed integer",
        ),
        (
            "-9223372036854775808 % -1",
            "the result of `%` overflows a 64-bit signed integer",
        ),
        ("1 % 0", "division by zero"),
    ];
    for (source, message) in cases {
        let project = Project::with_file("main.belc", source);
        let output = project.belc(&["build", "main.belc"]);
        assert_eq!(output.status.code(), Some(1), "{source:?}");
        let first_line = stderr(&output).lines().next().unwrap();
        assert_eq!(first_line, format!("error: {message}"), "{source:?}");
    }
}

#[test]
fn displays_messages_in_japanese_when_asked() {
    let project = Project::with_file("main.belc", "1 / 0");
    let expected = "\
エラー: ゼロによる除算です
 --> main.belc:1:1
  |
1 | 1 / 0
  | ^^^^^
";
    let by_option = project.belc(&["--lang", "ja", "build", "main.belc"]);
    assert_eq!(stderr(&by_option), expected);
    let by_trailing_option = project.belc(&["build", "main.belc", "--lang=ja"]);
    assert_eq!(stderr(&by_trailing_option), expected);
    let by_variable = project
        .command()
        .env("BELC_LANG", "ja")
        .args(["build", "main.belc"])
        .output()
        .unwrap();
    assert_eq!(stderr(&by_variable), expected);
}

#[test]
fn prefers_the_language_option_to_the_variable() {
    let project = Project::with_file("main.belc", "1 / 0");
    let output = project
        .command()
        .env("BELC_LANG", "ja")
        .args(["--lang", "en", "build", "main.belc"])
        .output()
        .unwrap();
    assert!(stderr(&output).starts_with("error: division by zero\n"));
}

#[test]
fn rejects_an_unknown_language_option() {
    let project = Project::with_file("main.belc", "1");
    let output = project.belc(&["--lang", "fr", "build", "main.belc"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr(&output),
        "error: unknown language `fr` (expected `en` or `ja`)\n"
    );
    assert!(!project.path("target").exists());
}

#[test]
fn continues_in_english_with_an_unknown_language_variable() {
    let project = Project::with_file("main.belc", "1 / 0");
    let output = project
        .command()
        .env("BELC_LANG", "fr")
        .args(["build", "main.belc"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).starts_with("error: division by zero\n"));
}

#[test]
fn falls_back_to_english_without_translation_files() {
    let project = Project::with_file("main.belc", "1 / 0");
    let belc = project.path(&format!("belc{EXE_SUFFIX}"));
    fs::copy(env!("CARGO_BIN_EXE_belc"), &belc).unwrap();
    let output = Command::new(belc)
        .current_dir(&project.dir)
        .args(["--lang", "ja", "build", "main.belc"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).starts_with("error: division by zero\n"));
}

#[test]
fn reads_translation_files_next_to_the_executable() {
    let project = Project::with_file("main.belc", "1 / 0");
    let belc = project.path(&format!("belc{EXE_SUFFIX}"));
    fs::copy(env!("CARGO_BIN_EXE_belc"), &belc).unwrap();
    fs::create_dir_all(project.path("locales/ja")).unwrap();
    fs::write(
        project.path("locales/ja/belc.ftl"),
        "label-error = 誤り\nsema-division-by-zero = ゼロで割りました\n",
    )
    .unwrap();
    let output = Command::new(belc)
        .current_dir(&project.dir)
        .args(["--lang", "ja", "build", "main.belc"])
        .output()
        .unwrap();
    assert!(stderr(&output).starts_with("誤り: ゼロで割りました\n"));
}

#[test]
fn rejects_files_without_the_source_extension() {
    for name in ["main.txt", "main", "main.belc.bak"] {
        let project = Project::with_file(name, "1");
        let output = project.belc(&["build", name]);
        assert_eq!(output.status.code(), Some(1));
        assert_eq!(
            stderr(&output),
            format!("error: `{name}` does not have the `.belc` extension\n")
        );
    }
}

#[test]
fn reports_files_that_cannot_be_read() {
    let project = Project::new();
    let output = project.belc(&["build", "missing.belc"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).starts_with("error: cannot read `missing.belc`: "));
}

#[test]
fn rejects_files_that_are_not_utf8() {
    let project = Project::with_file("main.belc", [0xFF]);
    let output = project.belc(&["build", "main.belc"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stderr(&output), "error: `main.belc` is not valid UTF-8\n");
}

#[test]
fn reports_a_clang_that_cannot_be_run() {
    let project = Project::with_file("main.belc", "1");
    let clang = Path::new("no").join("such").join("clang");
    let output = project.belc(&["build", "main.belc", "--clang", clang.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1));
    let prefix = format!("error: cannot run Clang (`{}`): ", clang.display());
    assert!(stderr(&output).starts_with(&prefix));
}

#[test]
fn uses_the_clang_given_by_the_option() {
    let project = Project::with_file("main.belc", "1");
    let output = project.belc(&["build", "main.belc", "--clang", "clang"]);
    assert!(output.status.success());
    assert_eq!(project.run("target/debug/main"), "1\n");
}

#[test]
fn prints_help_in_english() {
    let project = Project::new();
    let expected = "\
Compile a source file

Usage: belc build [OPTIONS] <FILE>

Arguments:
  <FILE>  The source file to compile (`.belc`)

Options:
      --emit <KIND>        What to produce: `exe` for an executable (default), `c` for the C source only
      --release            Optimize with `-O2` and write the output to `target/release`
  -O, --opt-level <LEVEL>  The optimization level: `0` (default), `1`, `2`, `3`, `s` or `z`
      --clang <PATH>       The path of the Clang executable to use instead of `clang`
      --lang <LANG>        The language of messages: `en` (default) or `ja`
  -h, --help               Print help
";
    let output = project.belc(&["build", "--help"]);
    assert!(output.status.success());
    assert_eq!(stdout(&output), expected);
    assert_eq!(stderr(&output), "");
}

#[test]
fn prints_help_in_japanese() {
    let project = Project::new();
    let expected = "\
Belcantokコンパイラ

使い方: belc [オプション] <コマンド>

コマンド:
  build  ソースファイルをコンパイルする

オプション:
      --lang <言語>  メッセージの言語: `en`（既定）または `ja`
  -h, --help         ヘルプを表示する
";
    let output = project.belc(&["--lang", "ja", "-h"]);
    assert!(output.status.success());
    assert_eq!(stdout(&output), expected);
}

#[test]
fn prints_help_as_an_error_without_arguments() {
    let project = Project::new();
    let output = project.belc(&[]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert!(stderr(&output).starts_with("The Belcantok compiler\n"));
}

#[test]
fn reports_invalid_arguments() {
    let cases: [(&[&str], &str); 8] = [
        (&["build"], "missing required argument `<FILE>`"),
        (&["biuld"], "unknown command `biuld`"),
        (&["build", "--wat", "a.belc"], "unknown argument `--wat`"),
        (&["build", "a.belc", "b.belc"], "unknown argument `b.belc`"),
        (
            &["build", "a.belc", "--emit"],
            "`--emit <KIND>` requires a value",
        ),
        (
            &["build", "a.belc", "--emit", "o"],
            "invalid value `o` for `--emit <KIND>`",
        ),
        (
            &["build", "a.belc", "-O4"],
            "invalid value `4` for `--opt-level <LEVEL>`",
        ),
        (
            &["build", "a.belc", "-O1", "-O2"],
            "`--opt-level <LEVEL>` cannot be used more than once",
        ),
    ];
    for (args, message) in cases {
        let project = Project::new();
        let output = project.belc(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert_eq!(
            stderr(&output),
            format!("error: {message}\nFor more information, run `belc --help`.\n"),
            "{args:?}"
        );
    }
}

#[test]
fn reports_invalid_arguments_in_japanese() {
    let project = Project::new();
    let output = project.belc(&["build", "--lang", "ja", "--wat"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr(&output),
        "エラー: 不明な引数 `--wat` です\n詳しくは `belc --help` を実行してください。\n"
    );
}
