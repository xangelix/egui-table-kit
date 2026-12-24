use fluent_zero_build::{FluentZeroBuilder, MissingTranslations};

fn main() {
    FluentZeroBuilder::new("assets/locales")
        .missing_translations(MissingTranslations::Deny)
        .generate();
}
