use std::collections::{HashMap, HashSet};
use vnu_core::VNuMessage;

#[derive(Default)]
pub struct TableGridModel {
    pub table_counter: usize,
    pub table_stack: Vec<TableScope>,
    pub finished_table_th_ids: HashMap<usize, HashSet<String>>,
}

/// Java `ColumnRange`: 0-based columns `left..right` established by `element`.
pub struct ColumnRange {
    element: &'static str,
    left: usize,
    right: usize,
    line: usize,
    col: usize,
}

#[derive(Default)]
pub struct TableScope {
    pub table_index: usize,
    pub th_ids: HashSet<String>,
    pub columns_established_by_markup: Option<usize>,
    pub first_row_columns: Option<usize>,
    pub current_row_columns: usize,
    pub current_row_index: usize,
    pub current_row_has_cells: bool,
    pub active_row_group: Option<String>,
    pub row_group_row_count: usize,
    pub max_row_span_in_group: usize,
    /// Java `Table` column ranges no cell begins in yet, in column order.
    pub col_ranges: Vec<ColumnRange>,
    /// Java `realColumnCount`.
    pub real_column_count: usize,
    /// Java `currentColRange`: index into `col_ranges`, reset at each row.
    pub current_col_range: usize,
    pub grid: HashMap<(usize, usize), bool>,
    pub next_free_col_by_row: HashMap<usize, usize>,
    pub overlap_emitted: bool,
}

impl TableGridModel {
    pub fn reset(&mut self) {
        self.table_counter = 0;
        self.table_stack.clear();
        self.finished_table_th_ids.clear();
    }

    pub fn enter_table(&mut self) {
        self.table_counter += 1;
        self.table_stack.push(TableScope {
            table_index: self.table_counter,
            ..Default::default()
        });
    }

    pub fn enter_th_id(&mut self, id: &str) {
        if let Some(active) = self.table_stack.last_mut() {
            active.th_ids.insert(id.to_string());
        }
    }

    pub fn add_column_markup(
        &mut self,
        element: &'static str,
        span_val: usize,
        line: usize,
        col: usize,
    ) {
        if let Some(active) = self.table_stack.last_mut() {
            let left = *active.columns_established_by_markup.get_or_insert(0);
            let right = left + span_val;
            active.columns_established_by_markup = Some(right);
            active.col_ranges.push(ColumnRange {
                element,
                left,
                right,
                line,
                col,
            });
            active.real_column_count = right;
        }
    }

    pub fn enter_row_group(&mut self, group_name: &str) {
        if let Some(active) = self.table_stack.last_mut() {
            active.active_row_group = Some(group_name.to_string());
            // Cells do not span into the next row group.
            active.grid.clear();
            active.next_free_col_by_row.clear();
            active.row_group_row_count = 0;
            active.max_row_span_in_group = 0;
        }
    }

    pub fn enter_tr(&mut self, auto_tbody: bool) {
        if let Some(active) = self.table_stack.last_mut() {
            if auto_tbody && active.active_row_group.is_none() {
                active.active_row_group = Some("tbody".to_string());
            }
            active.current_row_index += 1;
            // Rows already ended no longer matter, so they do not count toward the size limit.
            let row = active.current_row_index;
            active.grid.retain(|&(r, _), _| r >= row);
            active.next_free_col_by_row.retain(|&r, _| r >= row);
            active.row_group_row_count += 1;
            active.current_row_columns = 0;
            active.current_row_has_cells = false;
            active.current_col_range = 0;
        }
    }

    pub fn place_cell(
        &mut self,
        element: &'static str,
        colspan: usize,
        rowspan: usize,
        line: usize,
        col: usize,
        msgs: &mut Vec<VNuMessage>,
    ) {
        let Some(active) = self.table_stack.last_mut() else {
            return;
        };

        if colspan > 1000 || rowspan > 65534 {
            return;
        }

        active.current_row_has_cells = true;
        let r = active.current_row_index;

        let sim_colspan = colspan.min(1000);
        // rowspan="0" spans to the end of the row group; the next row group clears the grid.
        let sim_rowspan = if rowspan == 0 {
            1024
        } else {
            rowspan.min(1024)
        };

        let next_free = active.next_free_col_by_row.entry(r).or_insert(1);
        let mut c = *next_free;
        while active.grid.contains_key(&(r, c)) {
            c += 1;
        }
        *next_free = c + sim_colspan.max(1);

        if active.grid.contains_key(&(r, c)) && !active.overlap_emitted {
            msgs.push(VNuMessage::error(
                "Table cell is overlapped by later table cell.",
                line,
                col,
            ));
            active.overlap_emitted = true;
        }

        let span_area = sim_colspan.max(1).saturating_mul(sim_rowspan.max(1));
        if active.grid.len() + span_area <= 65536 {
            for ro in 0..sim_rowspan.max(1) {
                if ro > 0 {
                    let row_free = active.next_free_col_by_row.entry(r + ro).or_insert(1);
                    if *row_free == c {
                        *row_free = c + sim_colspan.max(1);
                    }
                }
                for co in 0..sim_colspan.max(1) {
                    let cell_slot = (r + ro, c + co);
                    if active.grid.insert(cell_slot, true).is_some() && !active.overlap_emitted {
                        msgs.push(VNuMessage::error(
                            "Table cell is overlapped by later table cell.",
                            line,
                            col,
                        ));
                        active.overlap_emitted = true;
                    }
                }
            }
        } else {
            for ro in 0..sim_rowspan.max(1) {
                if ro > 0 {
                    let row_free = active.next_free_col_by_row.entry(r + ro).or_insert(1);
                    if *row_free == c {
                        *row_free = c + sim_colspan.max(1);
                    }
                }
            }
        }

        // Java `RowGroup.insertionPoint`: the right edge of the last cell.
        active.current_row_columns = c + colspan.max(1) - 1;
        active.note_cell_columns(element, c - 1, c - 1 + colspan.max(1), line, col);

        if rowspan > 1 {
            active.max_row_span_in_group = active
                .max_row_span_in_group
                .max(active.row_group_row_count + rowspan - 1);
        }
    }

