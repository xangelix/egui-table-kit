//! Table management actions and toolbar operations frameworks.

use std::{
    borrow::Cow,
    collections::HashSet,
    ops::{Range, RangeInclusive},
};

use compact_str::{CompactString, ToCompactString as _};
use fluent_zero::t;
use roaring::RoaringTreemap;

use super::{
    error::TableError,
    filter::Filter,
    state::{ActiveRowsIter, TableState, row_bit, row_bits},
};

/// Represents cell data, providing the primary text and an optional tooltip/hover override.
pub type TableCell<'a> = (Cow<'a, str>, Option<Cow<'a, str>>);

/// Owned counterpart of [`TableCell`] with a `'static` lifetime, used when a row's
/// data must outlive the provider borrow (e.g. when caching visible rows for rendering).
pub type TableCellOwned = (CompactString, Option<CompactString>);

/// A fully-owned row snapshot, cacheable across frames and usable anywhere a
/// [`Row`] is expected.
#[derive(Default, Clone, Debug)]
pub struct OwnedRow {
    /// Owned cell values, indexed by column offset.
    pub cells: Vec<TableCellOwned>,
}

impl Row for OwnedRow {
    fn cell(&self, col_index: usize) -> Option<TableCell<'_>> {
        self.cells.get(col_index).map(|(val, hover)| {
            (
                Cow::Borrowed(val.as_str()),
                hover.as_ref().map(|h| Cow::Borrowed(h.as_str())),
            )
        })
    }
    fn column_count(&self) -> usize {
        self.cells.len()
    }
}

/// A row element that resolves display text properties at specific column offsets.
pub trait Row {
    fn cell(&self, col_index: usize) -> Option<TableCell<'_>>;
    /// Fallible access for renderers that must propagate provider failures.
    fn try_cell(&self, col_index: usize) -> Result<Option<TableCell<'_>>, TableError> {
        Ok(self.cell(col_index))
    }
    fn column_count(&self) -> usize;

    /// Returns the physical index of this row within the provider, if available.
    fn row_index(&self) -> Option<usize> {
        None
    }

    /// Snapshots every column of this row into an [`OwnedRow`], detaching it from
    /// the provider's borrow lifetime so it can be cached.
    fn to_owned_row(&self) -> OwnedRow {
        let mut cells = Vec::with_capacity(self.column_count());
        for i in 0..self.column_count() {
            if let Some((val, hover)) = self.cell(i) {
                cells.push((
                    val.to_compact_string(),
                    hover.map(|h| h.to_compact_string()),
                ));
            }
        }
        OwnedRow { cells }
    }
}

impl Row for [TableCell<'_>] {
    fn cell(&self, col_index: usize) -> Option<TableCell<'_>> {
        self.get(col_index).map(|(val, hover)| {
            (
                Cow::Borrowed(val.as_ref()),
                hover.as_ref().map(|h| Cow::Borrowed(h.as_ref())),
            )
        })
    }
    fn column_count(&self) -> usize {
        self.len()
    }
}

/// The callback signature used to process streamed row data.
/// - `'b` represents the lifetime of any local variables captured by the closure.
pub type RowCallback<'b> = dyn FnMut(&dyn Row) -> Result<(), TableError> + 'b;

/// Structural nesting parameters for tree hierarchy nodes.
#[derive(Debug, Copy, Clone, serde::Serialize, serde::Deserialize)]
pub struct RowHierarchy {
    pub indent_level: usize,
    pub has_children: bool,
    pub is_expanded: bool,
}

/// What a table is about to draw in one show pass, given to [`TableProvider::prepare`].
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Viewport<'a> {
    /// The visible indices drawn: positions in [`TableState::active_rows`].
    pub visible: Range<u64>,
    /// The provider rows at those visible indices, in order.
    pub rows: VisibleRows<'a>,
    /// The provider columns drawn: the sticky ones, then the visible range, each through the
    /// table's column map.
    pub columns: &'a [usize],
}

impl<'a> Viewport<'a> {
    /// A viewport, for instance to test a provider's [`TableProvider::prepare`].
    #[must_use]
    pub const fn new(visible: Range<u64>, rows: VisibleRows<'a>, columns: &'a [usize]) -> Self {
        Self {
            visible,
            rows,
            columns,
        }
    }
}

/// The provider rows at a range of visible indices, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VisibleRows<'a> {
    /// The rows are their visible indices (every row is shown, in order): these rows.
    Identity(Range<usize>),
    /// The provider row at each visible index.
    Mapped(&'a [usize]),
}

impl<'a> VisibleRows<'a> {
    /// How many rows there are.
    #[must_use]
    pub fn len(&self) -> usize {
        match self {
            Self::Identity(rows) => rows.len(),
            Self::Mapped(rows) => rows.len(),
        }
    }

    /// Whether there are none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The provider row at position `index` of these rows.
    #[must_use]
    pub fn get(&self, index: usize) -> Option<usize> {
        match self {
            Self::Identity(rows) => rows.clone().nth(index),
            Self::Mapped(rows) => rows.get(index).copied(),
        }
    }

