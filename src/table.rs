//! High-level table runner to completely encapsulate `egui_table` and Delegate boilerplate.

use crate::{
    error::TableError,
    operations::{Row, TableProvider},
    state::TableState,
};

/// How many rows a full sizing pass lays out for a lazy provider ([`TableProvider::is_lazy`]).
pub const LAZY_SIZING_ROWS: u64 = 256;

pub struct TableKit<'a> {
    id: String,
    provider: &'a dyn TableProvider,
    state: &'a mut TableState,
    row_height: f32,
    cell_align: Option<egui::Align>,
    org_colors: &'a [[u8; 3]],
    user_colors: &'a [[u8; 3]],
    scroll_to_row: Option<(u64, egui::Align)>,
    striped: bool,
    striping_color: Option<egui::Color32>,
    hover_color: Option<egui::Color32>,
    selected_hover_color: Option<egui::Color32>,
    selected_text_color: Option<egui::Color32>,
    focus_outline: bool,
    row_rounding: u8,
    header: bool,
    max_height: Option<f32>,
    max_rows: Option<u64>,
    columns: Option<Vec<crate::layout::Column>>,
    auto_size_mode: crate::layout::AutoSizeMode,
    drag_enabled: bool,
    column_map: Option<Vec<usize>>,
    max_sizing_rows: Option<u64>,
    sticky_columns: usize,
    sticky_fill: Option<egui::Color32>,
    sticky_edge: Option<egui::Stroke>,
    header_height: Option<f32>,
    header_color: Option<egui::Color32>,
    header_text_color: Option<egui::Color32>,
}

impl<'a> TableKit<'a> {
    pub fn new(
        id: impl Into<String>,
        provider: &'a dyn TableProvider,
        state: &'a mut TableState,
    ) -> Self {
        Self {
            id: id.into(),
            provider,
            state,
            row_height: 16.0,
            cell_align: None,
            org_colors: &[],
            user_colors: &[],
            scroll_to_row: None,
            striped: false,
            striping_color: None,
            hover_color: None,
            selected_hover_color: None,
            selected_text_color: None,
            focus_outline: true,
            row_rounding: 0,
            header: true,
            max_height: Some(400.0), // Default limit fallback
            max_rows: None,
            columns: None,
            auto_size_mode: crate::layout::AutoSizeMode::OnParentResize,
            drag_enabled: false,
            column_map: None,
            max_sizing_rows: None,
            sticky_columns: 0,
            sticky_fill: None,
            sticky_edge: None,
            header_height: None,
            header_color: None,
            header_text_color: None,
        }
    }

    #[must_use]
    pub const fn with_drag_enabled(mut self, enabled: bool) -> Self {
        self.drag_enabled = enabled;
        self
    }

    #[must_use]
    pub fn with_columns(mut self, columns: Vec<crate::layout::Column>) -> Self {
        self.columns = Some(columns);
        self
    }

    #[must_use]
    pub const fn with_row_height(mut self, height: f32) -> Self {
        self.row_height = height;
        self
    }

    /// Where text sits across a row's height, in the table's own cells and its headers:
    /// [`egui::Align::Center`] in the middle, [`egui::Align::Min`] at the top (to line up with
    /// the first line of taller custom cells beside it), [`egui::Align::Max`] at the bottom.
    /// Unset, the text is laid out as `ui.horizontal` lays it out: in a row as tall as the
    /// style's widgets (`interact_size`), centered in a taller cell but from the top of a
    /// shorter one, where it sits low. Custom cells lay out their own contents.
    #[must_use]
    pub const fn with_cell_align(mut self, align: egui::Align) -> Self {
        self.cell_align = Some(align);
        self
    }

    #[must_use]
    pub const fn with_max_height(mut self, max_height: Option<f32>) -> Self {
        self.max_height = max_height;
        self
    }

    #[must_use]
    pub const fn with_colors(mut self, org: &'a [[u8; 3]], user: &'a [[u8; 3]]) -> Self {
        self.org_colors = org;
        self.user_colors = user;
        self
    }

