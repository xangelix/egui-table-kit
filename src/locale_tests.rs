//! The translations: that none is missing is up to `build.rs`.

use std::collections::BTreeMap;

use fluent_zero::{LocaleState, t_in};

/// Each language's texts by key, without the comments.
fn texts() -> BTreeMap<String, BTreeMap<String, String>> {
    let locales = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/locales");
    std::fs::read_dir(locales)
        .unwrap()
        .map(|entry| {
            let folder = entry.unwrap();
            let file = std::fs::read_to_string(folder.path().join("main.ftl")).unwrap();
            let mut texts = BTreeMap::new();
            let mut key = String::new();
            for line in file.lines().filter(|line| !line.starts_with('#')) {
                if let Some((name, text)) = line.split_once(" =")
                    && !line.starts_with(' ')
                {
                    key = name.to_owned();
                    texts.insert(key.clone(), text.trim().to_owned());
                } else if let Some(text) = texts.get_mut(&key) {
                    text.push('\n');
                    text.push_str(line.trim());
                }
            }
            (folder.file_name().into_string().unwrap(), texts)
        })
        .collect()
}

/// The words in Latin letters a reader sees: not the names of values and plural forms.
fn latin_words(text: &str) -> Vec<&str> {
    let mut words = vec![];
    for line in text.lines() {
        let line = line.split_once(']').map_or(line, |(_, text)| text);
        let mut rest = line;
        while let Some((before, after)) = rest.split_once('{') {
            words.extend(before.split(|c: char| !c.is_ascii_alphabetic()));
            rest = after.split_once('}').map_or("", |(_, after)| after);
        }
        words.extend(rest.split(|c: char| !c.is_ascii_alphabetic()));
    }
    words.retain(|word| word.len() > 1);
    words
}

#[test]
fn no_english_is_left_in_other_scripts() {
    let texts = texts();
    assert_eq!(texts.len(), 20);
    let scripts = [
        "ar-SA", "bn-BD", "hi-IN", "ja-JP", "ko-KR", "ru-RU", "uk-UA", "zh-CN", "zh-TW",
    ];
    for language in scripts {
        for (key, text) in &texts[language] {
            for word in latin_words(text) {
                assert!(
                    word.eq_ignore_ascii_case("regex"),
                    "{language} {key}: {word}"
                );
            }
        }
    }
}

#[test]
fn no_text_is_the_english_one() {
    let texts = texts();
    for (language, theirs) in texts.iter().filter(|(language, _)| *language != "en-US") {
        for (key, english) in &texts["en-US"] {
            if (language.as_str(), key.as_str()) != ("es-ES", "error") {
                assert_ne!(&theirs[key], english, "{language} {key}");
            }
        }
    }
}

fn id(language: &str) -> LocaleState {
    LocaleState::new(language.parse().unwrap())
}

/// `text` without the marks Fluent puts around values.
fn plain(text: &str) -> String {
    text.replace(['\u{2068}', '\u{2069}'], "")
}

#[test]
fn counts_agree_with_their_words() {
    let total = |language: &str, count: usize| {
        plain(&t_in!(&id(language), "total-rows", { "count" => count }))
    };
    assert_eq!(total("en-US", 1), "1 row total");
    assert_eq!(total("pl-PL", 1), "Łącznie 1 wiersz");
    assert_eq!(total("pl-PL", 3), "Łącznie 3 wiersze");
    assert_eq!(total("pl-PL", 5), "Łącznie 5 wierszy");
    assert_eq!(total("ru-RU", 21), "Всего 21 строка");
    assert_eq!(total("uk-UA", 12), "Усього 12 рядків");

    let selected = |count: usize| plain(&t_in!(&id("fr-FR"), "selected", { "count" => count }));
    assert_eq!(selected(1), "1 sélectionnée");
    assert_eq!(selected(4), "4 sélectionnées");

    for language in texts().keys() {
        for count in [0usize, 1, 2, 3, 5, 11, 100] {
            for text in [
                t_in!(&id(language), "total-rows", { "count" => count }),
                t_in!(&id(language), "passing-filter", { "count" => count }),
                t_in!(&id(language), "selected", { "count" => count }),
            ] {
                assert!(!text.contains(['{', '$']), "{language}: {text}");
            }
        }
    }
}

#[test]
fn related_languages_take_the_closest_text() {
    let options = |language: &str| t_in!(&id(language), "column-options").into_owned();
    assert_eq!(options("zh-CN"), "列选项");
    assert_eq!(options("zh-HK"), "欄位選項");
    assert_eq!(options("zh-TW"), "欄位選項");
    assert_eq!(options("de-AT"), options("de-DE"));
    assert_eq!(options("sv-SE"), options("en-US"));
}