    pub fn exit_tr(&mut self, line: usize, col: usize, msgs: &mut Vec<VNuMessage>) {
        let Some(active) = self.table_stack.last_mut() else {
            return;
        };

        if !active.current_row_has_cells {
            if let Some(ref group) = active.active_row_group {
                msgs.push(VNuMessage::error(
                    format!(
                        "Row {} of a row group established by a “{}” element has no cells beginning on it.",
                        active.row_group_row_count, group
                    ),
                    line,
                    col,
                ));
            } else {
                msgs.push(VNuMessage::error(
                    format!(
                        "Row {} of an implicit row group has no cells beginning on it.",
                        active.current_row_index
                    ),
                    line,
                    col,
                ));
            }
        }

        // Like Java, the row also takes in cells from earlier rows that continue it.
        let mut w = active.current_row_columns;
        while active.grid.contains_key(&(active.current_row_index, w + 1)) {
            w += 1;
        }
        if let Some(markup) = active.columns_established_by_markup {
            if w > markup {
                msgs.push(VNuMessage::error(
                    format!(
                        "A table row was {} columns wide and exceeded the column count established using column markup ({}).",
                        w, markup
                    ),
                    line,
                    col,
                ));
            } else if w < markup {
                msgs.push(VNuMessage::error(
                    format!(
                        "A table row was {} columns wide, which is less than the column count established using column markup ({}).",
                        w, markup
                    ),
                    line,
                    col,
                ));
            }
        } else if let Some(first_w) = active.first_row_columns {
            if w > first_w {
                msgs.push(VNuMessage::warning(
                    format!(
                        "A table row was {} columns wide and exceeded the column count established by the first row ({}).",
                        w, first_w
                    ),
                    line,
                    col,
                ));
            } else if w < first_w {
                msgs.push(VNuMessage::warning(
                    format!(
                        "A table row was {} columns wide, which is less than the column count established by the first row ({}).",
                        w, first_w
                    ),
                    line,
                    col,
                ));
            }
        } else if w > 0 {
            active.first_row_columns = Some(w);
        }
    }

    pub fn exit_tbody(&mut self, line: usize, col: usize, msgs: &mut Vec<VNuMessage>) {
        if let Some(active) = self.table_stack.last() {
            if active.max_row_span_in_group > active.row_group_row_count {
                msgs.push(VNuMessage::error(
                    "Table cell spans past the end of its row group established by a “tbody” element; clipped to the end of the row group.",
                    line,
                    col,
                ));
            }
        }
    }

    pub fn exit_table(&mut self, msgs: &mut Vec<VNuMessage>) {
        let Some(finished) = self.table_stack.pop() else {
            return;
        };

        for range in &finished.col_ranges {
            let text = if range.left + 1 == range.right {
                format!(
                    "Table column {} established by element “{}” has no cells beginning in it.",
                    range.right, range.element
                )
            } else {
                format!(
                    "Table columns in range {}…{} established by element “{}” have no cells beginning in them.",
                    range.left + 1,
                    range.right,
                    range.element
                )
            };
            msgs.push(VNuMessage::error(text, range.line, range.col));
        }

        self.finished_table_th_ids
            .insert(finished.table_index, finished.th_ids);
    }
}

impl TableScope {
    /// Java `Table.cell`: a cell at 0-based columns `left..right` begins in
    /// column `left`, and the columns it adds past the table's width form a
    /// new range.
    fn note_cell_columns(
        &mut self,
        element: &'static str,
        left: usize,
        right: usize,
        line: usize,
        col: usize,
    ) {
        if right > self.real_column_count {
            let from = self.real_column_count;
            self.real_column_count = right;
            if left == from {
                if left + 1 != right {
                    self.col_ranges.push(ColumnRange {
                        element,
                        left: left + 1,
                        right,
                        line,
                        col,
                    });
                }
                return;
            }
            self.col_ranges.push(ColumnRange {
                element,
                left: from,
                right,
                line,
                col,
            });
        }
        while let Some(range) = self.col_ranges.get_mut(self.current_col_range) {
            if left < range.left {
                return;
            }
            if left >= range.right {
                self.current_col_range += 1;
                continue;
            }
            if range.left + 1 == range.right {
                self.col_ranges.remove(self.current_col_range);
            } else if left == range.left {
                range.left += 1;
            } else if left + 1 == range.right {
                range.right -= 1;
            } else {
                let split = ColumnRange {
                    element: range.element,
                    left: left + 1,
                    right: range.right,
                    line: range.line,
                    col: range.col,
                };
                range.right = left;
                self.current_col_range += 1;
                self.col_ranges.insert(self.current_col_range, split);
            }
            return;
        }
    }
}
