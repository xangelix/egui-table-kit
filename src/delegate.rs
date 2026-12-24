use egui::{Color32, Margin, Response, Sense, Ui};
use fluent_zero::t;

use super::{
    error::TableError,
    filter::highlight::select_color,
    header::{
        ColResponse, HEADER_INSET, HeaderControls, HeaderMenuAnchor, show_header_cell_inset,
        text_row, text_row_right,
    },
    layout::{CellInfo, HeaderCellInfo, PrefetchInfo, TableDelegate},
    operations::{BorrowedRow, CellStatus, Row, TableProvider, Viewport},
    state::{TREE_ARROW, TREE_INDENT, TableState},
};
use crate::interaction::{RowEvent, RowEventKind, RowGeometry, SelectionInput};

/// Shared callback definition used to render custom interactive cellular components.
pub type CustomCellCallback<'a> =
    dyn FnMut(&mut Ui, &CellInfo, &dyn Row, Color32) -> Option<Response> + 'a;

/// The central delegate translating kit properties to the underlying `egui_table` layout.
pub struct TableKitDelegate<'a> {
    pub provider: &'a dyn TableProvider,
    pub state: &'a mut TableState,
    pub org_colors: &'a [[u8; 3]],
    pub user_colors: &'a [[u8; 3]],
    pub collected_responses: &'a mut Vec<ColResponse>,
    pub halt_error: &'a mut Option<TableError>,
    pub custom_cell_ui: Option<Box<CustomCellCallback<'a>>>,
    pub item_clicked: &'a mut Option<usize>,
    pub secondary_clicked: &'a mut Option<usize>,
    pub is_new_pass: bool,

    // Configurations
    pub cell_padding: Margin,
    pub highlight_entire_row: bool,
    pub hovered_row: Option<u64>,
    pub header_menu_anchor: HeaderMenuAnchor,
    pub row_height: f32,
    /// Where the built-in cell text and the headers' titles sit across a row's height; `None`
    /// lays them out as `ui.horizontal` does. Custom cells lay out their own contents.
    pub cell_align: Option<egui::Align>,
    pub header_bg_color: Option<Color32>,
    /// The color of the columns' titles, but for the sorted column's, which keeps the strong text
    /// color; `None` gives it to them all.
    pub header_text_color: Option<Color32>,
    /// How many layout columns stay in place (the table's sticky columns).
    pub sticky_columns: usize,
    /// The sticky columns' cells' fill, in place of the stripes; `None` fills them as any other.
    pub sticky_fill: Option<Color32>,
    /// A line down the right edge of the last sticky column; `None` draws none.
    pub sticky_edge: Option<egui::Stroke>,

    pub striped: bool,
    pub striping_color: Option<Color32>,
    pub hover_color: Option<Color32>,
    /// An overlay over a selected row while hovered; `None` leaves it as it is.
    pub selected_hover_color: Option<Color32>,
    /// The text colour of a selected row's cells; `None` keeps the selection stroke's.
    pub selected_text_color: Option<Color32>,
    /// A line down the left edge of a selected row; `None` draws none. A tree begins to the right
    /// of it, selected or not.
    pub selected_edge: Option<egui::Stroke>,
    /// Whether the focused row's cells are outlined.
    pub focus_outline: bool,
    /// The radius of a row's outer corners where it is filled; 0 is square.
    pub row_rounding: u8,

    /// Opt-in drag sensing; existing consumers keep click-only interaction.
    pub drag_enabled: bool,
    /// Whether to collect `RowEvent`s during this pass.
    pub track_events: bool,
    /// Whether to calculate and collect `RowGeometry`s during this pass.
    pub track_geometry: bool,
    pub events: Vec<RowEvent>,
    pub rows: Vec<RowGeometry>,

    /// Layout-column to provider-column mapping. Keep a tree's column 0 first.
    pub column_map: Option<Vec<usize>>,
}