    /// The provider rows, in order.
    #[must_use]
    pub fn iter(&self) -> ActiveRowsIter<'a> {
        match self {
            Self::Identity(rows) => ActiveRowsIter::identity(rows.clone()),
            Self::Mapped(rows) => ActiveRowsIter::mapped(rows),
        }
    }

    /// The lowest and highest provider row among them, if any: at once for
    /// [`Self::Identity`], by a pass over the rows otherwise.
    #[must_use]
    pub fn span(&self) -> Option<RangeInclusive<usize>> {
        match self {
            Self::Identity(rows) => (!rows.is_empty()).then(|| rows.start..=rows.end - 1),
            Self::Mapped(rows) => {
                let low = rows.iter().min()?;
                let high = rows.iter().max()?;
                Some(*low..=*high)
            }
        }
    }
}

impl<'a> IntoIterator for VisibleRows<'a> {
    type Item = usize;
    type IntoIter = ActiveRowsIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a> IntoIterator for &VisibleRows<'a> {
    type Item = usize;
    type IntoIter = ActiveRowsIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// Whether a cell's value can be drawn yet, from [`TableProvider::cell_status`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum CellStatus<'a> {
    /// The value is there: the table asks [`TableProvider::cell_at`] for it.
    #[default]
    Ready,
    /// The value is on its way: the table draws a placeholder.
    Loading,
    /// The value couldn't be had: the table draws a short error, with this message on hover.
    Failed(Cow<'a, str>),
}

/// Zero-allocation lazy headers iterator.
pub struct HeaderIter<'a> {
    provider: &'a dyn TableProvider,
    index: usize,
    count: usize,
}

impl<'a> HeaderIter<'a> {
    pub fn new(provider: &'a dyn TableProvider) -> Self {
        Self {
            provider,
            index: 0,
            count: provider.column_count(),
        }
    }
}

impl<'a> Iterator for HeaderIter<'a> {
    type Item = Cow<'a, str>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index < self.count {
            let res = self.provider.header(self.index);
            self.index += 1;
            res
        } else {
            None
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.count.saturating_sub(self.index);
        (remaining, Some(remaining))
    }
}

impl ExactSizeIterator for HeaderIter<'_> {
    fn len(&self) -> usize {
        self.count.saturating_sub(self.index)
    }
}

/// A zero-allocation row wrapper that references cell data directly from a provider.
#[derive(Copy, Clone)]
pub struct BorrowedRow<'a> {
    pub provider: &'a dyn TableProvider,
    pub row_index: usize,
}

impl Row for BorrowedRow<'_> {
    fn try_cell(&self, col_index: usize) -> Result<Option<TableCell<'_>>, TableError> {
        self.provider.cell_at(self.row_index, col_index)
    }

    fn cell(&self, col_index: usize) -> Option<TableCell<'_>> {
        self.provider
            .cell_at(self.row_index, col_index)
            .ok()
            .flatten()
    }

    fn row_index(&self) -> Option<usize> {
        Some(self.row_index)
    }

    fn column_count(&self) -> usize {
        self.provider.column_count()
    }
}

/// Trait implemented by datasets to back the interactive table system.
///
/// ## Lazy tables
///
/// A provider whose rows aren't all in memory (a file of billions of rows read as the user
/// scrolls) says so with [`Self::is_lazy`], and loads what is drawn: [`Self::prepare`] is told
/// the rows and columns of each show pass before any cell is asked for, and
/// [`Self::cell_status`] says which cells are still [`CellStatus::Loading`] (drawn as a
/// placeholder) or [`CellStatus::Failed`]; only [`CellStatus::Ready`] cells are asked for with
/// [`Self::cell_at`]. The table doesn't repaint by itself while cells load: request a repaint
/// ([`egui::Context::request_repaint`]) when data arrives. Columns that can't be sorted or
/// filtered without reading every row say so with [`Self::can_sort`] and [`Self::can_filter`],
/// which hides those controls.
pub trait TableProvider {
    /// Stable identity within this table. Override when physical row indices can change.
    /// Keys must be unique and must not be reused for a different logical row.
    fn row_key(&self, row_index: usize) -> egui::Id {
        egui::Id::unique(row_index)
    }

    fn row_selectable(&self, _row_index: usize) -> bool {
        true
    }

    /// Called once per show pass, before any [`Self::cell_at`] or [`Self::cell_status`], with
    /// what is about to be drawn: start loading it here. A full sizing pass (columns fitted to
    /// their contents) gives every column; a lazy provider's gives at most a few hundred rows.
    fn prepare(&self, _view: &Viewport<'_>) {}

    /// Whether a cell's value can be drawn yet. Only a [`CellStatus::Ready`] cell is asked for
    /// with [`Self::cell_at`] (and given to a custom cell renderer); a loading cell is drawn as a
    /// placeholder, and a failed one as a short error with the message on hover. Rows are
    /// selected and clicked alike, whatever their cells' status. Ready by default.
    fn cell_status(&self, _row_index: usize, _col_index: usize) -> CellStatus<'_> {
        CellStatus::Ready
    }

    /// Whether the rows aren't all in memory, so the table must only touch the rows drawn: a
    /// full sizing pass then lays out at most the visible rows (a few hundred), never all of
    /// them. `false` by default.
    fn is_lazy(&self) -> bool {
        false
    }

    /// Whether the column can be sorted ([`Self::sort_active_rows`]). The header hides its sort
    /// control for a column that can't, and the table never sorts by it. `true` by default.
    fn can_sort(&self, _col_index: usize) -> bool {
        true
    }

    /// Whether the column can be filtered ([`Self::filter_rows`]). The header hides its filter
    /// controls for a column that can't, and the table never filters by it. `true` by default.
    fn can_filter(&self, _col_index: usize) -> bool {
        true
    }

