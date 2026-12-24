//! Custom interactive view states mapped seamlessly to virtualization targets.

use std::{
    collections::HashMap,
    iter::FusedIterator,
    ops::{Range, RangeInclusive},
    sync::Arc,
};

use compact_str::CompactString;
use fluent_zero::t;
use roaring::{RoaringBitmap, RoaringTreemap};

use crate::operations::Row as _;

use super::{
    error::TableError,
    filter::Filter,
    header::{ColResponse, ColumnState},
    highlights::Highlights,
    operations::{RowHierarchy, TableProvider, VisibleRows},
};

/// How much further in each level of a tree begins.
pub(crate) const TREE_INDENT: f32 = 22.0;

/// The side of the square an expand/collapse arrow has.
pub(crate) const TREE_ARROW: f32 = 14.0;

/// How many rows the table's bitmaps can hold: rows `0..2^32`.
///
/// Selection ([`TableState::selected_rows`]), expansion ([`TableState::expanded_rows`]),
/// highlights ([`Highlights`]), and a tree's filter matches ([`TableState::filter_matches`]) are
/// `RoaringBitmap`s of `u32`. A row past them (only a lazy provider has that many) is never
/// selected, highlighted, or expanded: selecting it does nothing, and selecting every row selects
/// the first `2^32`. No row is ever stored as another (see [`row_bit`]).
pub const BITMAP_ROWS: u64 = 1 << 32;

/// A row's bit in the table's bitmaps, or `None` for a row past [`BITMAP_ROWS`].
///
/// Every bitmap access goes through this, so a row past them is left out rather than truncated
/// onto another row (row `2^32 + 5` is never row 5).
#[must_use]
#[inline]
pub fn row_bit(row: usize) -> Option<u32> {
    u32::try_from(row).ok()
}

/// The bits of rows `0..rows`, as far as the bitmaps reach ([`BITMAP_ROWS`]); `None` for no
/// rows. Insert it with `RoaringBitmap::insert_range` to select every row there can be.
#[must_use]
pub fn row_bits(rows: usize) -> Option<RangeInclusive<u32>> {
    let last = rows.checked_sub(1)?;
    Some(0..=row_bit(last).unwrap_or(u32::MAX))
}

/// How many of the first `rows` rows have bits.
pub(crate) fn rows_with_bits(rows: usize) -> usize {
    usize::try_from(BITMAP_ROWS).map_or(rows, |limit| rows.min(limit))
}

/// The rows a table shows, in order: the provider row at each visible index.
///
/// A table with no filter and no sort (and no tree) shows every row in the provider's order,
/// which is held as [`Self::All`] without a list, however many rows there are. Filtering,
/// sorting, and flattening a tree make a list ([`Self::Rows`]); clearing the filters and the sort
/// of a flat table returns it to [`Self::All`].
///
/// Read it with [`Self::get`], [`Self::position`], [`Self::iter`], and [`Self::iter_range`]; take a
/// list to change with [`Self::to_mut`] (which makes one from [`Self::All`]), for instance to sort
/// it with [`TableProvider::sort_active_rows`]
/// (`provider.sort_active_rows(state.active_rows.to_mut(), column, ascending)`):
///
/// ```
/// use egui_table_kit::state::{ActiveRows, TableState};
///
/// let mut state = TableState::new("table", 3);
/// assert_eq!(state.active_rows, ActiveRows::All(3));
/// assert_eq!(state.active_rows.get(1), Some(1));
///
/// state.active_rows.to_mut().reverse();
/// assert_eq!(state.active_rows, [2, 1, 0]);
/// assert_eq!(state.active_rows.position(2), Some(0));
/// ```
#[derive(Clone, Debug)]
pub enum ActiveRows {
    /// Rows `0..n` in the provider's order: visible index `i` shows row `i`.
    All(usize),
    /// The provider row at each visible index.
    Rows(Vec<usize>),
}

impl Default for ActiveRows {
    fn default() -> Self {
        Self::All(0)
    }
}

impl ActiveRows {
    /// How many rows are shown.
    #[must_use]
    #[inline]
    pub fn len(&self) -> usize {
        match self {
            Self::All(rows) => *rows,
            Self::Rows(rows) => rows.len(),
        }
    }

    /// Whether no row is shown.
    #[must_use]
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Whether this is [`Self::All`]: every row in the provider's order, without a list. A list
    /// that happens to be in order is not.
    #[must_use]
    #[inline]
    pub const fn is_identity(&self) -> bool {
        matches!(self, Self::All(_))
    }

    /// The provider row shown at `visible`.
    #[must_use]
    #[inline]
    pub fn get(&self, visible: usize) -> Option<usize> {
        match self {
            Self::All(rows) => (visible < *rows).then_some(visible),
            Self::Rows(rows) => rows.get(visible).copied(),
        }
    }

    /// Where the provider row `row` is shown, if it is: at once for [`Self::All`], by a search
    /// of the list otherwise (which tries `row` itself first).
    #[must_use]
    pub fn position(&self, row: usize) -> Option<usize> {
        match self {
            Self::All(rows) => (row < *rows).then_some(row),
            Self::Rows(rows) => {
                if rows.get(row) == Some(&row) {
                    Some(row)
                } else {
                    rows.iter().position(|&shown| shown == row)
                }
            }
        }
    }

    /// The provider rows shown, in order.
    #[must_use]
    pub fn iter(&self) -> ActiveRowsIter<'_> {
        self.iter_range(0..self.len())
    }

    /// The provider rows shown at the visible indices `visible` (cut to the rows there are).
    #[must_use]
    pub fn iter_range(&self, visible: Range<usize>) -> ActiveRowsIter<'_> {
        self.slice(visible).iter()
    }

    /// The provider rows shown at the visible indices `visible` (cut to the rows there are).
    #[must_use]
    pub fn slice(&self, visible: Range<usize>) -> VisibleRows<'_> {
        let len = self.len();
        let start = visible.start.min(len);
        let end = visible.end.clamp(start, len);
        match self {
            Self::All(_) => VisibleRows::Identity(start..end),
            Self::Rows(rows) => VisibleRows::Mapped(&rows[start..end]),
        }
    }

    /// The list, to change: [`Self::All`] becomes the list of its rows first.
    pub fn to_mut(&mut self) -> &mut Vec<usize> {
        if let Self::All(rows) = *self {
            *self = Self::Rows((0..rows).collect());
        }
        match self {
            Self::Rows(rows) => rows,
            Self::All(_) => unreachable!("made a list above"),
        }
    }

    /// The list, if there is one ([`Self::Rows`]).
    #[must_use]
    pub fn as_slice(&self) -> Option<&[usize]> {
        match self {
            Self::All(_) => None,
            Self::Rows(rows) => Some(rows),
        }
    }

    /// The rows shown as a list (made for [`Self::All`]).
    #[must_use]
    pub fn into_vec(self) -> Vec<usize> {
        match self {
            Self::All(rows) => (0..rows).collect(),
            Self::Rows(rows) => rows,
        }
    }

    /// Shows no row.
    pub fn clear(&mut self) {
        match self {
            Self::All(rows) => *rows = 0,
            Self::Rows(rows) => rows.clear(),
        }
    }
}

