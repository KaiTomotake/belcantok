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

    /// Runs the executable `relative`, without its platform suffix.
    fn run_output(&self, relative: &str) -> Output {
        Command::new(self.path(&format!("{relative}{EXE_SUFFIX}")))
            .output()
            .unwrap()
    }

    /// Runs the executable `relative`, without its platform suffix, and
    /// returns what it printed.
    fn run(&self, relative: &str) -> String {
        let output = self.run_output(relative);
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

/// A program that does nothing.
const MINIMAL: &str = "fn main() { }\n";

/// A program that prints 42.
const ANSWER: &str = "fn main() { print 6 * 7; }\n";

/// A program whose only error is a division by zero found at compile time.
const DIVISION_BY_ZERO: &str = "fn main() { print 1 / 0; }";

/// Compiles and runs `source` in a debug build, and returns the result of
/// running it.
fn run_debug(source: &str) -> Output {
    let project = Project::with_file("main.belc", source);
    let output = project.belc(&["build", "main.belc"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stderr(&output), "");
    project.run_output("build/debug/main")
}

/// Compiles and runs `source` in a release build, and returns what the
/// program printed.
fn run_release(source: &str) -> String {
    let project = Project::with_file("main.belc", source);
    let output = project.belc(&["build", "main.belc", "--release"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stderr(&output), "");
    project.run("build/release/main")
}

/// Compiles and runs `source`, and returns what the program printed. The
/// program must behave the same in debug and release builds.
fn run(source: &str) -> String {
    let debug = run_debug(source);
    assert!(debug.status.success(), "{}", stderr(&debug));
    let printed = stdout(&debug).to_owned();
    assert_eq!(run_release(source), printed);
    printed
}

/// Returns what a program that prints the expression `expr` prints.
fn evaluate(expr: &str) -> String {
    run(&format!("fn main() {{ print {expr}; }}"))
}

/// Runs the statements `body` in the `main` function of a debug build and
/// returns what the program printed and the error it stopped with.
fn fail(body: &str) -> (String, String) {
    let output = run_debug(&format!("fn main() {{\n{body}\n}}\n"));
    assert!(!output.status.success());
    (stdout(&output).to_owned(), stderr(&output).to_owned())
}

#[test]
fn builds_an_executable_that_prints_values() {
    let project = Project::with_file("main.belc", "fn main() { print 1 + 2 * 3; }\n");
    let output = project.belc(&["build", "main.belc"]);
    assert!(output.status.success());
    assert_eq!(stdout(&output), "");
    assert_eq!(stderr(&output), "");
    assert_eq!(project.run("build/debug/main"), "7\n");
    assert!(project.path("build/debug/main.c").is_file());
}

#[test]
fn evaluates_arithmetic_like_the_language_defines() {
    assert_eq!(evaluate("(1 + 2) * 3 / 4"), "2\n");
    assert_eq!(evaluate("-2 + 3 * 4"), "10\n");
    assert_eq!(evaluate("-7 / 2"), "-3\n");
    assert_eq!(evaluate("-7 % 2"), "-1\n");
    assert_eq!(evaluate("7 % -2"), "1\n");
    assert_eq!(evaluate("--5 - -5"), "10\n");
    assert_eq!(evaluate("2147483647"), "2147483647\n");
    assert_eq!(evaluate("-2147483648"), "-2147483648\n");
    assert_eq!(evaluate("-2147483648 / 3 % -5"), "-2\n");
    assert_eq!(
        run("\u{FEFF}fn main() { print 1\u{2028}+\u{0085}1; }"),
        "2\n"
    );
}

#[test]
fn prints_values_of_every_type() {
    let source = "fn main() {
        print -128i8; print 127i8; print -32768i16; print 32767i16;
        print -2147483648i32; print 2147483647i32;
        print -9223372036854775808i64; print 9223372036854775807i64;
        print 255u8; print 65535u16; print 4294967295u32; print 18446744073709551615u64;
        print true; print false;
    }";
    assert_eq!(
        run(source),
        "-128\n127\n-32768\n32767\n-2147483648\n2147483647\n-9223372036854775808\n\
         9223372036854775807\n255\n65535\n4294967295\n18446744073709551615\ntrue\nfalse\n"
    );
}

#[test]
fn evaluates_comparisons_and_logic() {
    assert_eq!(evaluate("1 < 2"), "true\n");
    assert_eq!(evaluate("2 <= 1"), "false\n");
    assert_eq!(evaluate("3 > 2 && 2 >= 2"), "true\n");
    assert_eq!(evaluate("1 == 2 || 1 != 2"), "true\n");
    assert_eq!(evaluate("!(1 == 1)"), "false\n");
    assert_eq!(evaluate("(1 < 2) == (2 < 1)"), "false\n");
    assert_eq!(evaluate("true != false"), "true\n");
    assert_eq!(evaluate("false || true && false"), "false\n");
    assert_eq!(evaluate("200u8 > 100u8"), "true\n");
    assert_eq!(evaluate("-1i8 < 1i8"), "true\n");
    assert_eq!(
        evaluate("18446744073709551615u64 > 9223372036854775808u64"),
        "true\n"
    );
}

#[test]
fn converts_between_types() {
    assert_eq!(evaluate("100 as int8"), "100\n");
    assert_eq!(evaluate("-5i8 as int64 * 2i64"), "-10\n");
    assert_eq!(evaluate("255u8 as int"), "255\n");
    assert_eq!(evaluate("true as int + (false as int)"), "1\n");
    assert_eq!(evaluate("5 as bool"), "true\n");
    assert_eq!(evaluate("0u64 as bool"), "false\n");
    assert_eq!(evaluate("7 as int"), "7\n");
    let source = "type Meters = int64;
        fn double(m: Meters) -> Meters { return m * 2i64; }
        fn main() { let x: int = 21; print double(x as Meters); }";
    assert_eq!(run(source), "42\n");
}

#[test]
fn runs_variables_and_control_flow() {
    let source = "fn main() {
        let x = 1;
        let y: int = x + 1;
        x = y * 10;
        x += 5; x -= 1; x *= 2; x /= 3; x %= 7;
        print x;
        let x = x == 2;
        print x;
        if x { print 1; } elif y == 2 { print 2; } else { print 3; }
        if !x { print 4; } elif y == 2 { print 5; } else { print 6; }
        if !x { print 7; } elif y == 3 { print 8; } else { print 9; }
        let n = 0;
        while n < 10 {
            n += 1;
            if n % 2 == 0 { continue; }
            if n > 6 { break; }
            print n;
        }
        if true { let n = 100; print n; }
        print n;
    }";
    assert_eq!(run(source), "2\ntrue\n1\n5\n9\n1\n3\n5\n100\n7\n");
}

#[test]
fn runs_for_loops() {
    let source = "fn main() {
        for i in 0..3 { print i; }
        for i in 1..=3 { print i; }
        for i in 5..5 { print 100; }
        for i in 6..=5 { print 101; }
        for i in 3..1 { print 102; }
        for i in 254u8..=255u8 { print i; }
        for i in 126i8..127i8 { print i; }
        let count = 0;
        for i in 0..10 { i += 2; count += 1; }
        print count;
        for i in 0..=9 {
            if i == 1 { continue; }
            if i == 3 { i = 8; continue; }
            if i == 9 { i = 100; }
            print i;
        }
        for i in 0..10 { if i == 2 { break; } print i; }
        let n = 3;
        for i in 0..n { n = 100; print i; }
        for i in 0..3 { let i = true; print i; }
    }";
    assert_eq!(
        run(source),
        "0\n1\n2\n1\n2\n3\n254\n255\n126\n4\n0\n2\n100\n0\n1\n0\n1\n2\ntrue\ntrue\ntrue\n"
    );
}