    fn column_count(&self) -> usize;
    fn header(&self, index: usize) -> Option<Cow<'_, str>>;

    /// Which side of its column a column's title and built-in cell text sit against:
    /// `Align::Min` (the default) for the left, `Align::Max` for the right, as suits numbers.
    /// Custom cells lay out their own contents.
    fn column_halign(&self, _col_index: usize) -> egui::Align {
        egui::Align::Min
    }

    /// A description of the column shown while the pointer rests on its header (its type,
    /// sizes, statistics), or `None` for no tooltip. Asked only while the header is hovered, so
    /// it may take time to build: cache it if it does. `None` by default.
    fn header_tooltip(&self, _index: usize) -> Option<Cow<'_, str>> {
        None
    }

    /// A second, smaller line under the column's title (its type or unit), drawn when the header
    /// row is tall enough for two lines ([`crate::table::TableKit::with_header_height`]), or
    /// `None` for none. `None` by default.
    fn header_subtitle(&self, _index: usize) -> Option<Cow<'_, str>> {
        None
    }

    fn headers(&self) -> HeaderIter<'_>;

    fn row_count(&self) -> usize;

    /// Direct cellular random-access method.
    ///
    /// Override this in your custom collections to achieve O(1) performance
    /// and completely bypass heap-allocation pathways during rendering.
    fn cell_at(
        &self,
        row_index: usize,
        col_index: usize,
    ) -> Result<Option<TableCell<'_>>, TableError> {
        // Fallback default: Query row_at and copy values to satisfy lifetimes
        if let Some(owned_row) = self.row_at(row_index)?
            && let Some((val, hover)) = owned_row.cells.get(col_index)
        {
            return Ok(Some((
                Cow::Owned(val.to_string()),
                hover.as_ref().map(|h| Cow::Owned(h.to_string())),
            )));
        }
        Ok(None)
    }

    /// Processes a single row by index. Override this for O(1) random access.
    fn for_row_at(&self, index: usize, f: &mut RowCallback<'_>) -> Result<(), TableError> {
        let mut idx = 0;
        self.for_all_rows(&mut |row| {
            if idx == index {
                f(row)?;
            }
            idx += 1;
            Ok(())
        })
    }

    /// Randomly fetches a single row as an [`OwnedRow`]. This is the access path used
    /// by the rendering delegate for visible rows.
    ///
    /// The default implementation walks the dataset sequentially (O(N)) and should be
    /// overridden for true O(1) random access whenever the backing store supports it.
    fn row_at(&self, index: usize) -> Result<Option<OwnedRow>, TableError> {
        if index >= self.row_count() {
            return Ok(None);
        }
        let mut out: Option<OwnedRow> = None;
        let mut idx = 0usize;
        self.for_all_rows(&mut |row| {
            if idx == index {
                out = Some(row.to_owned_row());
            }
            idx += 1;
            Ok(())
        })?;
        Ok(out)
    }

    /// Sequentially processes each selected row with the provided callback.
    fn for_selected_rows(
        &self,
        state: &TableState,
        f: &mut RowCallback<'_>,
    ) -> Result<(), TableError>;

    /// Sequentially processes every row in the dataset.
    fn for_all_rows(&self, f: &mut RowCallback<'_>) -> Result<(), TableError>;

    /// Sorts the active row indices by the specified column.
    /// Uses a generic string-based fallback sorting implementation, but can be overridden.
    fn sort_active_rows(
        &self,
        active_rows: &mut Vec<usize>,
        col_index: usize,
        ascending: bool,
    ) -> Result<(), TableError> {
        if active_rows.len() <= 1 {
            return Ok(());
        }

        let active_set: RoaringTreemap = active_rows.iter().map(|&i| i as u64).collect();
        let mut sort_keys = Vec::with_capacity(active_rows.len());

        let mut idx = 0usize;
        self.for_all_rows(&mut |row| {
            if active_set.contains(idx as u64) {
                let val = row
                    .cell(col_index)
                    .map(|(v, _)| v.to_compact_string())
                    .unwrap_or_default();
                sort_keys.push((idx, val));
            }
            idx += 1;
            Ok(())
        })?;

        if ascending {
            sort_keys.sort_by(|a, b| a.1.cmp(&b.1));
        } else {
            sort_keys.sort_by(|a, b| b.1.cmp(&a.1));
        }

        *active_rows = sort_keys.into_iter().map(|(idx, _)| idx).collect();
        Ok(())
    }

    /// Filters all rows sequentially. Override this to implement custom parallel filtering (e.g. Rayon).
    ///
    /// The table calls it only with at least one filter, each on a column the provider can filter
    /// ([`Self::can_filter`]); with none, every row is shown in order without asking.
    fn filter_rows(
        &self,
        state: &TableState,
        filters: &[(usize, Filter)],
    ) -> Result<Vec<usize>, TableError> {
        if filters.is_empty() {
            return Ok((0..self.row_count()).collect());
        }

        let initial_capacity = self.row_count().min(2048);
        let mut passing_indices = Vec::with_capacity(initial_capacity);
        let mut row_idx = 0;

        self.for_all_rows(&mut |row| {
            let highlight = state.highlights.get_usize(row_idx);
            let mut matches = true;

            for &(col_idx, ref filter) in filters {
                if let Some(cell) = row.cell(col_idx) {
                    if !filter.matches(&cell.0, highlight) {
                        matches = false;
                        break;
                    }
                } else {
                    matches = false;
                    break;
                }
            }

            if matches {
                passing_indices.push(row_idx);
            }
            row_idx += 1;
            Ok(())
        })?;

        Ok(passing_indices)
    }

    /// Returns tree nesting parameters for a given row.
    /// Evaluates to `None` by default (representing traditional non-hierarchical flat tables).
    fn row_hierarchy(&self, _state: &TableState, _row_index: usize) -> Option<RowHierarchy> {
        None
    }

    /// Returns whether this provider represents a hierarchical tree table.
    /// Returns `false` by default.
    fn is_tree(&self) -> bool {
        false
    }

    /// Returns the active parent row index for a given row (if any).
    fn row_parent(&self, _row_index: usize) -> Option<usize> {
        None
    }

    /// Returns the child row indices nested immediately under the specified row.
    fn row_children(&self, _row_index: usize) -> Vec<usize> {
        Vec::new()
    }

    /// Returns whether an individual row matches the currently active column filters.
    fn row_matches(
        &self,
        _state: &TableState,
        _row_index: usize,
        _filters: &[(usize, Filter)],
        _highlight: Option<u8>,
    ) -> bool {
        true
    }
}