impl PartialEq for ActiveRows {
    /// Equal when the same rows are shown in the same order, list or not.
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::All(a), Self::All(b)) => a == b,
            (Self::Rows(a), Self::Rows(b)) => a == b,
            (Self::All(_), Self::Rows(rows)) | (Self::Rows(rows), Self::All(_)) => {
                self.len() == other.len() && rows.iter().enumerate().all(|(i, &row)| i == row)
            }
        }
    }
}

impl Eq for ActiveRows {}

impl PartialEq<[usize]> for ActiveRows {
    fn eq(&self, other: &[usize]) -> bool {
        match self {
            Self::All(rows) => {
                *rows == other.len() && other.iter().enumerate().all(|(i, &row)| i == row)
            }
            Self::Rows(rows) => rows.as_slice() == other,
        }
    }
}

impl<const N: usize> PartialEq<[usize; N]> for ActiveRows {
    fn eq(&self, other: &[usize; N]) -> bool {
        *self == other[..]
    }
}

impl PartialEq<Vec<usize>> for ActiveRows {
    fn eq(&self, other: &Vec<usize>) -> bool {
        *self == other[..]
    }
}

impl From<Vec<usize>> for ActiveRows {
    fn from(rows: Vec<usize>) -> Self {
        Self::Rows(rows)
    }
}

impl FromIterator<usize> for ActiveRows {
    fn from_iter<I: IntoIterator<Item = usize>>(rows: I) -> Self {
        Self::Rows(rows.into_iter().collect())
    }
}

impl<'a> IntoIterator for &'a ActiveRows {
    type Item = usize;
    type IntoIter = ActiveRowsIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// The provider rows of an [`ActiveRows`] or a [`VisibleRows`], in order.
#[derive(Clone, Debug)]
pub struct ActiveRowsIter<'a>(Inner<'a>);

#[derive(Clone, Debug)]
enum Inner<'a> {
    Identity(Range<usize>),
    Mapped(std::iter::Copied<std::slice::Iter<'a, usize>>),
}

impl<'a> ActiveRowsIter<'a> {
    pub(crate) const fn identity(rows: Range<usize>) -> Self {
        Self(Inner::Identity(rows))
    }

    pub(crate) fn mapped(rows: &'a [usize]) -> Self {
        Self(Inner::Mapped(rows.iter().copied()))
    }
}

impl Iterator for ActiveRowsIter<'_> {
    type Item = usize;

    #[inline]
    fn next(&mut self) -> Option<usize> {
        match &mut self.0 {
            Inner::Identity(rows) => rows.next(),
            Inner::Mapped(rows) => rows.next(),
        }
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        match &self.0 {
            Inner::Identity(rows) => rows.size_hint(),
            Inner::Mapped(rows) => rows.size_hint(),
        }
    }

    #[inline]
    fn nth(&mut self, n: usize) -> Option<usize> {
        match &mut self.0 {
            Inner::Identity(rows) => rows.nth(n),
            Inner::Mapped(rows) => rows.nth(n),
        }
    }
}

impl DoubleEndedIterator for ActiveRowsIter<'_> {
    #[inline]
    fn next_back(&mut self) -> Option<usize> {
        match &mut self.0 {
            Inner::Identity(rows) => rows.next_back(),
            Inner::Mapped(rows) => rows.next_back(),
        }
    }
}

impl ExactSizeIterator for ActiveRowsIter<'_> {}

impl FusedIterator for ActiveRowsIter<'_> {}

#[derive(Debug)]
pub enum FilterUpdate {
    Added(usize, Filter),
    Removed(usize),
    Modified(usize, Filter),
}

#[derive(Debug)]
pub struct TableChanges {
    pub filter_update: Option<FilterUpdate>,
    pub sort_update: Option<usize>,
    pub filter_state: Vec<(usize, Filter)>,
    pub sort_state: Option<(usize, bool)>,
}

/// What a filter opened in a tree ([`TableState::reveal_matches`]).
#[doc(hidden)]
#[derive(Debug)]
pub struct Revealed {
    /// The expanded rows without the filter.
    expanded: RoaringBitmap,
    /// The rows opened for it: those with a match somewhere below.
    opened: RoaringBitmap,
    filters: Vec<(usize, Filter)>,
}

/// Holds interactive visual properties for columns and selection structures.
///
/// Selection, expansion, highlights, and a tree's filter matches are bitmaps holding rows
/// `0..2^32` ([`BITMAP_ROWS`]); a row past them is never selected, highlighted, or expanded.
#[derive(Debug, Default)]
pub struct TableState {
    pub id: CompactString,
    pub columns: Vec<ColumnState>,
    pub highlights: Highlights,
    pub highlights_changed: bool,
    /// The provider row at each visible index (see [`ActiveRows`]).
    pub active_rows: ActiveRows,
    pub selected_rows: RoaringBitmap,
    pub expanded_rows: RoaringBitmap,
    pub last_clicked_visible_index: Option<usize>,
    pub filter_matches: RoaringBitmap,
    pub filter_cache_dirty: bool,
    /// In a tree, whether a filter opens the way to its matches, which are otherwise hidden in
    /// collapsed rows. Off by default.
    ///
    /// The rows it opens are added to [`Self::expanded_rows`], where the user can close them
    /// again. Clearing the filter brings back the expansion from before it
    /// ([`Self::expanded_without_filter`]), with the way to the selected rows left open. Replace
    /// the expansion with [`Self::set_expanded`] and [`Self::collapse_all`], which know of both.
    pub reveal_matches: bool,
    /// In a tree, whether to leave out the dotted lines that connect a row with its parents.
    pub hide_indent_guides: bool,
    pub sorted_children_cache: HashMap<usize, Arc<Vec<usize>>, ahash::RandomState>,

    // Row interaction, selection model and keyboard focus state
    pub selection_mode: crate::interaction::SelectionMode,
    pub focused_key: Option<egui::Id>,
    /// Where the focused row was shown when it was focused: a hint, used only while the row
    /// there still has [`Self::focused_key`].
    pub focused_visible_index: Option<usize>,
    pub anchor_key: Option<egui::Id>,

    #[doc(hidden)]
    pub revealed: Option<Revealed>,
    #[doc(hidden)]
    pub event_frame: Option<u64>,
    #[doc(hidden)]
    pub frame_events:
        std::collections::HashSet<(egui::Id, crate::interaction::RowEventKind), ahash::RandomState>,
}

impl TableState {
    /// Constructs and initializes view settings.
    #[must_use]
    pub fn new(id: impl Into<CompactString>, row_count: usize) -> Self {
        Self {
            id: id.into(),
            active_rows: ActiveRows::All(row_count),
            filter_cache_dirty: true, // Mark dirty initially to force first-frame population
            ..Default::default()
        }
    }