#[test]
fn runs_functions() {
    let source = "
        fn main() {
            print fib(20);
            print is_even(10);
            show(gcd(48u64, 18u64));
            print add(1i8, 2i8) as int + twice(20);
            nothing();
        }
        fn fib(n: int) -> int { if n < 2 { return n; } return fib(n - 1) + fib(n - 2); }
        fn is_even(n: int) -> bool { if n == 0 { return true; } return is_odd(n - 1); }
        fn is_odd(n: int) -> bool { if n == 0 { return false; } return is_even(n - 1); }
        fn gcd(a: uint64, b: uint64) -> uint64 {
            while b != 0u64 { let rest = a % b; a = b; b = rest; }
            return a;
        }
        fn show(value: uint64) { print value; return; }
        fn add(a: int8, b: int8) -> int8 { return a + b; }
        fn twice(n: int) -> int { n *= 2; return n; }
        fn nothing() { }
    ";
    assert_eq!(run(source), "6765\ntrue\n6\n43\n");
}

#[test]
fn accepts_names_that_are_special_in_c() {
    let source = "
        type char = int8;
        fn printf(double: int, int32_t: char) -> int { let tmp0 = double; return tmp0 + (int32_t as int); }
        fn abort() -> int { return 1; }
        fn main() { let main = printf(40, 1i8) + abort(); print main; }
    ";
    assert_eq!(run(source), "42\n");
}