impl dyn TableProvider + '_ {
    /// Maps over each selected row with a closure and collects the results into a flat Vector.
    pub fn map_selected_rows<T, F>(
        &self,
        state: &TableState,
        mut f: F,
    ) -> Result<Vec<T>, TableError>
    where
        F: FnMut(&dyn Row) -> Result<T, TableError>,
    {
        let mut results = Vec::with_capacity(state.selected_rows.len() as usize);
        self.for_selected_rows(state, &mut |row| {
            results.push(f(row)?);
            Ok(())
        })?;
        Ok(results)
    }

    /// Maps only the first selected row (if any) and returns the result, stopping iteration immediately.
    pub fn map_first_selected_row<T, F>(
        &self,
        state: &TableState,
        f: F,
    ) -> Result<Option<T>, TableError>
    where
        F: FnOnce(&dyn Row) -> Result<T, TableError>,
    {
        let mut result = None;
        let mut f_opt = Some(f);

        self.for_selected_rows(state, &mut |row| {
            if let Some(f_once) = f_opt.take() {
                result = Some(f_once(row)?);
            }
            Ok(())
        })?;

        Ok(result)
    }
}

/// Helper trait to parse, extract, or fall back between primary text and hover text in rows.
pub trait RowSliceExt {
    /// Extracts the primary text at the specified column index.
    fn get_primary(&self, col_index: usize) -> Result<Cow<'_, str>, TableError>;

    /// Extracts the hover/alternate text at the specified column index.
    fn get_hover(&self, col_index: usize) -> Result<Cow<'_, str>, TableError>;

    /// Parses the primary text at the specified column index into type `T`.
    fn parse_primary<T>(&self, col_index: usize) -> Result<T, TableError>
    where
        T: std::str::FromStr,
        <T as std::str::FromStr>::Err: std::fmt::Display;

    /// Parses the hover text at the specified column index into type `T`.
    fn parse_hover<T>(&self, col_index: usize) -> Result<T, TableError>
    where
        T: std::str::FromStr,
        <T as std::str::FromStr>::Err: std::fmt::Display;
}

impl RowSliceExt for dyn Row + '_ {
    fn get_primary(&self, col_index: usize) -> Result<Cow<'_, str>, TableError> {
        self.cell(col_index)
            .map(|(val, _)| val)
            .ok_or(TableError::CorruptedState)
    }

    fn get_hover(&self, col_index: usize) -> Result<Cow<'_, str>, TableError> {
        self.cell(col_index)
            .and_then(|(_, hover)| hover)
            .ok_or(TableError::CorruptedState)
    }

    fn parse_primary<T>(&self, col_index: usize) -> Result<T, TableError>
    where
        T: std::str::FromStr,
        <T as std::str::FromStr>::Err: std::fmt::Display,
    {
        T::from_str(self.get_primary(col_index)?.as_ref())
            .map_err(|e| TableError::Generic(e.to_string()))
    }

    fn parse_hover<T>(&self, col_index: usize) -> Result<T, TableError>
    where
        T: std::str::FromStr,
        <T as std::str::FromStr>::Err: std::fmt::Display,
    {
        T::from_str(self.get_hover(col_index)?.as_ref())
            .map_err(|e| TableError::Generic(e.to_string()))
    }
}

/// Evaluation context supplied to active toolbar operations during executions.
pub struct OperationContext<'a, 'b> {
    pub ui: &'a mut egui::Ui,
    pub data: &'a mut TableState,
    pub provider: &'b dyn TableProvider,
}

/// Coordinates grouped sequences of toolbar actions, polling systems, and error dialogs.
#[derive(Debug, Default)]
pub struct TableOperations {
    pub groups: Vec<Vec<Box<dyn TableOperation>>>,
    pub pending_tracker: HashSet<(usize, usize), ahash::RandomState>,
    pub last_tick: u64,
}

impl TableOperations {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_group(mut self, group: Vec<Box<dyn TableOperation>>) -> Self {
        self.groups.push(group);
        self
    }

