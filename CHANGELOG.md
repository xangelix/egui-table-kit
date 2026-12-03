# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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

[Unreleased]: https://github.com/xangelix/egui-table-kit/compare/v0.10.0...HEAD
[0.10.0]: https://github.com/xangelix/egui-table-kit/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/xangelix/egui-table-kit/compare/v0.8.0...v0.9.0