#[test]
fn evaluates_operands_from_left_to_right() {
    let source = "
        fn show(n: int) -> int { print n; return n; }
        fn three(a: int, b: int, c: int) -> int { return a + b + c; }
        fn main() {
            print show(1) + show(2) * show(3);
            print show(4) - (show(5) - show(6));
            print three(show(7), show(8), show(9));
            print show(10) < show(11);
            print (show(12) + 1) / (show(13) - show(14) + 2);
            print three(show(15), 0, show(16)) as int64 + (show(17) as int64);
            let x = 0;
            x += show(18) * show(19);
            print x;
        }
    ";
    assert_eq!(
        run(source),
        "1\n2\n3\n7\n4\n5\n6\n5\n7\n8\n9\n24\n10\n11\ntrue\n12\n13\n14\n13\n15\n16\n17\n48\n\
         18\n19\n342\n"
    );
}

#[test]
fn skips_the_right_operand_when_the_left_one_decides() {
    let source = "
        fn show(n: int, value: bool) -> bool { print n; return value; }
        fn positive(n: int) -> bool { print n; return n > 0; }
        fn main() {
            print show(1, false) && show(2, true);
            print show(3, true) && show(4, false);
            print show(5, true) || show(6, false);
            print show(7, false) || show(8, true);
            print show(9, false) && positive(1 / zero());
            print show(10, true) || show(11, true) && show(12, true);
            let d = 0;
            if d != 0 && 10 / d > 1 { print 100; } else { print 200; }
            while show(13, false) || positive(d - 1 + d) { d = 1; }
        }
        fn zero() -> int { return 0; }
    ";
    assert_eq!(
        run(source),
        "1\nfalse\n3\n4\nfalse\n5\ntrue\n7\n8\ntrue\n9\nfalse\n10\ntrue\n200\n13\n-1\n"
    );
}

#[test]
fn evaluates_conditions_again_before_every_iteration() {
    let source = "
        fn below(n: int, limit: int) -> bool { print n; return n < limit; }
        fn main() {
            let n = 0;
            while below(n, 2) && below(n * 10, 15) { n += 1; if n == 1 { continue; } }
            if below(5, 1) { } elif below(6, 1) && below(7 * n, 1) { } elif below(8, 9) { print n; }
        }
    ";
    assert_eq!(run(source), "0\n0\n1\n10\n2\n5\n6\n8\n2\n");
}

#[test]
fn returns_the_value_of_main_as_the_exit_code() {
    let project = Project::with_file("main.belc", "fn main() -> int { print 1; return 3; }");
    assert!(project.belc(&["build", "main.belc"]).status.success());
    let output = project.run_output("build/debug/main");
    assert_eq!(output.status.code(), Some(3));
    assert_eq!(stdout(&output), "1\n");
    assert_eq!(run("fn main() -> int { return 0; }"), "");
    assert_eq!(run("fn main() { return; }"), "");
}