    #[must_use]
    pub fn with_operation(mut self, op: impl TableOperation + 'static) -> Self {
        if let Some(group) = self.groups.last_mut() {
            group.push(Box::new(op));
        } else {
            self.groups.push(vec![Box::new(op)]);
        }
        self
    }

    /// Evaluates state transitions exactly once per unique frame tick.
    /// Returns `true` if any completed operation requested a view refresh.
    pub fn update(&mut self, ctx: &egui::Context) -> bool {
        let mut refresh = false;
        let current_tick = ctx.cumulative_frame_nr();
        if self.last_tick != current_tick {
            self.last_tick = current_tick;

            for (g_idx, op_group) in self.groups.iter_mut().enumerate() {
                for (op_idx, op) in op_group.iter_mut().enumerate() {
                    let key = (g_idx, op_idx);
                    let pending = op.is_pending();
                    let was_pending = self.pending_tracker.contains(&key);

                    if was_pending && !pending {
                        self.pending_tracker.remove(&key);
                        let success = op.error().is_none();
                        op.on_completed(success);
                        if op.refresh_on_completion() {
                            refresh = true;
                        }
                    } else if !was_pending && pending {
                        self.pending_tracker.insert(key);
                    }
                }
            }
        }
        refresh
    }

    /// Renders standard table operation buttons with default look.
    pub fn gui(
        &mut self,
        ui: &mut egui::Ui,
        provider: &dyn TableProvider,
        data: &mut TableState,
        context_menu: bool,
    ) -> Result<bool, TableError> {
        self.gui_custom(
            ui,
            provider,
            data,
            context_menu,
            |ui, op, enabled, reason, context_menu| {
                ui.add_enabled_ui(enabled, |ui| {
                    let mut button = ui
                        .button(op.get_name(context_menu).as_ref())
                        .on_hover_text(op.name());
                    if !enabled {
                        button = button.on_disabled_hover_text(format!("{}\n{reason}", op.name()));
                    }
                    button
                })
                .inner
            },
        )
    }

    /// Renders table operations using a custom button builder callback.
    ///
    /// This handles all the state machine details (polling, execution, pending modes, group separation)
    /// but allows full control over the visual presentation of each button.
    pub fn gui_custom<F>(
        &mut self,
        ui: &mut egui::Ui,
        provider: &dyn TableProvider,
        data: &mut TableState,
        context_menu: bool,
        mut button_renderer: F,
    ) -> Result<bool, TableError>
    where
        F: FnMut(
            &mut egui::Ui,
            &mut Box<dyn TableOperation>,
            bool, // enabled
            &str, // localized disabled reason
            bool, // context_menu
        ) -> egui::Response,
    {
        let refresh = self.update(ui.ctx());
        let mut any_clicked = false;
        let num_groups = self.groups.len();

        // Render operations and process interactions
        for (g_idx, op_group) in self.groups.iter_mut().enumerate() {
            for op in op_group {
                let is_pending = op.is_pending();

                if op.pollable() {
                    op.poll(ui, data)?;
                }
                let (enabled, reason) = if is_pending {
                    (false, t!("operation-pending"))
                } else {
                    op.evaluate_enablement(data)
                };
                if !context_menu {
                    op.extra_ui(ui, data)?;
                }
                let response = button_renderer(ui, op, enabled, reason.as_ref(), context_menu);
                if response.clicked() {
                    any_clicked = true;
                    let mut ctx = OperationContext { ui, data, provider };
                    op.exec(&mut ctx)?;
                }
            }
            // Draw group separators in standard layouts and menus alike
            if g_idx + 1 < num_groups {
                ui.separator();
            }
        }
        if any_clicked && context_menu {
            ui.close_kind(egui::UiKind::Menu);
        }
        Ok(refresh)
    }

    /// Renders all operations in a specific group.
    /// This is useful for building custom caller layouts, submenus, and advanced structural separations.
    pub fn show_group<F>(
        &mut self,
        ui: &mut egui::Ui,
        provider: &dyn TableProvider,
        data: &mut TableState,
        group_idx: usize,
        context_menu: bool,
        mut button_renderer: F,
    ) -> Result<bool, TableError>
    where
        F: FnMut(
            &mut egui::Ui,
            &mut Box<dyn TableOperation>,
            bool, // enabled
            &str, // localized disabled reason
        ) -> egui::Response,
    {
        if group_idx >= self.groups.len() {
            return Ok(false);
        }

        let refresh = self.update(ui.ctx());
        let mut any_clicked = false;

        let op_group = &mut self.groups[group_idx];
        for op in op_group {
            let is_pending = op.is_pending();

            if op.pollable() {
                op.poll(ui, data)?;
            }
            let (enabled, reason) = if is_pending {
                (false, t!("operation-pending"))
            } else {
                op.evaluate_enablement(data)
            };

            if !context_menu {
                op.extra_ui(ui, data)?;
            }

            let response = button_renderer(ui, op, enabled, reason.as_ref());
            if response.clicked() {
                any_clicked = true;
                let mut ctx = OperationContext { ui, data, provider };
                op.exec(&mut ctx)?;
            }
        }

        if any_clicked && context_menu {
            ui.close_kind(egui::UiKind::Menu);
        }

        Ok(refresh)
    }