    #[must_use]
    pub const fn with_auto_size_mode(mut self, mode: crate::layout::AutoSizeMode) -> Self {
        self.auto_size_mode = mode;
        self
    }

    #[must_use]
    pub const fn with_max_rows(mut self, max_rows: u64) -> Self {
        self.max_rows = Some(max_rows);
        self.max_height = None; // Prioritize explicit row limit over pixel defaults
        self
    }

    /// Set an optional row to scroll to during the next rendering pass.
    #[must_use]
    pub const fn with_scroll_to_row(mut self, row_nr: u64, align: egui::Align) -> Self {
        self.scroll_to_row = Some((row_nr, align));
        self
    }

    /// Enable or disable alternating row background colors.
    #[must_use]
    pub const fn with_striped(mut self, striped: bool) -> Self {
        self.striped = striped;
        self
    }

    /// Provide a custom background color for alternating striped rows.
    /// If none is provided, it falls back to `ui.visuals().faint_bg_color`.
    #[must_use]
    pub const fn with_striping_color(mut self, color: egui::Color32) -> Self {
        self.striping_color = Some(color);
        self
    }

    /// Set an optional custom background overlay color for hovered rows.
    #[must_use]
    pub const fn with_hover_color(mut self, color: egui::Color32) -> Self {
        self.hover_color = Some(color);
        self
    }

    /// Set an overlay painted over a selected row while it is hovered, so it answers the pointer
    /// as other rows do. Unset, a selected row doesn't change on hover.
    #[must_use]
    pub const fn with_selected_hover_color(mut self, color: egui::Color32) -> Self {
        self.selected_hover_color = Some(color);
        self
    }

    /// Set the text colour of a selected row's cells (and the colour custom cells are given for
    /// it). Unset, it is the selection stroke's colour, as before.
    #[must_use]
    pub const fn with_selected_text_color(mut self, color: egui::Color32) -> Self {
        self.selected_text_color = Some(color);
        self
    }

    /// Set whether the focused row's cells are outlined (each its own outline). Off suits a
    /// table whose selection already shows where the keyboard is. On by default, as before.
    #[must_use]
    pub const fn with_focus_outline(mut self, outline: bool) -> Self {
        self.focus_outline = outline;
        self
    }

    /// Set the radius of a row's outer corners (its first cell's left ones, its last cell's
    /// right ones), where its selection, hover, highlight, or stripe is filled: rows inside a
    /// rounded container can follow its corners. Square (0) by default, as before.
    #[must_use]
    pub const fn with_row_rounding(mut self, radius: u8) -> Self {
        self.row_rounding = radius;
        self
    }

    /// Set whether the header row (the columns' titles, sorting, filters) is shown. A list
    /// whose columns explain themselves may leave it out. Shown by default, as before.
    #[must_use]
    pub const fn with_header(mut self, header: bool) -> Self {
        self.header = header;
        self
    }

    /// Limits the rows a full sizing pass (the first frame of a table with auto-fitted columns)
    /// lays out to at most `rows` of the visible ones (see
    /// [`crate::layout::Table::max_sizing_rows`]). Unset, a lazy provider's table lays out at
    /// most [`LAZY_SIZING_ROWS`], any other every row, as before.
    #[must_use]
    pub const fn with_max_sizing_rows(mut self, rows: u64) -> Self {
        self.max_sizing_rows = Some(rows);
        self
    }

    /// Keep the first `columns` layout columns (after the column map) in place while the others
    /// scroll sideways: a row-number gutter, or a name column. Their cells and headers are drawn
    /// as any other's, and [`TableProvider::prepare`] is told about them first. None by default,
    /// as before; more than there are columns makes every column sticky.
    #[must_use]
    pub const fn with_sticky_columns(mut self, columns: usize) -> Self {
        self.sticky_columns = columns;
        self
    }