#[test]
fn stops_on_overflow_in_debug_builds() {
    let cases = [
        ("let a = 2147483647; print a + 1;", "2:27"),
        ("let a = -2147483648;\nprint a - 1;", "3:7"),
        ("let a = 65536; print a * a;", "2:22"),
        ("let a = -2147483648; print -a;", "2:28"),
        ("let a = -128i8; print a / -1i8;", "2:23"),
        ("let a = -128i8; print a % -1i8;", "2:23"),
        ("let a = 255u8; print a + 1u8;", "2:22"),
        ("let a = 0u64; print a - 1u64;", "2:21"),
        ("let a = 127i8; a += 1i8;", "2:16"),
        (
            "let a = 9223372036854775807i64; print 1i64 * (a + 1i64);",
            "2:47",
        ),
    ];
    for (body, position) in cases {
        let (printed, error) = fail(body);
        assert_eq!(printed, "", "{body}");
        assert_eq!(
            error,
            format!("main.belc:{position}: error: integer overflow\n"),
            "{body}"
        );
    }
}

#[test]
fn stops_on_division_by_zero_in_debug_builds() {
    for (body, position) in [
        ("let a = 0; print 1 / a;", "2:18"),
        ("let a = 0u8; print 1u8 % a;", "2:20"),
        ("let a = 5; a /= a - a;", "2:12"),
    ] {
        let (_, error) = fail(body);
        assert_eq!(
            error,
            format!("main.belc:{position}: error: division by zero\n"),
            "{body}"
        );
    }
}

#[test]
fn stops_on_conversions_out_of_range_in_debug_builds() {
    for body in [
        "let a = 300; print a as uint8;",
        "let a = -1; print a as uint64;",
        "let a = 128u8; print a as int8;",
        "let a = 4294967296i64; print a as uint;",
        "let a = 18446744073709551615u64; print a as int64;",
    ] {
        let position = body.find("a as").unwrap() + 1;
        let (_, error) = fail(body);
        assert_eq!(
            error,
            format!(
                "main.belc:2:{position}: error: the value is out of range for the type it is \
                 converted to\n"
            ),
            "{body}"
        );
    }
}

#[test]
fn prints_everything_before_stopping_on_an_error() {
    let (printed, error) = fail(
        "print 1;\nprint show(2) + (show(3) + 2147483647);\nprint 4;\n}\n\
         fn show(n: int) -> int { print n; return n;",
    );
    assert_eq!(printed, "1\n2\n3\n");
    assert_eq!(error, "main.belc:3:18: error: integer overflow\n");
}

#[test]
fn wraps_around_in_release_builds() {
    let source = "
        fn i8(x: int8) -> int8 { return x; }
        fn main() {
            print i8(127i8) + 1i8;
            print i8(-128i8) - 1i8;
            print i8(100i8) * 3i8;
            print -i8(-128i8);
            print i8(-128i8) / -1i8;
            print i8(-128i8) % -1i8;
            let u = 65535u16;
            print u * u;
            print u + 1u16;
            let a = 2147483647;
            a += 1;
            print a;
            let b = 9223372036854775807i64;
            print b + 1i64;
            print b * 2i64;
            let c = 0u64;
            print c - 1u64;
            let d = 300;
            print d as uint8;
            print -d as uint64;
            print (d + 65236) as int16;
        }
    ";
    assert_eq!(
        run_release(source),
        "-128\n127\n44\n-128\n-128\n0\n1\n0\n-2147483648\n-9223372036854775808\n-2\n\
         18446744073709551615\n44\n18446744073709551316\n0\n"
    );
}

#[test]
fn reports_run_time_errors_in_the_chosen_language() {
    let project = Project::with_file("main.belc", "fn main() { let a = 0; print 1 / a; }");
    let japanese = "main.belc:1:30: エラー: ゼロによる除算です\n";
    let english = "main.belc:1:30: error: division by zero\n";
    let error_with = |args: &[&str], variable: Option<&str>| {
        let mut command = project.command();
        command.args(["build", "main.belc"]).args(args);
        if let Some(value) = variable {
            command.env("BELC_RUNTIME_LANG", value);
        }
        let output = command.output().unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        stderr(&project.run_output("build/debug/main")).to_owned()
    };
    assert_eq!(error_with(&[], None), english);
    assert_eq!(error_with(&["--runtime-lang", "ja"], None), japanese);
    assert_eq!(error_with(&["--runtime-lang=ja"], None), japanese);
    assert_eq!(error_with(&[], Some("ja")), japanese);
    assert_eq!(error_with(&["--runtime-lang", "en"], Some("ja")), english);
    assert_eq!(error_with(&[], Some("fr")), english);
    // The language of the compiler does not change the compiled program.
    assert_eq!(error_with(&["--lang", "ja"], None), english);
}