    /// Whether provider row `row` is selected (never, for a row past [`BITMAP_ROWS`]).
    #[must_use]
    pub fn is_selected(&self, row: usize) -> bool {
        row_bit(row).is_some_and(|bit| self.selected_rows.contains(bit))
    }

    /// Whether provider row `row` is expanded (never, for a row past [`BITMAP_ROWS`]).
    #[must_use]
    pub fn is_expanded(&self, row: usize) -> bool {
        row_bit(row).is_some_and(|bit| self.expanded_rows.contains(bit))
    }

    /// The expanded rows as they are without a filter: [`Self::expanded_rows`], unless a filter
    /// opened some to show its matches ([`Self::reveal_matches`]).
    ///
    /// To keep the expansion while rows change their indices, save this one.
    #[must_use]
    pub fn expanded_without_filter(&self) -> &RoaringBitmap {
        self.revealed
            .as_ref()
            .map_or(&self.expanded_rows, |revealed| &revealed.expanded)
    }

    /// Replaces the expanded rows. An active filter opens the way to its matches anew, on top.
    pub fn set_expanded(&mut self, rows: RoaringBitmap) {
        self.expanded_rows = rows;
        self.revealed = None;
        self.filter_cache_dirty = true;
    }

    /// Collapses every row, those an active filter opened too.
    pub fn collapse_all(&mut self) {
        self.expanded_rows.clear();
        if let Some(revealed) = &mut self.revealed {
            revealed.expanded.clear();
        }
        self.filter_cache_dirty = true;
    }

    /// Opens the rows on the way to the filter's matches, or closes them once it's gone.
    ///
    /// `with_match_below` are the rows with a match among their descendants.
    fn reveal(
        &mut self,
        provider: &dyn TableProvider,
        filters: Vec<(usize, Filter)>,
        with_match_below: RoaringBitmap,
    ) {
        if !self.reveal_matches || filters.is_empty() {
            if let Some(revealed) = self.revealed.take() {
                self.expanded_rows = revealed.expanded;
                self.expand_ancestors_of_selected(provider);
            }
            return;
        }
        match &mut self.revealed {
            // The same filter over other rows, or after a sort: only what's new opens, so what
            // the user closed stays closed.
            Some(revealed) if revealed.filters == filters => {
                self.expanded_rows |= &with_match_below - &revealed.opened;
                revealed.opened = with_match_below;
            }
            Some(revealed) => {
                self.expanded_rows = &revealed.expanded | &with_match_below;
                revealed.opened = with_match_below;
                revealed.filters = filters;
            }
            None => {
                let expanded = self.expanded_rows.clone();
                self.expanded_rows |= &with_match_below;
                self.revealed = Some(Revealed {
                    expanded,
                    opened: with_match_below,
                    filters,
                });
            }
        }
    }

    fn expand_ancestors_of_selected(&mut self, provider: &dyn TableProvider) {
        let row_count = provider.row_count();
        let mut seen = RoaringBitmap::new();
        for selected in &self.selected_rows {
            let mut row = selected as usize;
            // Rows in range only, and each once: a tree can be out of date, or have a cycle
            while row < row_count
                && let Some(parent) = provider.row_parent(row)
                && let Some(bit) = row_bit(parent)
                && seen.insert(bit)
            {
                self.expanded_rows.insert(bit);
                row = parent;
            }
        }
    }

    /// The active filters of the columns the provider can filter.
    fn usable_filters(&self, provider: &dyn TableProvider) -> Vec<(usize, Filter)> {
        let mut filters = self.get_filter_state();
        filters.retain(|(column, _)| provider.can_filter(*column));
        filters
    }

    /// The sort, if the provider can sort its column.
    fn usable_sort(&self, provider: &dyn TableProvider) -> Option<(usize, bool)> {
        self.get_sort_state()
            .filter(|(column, _)| provider.can_sort(*column))
    }

    /// Accesses the active filter options defined for each column.
    #[must_use]
    pub fn get_filter_state(&self) -> Vec<(usize, Filter)> {
        self.columns
            .iter()
            .enumerate()
            .filter_map(|(col_index, col)| {
                if col.response.filtering.is_empty() {
                    None
                } else {
                    Some((col_index, col.response.filtering.clone()))
                }
            })
            .collect()
    }

    /// Accesses active sorting criteria (column offset and sorting order).
    #[must_use]
    pub fn get_sort_state(&self) -> Option<(usize, bool)> {
        self.columns
            .iter()
            .enumerate()
            .find_map(|(col_index, col)| col.sort_up.map(|sort_up| (col_index, sort_up)))
    }

    /// Renders dynamic status headers detailing matching selection counts.
    #[must_use]
    pub fn counts_header(&self, row_len: usize) -> String {
        let mut counts = String::with_capacity(64);
        counts.push_str(&t!("total-rows", { "count" => row_len }));

        let active_rows_count = self.active_rows.len();
        if active_rows_count != row_len {
            counts.push_str(", ");
            counts.push_str(&t!("passing-filter", { "count" => active_rows_count }));
        }

        let selected_rows_count = self.selected_rows.len();
        if selected_rows_count != 0 {
            counts.push_str(", ");
            counts.push_str(&t!("selected", { "count" => selected_rows_count }));
        }

        counts
    }

    /// Applies header actions (sorting updates and filtering changes) to the active indices.
    pub fn process_responses(
        &mut self,
        provider: &dyn TableProvider,
        responses: Vec<ColResponse>,
    ) -> Result<(), TableError> {
        let anchor_row = self
            .last_clicked_visible_index
            .and_then(|visible| self.active_rows.get(visible));
        let changes = self.collect_responses(responses);
        let filter_update = changes.filter_update;
        // Columns the provider can't sort or filter take no part (their controls are hidden).
        let sort_update = changes
            .sort_update
            .filter(|&column| provider.can_sort(column));
        let mut filter_state = changes.filter_state;
        filter_state.retain(|(column, _)| provider.can_filter(*column));
        let sort_state = changes
            .sort_state
            .filter(|&(column, _)| provider.can_sort(column));

        if provider.is_tree() {
            if let Some(sort_col) = sort_update {
                let ascending = sort_state
                    .is_none_or(|(previous, ascending)| previous != sort_col || !ascending);
                for (index, column) in self.columns.iter_mut().enumerate() {
                    column.sort_up = (index == sort_col).then_some(ascending);
                }
                self.filter_cache_dirty = true;
            }
            if filter_update.is_some() || self.highlights_changed {
                self.filter_cache_dirty = true;
            }
            self.highlights_changed = false;
            // Sort siblings while traversing the tree. Sorting active_rows directly
            // detaches descendants from their parents and can move the root itself.
            if self.filter_cache_dirty {
                self.sorted_children_cache.clear();
                self.flatten_tree(provider)?;
                self.last_clicked_visible_index =
                    anchor_row.and_then(|row| self.active_rows.position(row));
            }
            return Ok(());
        }

        if self.highlights_changed {
            self.highlights_changed = false;
            self.filter_cache_dirty = true;
            self.sorted_children_cache.clear();

            // Only apply flat filters if this is a flat table
            if !provider.is_tree() {
                self.apply_all_filters(provider, &filter_state)?;
            }

            if let Some((sort_col, sort_up)) = sort_state {
                provider.sort_active_rows(self.active_rows.to_mut(), sort_col, sort_up)?;
            }
            return Ok(());
        }

        if let Some(update) = filter_update {
            self.sorted_children_cache.clear();

            // Only apply flat filters if this is a flat table
            if !provider.is_tree() {
                match update {
                    FilterUpdate::Added(col, filter) if provider.can_filter(col) => {
                        self.apply_incremental_filter(provider, col, &filter)?;
                    }
                    FilterUpdate::Added(..)
                    | FilterUpdate::Removed(_)
                    | FilterUpdate::Modified(_, _) => {
                        self.apply_all_filters(provider, &filter_state)?;
                    }
                }
            }

            if let Some((sort_col, sort_up)) = sort_state {
                provider.sort_active_rows(self.active_rows.to_mut(), sort_col, sort_up)?;
            }
        } else if let Some(sort_col) = sort_update {
            self.sorted_children_cache.clear();
            if let Some((already_sorted_col, sort_up)) = sort_state {
                if already_sorted_col == sort_col {
                    let column = self
                        .columns
                        .get_mut(sort_col)
                        .ok_or(TableError::CorruptedState)?;

                    let new_sort_up = !sort_up;
                    column.sort_up = Some(new_sort_up);

                    // Apply the sorted indices to active_rows in the new direction
                    provider.sort_active_rows(self.active_rows.to_mut(), sort_col, new_sort_up)?;
                } else {
                    self.apply_new_sort(provider, sort_col)?;
                }
            } else {
                self.apply_new_sort(provider, sort_col)?;
            }
        }

        Ok(())
    }