    /// Renders a single operation directly at a specific group and operation index.
    /// Gives the caller total control over fine-grained placement and visual arrangement.
    #[expect(
        clippy::too_many_arguments,
        reason = "Preserve the public single-operation renderer signature for existing callers"
    )]
    pub fn show_operation<F>(
        &mut self,
        ui: &mut egui::Ui,
        provider: &dyn TableProvider,
        data: &mut TableState,
        group_idx: usize,
        op_idx: usize,
        context_menu: bool,
        button_renderer: F,
    ) -> Result<bool, TableError>
    where
        F: FnOnce(
            &mut egui::Ui,
            &mut Box<dyn TableOperation>,
            bool, // enabled
            &str, // localized disabled reason
        ) -> egui::Response,
    {
        if group_idx >= self.groups.len() || op_idx >= self.groups[group_idx].len() {
            return Ok(false);
        }

        let refresh = self.update(ui.ctx());

        let op = &mut self.groups[group_idx][op_idx];
        let is_pending = op.is_pending();

        if op.pollable() {
            op.poll(ui, data)?;
        }
        let (enabled, reason) = if is_pending {
            (false, t!("operation-pending"))
        } else {
            op.evaluate_enablement(data)
        };

        if !context_menu {
            op.extra_ui(ui, data)?;
        }

        let response = button_renderer(ui, op, enabled, reason.as_ref());
        if response.clicked() {
            let mut ctx = OperationContext { ui, data, provider };
            op.exec(&mut ctx)?;
            if context_menu {
                ui.close_kind(egui::UiKind::Menu);
            }
        }

        Ok(refresh)
    }
}

/// Triggers for when table actions can execute.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TableOperationEnablement {
    #[default]
    Always,
    AtLeastOneFiltered,
    AtLeastOneSelected,
    OneSelected,
}

/// Trait defining a single modular table operation.
pub trait TableOperation: std::any::Any + std::fmt::Debug + Send + Sync {
    fn name(&self) -> Cow<'_, str>;
    fn icon(&self) -> &'static str {
        "X"
    }
    fn get_name(&self, full: bool) -> Cow<'_, str> {
        if full {
            Cow::Owned(format!("{} {}", self.name(), self.icon()))
        } else {
            Cow::Borrowed(self.icon())
        }
    }
    fn refresh_on_completion(&self) -> bool {
        false
    }
    fn pollable(&self) -> bool {
        false
    }
    fn is_first_page(&self) -> bool {
        true
    }
    fn is_last_page(&self) -> bool {
        true
    }
    fn enabled(&self) -> TableOperationEnablement;
    fn exec(&mut self, ctx: &mut OperationContext<'_, '_>) -> Result<(), TableError>;
    fn extra_ui(&mut self, _ui: &mut egui::Ui, _data: &mut TableState) -> Result<(), TableError> {
        Ok(())
    }
    fn is_pending(&mut self) -> bool {
        false
    }

    /// Event hook called exactly once when the operation transitions from pending to completed.
    fn on_completed(&mut self, _success: bool) {}

    /// Routine tick loop, natively fired if `pollable()` evaluates to true.
    fn poll(&mut self, _ui: &mut egui::Ui, _data: &mut TableState) -> Result<(), TableError> {
        Ok(())
    }
    fn consume(&mut self) -> Result<(), TableError> {
        Ok(())
    }
    fn error(&self) -> Option<&str> {
        None
    }
    fn clear_error(&mut self) {}
    fn is_modal_open(&self) -> bool {
        false
    }
    fn set_modal_open(&mut self, _open: bool) {}
    fn reset(&mut self) {}

    /// Spawns an input form dialog, pausing interactions while polling.
    fn pollable_modal(
        &mut self,
        ui: &mut egui::Ui,
        centered: bool,
        action: Cow<'_, str>,
        action_progressive: Cow<'_, str>,
        input_ui: impl FnOnce(&mut egui::Ui, &mut Self) -> Result<(), TableError>,
    ) -> Result<(), TableError>
    where
        Self: Sized,
    {
        if self.is_modal_open() {
            egui::Modal::new(ui.scope_id().with("pollable_modal"))
                .show(ui.ctx(), |ui| {
                    ui.scope_builder(
                        egui::UiBuilder::new().layout(egui::Layout::top_down(if centered {
                            egui::Align::Center
                        } else {
                            egui::Align::Min
                        })),
                        |ui| {
                            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                            ui.heading(
                                egui::RichText::new(format!("{} {}", self.name(), self.icon()))
                                    .strong(),
                            );
                            ui.separator();
                            ui.spacing_mut().item_spacing.y = 5.0;

                            let is_pending = self.is_pending();
                            ui.add_enabled_ui(!is_pending, |ui| input_ui(ui, self))
                                .inner?;
                            ui.add_space(10.0);

                            if let Some(error) = self.error() {
                                ui.colored_label(egui::Color32::RED, t!("error"));
                                ui.colored_label(egui::Color32::RED, error);
                            }

                            if is_pending {
                                ui.label(action_progressive);
                                ui.add_space(5.0);
                                ui.spinner();
                            } else {
                                if self.is_last_page() {
                                    let is_allowed = self.poll_allow_execution();
                                    if ui
                                        .add_enabled(is_allowed, egui::Button::new(action))
                                        .clicked()
                                    {
                                        self.clear_error();
                                        self.consume()?;
                                    }
                                }
                                if self.is_first_page() && ui.button(t!("cancel")).clicked() {
                                    self.reset();
                                }
                            }
                            Ok(())
                        },
                    )
                    .inner
                })
                .inner
        } else {
            Ok(())
        }
    }

    /// Spawns a progress information dialog.
    fn polled_modal(
        &mut self,
        ui: &mut egui::Ui,
        heading: Cow<'_, str>,
        action_progressive: Cow<'_, str>,
        input_ui: impl FnOnce(&mut egui::Ui, &mut Self) -> Result<(), TableError>,
    ) -> Result<(), TableError>
    where
        Self: Sized,
    {
        if self.is_modal_open() {
            egui::Modal::new(ui.scope_id().with("polled_modal"))
                .show(ui.ctx(), |ui| {
                    ui.vertical_centered(|ui| {
                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                        ui.heading(heading);
                        ui.separator();
                        ui.spacing_mut().item_spacing.y = 5.0;

                        if self.is_pending() {
                            ui.label(action_progressive);
                            ui.add_space(5.0);
                            ui.spinner();
                        } else if let Some(error) = self.error() {
                            ui.colored_label(egui::Color32::RED, t!("error"));
                            ui.colored_label(egui::Color32::RED, error);
                        } else {
                            input_ui(ui, self)?;
                        }

                        ui.add_space(10.0);
                        if ui.button(t!("close")).clicked() {
                            self.reset();
                        }
                        Ok::<_, TableError>(())
                    })
                })
                .inner
                .inner?;
        }
        Ok(())
    }

    fn poll_allow_execution(&self) -> bool {
        true
    }

    /// Evaluates if the operation is enabled based on the current `TableState`,
    /// returning a tuple of `(is_enabled, localized_disabled_reason)`.
    fn evaluate_enablement(&self, state: &TableState) -> (bool, Cow<'static, str>) {
        match self.enabled() {
            TableOperationEnablement::Always => (true, Cow::Borrowed("")),
            TableOperationEnablement::AtLeastOneSelected => (
                !state.selected_rows.is_empty(),
                t!("operation-at-least-one"),
            ),
            TableOperationEnablement::OneSelected => {
                (state.selected_rows.len() == 1, t!("operation-one"))
            }
            TableOperationEnablement::AtLeastOneFiltered => (
                !state.active_rows.is_empty(),
                t!("operation-at-least-one-filtered"),
            ),
        }
    }
}