#[test]
fn rejects_an_unknown_run_time_language_option() {
    let project = Project::with_file("main.belc", MINIMAL);
    let output = project.belc(&["build", "main.belc", "--runtime-lang", "fr"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr(&output),
        "error: unknown language `fr` (expected `en` or `ja`)\n"
    );
    assert!(!project.path("build").exists());
}

#[test]
fn shows_the_given_path_in_run_time_errors() {
    let project = Project::new();
    fs::create_dir(project.path("src")).unwrap();
    fs::write(
        project.path("src/main.belc"),
        "fn main() {\n    let 名前 = 0;\n}\n",
    )
    .unwrap();
    fs::write(
        project.path("src/main.belc"),
        "fn main() {\n    let a = 0;\n    print 1 % a;\n}\n",
    )
    .unwrap();
    let path = Path::new("src").join("main.belc");
    let output = project.belc(&["build", path.to_str().unwrap()]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        stderr(&project.run_output("build/debug/main")),
        format!("{}:3:11: error: division by zero\n", path.display())
    );
}

#[test]
fn names_the_output_after_the_source_file() {
    let project = Project::new();
    fs::create_dir(project.path("src")).unwrap();
    fs::write(project.path("src/answer.belc"), ANSWER).unwrap();
    let output = project.belc(&["build", "src/answer.belc"]);
    assert!(output.status.success());
    assert_eq!(project.run("build/debug/answer"), "42\n");
    assert!(project.path("build/debug/answer.c").is_file());
}

#[test]
fn emits_only_the_c_source_when_asked() {
    let project = Project::with_file("main.belc", "fn main() { print (1 - 2) * -3; }");
    let output = project.belc(&["build", "main.belc", "--emit", "c"]);
    assert!(output.status.success());
    let code = fs::read_to_string(project.path("build/debug/main.c")).unwrap();
    assert!(code.contains(
        "belc_mul_i32(belc_sub_i32(INT32_C(1), INT32_C(2), \"main.belc:1:20\"), -INT32_C(3), \
         \"main.belc:1:19\")"
    ));
    assert!(
        !project
            .path(&format!("build/debug/main{EXE_SUFFIX}"))
            .exists()
    );
}

#[test]
fn accepts_exe_as_the_explicit_default() {
    let project = Project::with_file("main.belc", ANSWER);
    assert!(
        project
            .belc(&["build", "main.belc", "--emit=exe"])
            .status
            .success()
    );
    assert_eq!(project.run("build/debug/main"), "42\n");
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
        let project = Project::with_file("main.belc", ANSWER);
        let output = project
            .command()
            .args(["build", "main.belc"])
            .args(options)
            .output()
            .unwrap();
        assert!(output.status.success(), "{options:?}: {}", stderr(&output));
        assert!(
            project.path("build/release/main.c").is_file(),
            "{options:?}"
        );
        assert!(!project.path("build/debug").exists(), "{options:?}");
        if !options.contains(&"c") {
            assert_eq!(project.run("build/release/main"), "42\n", "{options:?}");
        }
    }
}

#[test]
fn checks_at_run_time_only_in_debug_builds() {
    let source = "fn main() { let a = 2147483647; print a + 1; }";
    for (options, checked) in [
        (&["-O0"][..], true),
        (&[][..], true),
        (&["-O1"][..], false),
        (&["-Os"][..], false),
        (&["--release"][..], false),
    ] {
        let project = Project::with_file("main.belc", source);
        let output = project
            .command()
            .args(["build", "main.belc", "--emit", "c"])
            .args(options)
            .output()
            .unwrap();
        assert!(output.status.success(), "{options:?}");
        let directory = if checked { "debug" } else { "release" };
        let code = fs::read_to_string(project.path(&format!("build/{directory}/main.c"))).unwrap();
        assert_eq!(code.contains("belc_fail"), checked, "{options:?}");
    }
}

#[test]
fn writes_unoptimized_builds_to_the_debug_directory() {
    let project = Project::with_file("main.belc", ANSWER);
    assert!(
        project
            .belc(&["build", "main.belc", "-O0"])
            .status
            .success()
    );
    assert_eq!(project.run("build/debug/main"), "42\n");
    assert!(!project.path("build/release").exists());
}