    /// Sets up a new sorting column constraint and sorts active elements.
    ///
    /// Does nothing for a column the provider can't sort ([`TableProvider::can_sort`]).
    pub fn apply_new_sort(
        &mut self,
        provider: &dyn TableProvider,
        sort_col: usize,
    ) -> Result<(), TableError> {
        if !provider.can_sort(sort_col) {
            return Ok(());
        }
        for (i, column) in self.columns.iter_mut().enumerate() {
            column.sort_up = if i == sort_col { Some(true) } else { None };
        }
        if provider.is_tree() {
            self.filter_cache_dirty = true;
            self.sorted_children_cache.clear();
            self.flatten_tree(provider)?;
            return Ok(());
        }
        provider.sort_active_rows(self.active_rows.to_mut(), sort_col, true)
    }

    /// Evaluates filtering constraints, resetting the active index map.
    ///
    /// Filters on columns the provider can't filter ([`TableProvider::can_filter`]) are left
    /// out. With no filter left, every row is shown in order ([`ActiveRows::All`]) without asking
    /// the provider ([`TableProvider::filter_rows`] isn't called).
    pub fn apply_all_filters(
        &mut self,
        provider: &dyn TableProvider,
        filters: &[(usize, Filter)],
    ) -> Result<(), TableError> {
        let usable;
        let filters = if filters
            .iter()
            .all(|(column, _)| provider.can_filter(*column))
        {
            filters
        } else {
            usable = filters
                .iter()
                .filter(|(column, _)| provider.can_filter(*column))
                .cloned()
                .collect::<Vec<_>>();
            &usable
        };
        self.active_rows = if filters.is_empty() {
            ActiveRows::All(provider.row_count())
        } else {
            ActiveRows::Rows(provider.filter_rows(self, filters)?)
        };
        Ok(())
    }

    /// Brings the active row set up to date only when the view is dirty, returning
    /// `true` if it was recomputed this call. This is the intended per-frame entry
    /// point: it is a cheap no-op when nothing has changed, avoiding a full O(N)
    /// filter pass and sort every frame.
    ///
    /// For tree providers this delegates to [`Self::flatten_tree`]; for flat tables
    /// it reapplies the active filters and (if any) the current sort. A flat table with neither
    /// shows every row in order ([`ActiveRows::All`]), without a list.
    ///
    /// Columns the provider can't filter or sort ([`TableProvider::can_filter`],
    /// [`TableProvider::can_sort`]) take no part: their filters and sort are left out.
    pub fn refresh_view(&mut self, provider: &dyn TableProvider) -> Result<bool, TableError> {
        if !self.filter_cache_dirty {
            return Ok(false);
        }

        if provider.is_tree() {
            self.flatten_tree(provider)?;
        } else {
            let filter_state = self.usable_filters(provider);
            self.apply_all_filters(provider, &filter_state)?;
            if let Some((sort_col, sort_up)) = self.usable_sort(provider) {
                provider.sort_active_rows(self.active_rows.to_mut(), sort_col, sort_up)?;
            }
        }

        self.filter_cache_dirty = false;
        Ok(true)
    }

    /// Runs filter constraints incrementally across the already-filtered row set.
    ///
    /// Does nothing for a column the provider can't filter ([`TableProvider::can_filter`]).
    pub fn apply_incremental_filter(
        &mut self,
        provider: &dyn TableProvider,
        filter_col: usize,
        filter: &Filter,
    ) -> Result<(), TableError> {
        if !provider.can_filter(filter_col) {
            return Ok(());
        }
        let mut new_active = Vec::with_capacity(self.active_rows.len());

        // Heuristic: If active rows are fewer than a threshold, look them up directly.
        if self.active_rows.len() < 1000 {
            for row_idx in &self.active_rows {
                if let Some(row) = provider.row_at(row_idx)? {
                    let highlight = self.highlights.get_usize(row_idx);
                    if let Some(cell) = row.cell(filter_col)
                        && filter.matches(&cell.0, highlight)
                    {
                        new_active.push(row_idx);
                    }
                }
            }
        } else {
            // Fallback to sequential scan if the active set is large
            let active_set = match &self.active_rows {
                ActiveRows::All(_) => None,
                ActiveRows::Rows(rows) => Some(
                    rows.iter()
                        .map(|&row| row as u64)
                        .collect::<RoaringTreemap>(),
                ),
            };
            let shown = self.active_rows.len();
            let mut row_idx = 0;
            provider.for_all_rows(&mut |row| {
                let active = match &active_set {
                    None => row_idx < shown,
                    Some(set) => set.contains(row_idx as u64),
                };
                if active {
                    let highlight = self.highlights.get_usize(row_idx);
                    if let Some(cell) = row.cell(filter_col)
                        && filter.matches(&cell.0, highlight)
                    {
                        new_active.push(row_idx);
                    }
                }
                row_idx += 1;
                Ok(())
            })?;
        }

        self.active_rows = ActiveRows::Rows(new_active);
        Ok(())
    }

