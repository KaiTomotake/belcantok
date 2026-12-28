use std::{error::Error, fmt, fs, path::Path, str::FromStr};

use fluent::{FluentArgs, FluentBundle, FluentResource, FluentValue};

/// The English messages, used when a translation file cannot be read.
const EMBEDDED_ENGLISH: &str = include_str!("../locales/en/belc.ftl");

/// The name of the translation file inside each language directory.
const FILE_NAME: &str = "belc.ftl";

/// A language in which the compiler can display its messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    /// English.
    En,
    /// Japanese.
    Ja,
}

impl Lang {
    /// Returns the language code, which is also the name of the directory
    /// holding the translation file of the language.
    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Ja => "ja",
        }
    }
}

/// The error returned when a language code is not supported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownLangError;

impl fmt::Display for UnknownLangError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("unknown language code")
    }
}

impl Error for UnknownLangError {}

impl FromStr for Lang {
    type Err = UnknownLangError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "en" => Ok(Self::En),
            "ja" => Ok(Self::Ja),
            _ => Err(UnknownLangError),
        }
    }
}

type Bundle = FluentBundle<FluentResource>;

/// Produces the text of messages in one language.
///
/// Messages are read at run time from `<locales_dir>/<lang>/belc.ftl`. When
/// that file is missing or cannot be read, or when it lacks a message, the
/// English text embedded in the compiler is used instead.
pub struct Translator {
    primary: Option<Bundle>,
    fallback: Bundle,
}

impl Translator {
    /// Creates a translator for `lang`, looking for translation files under
    /// `locales_dir`.
    pub fn new(lang: Lang, locales_dir: Option<&Path>) -> Self {
        let primary = locales_dir
            .map(|dir| dir.join(lang.code()).join(FILE_NAME))
            .and_then(|path| fs::read_to_string(path).ok())
            .and_then(|text| bundle(lang, text));
        let fallback = bundle(Lang::En, EMBEDDED_ENGLISH.to_owned())
            .expect("the embedded English messages are valid");
        Self { primary, fallback }
    }

    /// Returns the text of the message `id` with `args` substituted.
    ///
    /// If no message has this identifier, the identifier itself is returned.
    pub fn translate(&self, id: &str, args: &[(&str, String)]) -> String {
        self.primary
            .iter()
            .chain([&self.fallback])
            .find_map(|bundle| format(bundle, id, args))
            .unwrap_or_else(|| id.to_owned())
    }
}

/// Builds a bundle from the text of a translation file, or returns `None` if
/// the text is not valid.
fn bundle(lang: Lang, text: String) -> Option<Bundle> {
    let resource = FluentResource::try_new(text).ok()?;
    let locale = lang.code().parse().expect("language codes are valid");
    let mut bundle = FluentBundle::new(vec![locale]);
    bundle.set_use_isolating(false);
    bundle.add_resource(resource).ok()?;
    Some(bundle)
}

/// Formats the message `id` from `bundle`, or returns `None` if the bundle
/// cannot produce it.
fn format(bundle: &Bundle, id: &str, args: &[(&str, String)]) -> Option<String> {
    let pattern = bundle.get_message(id)?.value()?;
    let mut fluent_args = FluentArgs::new();
    for (name, value) in args {
        fluent_args.set(*name, FluentValue::from(value.as_str()));
    }
    let mut errors = Vec::new();
    let text = bundle.format_pattern(pattern, Some(&fluent_args), &mut errors);
    errors.is_empty().then(|| text.into_owned())
}

#[cfg(test)]
mod tests {
    use std::{env, process};

    use super::*;

    fn locales_dir() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("locales")
    }

    #[test]
    fn parses_language_codes() {
        assert_eq!("en".parse(), Ok(Lang::En));
        assert_eq!("ja".parse(), Ok(Lang::Ja));
        assert_eq!("fr".parse::<Lang>(), Err(UnknownLangError));
    }

    #[test]
    fn uses_embedded_english_without_files() {
        let translator = Translator::new(Lang::En, None);
        assert_eq!(translator.translate("label-error", &[]), "error");
    }

    #[test]
    fn reads_translation_files() {
        let translator = Translator::new(Lang::Ja, Some(&locales_dir()));
        assert_eq!(translator.translate("label-error", &[]), "エラー");
    }

    #[test]
    fn falls_back_to_english_when_the_file_is_missing() {
        let missing = env::temp_dir().join(format!("belc-diag-missing-{}", process::id()));
        let translator = Translator::new(Lang::Ja, Some(&missing));
        assert_eq!(translator.translate("label-error", &[]), "error");
    }

    #[test]
    fn substitutes_arguments() {
        let translator = Translator::new(Lang::En, None);
        let text = translator.translate("lex-unknown-token", &[("text", "$".to_owned())]);
        assert_eq!(text, "unknown token `$`");
    }

    #[test]
    fn returns_the_identifier_of_unknown_messages() {
        let translator = Translator::new(Lang::En, None);
        assert_eq!(
            translator.translate("no-such-message", &[]),
            "no-such-message"
        );
    }

    #[test]
    fn translation_files_define_the_same_messages() {
        let ids = |lang: Lang| {
            let path = locales_dir().join(lang.code()).join(FILE_NAME);
            let text = fs::read_to_string(path).unwrap();
            let mut ids: Vec<String> = text
                .lines()
                .filter(|line| !line.starts_with([' ', '#']))
                .filter_map(|line| line.split_once(" = "))
                .map(|(id, _)| id.to_owned())
                .collect();
            ids.sort();
            ids
        };
        assert_eq!(ids(Lang::En), ids(Lang::Ja));
    }
}