    /// Fill the sticky columns' cells with `color` instead of the stripes, across each whole
    /// cell, so a gutter reads as one band. Highlights, hovering, and selection still show over
    /// it. Unset, sticky cells are filled as any other, as before.
    #[must_use]
    pub const fn with_sticky_fill(mut self, color: egui::Color32) -> Self {
        self.sticky_fill = Some(color);
        self
    }

    /// Draw `stroke` down the right edge of the last sticky column, header included, where the
    /// columns that scroll pass under it. None by default.
    #[must_use]
    pub const fn with_sticky_edge(mut self, stroke: egui::Stroke) -> Self {
        self.sticky_edge = Some(stroke);
        self
    }

    /// Set the header row's height (the row height by default). A header at least two lines
    /// tall shows each column's [`TableProvider::header_subtitle`] under its title.
    #[must_use]
    pub const fn with_header_height(mut self, height: f32) -> Self {
        self.header_height = Some(height);
        self
    }

    /// Set the header row's background (a gray by default).
    #[must_use]
    pub const fn with_header_color(mut self, color: egui::Color32) -> Self {
        self.header_color = Some(color);
        self
    }

    /// Set the color of the columns' titles, but for the sorted column's (the strong text color by
    /// default).
    #[must_use]
    pub const fn with_header_text_color(mut self, color: egui::Color32) -> Self {
        self.header_text_color = Some(color);
        self
    }

    /// Select/reorder provider columns. Custom cell callbacks receive provider column indices.
    #[must_use]
    pub fn with_column_map(mut self, columns: Vec<usize>) -> Self {
        self.column_map = Some(columns);
        self
    }

    pub fn show<F>(self, ui: &mut egui::Ui, custom_cell_ui: F) -> Result<egui::Response, TableError>
    where
        F: FnMut(
                &mut egui::Ui,
                &crate::layout::CellInfo,
                &dyn Row,
                egui::Color32,
            ) -> Option<egui::Response>
            + 'a,
    {
        self.show_internal(ui, custom_cell_ui, false, false)
            .map(|output| output.response)
    }

    /// Row events and visible geometry use the same immutable provider snapshot as rendering.
    pub fn show_with_output<F>(
        self,
        ui: &mut egui::Ui,
        custom_cell_ui: F,
    ) -> Result<crate::interaction::TableOutput, TableError>
    where
        F: FnMut(
                &mut egui::Ui,
                &crate::layout::CellInfo,
                &dyn Row,
                egui::Color32,
            ) -> Option<egui::Response>
            + 'a,
    {
        self.show_internal(ui, custom_cell_ui, true, true)
    }