    /// Renders the tree indentation guidelines and expand/collapse arrow inside a tree cell.
    /// Returns `true` if the expansion state changed (allowing immediate-mode viewport updates).
    pub fn show_tree_cell(
        &mut self,
        ui: &mut egui::Ui,
        row_index: usize,
        hierarchy: RowHierarchy,
    ) -> bool {
        let mut changed = false;
        let left = ui.cursor().left();

        #[allow(clippy::cast_precision_loss)]
        let spacing = hierarchy.indent_level as f32 * TREE_INDENT;
        if spacing > 0.0 {
            ui.add_space(spacing);

            let rect = ui.max_rect();
            let painter = ui.painter();
            let guide = if ui.visuals().dark_mode { 65 } else { 190 };
            let stroke = egui::Stroke::new(1.0, egui::Color32::from_gray(guide));

            let dash_length = 2.0;
            let gap_length = 2.0;
            let step = dash_length + gap_length;
            let total_height = rect.max.y - rect.min.y;

            if total_height > 0.0 && !self.hide_indent_guides {
                let num_steps = (total_height / step).ceil() as usize;

                let segments = (0..hierarchy.indent_level).flat_map(|i| {
                    #[allow(clippy::cast_precision_loss)]
                    let x = (i as f32).mul_add(TREE_INDENT, left) + 6.8;
                    (0..num_steps).map(move |step_idx| {
                        #[allow(clippy::cast_precision_loss)]
                        let segment_y = (step_idx as f32).mul_add(step, rect.min.y);
                        let next_y = (segment_y + dash_length).min(rect.max.y);
                        egui::Shape::line_segment(
                            [egui::pos2(x, segment_y), egui::pos2(x, next_y)],
                            stroke,
                        )
                    })
                });

                painter.extend(segments);
            }
        }

        ui.scope(|ui| {
            // Bypass minimum interactive limits to let the region shrink to its natural 14px size
            ui.spacing_mut().interact_size.x = 0.0;
            ui.spacing_mut().item_spacing.x = 4.0;

            // The same room with an arrow or without, so that rows of a level begin in line
            let arrow_size = egui::Vec2::splat(TREE_ARROW);

            if hierarchy.has_children {
                let arrow = if hierarchy.is_expanded { "⏷" } else { "⏵" };

                // Allocate an exact interactive rectangle
                let (rect, response) = ui.allocate_exact_size(arrow_size, egui::Sense::click());

                // Resolve responsive colors based on interaction states
                let arrow_color = if response.hovered() {
                    if hierarchy.is_expanded {
                        ui.visuals().warn_fg_color.linear_multiply(0.9)
                    } else {
                        ui.visuals().widgets.hovered.text_color()
                    }
                } else if hierarchy.is_expanded {
                    ui.visuals().widgets.active.text_color()
                } else {
                    ui.visuals()
                        .widgets
                        .inactive
                        .text_color()
                        .linear_multiply(0.5)
                };

                // Draw the glyph centered inside the allocated rectangle
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    arrow,
                    egui::FontId::proportional(11.0),
                    arrow_color,
                );

                let frame = ui.ctx().cumulative_frame_nr();
                let activation_id = response.id.with("expansion_frame");
                if response.clicked()
                    && !ui.is_sizing_pass()
                    && ui.ctx().data(|d| d.get_temp::<u64>(activation_id)) != Some(frame)
                {
                    ui.ctx().data_mut(|d| d.insert_temp(activation_id, frame));
                    // A row past the bitmaps can't be expanded (see `BITMAP_ROWS`).
                    if let Some(bit) = row_bit(row_index) {
                        if hierarchy.is_expanded {
                            self.expanded_rows.remove(bit);
                        } else {
                            self.expanded_rows.insert(bit);
                        }

                        self.sorted_children_cache.remove(&row_index);
                        self.filter_cache_dirty = true;
                        changed = true;
                    }
                }
            } else {
                ui.allocate_exact_size(arrow_size, egui::Sense::hover());
            }
        });

        changed
    }

    /// Evaluates clicks and modifier keys to update row selections.
    pub fn handle_row_selection(&mut self, modifiers: egui::Modifiers, row_index: usize) {
        self.handle_row_selection_at_visible(modifiers, row_index, None);
    }

    /// Evaluates clicks and modifier keys to update row selections using an optional precomputed visible index.
    ///
    /// A row past the bitmaps ([`BITMAP_ROWS`]) can't be selected: clicking it does nothing.
    pub fn handle_row_selection_at_visible(
        &mut self,
        modifiers: egui::Modifiers,
        row_index: usize,
        visible_index: Option<usize>,
    ) {
        let active_rows = &self.active_rows;
        let Some(row_idx_u32) = row_bit(row_index) else {
            return;
        };

        let current_visible_pos = visible_index
            .filter(|&idx| active_rows.get(idx) == Some(row_index))
            .or_else(|| active_rows.position(row_index));

        if modifiers.command || modifiers.ctrl {
            if self.selected_rows.contains(row_idx_u32) {
                self.selected_rows.remove(row_idx_u32);
                self.last_clicked_visible_index = None;
            } else {
                self.selected_rows.insert(row_idx_u32);
                self.last_clicked_visible_index = current_visible_pos;
            }
        } else if modifiers.shift && self.last_clicked_visible_index.is_some() {
            if let Some(anchor_visible_pos) = self.last_clicked_visible_index
                && let Some(cur_pos) = current_visible_pos
            {
                let start = anchor_visible_pos.min(cur_pos);
                let end = anchor_visible_pos.max(cur_pos);
                let visible = start..end.saturating_add(1).min(active_rows.len());
                if active_rows.is_identity() {
                    // Rows are their visible indices: insert the range at once.
                    if let Some(first) = row_bit(visible.start)
                        && let Some(bits) = row_bits(visible.end)
                        && first <= *bits.end()
                    {
                        self.selected_rows.insert_range(first..=*bits.end());
                    }
                } else {
                    for actual_row_idx in active_rows.iter_range(visible) {
                        if let Some(bit) = row_bit(actual_row_idx) {
                            self.selected_rows.insert(bit);
                        }
                    }
                }
            }
        } else if self.selected_rows.len() == 1 && self.selected_rows.contains(row_idx_u32) {
            self.selected_rows.clear();
            self.last_clicked_visible_index = None;
        } else {
            self.selected_rows.clear();
            self.selected_rows.insert(row_idx_u32);
            self.last_clicked_visible_index = current_visible_pos;
        }
    }

    /// Rebuilds the O(N) reverse-propagation subtree filter cache from scratch if dirty.
    pub fn rebuild_tree_filter_cache(&mut self, provider: &dyn TableProvider) {
        let row_count = provider.row_count();

        // Invalidate and clear sibling sort caches if the snapshot shifted (row count changed)
        let is_empty = self.filter_matches.is_empty();
        if self.filter_cache_dirty || is_empty {
            self.sorted_children_cache.clear();
        }

        if !self.filter_cache_dirty && !is_empty {
            return; // Cache is warm: do nothing!
        }
        self.filter_cache_dirty = false;
        self.filter_matches.clear();

        let active_filters = self.usable_filters(provider);
        if active_filters.is_empty() {
            // Memory Optimization: populate the entire range in O(1) time
            if let Some(bits) = row_bits(row_count) {
                self.filter_matches.insert_range(bits);
            }
            self.reveal(provider, active_filters, RoaringBitmap::new());
            return;
        }

        let mut with_match_below = RoaringBitmap::new();

        // Single-pass O(N) reverse propagation of matching subtrees. Rows past the bitmaps
        // never match (see `BITMAP_ROWS`).
        for row_idx in (0..rows_with_bits(row_count)).rev() {
            let Some(bit) = row_bit(row_idx) else {
                continue;
            };
            let highlight = self.highlights.get_usize(row_idx);
            let matches = provider.row_matches(self, row_idx, &active_filters, highlight);

            if matches {
                self.filter_matches.insert(bit);
            }

            // Propagate match state upwards to parents
            if self.filter_matches.contains(bit)
                && let Some(parent_bit) = provider.row_parent(row_idx).and_then(row_bit)
            {
                self.filter_matches.insert(parent_bit);
                if self.reveal_matches {
                    with_match_below.insert(parent_bit);
                }
            }
        }
        self.reveal(provider, active_filters, with_match_below);
    }

    /// Iteratively flattens the visible tree nodes matching the active filters into `active_rows`.
    ///
    /// Returns `Err(TableError::CorruptedState)` if a cycle or out-of-bounds row index is detected.
    pub fn flatten_tree(&mut self, provider: &dyn TableProvider) -> Result<(), TableError> {
        self.rebuild_tree_filter_cache(provider);
        let mut active = Vec::with_capacity(provider.row_count().min(4096));
        let mut stack = Vec::with_capacity(provider.row_count().min(64));
        if provider.row_count() > 0 {
            stack.push(0);
        }
        let mut visited = RoaringBitmap::new();
        let result = (|| {
            while let Some(row) = stack.pop() {
                if row >= provider.row_count() {
                    return Err(TableError::CorruptedState);
                }
                // A row past the bitmaps never matches, so it's never shown (see `BITMAP_ROWS`).
                let Some(bit) = row_bit(row).filter(|&bit| self.filter_matches.contains(bit))
                else {
                    continue;
                };
                if !visited.insert(bit) {
                    return Err(TableError::CorruptedState);
                }
                active.push(row);
                if !self.expanded_rows.contains(bit) {
                    continue;
                }
                let children = if let Some(cached) = self.sorted_children_cache.get(&row) {
                    Arc::clone(cached)
                } else {
                    let mut children = provider.row_children(row);
                    if children.iter().any(|&child| child >= provider.row_count()) {
                        return Err(TableError::CorruptedState);
                    }
                    if let Some((column, ascending)) = self.usable_sort(provider) {
                        provider.sort_active_rows(&mut children, column, ascending)?;
                    }
                    let children = Arc::new(children);
                    self.sorted_children_cache
                        .insert(row, Arc::clone(&children));
                    children
                };
                stack.extend(children.iter().rev().copied());
            }
            Ok(())
        })();
        if result.is_err() {
            self.filter_cache_dirty = true;
            self.sorted_children_cache.clear();
        } else {
            self.active_rows = ActiveRows::Rows(active);
        }
        result
    }
}