#[test]
fn rejects_release_together_with_an_optimization_level() {
    let project = Project::with_file("main.belc", MINIMAL);
    let output = project.belc(&["build", "main.belc", "--release", "-O3"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr(&output),
        "error: `--release` cannot be used with `--opt-level <LEVEL>`\n\
         For more information, run `belc --help`.\n"
    );
    assert!(!project.path("build").exists());
}

#[test]
fn reports_all_errors_in_source_order() {
    let project = Project::with_file(
        "main.belc",
        "fn main() {\n    print 1 / 0 + (2147483647 + 1) * $;\n    print x\n}\n",
    );
    let output = project.belc(&["build", "main.belc"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), "");
    let expected = "\
error: division by zero
 --> main.belc:2:11
  |
2 |     print 1 / 0 + (2147483647 + 1) * $;
  |           ^^^^^

error: the result of `+` overflows `int`
 --> main.belc:2:20
  |
2 |     print 1 / 0 + (2147483647 + 1) * $;
  |                    ^^^^^^^^^^^^^^

error: unknown token `$`
 --> main.belc:2:38
  |
2 |     print 1 / 0 + (2147483647 + 1) * $;
  |                                      ^

error: expected an expression, found `;`
 --> main.belc:2:39
  |
2 |     print 1 / 0 + (2147483647 + 1) * $;
  |                                       ^

error: expected `;`, found `}`
 --> main.belc:4:1
  |
4 | }
  | ^
";
    assert_eq!(stderr(&output), expected);
    assert!(!project.path("build").exists());
}

#[test]
fn rejects_invalid_programs() {
    let cases = [
        ("", "the program has no `main` function"),
        ("print 1;", "expected `fn` or `type`, found `print`"),
        ("fn main() { print (1; }", "expected `)`, found `;`"),
        (
            "fn main() { print 007; }",
            "integer literal `007` must not start with `0`",
        ),
        (
            "fn main() { print 1\u{3000}+ 1; }",
            "unknown token `\u{3000}`",
        ),
        (
            "fn main() { print 1int; }",
            "unknown integer literal suffix `int` (expected `i8`, `i16`, `i32`, `i64`, `u8`, \
             `u16`, `u32` or `u64`)",
        ),
        (
            "fn main() { print 2147483648; }",
            "integer literal `2147483648` is out of range for `int`",
        ),
        (
            "fn main() { print -(2147483648); }",
            "integer literal `2147483648` is out of range for `int`",
        ),
        (
            "fn main() { print -128i8 % -1i8; }",
            "the result of `%` overflows `int8`",
        ),
        ("fn main() { print 1 % 0; }", "division by zero"),
        (
            "fn main() { print 300 as uint8; }",
            "the value `300` is out of range for `uint8`",
        ),
        (
            "fn main() { print -1u8; }",
            "`-` cannot be applied to the unsigned type `uint8`",
        ),
        (
            "fn main() { print 1 < 2 < 3; }",
            "comparison operators cannot be chained",
        ),
        (
            "fn main() { if true { } else if false { } }",
            "`else if` is not allowed; use `elif`",
        ),
        (
            "fn main() { let x: int64 = 1; }",
            "expected a value of type `int64`, found `int`",
        ),
        (
            "fn main() { print 1i8 + 1; }",
            "the operands of `+` have different types: `int8` and `int`",
        ),
        (
            "fn main() { if 1 { } }",
            "a condition must be of type `bool`, found `int`",
        ),
        (
            "fn f() -> int { } fn main() { }",
            "function `f` must return a value of type `int` on every path",
        ),
        (
            "fn f() -> int { while true { return 1; } } fn main() { }",
            "function `f` must return a value of type `int` on every path",
        ),
        (
            "fn main() { break; }",
            "`break` can only be used inside a loop",
        ),
        ("fn main() { let int = 1; }", "expected a name, found `int`"),
        ("fn main() { print x; }", "undefined variable `x`"),
        ("fn main() { f(); }", "undefined function `f`"),
        (
            "fn main() { let x = 1; x(); }",
            "`x` is a variable, not a function",
        ),
        (
            "fn main() { f(1,); } fn f(a: int, b: int) { }",
            "expected an expression, found `)`",
        ),
        ("fn main(a: int) { }", "`main` must not have parameters"),
        (
            "fn main() -> bool { return true; }",
            "`main` must return `int` or nothing, found `bool`",
        ),
        ("fn main() { let 名前 = 1; }", "unknown token `名前`"),
    ];
    for (source, message) in cases {
        let project = Project::with_file("main.belc", source);
        let output = project.belc(&["build", "main.belc"]);
        assert_eq!(output.status.code(), Some(1), "{source:?}");
        let first_line = stderr(&output).lines().next().unwrap();
        assert_eq!(first_line, format!("error: {message}"), "{source:?}");
        assert!(!project.path("build").exists(), "{source:?}");
    }
}