    fn show_internal<F>(
        self,
        ui: &mut egui::Ui,
        custom_cell_ui: F,
        track_events: bool,
        track_geometry: bool,
    ) -> Result<crate::interaction::TableOutput, TableError>
    where
        F: FnMut(
                &mut egui::Ui,
                &crate::layout::CellInfo,
                &dyn Row,
                egui::Color32,
            ) -> Option<egui::Response>
            + 'a,
    {
        if let Some(map) = &self.column_map {
            let col_count = self.provider.column_count();
            if map.is_empty()
                || self
                    .columns
                    .as_ref()
                    .is_some_and(|columns| columns.len() != map.len())
            {
                return Err(TableError::CorruptedState);
            }
            if col_count <= 64 {
                let mut seen = 0u64;
                for &c in map {
                    if c >= col_count || (seen & (1u64 << c)) != 0 {
                        return Err(TableError::CorruptedState);
                    }
                    seen |= 1u64 << c;
                }
            } else {
                let mut seen = std::collections::HashSet::with_capacity(map.len());
                for &c in map {
                    if c >= col_count || !seen.insert(c) {
                        return Err(TableError::CorruptedState);
                    }
                }
            }
        }

        // Refresh filter/sorting view when dirty
        self.state.refresh_view(self.provider)?;

        // Prioritize custom pre-configured layout columns over fallback defaults
        let columns = self.columns.unwrap_or_else(|| {
            (0..self
                .column_map
                .as_ref()
                .map_or(self.provider.column_count(), Vec::len))
                .map(|_| {
                    crate::layout::Column::new(120.0)
                        .range(15.0..=f32::INFINITY)
                        .resizable(true)
                })
                .collect::<Vec<_>>()
        });

        let max_sizing_rows = self
            .max_sizing_rows
            .or_else(|| self.provider.is_lazy().then_some(LAZY_SIZING_ROWS));
        let mut table = crate::layout::Table::new()
            .id_salt(&self.id)
            .num_rows(self.state.active_rows.len() as u64)
            .max_sizing_rows(max_sizing_rows)
            .columns(columns)
            .num_sticky_cols(self.sticky_columns)
            .auto_size_mode(self.auto_size_mode) // <--- Forward auto-size mode
            .headers(if self.header {
                vec![crate::layout::HeaderRow::new(
                    self.header_height.unwrap_or(self.row_height),
                )]
            } else {
                Vec::new()
            });

        // Apply scroll-to-row instruction to the table builder
        if let Some((row_nr, align)) = self.scroll_to_row {
            table = table.scroll_to_row(row_nr, Some(align));
        }

        if let Some(max_r) = self.max_rows {
            table = table.max_rows(max_r);
        } else if let Some(max_h) = self.max_height {
            table = table.max_height(max_h);
        }

        let mut collected_responses = Vec::new();
        let mut halt_error = None;

        let events;
        let rows;
        let response = {
            let mut item_clicked = None;
            let mut secondary_clicked = None;

            let mut delegate = crate::delegate::TableKitDelegate::new(
                self.provider,
                self.state,
                self.org_colors,
                self.user_colors,
                &mut collected_responses,
                &mut halt_error,
                Some(Box::new(custom_cell_ui)),
                &mut item_clicked,
                &mut secondary_clicked,
            );
            delegate.row_height = self.row_height;
            delegate.header_bg_color = self.header_color;
            delegate.header_text_color = self.header_text_color;
            delegate.sticky_columns = self.sticky_columns;
            delegate.sticky_fill = self.sticky_fill;
            delegate.sticky_edge = self.sticky_edge;
            delegate.cell_align = self.cell_align;
            delegate.striped = self.striped;
            delegate.striping_color = self.striping_color;
            delegate.hover_color = self.hover_color;
            delegate.selected_hover_color = self.selected_hover_color;
            delegate.selected_text_color = self.selected_text_color;
            delegate.focus_outline = self.focus_outline;
            delegate.row_rounding = self.row_rounding;
            delegate.drag_enabled = self.drag_enabled;
            delegate.column_map = self.column_map;
            delegate.track_events = track_events;
            delegate.track_geometry = track_geometry;
            if track_events {
                delegate.events.reserve(4);
            }
            if track_geometry {
                delegate.rows.reserve(32);
            }

            let response = table.show(ui, &mut delegate);
            events = delegate.events;
            rows = delegate.rows;
            response
        };

        if let Some(err) = halt_error {
            return Err(err);
        }

        self.state
            .process_responses(self.provider, collected_responses)?;

        Ok(crate::interaction::TableOutput {
            response,
            events,
            rows,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::operations::{BorrowedRow, HeaderIter, RowCallback, TableCell};
    use std::borrow::Cow;

    struct TestProvider {
        names: Vec<&'static str>,
    }
    impl TableProvider for TestProvider {
        fn column_count(&self) -> usize {
            2
        }
        fn header(&self, index: usize) -> Option<Cow<'_, str>> {
            ["First", "Second"].get(index).map(|s| Cow::Borrowed(*s))
        }
        fn headers(&self) -> HeaderIter<'_> {
            HeaderIter::new(self)
        }
        fn row_count(&self) -> usize {
            self.names.len()
        }
        fn cell_at(&self, row: usize, col: usize) -> Result<Option<TableCell<'_>>, TableError> {
            let val = format!("{}-{}", self.names[row], col);
            Ok(Some((Cow::Owned(val), None)))
        }
        fn for_all_rows(&self, f: &mut RowCallback<'_>) -> Result<(), TableError> {
            for row_index in 0..self.row_count() {
                f(&BorrowedRow {
                    provider: self,
                    row_index,
                })?;
            }
            Ok(())
        }
        fn for_selected_rows(
            &self,
            _state: &TableState,
            _f: &mut RowCallback<'_>,
        ) -> Result<(), TableError> {
            Ok(())
        }
    }