pub trait TableStateExt {
    fn collect_responses(&mut self, responses: Vec<ColResponse>) -> TableChanges;
}

impl TableStateExt for TableState {
    fn collect_responses(&mut self, responses: Vec<ColResponse>) -> TableChanges {
        let mut filter_update = None;
        let mut sort_update = None;
        let mut filter_state = Vec::with_capacity(responses.len());

        // Ensure the vector capacity covers the received header layout size
        if self.columns.len() < responses.len() {
            self.columns
                .resize_with(responses.len(), ColumnState::default);
        }

        for (col_index, response) in responses.into_iter().enumerate() {
            let col = &mut self.columns[col_index];
            let old_active = !col.response.filtering.is_empty();
            let new_active = !response.filtering.is_empty();

            if !old_active && new_active {
                filter_update = Some(FilterUpdate::Added(col_index, response.filtering.clone()));
                self.filter_cache_dirty = true;
            } else if old_active && !new_active {
                filter_update = Some(FilterUpdate::Removed(col_index));
                self.filter_cache_dirty = true;
            } else if old_active && new_active {
                let old = &col.response.filtering;
                let new = &response.filtering;

                if old.search.text() != new.search.text()
                    || old.search.options() != new.search.options()
                    || old.highlight != new.highlight
                {
                    filter_update = Some(FilterUpdate::Modified(
                        col_index,
                        response.filtering.clone(),
                    ));
                    self.filter_cache_dirty = true;
                }
            }

            if new_active {
                filter_state.push((col_index, response.filtering.clone()));
            }

            col.response = response;
            if col.response.to_sort {
                col.response.to_sort = false;
                sort_update = Some(col_index);
            }
        }

        let sort_state = self.get_sort_state();

        TableChanges {
            filter_update,
            sort_update,
            filter_state,
            sort_state,
        }
    }
}

#[cfg(test)]
mod tree_response_tests {
    use super::*;
    use crate::operations::{BorrowedRow, HeaderIter, RowCallback, TableCell};
    use std::borrow::Cow;