impl<'a> TableKitDelegate<'a> {
    /// A cell's corners that are its row's outer ones (the first column's left, the last's
    /// right), rounded by `row_rounding`; the others square, so a row's fill stays whole.
    fn row_corners(&self, layout_col: usize) -> egui::CornerRadius {
        let radius = self.row_rounding;
        if radius == 0 {
            return egui::CornerRadius::ZERO;
        }
        let columns = self
            .column_map
            .as_ref()
            .map_or_else(|| self.provider.column_count(), Vec::len);
        let left = if layout_col == 0 { radius } else { 0 };
        let right = if layout_col + 1 >= columns { radius } else { 0 };
        egui::CornerRadius {
            nw: left,
            sw: left,
            ne: right,
            se: right,
        }
    }

    /// Whether layout column `layout_col` is the last sticky one, where the sticky edge is drawn.
    fn is_sticky_end(&self, layout_col: usize) -> bool {
        let columns = self
            .column_map
            .as_ref()
            .map_or_else(|| self.provider.column_count(), Vec::len);
        self.sticky_columns > 0 && layout_col + 1 == self.sticky_columns.min(columns)
    }

    /// Draws the sticky edge down the right of `rect` (the cell's own, inside its clip).
    fn paint_sticky_edge(&self, ui: &Ui, rect: egui::Rect, layout_col: usize) {
        if let Some(stroke) = self.sticky_edge
            && self.is_sticky_end(layout_col)
        {
            let x = rect.right() - 0.5 * stroke.width;
            ui.painter().vline(x, rect.y_range(), stroke);
        }
    }

    /// How far into layout column `layout_col` its tree's arrows begin: clear of the selected
    /// rows' edge, by the cells' padding; at the very left without an edge.
    fn tree_inset(&self, layout_col: usize) -> f32 {
        match self.selected_edge {
            Some(edge) if layout_col == 0 && self.provider.is_tree() => {
                edge.width + self.cell_padding.leftf()
            }
            _ => 0.0,
        }
    }

    /// Creates a new delegate instance with robust visual defaults.
    #[expect(
        clippy::too_many_arguments,
        reason = "Preserve the public delegate constructor; TableKit provides the builder API"
    )]
    pub fn new(
        provider: &'a dyn TableProvider,
        state: &'a mut TableState,
        org_colors: &'a [[u8; 3]],
        user_colors: &'a [[u8; 3]],
        collected_responses: &'a mut Vec<ColResponse>,
        halt_error: &'a mut Option<TableError>,
        custom_cell_ui: Option<Box<CustomCellCallback<'a>>>,
        item_clicked: &'a mut Option<usize>,
        secondary_clicked: &'a mut Option<usize>,
    ) -> Self {
        Self {
            provider,
            state,
            org_colors,
            user_colors,
            collected_responses,
            halt_error,
            custom_cell_ui,
            item_clicked,
            secondary_clicked,
            is_new_pass: true,
            cell_padding: Margin::symmetric(8, 0),
            highlight_entire_row: true,
            hovered_row: None,
            header_menu_anchor: HeaderMenuAnchor::Cursor,
            row_height: 16.0,
            cell_align: None,
            header_bg_color: None,
            header_text_color: None,
            sticky_columns: 0,
            sticky_fill: None,
            sticky_edge: None,
            striped: false,
            striping_color: None,
            hover_color: None,
            selected_hover_color: None,
            selected_text_color: None,
            selected_edge: None,
            focus_outline: true,
            row_rounding: 0,
            drag_enabled: false,
            track_events: false,
            track_geometry: false,
            events: Vec::new(),
            rows: Vec::new(),
            column_map: None,
        }
    }

    #[must_use]
    pub const fn with_track_events(mut self, track: bool) -> Self {
        self.track_events = track;
        self
    }

    #[must_use]
    pub const fn with_track_geometry(mut self, track: bool) -> Self {
        self.track_geometry = track;
        self
    }
}

