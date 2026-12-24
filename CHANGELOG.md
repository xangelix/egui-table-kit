# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.13.1] - 2026-12-24

### Added

- Translations: Arabic, Brazilian Portuguese, Dutch, Italian, Polish, Russian, Simplified Chinese,
  Turkish, Ukrainian and Vietnamese, for twenty languages in all.
- A `links` key, `egui_table_kit`: apps that subset their fonts by `fluent-zero-build`'s charset get
  the letters of the tables' texts too.

### Changed

- `TableState::counts_header` words the rows that pass the filter and those selected by how many
  they are, as languages need.
- The build fails if a translation lacks a text.

### Fixed

- A search opened from a column's menu, without any text yet, counted as a filter that every row
  passes: with `TableState::reveal_matches`, it opened the whole tree. `Filter::is_empty` is true
  for it now.
- The search field's hint, "Search...", is translated.
- Korean "Descending", the Japanese title of the column menu, and Bengali "Ascending" were
  misspelled or partly in English; Hindi and Bengali had English words in brackets.
- The column menu's lines are as wide as the menu.
- The column menu's "Aa" and ".*" were hard to read when on. They have the app's selection colors.

## [0.13.0] - 2026-12-24

This release upgrades to **`fluent-zero` 0.2** and **`parking_lot` 0.13**.

### Changed

- **Breaking:** The `fluent-zero` dependency is now `0.2`. The language set with
  `fluent_zero::set_lang` is per version of that crate, so apps have to move to `0.2` too, or the
  tables' own text stays in English. Languages now fall back to related ones: `pt-BR` finds the
  tables' `pt-PT`.
- **Breaking:** The `parking_lot` dependency is now `0.13`. Its `RwLock` is part of this crate's
  API, in `filter::highlight::SELECT_COLOR`. It needs Rust 1.95 or later, and no longer has the
  `hardware-lock-elision` feature, which this crate used to turn on.

## [0.12.1] - 2026-12-24

### Fixed

- In a tree, rows without children begin in line with those that have them. They kept room for an
  arrow's text rather than for the arrow, so they were a few points off, by the font.
- `TableKitDelegate::selected_edge` no longer runs into a tree's arrows: with it, the tree begins
  to its right, and the column's title goes along. Tables without the edge are as they were.
- The gap between a tree row's arrow and its text selects the row when clicked, but for the few
  points beside the arrow. It did nothing.

## [0.12.0] - 2026-12-23

This release adds **right-aligned columns** and **filters that open the way to their matches** in
trees.

### Added

- `TableProvider::column_halign`: a column's title and built-in cell text can sit against the
  right of the column, as suits numbers. The sort indicator and the menu's button go to the
  title's left, so it stays in place when they appear. Left by default.
- `HeaderControls::halign` and `with_halign`, the same for `show_header_cell_with_controls`.
- `Column::shrinks`: a column that narrows, down to its minimum, when the columns no longer fit
  the table. With `remainder`, it follows the table's width both ways.
- `TableKitDelegate::selected_edge`: a line down the left edge of selected rows.
- `TableKitDelegate::header_text_color` and `TableKit::with_header_text_color`: a color for the
  titles of the columns the table isn't sorted by.
- `TableState::hide_indent_guides`: a tree without the dotted lines between a row and its parents.
- `TableState::reveal_matches`: in a tree, a filter opens the rows on the way to its matches, and
  clearing it brings back the expansion from before, with the way to the selected rows left open.
  Off by default. With it, `TableState::expanded_without_filter`, `set_expanded` and
  `collapse_all`.
- `Filter` and `Search` implement `PartialEq` and `Eq`.

### Changed

- **Breaking:** `TableKitDelegate` has new public fields, `selected_edge` and `header_text_color`:
  code that builds one has to give them (`None` leaves the look as before). `TableState` has new
  fields too, which `..Default::default()` covers.
- A tree's indent guides are light gray in light themes, where they were nearly black.

## [0.11.0] - 2026-12-03

This release upgrades to **`roaring` 0.12**.

### Added

- The crate root re-exports `roaring` (`egui_table_kit::roaring`), so apps build the bitmaps this
  crate takes and hands out with exactly the `roaring` it uses, without a `roaring` dependency of
  their own to keep in step.

### Changed

- **Breaking:** The `roaring` dependency is now `0.12`. Its `RoaringBitmap` is part of this
  crate's API (`TableState::selected_rows`, `expanded_rows` and `filter_matches`, `Highlights`,
  and `Highlights::insert_map`/`remove_map`), so an app that depends on `roaring` itself must
  upgrade it to 0.12 alongside this crate, or use `egui_table_kit::roaring` instead. `roaring`
  0.12 removed `RoaringBitmap::push` and `RoaringTreemap::push` (deprecated since 0.11: use
  `try_push`); the rest of the API this crate exposes, and the bitmaps' serialized form, are
  unchanged. `egui-table-kit`'s own code needed no change.

### Removed

- **Breaking:** The `simd` feature. It turned on `roaring`'s `simd` feature, which needed nightly
  Rust and is gone in `roaring` 0.12: `roaring` now uses SIMD on stable Rust with no feature to
  enable (on x86 it picks the instructions at run time). Remove `features = ["simd"]` from your
  `egui-table-kit` dependency.

## [0.10.0] - 2026-12-03

This release upgrades to **`egui` 0.38**.

### Changed

- **Breaking:** The `egui` dependency is now `0.38`, so apps must upgrade `egui`/`eframe`
  (and `egui_extras`) to 0.38 alongside this crate. The `egui-table-kit` API itself is
  unchanged: no `egui` 0.38 change required a change to its types, traits, or methods.
- Bumped `eframe` to 0.38 for the examples.

## [0.9.0] - 2026-12-03

This release upgrades to **`egui` 0.37**.

### Changed

- **Breaking:** The `egui` dependency is now `0.37`, so apps must upgrade `egui`/`eframe`
  (and `egui_extras`) to 0.37 alongside this crate.
- `egui` 0.37 no longer enables its `default_fonts` feature by default. `egui-table-kit`
  depends on `egui` with its default features, so it no longer turns `default_fonts` on in
  your build. `eframe` still enables it; apps that depend on bare `egui` and need the bundled
  fonts must now enable `default_fonts` themselves.
- Replaced the APIs `egui` 0.37 deprecated: `Id::new` with `Id::unique`, and `Ui::id` with
  `Ui::scope_id`. Widget IDs, and so any stored widget state, are unchanged, and so is the
  default `TableProvider::row_key`.
- Accessibility: cells report the `egui::Role::Button` role and highlight color buttons the
  `egui::Role::ColorWell` role, the roles `egui` 0.37 maps the old `WidgetType::SelectableLabel`
  and `WidgetType::ColorButton` to. Screen readers see the same roles as before.
- Bumped `eframe` to 0.37 for the examples.

[Unreleased]: https://github.com/xangelix/egui-table-kit/compare/v0.13.1...HEAD
[0.13.1]: https://github.com/xangelix/egui-table-kit/compare/v0.13.0...v0.13.1
[0.13.0]: https://github.com/xangelix/egui-table-kit/compare/v0.12.1...v0.13.0
[0.12.1]: https://github.com/xangelix/egui-table-kit/compare/v0.12.0...v0.12.1
[0.12.0]: https://github.com/xangelix/egui-table-kit/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/xangelix/egui-table-kit/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/xangelix/egui-table-kit/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/xangelix/egui-table-kit/compare/v0.8.0...v0.9.0