    struct Tree;
    impl TableProvider for Tree {
        fn column_count(&self) -> usize {
            1
        }
        fn header(&self, column: usize) -> Option<Cow<'_, str>> {
            (column == 0).then_some(Cow::Borrowed("Name"))
        }
        fn headers(&self) -> HeaderIter<'_> {
            HeaderIter::new(self)
        }
        fn row_count(&self) -> usize {
            5
        }
        fn cell_at(&self, row: usize, col: usize) -> Result<Option<TableCell<'_>>, TableError> {
            Ok(if col == 0 {
                ["root", "Zulu", "A file", "Alpha", "Z file"]
                    .get(row)
                    .map(|s| (Cow::Borrowed(*s), None))
            } else {
                None
            })
        }
        fn for_all_rows(&self, f: &mut RowCallback<'_>) -> Result<(), TableError> {
            for row_index in 0..5 {
                f(&BorrowedRow {
                    provider: self,
                    row_index,
                })?;
            }
            Ok(())
        }
        fn for_selected_rows(
            &self,
            state: &TableState,
            f: &mut RowCallback<'_>,
        ) -> Result<(), TableError> {
            for row_index in &state.selected_rows {
                f(&BorrowedRow {
                    provider: self,
                    row_index: row_index as usize,
                })?;
            }
            Ok(())
        }
        fn is_tree(&self) -> bool {
            true
        }
        fn row_matches(
            &self,
            _state: &TableState,
            row: usize,
            filters: &[(usize, Filter)],
            highlight: Option<u8>,
        ) -> bool {
            filters.iter().all(|(column, filter)| {
                self.cell_at(row, *column)
                    .ok()
                    .flatten()
                    .is_some_and(|(text, _)| filter.matches(&text, highlight))
            })
        }
        fn row_parent(&self, row: usize) -> Option<usize> {
            [None, Some(0), Some(1), Some(0), Some(3)][row]
        }
        fn row_children(&self, row: usize) -> Vec<usize> {
            match row {
                0 => vec![1, 3],
                1 => vec![2],
                3 => vec![4],
                _ => vec![],
            }
        }
    }

    #[test]
    fn header_sort_filter_and_highlight_changes_preserve_tree_order() {
        let mut state = TableState::new("tree", 5);
        state.expanded_rows.extend([0, 1, 3]);
        state.selected_rows.insert(2);
        state.refresh_view(&Tree).unwrap();
        state.last_clicked_visible_index = Some(2);
        let sort = || {
            vec![ColResponse {
                to_sort: true,
                ..Default::default()
            }]
        };
        state.process_responses(&Tree, sort()).unwrap();
        assert_eq!(state.active_rows, [0, 3, 4, 1, 2]);
        assert_eq!(state.last_clicked_visible_index, Some(4));
        state.process_responses(&Tree, sort()).unwrap();
        assert_eq!(state.active_rows, [0, 1, 2, 3, 4]);
        assert_eq!(state.last_clicked_visible_index, Some(2));
        let mut filter = ColResponse::default();
        filter.filtering.search.set_text("Z file");
        filter.filtering.search.open();
        state
            .process_responses(&Tree, vec![filter.clone()])
            .unwrap();
        assert_eq!(state.active_rows, [0, 3, 4]);
        state.highlights_changed = true;
        state.process_responses(&Tree, vec![filter]).unwrap();
        assert_eq!(state.active_rows, [0, 3, 4]);
        state
            .process_responses(&Tree, vec![ColResponse::default()])
            .unwrap();
        assert_eq!(state.active_rows, [0, 1, 2, 3, 4]);
        assert!(state.selected_rows.contains(2));
        assert!(!state.filter_cache_dirty);
    }

    /// Filters [`Tree`] by `text`, as its header does.
    fn filter_tree(state: &mut TableState, text: &str) {
        let mut response = ColResponse::default();
        if !text.is_empty() {
            response.filtering.search.set_text(text);
            response.filtering.search.open();
        }
        state.process_responses(&Tree, vec![response]).unwrap();
        state.refresh_view(&Tree).unwrap();
    }

    fn rows(rows: impl IntoIterator<Item = u32>) -> RoaringBitmap {
        rows.into_iter().collect()
    }

    #[test]
    fn a_filter_opens_the_way_to_its_matches_and_closes_it_again() {
        let mut state = TableState::new("tree", 5);
        state.expanded_rows.insert(0);
        filter_tree(&mut state, "Z file");
        assert_eq!(state.active_rows, [0, 3], "as before, unless asked for");

        filter_tree(&mut state, "");
        state.reveal_matches = true;
        filter_tree(&mut state, "Z file");
        assert_eq!(state.active_rows, [0, 3, 4]);
        assert_eq!(*state.expanded_without_filter(), rows([0]));

        // Closed by the user, and still closed after a sort or other rows
        state.expanded_rows.remove(3);
        state.filter_cache_dirty = true;
        state.refresh_view(&Tree).unwrap();
        assert_eq!(state.active_rows, [0, 3]);

        // Another filter starts from the expansion without one
        filter_tree(&mut state, "file");
        assert_eq!(state.active_rows, [0, 1, 2, 3, 4]);

        filter_tree(&mut state, "");
        assert_eq!(state.expanded_rows, rows([0]));
        assert_eq!(state.active_rows, [0, 1, 3]);
    }

    #[test]
    fn a_search_without_text_filters_nothing() {
        let mut state = TableState::new("tree", 5);
        state.reveal_matches = true;
        state.expanded_rows.insert(0);
        filter_tree(&mut state, "");
        let search = |state: &mut TableState, text: &str| {
            let mut response = ColResponse::default();
            response.filtering.search.open();
            response.filtering.search.set_text(text);
            state.process_responses(&Tree, vec![response]).unwrap();
            state.refresh_view(&Tree).unwrap();
        };

        // The search field opens: nothing else does
        search(&mut state, "");
        assert!(state.columns[0].response.filtering.search.is_active());
        assert_eq!(state.active_rows, [0, 1, 3]);
        assert_eq!(state.expanded_rows, rows([0]));

        // Its text deleted again, all is as it was, and the field still open
        search(&mut state, "Z file");
        assert_eq!(state.active_rows, [0, 3, 4]);
        search(&mut state, "");
        assert!(state.columns[0].response.filtering.search.is_active());
        assert_eq!(state.active_rows, [0, 1, 3]);
        assert_eq!(state.expanded_rows, rows([0]));
    }

    #[test]
    fn a_match_selected_while_filtering_stays_in_view() {
        let mut state = TableState::new("tree", 5);
        state.reveal_matches = true;
        filter_tree(&mut state, "file");
        state.selected_rows.insert(4);
        filter_tree(&mut state, "");
        assert_eq!(state.expanded_rows, rows([0, 3]));
        assert_eq!(state.active_rows, [0, 1, 3, 4]);
    }

    #[test]
    fn the_expansion_can_be_replaced_while_filtering() {
        let mut state = TableState::new("tree", 5);
        state.reveal_matches = true;
        filter_tree(&mut state, "Z file");
        state.set_expanded(rows([1]));
        state.refresh_view(&Tree).unwrap();
        assert_eq!(state.expanded_rows, rows([0, 1, 3]));
        assert_eq!(*state.expanded_without_filter(), rows([1]));

        state.collapse_all();
        state.refresh_view(&Tree).unwrap();
        assert_eq!(state.active_rows, [0]);
        filter_tree(&mut state, "");
        assert!(state.expanded_rows.is_empty());
    }

    #[test]
    fn applying_a_tree_sort_directly_preserves_hierarchy() {
        let mut state = TableState::new("tree", 5);
        state.columns.push(ColumnState::default());
        state.expanded_rows.extend([0, 1, 3]);
        state.apply_new_sort(&Tree, 0).unwrap();
        assert_eq!(state.active_rows, [0, 3, 4, 1, 2]);
    }

    struct CyclicTree;
    impl TableProvider for CyclicTree {
        fn column_count(&self) -> usize {
            1
        }
        fn header(&self, _col: usize) -> Option<Cow<'_, str>> {
            Some(Cow::Borrowed("Col"))
        }
        fn headers(&self) -> HeaderIter<'_> {
            HeaderIter::new(self)
        }
        fn row_count(&self) -> usize {
            3
        }
        fn cell_at(&self, _row: usize, _col: usize) -> Result<Option<TableCell<'_>>, TableError> {
            Ok(Some((Cow::Borrowed("item"), None)))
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
        fn is_tree(&self) -> bool {
            true
        }
        fn row_matches(
            &self,
            _state: &TableState,
            _row: usize,
            _filters: &[(usize, Filter)],
            _highlight: Option<u8>,
        ) -> bool {
            true
        }
        fn row_parent(&self, row: usize) -> Option<usize> {
            match row {
                1 => Some(0),
                0 => Some(1),
                _ => None,
            }
        }
        fn row_children(&self, row: usize) -> Vec<usize> {
            match row {
                0 => vec![1],
                1 => vec![0], // Cycle back to 0!
                _ => vec![],
            }
        }
    }

    #[test]
    fn test_tree_cycle_detection_returns_corrupted_state() {
        let mut state = TableState::new("cyclic", 3);
        state.expanded_rows.extend([0, 1]);
        let res = state.flatten_tree(&CyclicTree);
        assert!(matches!(res, Err(TableError::CorruptedState)));
        // Corrupted state should leave cache marked dirty and cleared
        assert!(state.filter_cache_dirty);
        assert!(state.sorted_children_cache.is_empty());
    }

    struct OutOfBoundsTree;
    impl TableProvider for OutOfBoundsTree {
        fn column_count(&self) -> usize {
            1
        }
        fn header(&self, _col: usize) -> Option<Cow<'_, str>> {
            Some(Cow::Borrowed("Col"))
        }
        fn headers(&self) -> HeaderIter<'_> {
            HeaderIter::new(self)
        }
        fn row_count(&self) -> usize {
            2
        }
        fn cell_at(&self, _row: usize, _col: usize) -> Result<Option<TableCell<'_>>, TableError> {
            Ok(Some((Cow::Borrowed("item"), None)))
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
        fn is_tree(&self) -> bool {
            true
        }
        fn row_matches(
            &self,
            _state: &TableState,
            _row: usize,
            _filters: &[(usize, Filter)],
            _highlight: Option<u8>,
        ) -> bool {
            true
        }
        fn row_parent(&self, _row: usize) -> Option<usize> {
            None
        }
        fn row_children(&self, row: usize) -> Vec<usize> {
            if row == 0 {
                vec![99] // 99 >= row_count (2)
            } else {
                vec![]
            }
        }
    }

    #[test]
    fn test_tree_out_of_bounds_child_returns_corrupted_state() {
        let mut state = TableState::new("oob", 2);
        state.expanded_rows.insert(0);
        let res = state.flatten_tree(&OutOfBoundsTree);
        assert!(matches!(res, Err(TableError::CorruptedState)));
    }

    #[test]
    fn test_refresh_view_clears_dirty_cache_for_trees() {
        let mut state = TableState::new("tree", 5);
        state.expanded_rows.extend([0, 1, 3]);
        assert!(state.filter_cache_dirty);

        let did_refresh = state.refresh_view(&Tree).unwrap();
        assert!(did_refresh);
        assert!(!state.filter_cache_dirty);
        assert_eq!(state.active_rows, [0, 1, 2, 3, 4]);

        // Subsequent frame: dirty flag is false, so refresh_view is a zero-work O(1) no-op
        let did_refresh_again = state.refresh_view(&Tree).unwrap();
        assert!(!did_refresh_again);
    }

    #[test]
    fn rows_with_and_without_children_begin_in_line() {
        let mut state = TableState::new("tree", 5);
        let ctx = egui::Context::default();
        for size in [9.0, 13.0, 20.0] {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                for font in ui.style_mut().text_styles.values_mut() {
                    font.size = size;
                }
                let mut contents = |has_children| {
                    let hierarchy = RowHierarchy {
                        indent_level: 2,
                        has_children,
                        is_expanded: false,
                    };
                    ui.horizontal(|ui| {
                        state.show_tree_cell(ui, 0, hierarchy);
                        ui.label("Name").rect.left()
                    })
                    .inner
                };
                assert_eq!(contents(true), contents(false), "at {size} points");
            });
            output.textures_delta.clear();
        }
    }

    #[test]
    fn test_show_tree_expander_arrow_sizing_pass_ignored() {
        let mut state = TableState::new("tree", 5);
        state.filter_cache_dirty = false;
        let hierarchy = RowHierarchy {
            indent_level: 1,
            has_children: true,
            is_expanded: false,
        };

        let make_input = |pos: egui::Pos2, pressed: bool, time: f64| egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(500.0, 350.0),
            )),
            time: Some(time),
            events: vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    pressed,
                    button: egui::PointerButton::Primary,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
            ..Default::default()
        };
        let arrow_pos = egui::pos2(7.0, 29.0);

        // Pass 1: Sizing pass - click must be ignored even when clicked
        let ctx1 = egui::Context::default();
        let mut out = ctx1.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(500.0, 350.0),
                )),
                time: Some(0.0),
                events: vec![egui::Event::PointerMoved(arrow_pos)],
                ..Default::default()
            },
            |ui| {
                let mut sizing_ui = ui.new_child(egui::UiBuilder::new().sizing_pass());
                let _ = state.show_tree_cell(&mut sizing_ui, 0, hierarchy);
            },
        );
        out.textures_delta.clear();

        let mut out = ctx1.run_ui(make_input(arrow_pos, true, 1.0), |ui| {
            let mut sizing_ui = ui.new_child(egui::UiBuilder::new().sizing_pass());
            let _ = state.show_tree_cell(&mut sizing_ui, 0, hierarchy);
        });
        out.textures_delta.clear();

        let mut out = ctx1.run_ui(make_input(arrow_pos, false, 1.05), |ui| {
            let mut sizing_ui = ui.new_child(egui::UiBuilder::new().sizing_pass());
            let changed = state.show_tree_cell(&mut sizing_ui, 0, hierarchy);
            assert!(!changed, "Sizing pass must never toggle expansion");
            assert!(!state.expanded_rows.contains(0));
            assert!(!state.filter_cache_dirty);
        });
        out.textures_delta.clear();

        // Pass 2: Normal pass with click
        let ctx2 = egui::Context::default();
        // Frame 0: layout pass so widget bounds are registered
        let mut out = ctx2.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(500.0, 350.0),
                )),
                time: Some(0.0),
                events: vec![egui::Event::PointerMoved(arrow_pos)],
                ..Default::default()
            },
            |ui| {
                let _ = state.show_tree_cell(ui, 0, hierarchy);
            },
        );
        out.textures_delta.clear();

        // Frame 1: Pointer press
        let mut out = ctx2.run_ui(make_input(arrow_pos, true, 1.0), |ui| {
            let _ = state.show_tree_cell(ui, 0, hierarchy);
        });
        out.textures_delta.clear();

        // Frame 2: Pointer release -> click
        let mut out = ctx2.run_ui(make_input(arrow_pos, false, 1.05), |ui| {
            let changed = state.show_tree_cell(ui, 0, hierarchy);
            assert!(changed, "Normal pass must process click");
            assert!(state.expanded_rows.contains(0));
            assert!(state.filter_cache_dirty);

            // Attempt duplicate activation in same frame
            let hierarchy_expanded = RowHierarchy {
                indent_level: 1,
                has_children: true,
                is_expanded: true,
            };
            let changed_dup = state.show_tree_cell(ui, 0, hierarchy_expanded);
            assert!(
                !changed_dup,
                "Second activation in same frame must be de-duplicated"
            );
        });
        out.textures_delta.clear();
    }
}