impl TableDelegate for TableKitDelegate<'_> {
    fn default_row_height(&self) -> f32 {
        self.row_height
    }

    fn prepare(&mut self, info: &PrefetchInfo) {
        if self.is_new_pass {
            self.is_new_pass = false;
            self.collected_responses.clear();
            self.hovered_row = None;
            self.events.clear();
            self.rows.clear();

            // Tell the provider what this pass draws, before any cell is asked for.
            let column_count = self.provider.column_count();
            let columns: Vec<usize> = (0..info.num_sticky_columns)
                .chain(info.visible_columns.clone())
                .filter_map(|layout_col| match &self.column_map {
                    Some(map) => map.get(layout_col).copied(),
                    None => Some(layout_col),
                })
                .filter(|&column| column < column_count)
                .collect();
            let shown = self.state.active_rows.len();
            let to_index = |row: u64| usize::try_from(row).map_or(shown, |row| row.min(shown));
            let start = to_index(info.visible_rows.start);
            let end = to_index(info.visible_rows.end).max(start);
            self.provider.prepare(&Viewport {
                visible: start as u64..end as u64,
                rows: self.state.active_rows.slice(start..end),
                columns: &columns,
            });
        }
    }

    fn header_cell_ui(&mut self, ui: &mut Ui, cell: &HeaderCellInfo) {
        let col_idx = match &self.column_map {
            Some(map) => map.get(cell.col_range.start).copied(),
            None => Some(cell.col_range.start),
        };
        let Some(col_idx) = col_idx.filter(|&c| c < self.provider.column_count()) else {
            *self.halt_error = Some(TableError::CorruptedState);
            return;
        };
        let title = self.provider.header(col_idx).unwrap_or_default();
        let controls = HeaderControls::new(
            self.provider.can_sort(col_idx),
            self.provider.can_filter(col_idx),
        )
        .with_halign(self.provider.column_halign(col_idx));

        let default_response = ColResponse::default();
        let (previous_response, sort_up) = self
            .state
            .columns
            .get(col_idx)
            .map_or((&default_response, None), |col| {
                (&col.response, col.sort_up)
            });

        // Apply custom header background color if configured
        let bg_color = self.header_bg_color.unwrap_or_else(|| {
            if ui.visuals().dark_mode {
                Color32::from_gray(38)
            } else {
                Color32::from_gray(230)
            }
        });
        ui.visuals_mut().widgets.noninteractive.weak_bg_fill = bg_color;
        // The titles are strong text, which has this color
        if let Some(color) = self.header_text_color
            && sort_up.is_none()
        {
            ui.visuals_mut().widgets.active.fg_stroke.color = color;
        }

        // In line with a tree's arrows, whose own margin is 2 points
        let title_inset = (self.tree_inset(cell.col_range.start) + 2.0).max(HEADER_INSET);

        // A subtitle takes the lower part of a header tall enough for two lines: the title and
        // its controls keep the upper part.
        let full = ui.max_rect();
        let line = ui.text_style_height(&egui::TextStyle::Body);
        let subtitle = self
            .provider
            .header_subtitle(col_idx)
            .filter(|_| full.height() >= 2.0 * line + 4.0);
        let split = full.top() + (full.height() * 0.56).round();

        // Isolate ID namespace per column to prevent sort/ellipsis widget ID collisions
        ui.push_id(col_idx, |ui| {
            let mut title_ui = subtitle.as_ref().map(|_| {
                let gapless = full.expand2(0.5 * ui.spacing().item_spacing);
                ui.painter()
                    .rect_filled(gapless, egui::CornerRadius::ZERO, bg_color);
                ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(egui::Rect::from_min_max(
                            full.min,
                            egui::pos2(full.max.x, split),
                        ))
                        .layout(*ui.layout())
                        .id_salt("title"),
                )
            });
            let title_ui = title_ui.as_mut().unwrap_or(ui);
            match show_header_cell_inset(
                title_ui,
                title.as_ref(),
                &sort_up,
                previous_response,
                self.org_colors,
                self.user_colors,
                self.header_menu_anchor,
                self.cell_align,
                controls,
                title_inset,
            ) {
                Ok(response) => {
                    // A column not drawn this pass (scrolled out of view, or left out of the
                    // column map) keeps its filter: it has no header to change it.
                    while self.collected_responses.len() <= col_idx {
                        let column = self.collected_responses.len();
                        let kept = self.state.columns.get(column).map_or_else(
                            ColResponse::default,
                            |state| ColResponse {
                                filtering: state.response.filtering.clone(),
                                ..ColResponse::default()
                            },
                        );
                        self.collected_responses.push(kept);
                    }
                    self.collected_responses[col_idx] = response;
                }
                Err(e) => {
                    *self.halt_error = Some(e);
                }
            }

            if let Some(subtitle) = &subtitle {
                let mut below = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(egui::Rect::from_min_max(
                            egui::pos2(full.min.x, split),
                            full.max,
                        ))
                        .layout(egui::Layout::left_to_right(egui::Align::Min))
                        .id_salt("subtitle"),
                );
                below.add_space(title_inset);
                below.add(
                    egui::Label::new(
                        egui::RichText::new(subtitle.as_ref())
                            .small()
                            .color(below.visuals().weak_text_color()),
                    )
                    .selectable(false)
                    .truncate(),
                );
            }

            // The provider's description of the column, asked only while the header is hovered.
            if !ui.is_sizing_pass() {
                let rect = ui.max_rect().expand2(0.5 * ui.spacing().item_spacing);
                let hover = ui.interact(rect, ui.scope_id().with("header_tooltip"), Sense::hover());
                if hover.hovered()
                    && let Some(tooltip) = self.provider.header_tooltip(col_idx)
                {
                    hover.on_hover_text(tooltip.as_ref());
                }
            }
        });
        self.paint_sticky_edge(ui, ui.max_rect(), cell.col_range.end.saturating_sub(1));
    }

    fn cell_ui(&mut self, ui: &mut Ui, cell: &CellInfo) {
        let layout_col_nr = cell.col_nr;
        let corners = self.row_corners(layout_col_nr);
        let mapped;
        let cell = match &self.column_map {
            Some(map) => {
                let Some(&column) = map
                    .get(layout_col_nr)
                    .filter(|&&c| c < self.provider.column_count())
                else {
                    *self.halt_error = Some(TableError::CorruptedState);
                    return;
                };
                mapped = CellInfo {
                    col_nr: column,
                    ..*cell
                };
                &mapped
            }
            None => cell,
        };
        let Ok(current_visible_idx) = usize::try_from(cell.row_nr) else {
            return;
        };
        let Some(row_idx) = self.state.active_rows.get(current_visible_idx) else {
            return;
        };

        let is_selected = self.state.is_selected(row_idx);
        let highlight = self.state.highlights.get_usize(row_idx);

        let item_spacing = ui.spacing().item_spacing;
        let cell_rect = ui.max_rect().expand2(0.5 * item_spacing);

        // Read the hover state computed by the layout pass
        let row_hovered = if self.highlight_entire_row {
            cell.row_hovered
        } else {
            ui.rect_contains_pointer(cell_rect)
        };

        // Resolve background highlight color
        let highlight_rgb = if let Some(color_idx) = highlight {
            select_color(color_idx, self.org_colors, self.user_colors).ok()
        } else {
            None
        };

        // Paint background layers
        if is_selected {
            ui.painter()
                .rect_filled(cell_rect, corners, ui.visuals().selection.bg_fill);
            if row_hovered && let Some(overlay) = self.selected_hover_color {
                ui.painter().rect_filled(cell_rect, corners, overlay);
            }
            if layout_col_nr == 0
                && let Some(stroke) = self.selected_edge
            {
                // Inside the cell's clip, which starts at its own left edge.
                let left = cell_rect.intersect(ui.clip_rect()).left();
                let x = left + 0.5 * stroke.width;
                ui.painter().vline(x, cell_rect.y_range(), stroke);
            }
        } else {
            // 1. Base layer
            let base_color = if let Some(rgb) = highlight_rgb {
                Some(Color32::from_rgb(rgb[0], rgb[1], rgb[2]))
            } else if let Some(fill) = self
                .sticky_fill
                .filter(|_| layout_col_nr < self.sticky_columns)
            {
                Some(fill)
            } else if self.striped && cell.row_nr % 2 == 1 {
                Some(
                    self.striping_color
                        .unwrap_or_else(|| ui.visuals().faint_bg_color),
                )
            } else {
                None
            };

            if let Some(color) = base_color {
                ui.painter().rect_filled(cell_rect, corners, color);
            }

            // 2. Hover layer
            if row_hovered {
                let hover_fill = self
                    .hover_color
                    .unwrap_or_else(|| ui.visuals().widgets.hovered.weak_bg_fill);

                ui.painter().rect_filled(cell_rect, corners, hover_fill);
            }
        }

        // The cell's own rect: the painting rect above reaches past it, into its clip.
        self.paint_sticky_edge(ui, ui.max_rect(), layout_col_nr);

        // Render visual guidelines inside the tree cells
        let tree_inset = self.tree_inset(layout_col_nr);
        let tree_left = ui.max_rect().left() + tree_inset;
        let is_tree_changed = if cell.col_nr == 0 && self.provider.is_tree() {
            if let Some(hierarchy) = self.provider.row_hierarchy(self.state, row_idx) {
                ui.add_space(tree_inset);
                self.state.show_tree_cell(ui, row_idx, hierarchy)
            } else {
                false
            }
        } else {
            false
        };

        if is_tree_changed {
            ui.ctx().request_repaint();
            if self.track_events {
                let key = self.provider.row_key(row_idx);
                let kind = RowEventKind::ExpansionChanged(self.state.is_expanded(row_idx));
                if self
                    .state
                    .accept_event(ui.ctx().cumulative_frame_nr(), key, kind)
                {
                    self.events.push(RowEvent {
                        key,
                        row_index: row_idx,
                        kind,
                        modifiers: ui.input(|i| i.modifiers),
                        dragged_keys: vec![],
                    });
                }
            }
        }

        // Set up cell text color matching selection state
        let text_color = if is_selected {
            self.selected_text_color
                .unwrap_or(ui.visuals().selection.stroke.color)
        } else {
            ui.visuals().widgets.inactive.text_color()
        };

        // Adjust the click-sensing area on Column 0 to protect expand/collapse button hits.
        // Only the arrow itself plus the first half of the gap after it is carved out; the
        // indent strip left of it keeps its own interact zone so clicks there still select
        // the row. Rows without children have a disabled placeholder arrow, so no
        // carve-out is needed.
        let mut interact_rect = cell_rect;
        let mut indent_strip_rect = None;
        if cell.col_nr == 0
            && self.provider.is_tree()
            && let Some(hierarchy) = self.provider.row_hierarchy(self.state, row_idx)
            && hierarchy.has_children
        {
            #[allow(clippy::cast_precision_loss)]
            let indent_width = hierarchy.indent_level as f32 * TREE_INDENT;
            let strip_end = (tree_left + indent_width).min(interact_rect.max.x);
            if strip_end > interact_rect.min.x {
                indent_strip_rect = Some(egui::Rect::from_min_max(
                    interact_rect.min,
                    egui::pos2(strip_end, interact_rect.max.y),
                ));
            }
            interact_rect.min.x =
                (strip_end + TREE_ARROW + 0.5 * item_spacing.x).min(interact_rect.max.x);
        }

        // Column separators own their resize hit regions, including body handles.
        let resize_margin = ui.style().interaction.resize_grab_radius_side;
        interact_rect.max.x = (interact_rect.max.x - resize_margin).max(interact_rect.min.x);
        if layout_col_nr > 0 {
            interact_rect.min.x = (interact_rect.min.x + resize_margin).min(interact_rect.max.x);
        }

        let key = self.provider.row_key(row_idx);
        if self.track_geometry && !ui.is_sizing_pass() {
            let clipped = cell_rect.intersect(ui.clip_rect());
            if clipped.is_positive() {
                let interact_clipped = interact_rect.intersect(ui.clip_rect());
                let strip_clipped = indent_strip_rect.map(|strip| strip.intersect(ui.clip_rect()));

                let existing_row = if let Some(last) = self.rows.last_mut()
                    && last.key == key
                {
                    Some(last)
                } else {
                    self.rows.iter_mut().find(|row| row.key == key)
                };

                if let Some(row) = existing_row {
                    row.rect = row.rect.union(clipped);
                    if interact_clipped.is_positive() {
                        row.hit_regions.push(interact_clipped);
                    }
                    if let Some(strip) = strip_clipped
                        && strip.is_positive()
                    {
                        row.hit_regions.push(strip);
                    }
                } else {
                    let mut hit_regions = Vec::with_capacity(2);
                    if interact_clipped.is_positive() {
                        hit_regions.push(interact_clipped);
                    }
                    if let Some(strip) = strip_clipped
                        && strip.is_positive()
                    {
                        hit_regions.push(strip);
                    }
                    self.rows.push(RowGeometry {
                        key,
                        row_index: row_idx,
                        visible_index: current_visible_idx,
                        rect: clipped,
                        hit_regions,
                    });
                }
            }
        }

        let sensing = if self.drag_enabled && self.provider.row_selectable(row_idx) {
            Sense::click_and_drag()
        } else {
            Sense::click()
        };

        let mut handle_row_click = |response: &egui::Response| {
            if ui.is_sizing_pass() {
                return;
            }

            let is_interacted = response.clicked()
                || response.double_clicked()
                || response.secondary_clicked()
                || (self.drag_enabled
                    && (response.drag_started_by(egui::PointerButton::Primary)
                        || response.drag_stopped_by(egui::PointerButton::Primary)));
            if !is_interacted {
                return;
            }

            let modifiers = ui.input(|i| i.modifiers);
            let frame = ui.ctx().cumulative_frame_nr();
            if response.clicked() && self.state.accept_event(frame, key, RowEventKind::Clicked) {
                *self.item_clicked = Some(row_idx);
                self.state.select_row_at_visible(
                    self.provider,
                    row_idx,
                    Some(current_visible_idx),
                    modifiers,
                    SelectionInput::Click,
                );
                if self.track_events {
                    self.events.push(RowEvent {
                        key,
                        row_index: row_idx,
                        kind: RowEventKind::Clicked,
                        modifiers,
                        dragged_keys: vec![],
                    });
                }
            }
            if response.double_clicked()
                && self.state.accept_event(frame, key, RowEventKind::Activated)
                && self.track_events
            {
                self.events.push(RowEvent {
                    key,
                    row_index: row_idx,
                    kind: RowEventKind::Activated,
                    modifiers,
                    dragged_keys: vec![],
                });
            }
            if response.secondary_clicked()
                && self
                    .state
                    .accept_event(frame, key, RowEventKind::SecondaryClicked)
            {
                *self.secondary_clicked = Some(row_idx);
                self.state.select_row_at_visible(
                    self.provider,
                    row_idx,
                    Some(current_visible_idx),
                    modifiers,
                    SelectionInput::Context,
                );
                if self.track_events {
                    self.events.push(RowEvent {
                        key,
                        row_index: row_idx,
                        kind: RowEventKind::SecondaryClicked,
                        modifiers,
                        dragged_keys: vec![],
                    });
                }
            }
            if response.drag_started_by(egui::PointerButton::Primary)
                && self
                    .state
                    .accept_event(frame, key, RowEventKind::DragStarted)
            {
                self.state.select_row_at_visible(
                    self.provider,
                    row_idx,
                    Some(current_visible_idx),
                    modifiers,
                    SelectionInput::Drag,
                );
                if self.track_events {
                    let mut dragged_keys =
                        Vec::with_capacity(self.state.selected_rows.len() as usize);
                    dragged_keys.extend(
                        self.state
                            .selected_rows
                            .iter()
                            .map(|row| row as usize)
                            .filter(|&row| {
                                row < self.provider.row_count() && self.provider.row_selectable(row)
                            })
                            .map(|row| self.provider.row_key(row)),
                    );
                    self.events.push(RowEvent {
                        key,
                        row_index: row_idx,
                        kind: RowEventKind::DragStarted,
                        modifiers,
                        dragged_keys,
                    });
                }
            }
            if response.drag_stopped_by(egui::PointerButton::Primary)
                && self
                    .state
                    .accept_event(frame, key, RowEventKind::DragStopped)
                && self.track_events
            {
                self.events.push(RowEvent {
                    key,
                    row_index: row_idx,
                    kind: RowEventKind::DragStopped,
                    modifiers,
                    dragged_keys: vec![],
                });
            }
        };

        let response = ui.interact(
            interact_rect,
            cell.table_id.with((key, cell.col_nr)),
            sensing,
        );
        handle_row_click(&response);

        if let Some(strip_rect) = indent_strip_rect {
            let strip_response = ui.interact(
                strip_rect,
                cell.table_id.with((key, cell.col_nr, "indent_strip")),
                sensing,
            );
            handle_row_click(&strip_response);
        }

        // Construct the zero-allocation borrowed row representation
        let borrowed_row = BorrowedRow {
            provider: self.provider,
            row_index: row_idx,
        };
        // Only a ready cell's value is asked for; a loading or failed one is drawn without it.
        let status = self.provider.cell_status(row_idx, cell.col_nr);
        let value = if matches!(status, CellStatus::Ready) {
            match borrowed_row.try_cell(cell.col_nr) {
                Ok(value) => value,
                Err(error) => {
                    *self.halt_error = Some(error);
                    return;
                }
            }
        } else {
            None
        };
        let widget_label = |label: &str| {
            egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), is_selected, label)
        };
        match &status {
            CellStatus::Loading => response.widget_info(|| widget_label(&t!("cell-loading"))),
            CellStatus::Failed(message) => {
                response.widget_info(|| widget_label(&format!("{}: {message}", t!("cell-failed"))))
            }
            _ => {
                if let Some((label, _)) = &value {
                    response.widget_info(|| widget_label(label.as_ref()));
                }
            }
        }
        if let CellStatus::Failed(message) = &status
            && !ui.is_sizing_pass()
        {
            response.on_hover_text(message.as_ref());
        }
        if self.focus_outline && self.state.focused_key == Some(key) {
            let clipped = cell_rect.intersect(ui.clip_rect());
            if clipped.is_positive() {
                ui.painter().rect_stroke(
                    clipped.shrink(1.0),
                    0.0,
                    ui.visuals().selection.stroke,
                    egui::StrokeKind::Inside,
                );
            }
        }

        let mut rendered = false;

        // Custom padding configuration to pull Column 0 snug to the expand arrow ONLY when rendering a tree
        let mut padding = self.cell_padding;
        if cell.col_nr == 0 && self.provider.is_tree() {
            padding.left = 0;
            padding.right = 4;
        }

        // Wrap everything inside an inner-margin Frame to provide clean cell margins
        egui::Frame::NONE.inner_margin(padding).show(ui, |ui| {
            ui.push_id((cell.row_nr, cell.col_nr), |ui| {
                match &status {
                    CellStatus::Ready => {}
                    CellStatus::Failed(_) => {
                        text_row(ui, self.cell_align, |ui| {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(t!("cell-failed"))
                                        .color(ui.visuals().error_fg_color),
                                )
                                .selectable(false)
                                .wrap_mode(egui::TextWrapMode::Truncate),
                            );
                        });
                        return;
                    }
                    _ => {
                        loading_placeholder(ui, text_color);
                        return;
                    }
                }

                let custom_renderer = self.custom_cell_ui.as_mut();

                if let Some(renderer) = custom_renderer
                    && renderer(ui, cell, &borrowed_row as &dyn Row, text_color).is_some()
                {
                    rendered = true;
                }

                if !rendered && let Some((val, _)) = &value {
                    let sizing = ui.is_sizing_pass();
                    let text = |ui: &mut Ui| {
                        ui.add(
                            egui::Label::new(egui::RichText::new(val.as_ref()).color(text_color))
                                .selectable(false)
                                .wrap_mode(if sizing {
                                    ui.wrap_mode()
                                } else {
                                    egui::TextWrapMode::Truncate
                                }),
                        );
                    };
                    // A sizing pass measures the text, whichever side it goes on.
                    if !sizing && self.provider.column_halign(cell.col_nr) == egui::Align::Max {
                        text_row_right(ui, self.cell_align, text);
                    } else {
                        text_row(ui, self.cell_align, text);
                    }
                }
            });
        });
    }
}

/// A loading cell's placeholder: a faint rounded bar across about 60% of the cell, centred on
/// its height. It takes no room, so it doesn't widen columns fitted to their contents.
fn loading_placeholder(ui: &Ui, text_color: Color32) {
    if ui.is_sizing_pass() {
        return;
    }
    let rect = ui.max_rect();
    let height = (ui.text_style_height(&egui::TextStyle::Body) * 0.55)
        .min(rect.height())
        .max(2.0);
    let bar = egui::Rect::from_min_size(
        egui::pos2(rect.left(), rect.center().y - height / 2.0),
        egui::vec2(rect.width() * 0.6, height),
    );
    if bar.is_positive() {
        let radius = (height / 2.0).round().clamp(0.0, f32::from(u8::MAX)) as u8;
        ui.painter()
            .rect_filled(bar, radius, text_color.gamma_multiply(0.18));
    }
}