#[test]
fn displays_messages_in_japanese_when_asked() {
    let project = Project::with_file("main.belc", DIVISION_BY_ZERO);
    let expected = "\
エラー: ゼロによる除算です
 --> main.belc:1:19
  |
1 | fn main() { print 1 / 0; }
  |                   ^^^^^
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
fn translates_every_compile_error_into_japanese() {
    let project = Project::with_file(
        "main.belc",
        "fn main() { let x: int64 = 1; if x { } print 1int + 2 < 3 < 4; }",
    );
    let output = project.belc(&["build", "main.belc", "--lang", "ja"]);
    let messages: Vec<&str> = stderr(&output)
        .lines()
        .filter(|line| line.starts_with("エラー"))
        .collect();
    assert_eq!(
        messages,
        [
            "エラー: 型 `int64` の値が必要ですが、`int` が見つかりました",
            "エラー: 条件の型は `bool` でなければなりませんが、`int64` が見つかりました",
            "エラー: 整数リテラルの接尾辞 `int` は不明です（`i8`、`i16`、`i32`、`i64`、`u8`、`u16`、\
             `u32`、`u64` のいずれかを指定してください）",
            "エラー: 比較演算子を続けて書くことはできません",
        ]
    );
}

#[test]
fn prefers_the_language_option_to_the_variable() {
    let project = Project::with_file("main.belc", DIVISION_BY_ZERO);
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
    let project = Project::with_file("main.belc", MINIMAL);
    let output = project.belc(&["--lang", "fr", "build", "main.belc"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr(&output),
        "error: unknown language `fr` (expected `en` or `ja`)\n"
    );
    assert!(!project.path("build").exists());
}

#[test]
fn continues_in_english_with_an_unknown_language_variable() {
    let project = Project::with_file("main.belc", DIVISION_BY_ZERO);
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
    let project = Project::with_file("main.belc", DIVISION_BY_ZERO);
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
    let project = Project::with_file("main.belc", DIVISION_BY_ZERO);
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
        let project = Project::with_file(name, MINIMAL);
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
    let project = Project::with_file("main.belc", ANSWER);
    let clang = Path::new("no").join("such").join("clang");
    let output = project.belc(&["build", "main.belc", "--clang", clang.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1));
    let prefix = format!("error: cannot run Clang (`{}`): ", clang.display());
    assert!(stderr(&output).starts_with(&prefix));
}

#[test]
fn uses_the_clang_given_by_the_option() {
    let project = Project::with_file("main.belc", ANSWER);
    let output = project.belc(&["build", "main.belc", "--clang", "clang"]);
    assert!(output.status.success());
    assert_eq!(project.run("build/debug/main"), "42\n");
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
      --emit <KIND>          What to produce: `exe` for an executable (default), `c` for the C source only
      --release              Optimize with `-O2` and write the output to `build/release`
  -O, --opt-level <LEVEL>    The optimization level: `0` (default), `1`, `2`, `3`, `s` or `z`
      --clang <PATH>         The path of the Clang executable to use instead of `clang`
      --runtime-lang <LANG>  The language of the errors the compiled program reports while it runs: `en` (default) or `ja`
      --lang <LANG>          The language of the messages of the compiler: `en` (default) or `ja`
  -h, --help                 Print help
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
      --lang <言語>  コンパイラのメッセージの言語: `en`（既定）または `ja`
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