    #[test]
    fn test_invalid_column_maps_return_error() {
        let provider = TestProvider { names: vec!["A"] };
        let mut state = TableState::new("test", 1);
        let ctx = egui::Context::default();

        for map in [vec![], vec![0, 0], vec![2]] {
            let mut full_output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let res = TableKit::new("bad_map", &provider, &mut state)
                    .with_column_map(map.clone())
                    .show(ui, |_, _, _, _| None);
                assert!(res.is_err());
            });
            full_output.textures_delta.clear();
        }
    }

    #[test]
    fn test_column_map_reordering_dispatches_provider_indices() {
        let provider = TestProvider {
            names: vec!["Item"],
        };
        let mut state = TableState::new("test", 1);
        let ctx = egui::Context::default();

        let mut visited_cols = Vec::new();
        let mut full_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let res = TableKit::new("reorder", &provider, &mut state)
                .with_column_map(vec![1, 0])
                .with_columns(vec![
                    crate::layout::Column::new(100.0),
                    crate::layout::Column::new(100.0),
                ])
                .show(ui, |_ui, cell, _row, _color| {
                    visited_cols.push(cell.col_nr);
                    None
                });
            assert!(res.is_ok());
        });
        full_output.textures_delta.clear();

        // Custom cell callback must receive provider column indices in layout order:
        // Visual col 0 -> provider col 1
        // Visual col 1 -> provider col 0
        assert_eq!(visited_cols, vec![1, 0]);
    }

    struct FailingCellProvider;

    impl TableProvider for FailingCellProvider {
        fn column_count(&self) -> usize {
            2
        }
        fn header(&self, index: usize) -> Option<Cow<'_, str>> {
            ["A", "B"].get(index).map(|s| Cow::Borrowed(*s))
        }
        fn headers(&self) -> HeaderIter<'_> {
            HeaderIter::new(self)
        }
        fn row_count(&self) -> usize {
            2
        }
        fn cell_at(&self, _row: usize, _col: usize) -> Result<Option<TableCell<'_>>, TableError> {
            Err(TableError::CorruptedState)
        }
        fn for_all_rows(&self, f: &mut RowCallback<'_>) -> Result<(), TableError> {
            for row_index in 0..self.row_count() {
                f(&BorrowedRow {
                    provider: self,
                    row_index,
                })?;
            }
            Ok(())
        }
        fn for_selected_rows(
            &self,
            _state: &TableState,
            _f: &mut RowCallback<'_>,
        ) -> Result<(), TableError> {
            Ok(())
        }
    }

    #[test]
    fn test_fallible_cell_error_propagates_to_show() {
        let provider = FailingCellProvider;
        let mut state = TableState::new("test", 1);
        let ctx = egui::Context::default();

        let mut full_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let res =
                TableKit::new("fail_table", &provider, &mut state).show(ui, |_, _, _, _| None);
            assert!(matches!(res, Err(TableError::CorruptedState)));
        });
        full_output.textures_delta.clear();
    }

    #[test]
    fn test_custom_cell_renderer_does_not_suppress_provider_errors() {
        let provider = FailingCellProvider;
        let mut state = TableState::new("test", 1);
        let ctx = egui::Context::default();

        let mut custom_called = false;
        let mut full_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let res = TableKit::new("fail_custom_table", &provider, &mut state).show(
                ui,
                |ui, _cell, _row, _color| {
                    custom_called = true;
                    Some(ui.label("Custom cell"))
                },
            );
            assert!(matches!(res, Err(TableError::CorruptedState)));
        });
        full_output.textures_delta.clear();
        assert!(!custom_called);
    }
}