// Default Operations

#[derive(Debug, Default)]
pub struct CopyRows {
    pub prioritize_hovers: bool,
}

impl TableOperation for CopyRows {
    fn name(&self) -> Cow<'_, str> {
        if self.prioritize_hovers {
            t!("copy-hovered-rows")
        } else {
            t!("copy-rows")
        }
    }
    fn icon(&self) -> &'static str {
        if self.prioritize_hovers {
            "📁"
        } else {
            "📋"
        }
    }
    fn enabled(&self) -> TableOperationEnablement {
        TableOperationEnablement::AtLeastOneSelected
    }
    fn exec(&mut self, ctx: &mut OperationContext<'_, '_>) -> Result<(), TableError> {
        // Pre-allocate a default chunk size to minimize system allocator pressure
        let mut output = String::with_capacity(2048);

        ctx.provider.for_selected_rows(ctx.data, &mut |row| {
            if !output.is_empty() {
                output.push('\n');
            }
            for i in 0..row.column_count() {
                if i > 0 {
                    output.push(',');
                }
                if let Some((val, hover)) = row.cell(i) {
                    let cell_text = if self.prioritize_hovers {
                        hover.as_ref().map_or_else(|| val.as_ref(), |h| h.as_ref())
                    } else {
                        val.as_ref()
                    };
                    output.push_str(cell_text);
                }
            }
            Ok(())
        })?;

        ctx.ui.ctx().copy_text(output);
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct CopyHeadersRows {
    pub prioritize_hovers: bool,
}

impl TableOperation for CopyHeadersRows {
    fn name(&self) -> Cow<'_, str> {
        if self.prioritize_hovers {
            t!("copy-hovered-rows-with-headers")
        } else {
            t!("copy-rows-with-headers")
        }
    }
    fn icon(&self) -> &'static str {
        if self.prioritize_hovers {
            "🗄"
        } else {
            "📜"
        }
    }
    fn enabled(&self) -> TableOperationEnablement {
        TableOperationEnablement::AtLeastOneSelected
    }

    fn exec(&mut self, ctx: &mut OperationContext<'_, '_>) -> Result<(), TableError> {
        // Pre-allocate a reasonable capacity for headers and initial rows
        let mut output = String::with_capacity(2048);

        // 1. Write the headers directly into the buffer (replacing headers.join(","))
        for (i, header) in ctx.provider.headers().enumerate() {
            if i > 0 {
                output.push(',');
            }
            output.push_str(&header);
        }

        // 2. Stream the selected rows sequentially into the same buffer
        ctx.provider.for_selected_rows(ctx.data, &mut |row| {
            output.push('\n');
            for i in 0..row.column_count() {
                if i > 0 {
                    output.push(',');
                }
                if let Some((val, hover)) = row.cell(i) {
                    let cell_text = if self.prioritize_hovers {
                        hover.as_ref().map_or_else(|| val.as_ref(), |h| h.as_ref())
                    } else {
                        val.as_ref()
                    };
                    output.push_str(cell_text);
                }
            }
            Ok(())
        })?;

        // 3. Send the single allocated string to the clipboard
        ctx.ui.ctx().copy_text(output);
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct FilterSelectAll;

impl TableOperation for FilterSelectAll {
    fn name(&self) -> Cow<'_, str> {
        t!("select-filtered")
    }
    fn icon(&self) -> &'static str {
        "☑"
    }
    fn enabled(&self) -> TableOperationEnablement {
        TableOperationEnablement::Always
    }
    fn exec(&mut self, ctx: &mut OperationContext<'_, '_>) -> Result<(), TableError> {
        let data = &mut *ctx.data;
        if data.active_rows.is_identity() {
            if let Some(bits) = row_bits(data.active_rows.len()) {
                data.selected_rows.insert_range(bits);
            }
        } else {
            let bits = data.active_rows.iter().filter_map(row_bit);
            data.selected_rows.extend(bits);
        }
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct FilterDeSelectAll;

impl TableOperation for FilterDeSelectAll {
    fn name(&self) -> Cow<'_, str> {
        t!("deselect-filtered")
    }
    fn icon(&self) -> &'static str {
        "❎"
    }
    fn enabled(&self) -> TableOperationEnablement {
        TableOperationEnablement::Always
    }
    fn exec(&mut self, ctx: &mut OperationContext<'_, '_>) -> Result<(), TableError> {
        let data = &mut *ctx.data;
        if data.active_rows.is_identity() {
            if let Some(bits) = row_bits(data.active_rows.len()) {
                data.selected_rows.remove_range(bits);
            }
        } else {
            for bit in data.active_rows.iter().filter_map(row_bit) {
                data.selected_rows.remove(bit);
            }
        }
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct SelectAll;

impl TableOperation for SelectAll {
    fn name(&self) -> Cow<'_, str> {
        t!("select-all")
    }
    fn icon(&self) -> &'static str {
        "✔"
    }
    fn enabled(&self) -> TableOperationEnablement {
        TableOperationEnablement::Always
    }
    /// Selects every row the bitmaps hold: the first `2^32` (see
    /// [`crate::state::BITMAP_ROWS`]).
    fn exec(&mut self, ctx: &mut OperationContext<'_, '_>) -> Result<(), TableError> {
        ctx.data.selected_rows.clear();
        if let Some(bits) = row_bits(ctx.provider.row_count()) {
            ctx.data.selected_rows.insert_range(bits);
        }
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct DeSelectAll;

impl TableOperation for DeSelectAll {
    fn name(&self) -> Cow<'_, str> {
        t!("deselect-all")
    }
    fn icon(&self) -> &'static str {
        "❌"
    }
    fn enabled(&self) -> TableOperationEnablement {
        TableOperationEnablement::Always
    }
    fn exec(&mut self, ctx: &mut OperationContext<'_, '_>) -> Result<(), TableError> {
        ctx.data.selected_rows.clear();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct DummyProvider {
        fail: bool,
    }

    impl TableProvider for DummyProvider {
        fn column_count(&self) -> usize {
            2
        }
        fn header(&self, _index: usize) -> Option<Cow<'_, str>> {
            Some(Cow::Borrowed("Col"))
        }
        fn headers(&self) -> HeaderIter<'_> {
            HeaderIter::new(self)
        }
        fn row_count(&self) -> usize {
            1
        }
        fn cell_at(&self, _row: usize, _col: usize) -> Result<Option<TableCell<'_>>, TableError> {
            if self.fail {
                Err(TableError::CorruptedState)
            } else {
                Ok(Some((Cow::Borrowed("val"), None)))
            }
        }
        fn for_all_rows(&self, _f: &mut RowCallback<'_>) -> Result<(), TableError> {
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
    fn test_owned_row_try_cell() {
        let row = OwnedRow {
            cells: vec![
                (compact_str::CompactString::new("alpha"), None),
                (compact_str::CompactString::new("beta"), None),
            ],
        };
        assert_eq!(
            row.try_cell(0).unwrap().map(|(val, _)| val),
            Some(Cow::Borrowed("alpha"))
        );
        assert_eq!(
            row.try_cell(1).unwrap().map(|(val, _)| val),
            Some(Cow::Borrowed("beta"))
        );
        assert!(row.try_cell(2).unwrap().is_none());
    }

    #[test]
    fn test_borrowed_row_try_cell_and_compatibility() {
        let ok_provider = DummyProvider { fail: false };
        let ok_row = BorrowedRow {
            provider: &ok_provider,
            row_index: 0,
        };
        assert_eq!(
            ok_row.try_cell(0).unwrap().map(|(val, _)| val),
            Some(Cow::Borrowed("val"))
        );
        assert_eq!(
            ok_row.cell(0).map(|(val, _)| val),
            Some(Cow::Borrowed("val"))
        );

        let err_provider = DummyProvider { fail: true };
        let err_row = BorrowedRow {
            provider: &err_provider,
            row_index: 0,
        };
        assert!(matches!(
            err_row.try_cell(0),
            Err(TableError::CorruptedState)
        ));
        // Backwards compatibility: cell() suppresses error to None
        assert!(err_row.cell(0).is_none());
    }

    #[test]
    fn test_table_provider_default_keys_and_selectable() {
        let provider = DummyProvider { fail: false };
        assert_eq!(provider.row_key(0), egui::Id::unique(0usize));
        assert_eq!(provider.row_key(42), egui::Id::unique(42usize));
        assert!(provider.row_selectable(0));
        assert!(provider.row_selectable(99));
    }
}
