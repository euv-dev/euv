use super::*;

/// Fluent schema builders for `EuvDataGridColumn`.
impl EuvDataGridColumn {
    /// Sets the preferred logical column width in pixels.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source column descriptor.
    /// - `f32` - Column width in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated column descriptor.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.set_width(width);
        self
    }

    /// Configures whether clicking the column header toggles sort order.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source column descriptor.
    /// - `bool` - Whether the column is sortable.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated column descriptor.
    #[must_use]
    pub fn sortable(mut self, sortable: bool) -> Self {
        self.set_unsortable(!sortable);
        self
    }

    /// Configures whether the column starts visible.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source column descriptor.
    /// - `bool` - Whether the column starts visible.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated column descriptor.
    #[must_use]
    pub fn visible(mut self, visible: bool) -> Self {
        self.set_initially_hidden(!visible);
        self
    }

    /// Enables numeric comparison when sorting this column.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source column descriptor.
    /// - `bool` - Whether numeric comparison is enabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated column descriptor.
    #[must_use]
    pub fn numeric(mut self, numeric: bool) -> Self {
        self.set_numeric(numeric);
        self
    }

    /// Returns `true` when this column permits sorting.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Column descriptor reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether sorting is enabled.
    #[must_use]
    pub fn is_sortable(&self) -> bool {
        !self.get_unsortable()
    }

    /// Returns `true` when this column starts visible by default.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Column descriptor reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the column is initially visible.
    #[must_use]
    pub fn is_visible_default(&self) -> bool {
        !self.get_initially_hidden()
    }
}

/// Signal builders and deterministic sorting, filtering, selection, and pagination logic for `EuvDataGrid`.
impl EuvDataGrid {
    /// Sets the number of rows displayed per page (`>= 1`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source data grid.
    /// - `usize` - Rows per page.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated data grid.
    #[must_use]
    pub fn page_size(mut self, page_size: usize) -> Self {
        self.set_page_size(Some(page_size.max(1)));
        self
    }

    /// Enables or disables row selection checkboxes and the select-all header.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source data grid.
    /// - `bool` - Whether row selection is enabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated data grid.
    #[must_use]
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.set_selectable(Some(selectable));
        self
    }

    /// Enables or disables the live quick-filter search input bar.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source data grid.
    /// - `bool` - Whether the search bar is shown.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated data grid.
    #[must_use]
    pub fn searchable(mut self, searchable: bool) -> Self {
        self.set_searchable(Some(searchable));
        self
    }

    /// Binds a controlled live search filter string signal.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source data grid.
    /// - `Signal<String>` - Controlled filter text signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated data grid.
    #[must_use]
    pub fn filter(mut self, filter: Signal<String>) -> Self {
        self.set_filter(Some(filter));
        self
    }

    /// Binds a controlled multi-column sort criteria stack signal.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source data grid.
    /// - `Signal<Vec<EuvDataGridSort>>` - Controlled sort criteria signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated data grid.
    #[must_use]
    pub fn sorts(mut self, sorts: Signal<Vec<EuvDataGridSort>>) -> Self {
        self.set_sorts(Some(sorts));
        self
    }

    /// Binds a controlled selected original row indices signal.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source data grid.
    /// - `Signal<Vec<usize>>` - Controlled selected row indices signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated data grid.
    #[must_use]
    pub fn selected_rows(mut self, selected_rows: Signal<Vec<usize>>) -> Self {
        self.set_selected_rows(Some(selected_rows));
        self
    }

    /// Binds a controlled 1-based current page signal.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source data grid.
    /// - `Signal<usize>` - Controlled 1-based page signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated data grid.
    #[must_use]
    pub fn page(mut self, page: Signal<usize>) -> Self {
        self.set_page(Some(page));
        self
    }

    /// Binds a controlled hidden column keys signal.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source data grid.
    /// - `Signal<Vec<String>>` - Controlled hidden column key list signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated data grid.
    #[must_use]
    pub fn hidden_columns(mut self, hidden_columns: Signal<Vec<String>>) -> Self {
        self.set_hidden_columns(Some(hidden_columns));
        self
    }

    /// Cycles sort criteria for `column_key` (`None -> Ascending -> Descending -> Removed`) in single-column or multi-column mode.
    ///
    /// # Arguments
    ///
    /// - `&[EuvDataGridSort]` - Active sort criteria stack.
    /// - `&str` - Activated column key.
    /// - `bool` - When `true`, preserves existing sort criteria for other columns (multi-column sort).
    ///
    /// # Returns
    ///
    /// - `Vec<EuvDataGridSort>` - Updated sort criteria stack.
    #[must_use]
    pub fn toggle_column_sort(
        sorts: &[EuvDataGridSort],
        column_key: &str,
        multi: bool,
    ) -> Vec<EuvDataGridSort> {
        let existing_idx: Option<usize> = sorts
            .iter()
            .position(|entry: &EuvDataGridSort| entry.get_column_key() == column_key);
        let mut next: Vec<EuvDataGridSort> = if multi {
            sorts.to_vec()
        } else {
            Vec::with_capacity(1)
        };
        match existing_idx {
            None => {
                next.push(EuvDataGridSort::new(
                    column_key.to_string(),
                    EuvDataGridSortDir::Ascending,
                ));
            }
            Some(pos) => {
                let prev_dir: EuvDataGridSortDir = sorts[pos].get_direction();
                if multi {
                    match prev_dir {
                        EuvDataGridSortDir::Ascending => {
                            let _: &mut EuvDataGridSort =
                                next[pos].set_direction(EuvDataGridSortDir::Descending);
                        }
                        EuvDataGridSortDir::Descending => {
                            let _: EuvDataGridSort = next.remove(pos);
                        }
                    }
                } else if prev_dir == EuvDataGridSortDir::Ascending {
                    next.push(EuvDataGridSort::new(
                        column_key.to_string(),
                        EuvDataGridSortDir::Descending,
                    ));
                }
            }
        }
        next
    }

    /// Filters `rows` case-insensitively by `query` across visible columns and sorts deterministically by `sorts`.
    ///
    /// # Arguments
    ///
    /// - `&[EuvDataGridColumn]` - Column schema definitions.
    /// - `&[Vec<String>]` - Source row matrix.
    /// - `&str` - Live quick-filter query string.
    /// - `&[EuvDataGridSort]` - Ordered multi-column sort criteria.
    /// - `&[String]` - Hidden column keys excluded from search.
    ///
    /// # Returns
    ///
    /// - `Vec<usize>` - Filtered and sorted original row indices.
    #[must_use]
    pub fn filter_and_sort_indices(
        columns: &[EuvDataGridColumn],
        rows: &[Vec<String>],
        query: &str,
        sorts: &[EuvDataGridSort],
        hidden_columns: &[String],
    ) -> Vec<usize> {
        let needle: String = query.trim().to_lowercase();
        let needle_ascii: bool = needle.is_ascii();
        let hidden_set: HashSet<&str> = hidden_columns.iter().map(String::as_str).collect();
        let vis_col_indices: Vec<usize> = columns
            .iter()
            .enumerate()
            .filter_map(|(idx, col): (usize, &EuvDataGridColumn)| {
                if !hidden_set.contains(col.get_key().as_str()) {
                    Some(idx)
                } else {
                    None
                }
            })
            .collect();
        let mut indices: Vec<usize> = Vec::with_capacity(rows.len());
        for (row_idx, cells) in rows.iter().enumerate() {
            if needle.is_empty() {
                indices.push(row_idx);
                continue;
            }
            let matched: bool = vis_col_indices.iter().any(|col_idx: &usize| {
                cells.get(*col_idx).is_some_and(|val: &String| {
                    contains_case_insensitive_needle(val.as_str(), needle.as_str(), needle_ascii)
                })
            });
            if matched {
                indices.push(row_idx);
            }
        }
        if !sorts.is_empty() {
            let resolved_sorts: Vec<(usize, EuvDataGridSortDir, bool)> = sorts
                .iter()
                .filter_map(|crit: &EuvDataGridSort| {
                    columns
                        .iter()
                        .position(|col: &EuvDataGridColumn| col.get_key() == crit.get_column_key())
                        .map(|ci: usize| (ci, crit.get_direction(), columns[ci].get_numeric()))
                })
                .collect();
            if !resolved_sorts.is_empty() {
                let mut keyed: Vec<(usize, Vec<GridCellSortKey>)> = indices
                    .iter()
                    .map(|&row_idx: &usize| {
                        let row_keys: Vec<GridCellSortKey> = resolved_sorts
                            .iter()
                            .map(|&(ci, _, is_num): &(usize, EuvDataGridSortDir, bool)| {
                                let cell_val: &str =
                                    rows[row_idx].get(ci).map(String::as_str).unwrap_or("");
                                precompute_grid_cell_key(cell_val, is_num)
                            })
                            .collect();
                        (row_idx, row_keys)
                    })
                    .collect();
                keyed.sort_by(
                    |lhs: &(usize, Vec<GridCellSortKey>), rhs: &(usize, Vec<GridCellSortKey>)| {
                        for (k_idx, &(_, dir, _)) in resolved_sorts.iter().enumerate() {
                            let ord: Ordering =
                                compare_grid_cell_keys(&lhs.1[k_idx], &rhs.1[k_idx]);
                            let directed: Ordering = match dir {
                                EuvDataGridSortDir::Ascending => ord,
                                EuvDataGridSortDir::Descending => ord.reverse(),
                            };
                            if directed != Ordering::Equal {
                                return directed;
                            }
                        }
                        lhs.0.cmp(&rhs.0)
                    },
                );
                indices = keyed
                    .into_iter()
                    .map(|(row_idx, _): (usize, Vec<GridCellSortKey>)| row_idx)
                    .collect();
            }
        }
        indices
    }

    /// Slices `indices` for 1-based `page` and `page_size`, returning `(clamped_page, total_pages, page_slice)`.
    ///
    /// # Arguments
    ///
    /// - `&[usize]` - Filtered and sorted original row indices.
    /// - `usize` - Requested 1-based page number.
    /// - `usize` - Rows displayed per page (`>= 1`).
    ///
    /// # Returns
    ///
    /// - `(usize, usize, &[usize])` - `(clamped_page, total_pages, slice_for_page)`.
    #[must_use]
    pub fn paginate_indices(
        indices: &[usize],
        page: usize,
        page_size: usize,
    ) -> (usize, usize, &[usize]) {
        let per_page: usize = page_size.max(1);
        let total_pages: usize = indices.len().div_ceil(per_page).max(1);
        let clamped_page: usize = page.clamp(1, total_pages);
        let start: usize = (clamped_page - 1) * per_page;
        let end: usize = (start + per_page).min(indices.len());
        (clamped_page, total_pages, &indices[start..end])
    }

    /// Resolves `(bg, fg, border)` colors for a data grid row with zebra striping, hover feedback, and selected highlight.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether the row is selected.
    /// - `bool` - Whether the pointer is hovering the row.
    /// - `bool` - Whether the row is an odd zebra stripe.
    ///
    /// # Returns
    ///
    /// - `SurfaceColors` - Paired contrast-safe row colors.
    #[must_use]
    pub fn row_colors(
        palette: ThemePalette,
        selected: bool,
        hovered: bool,
        zebra: bool,
    ) -> SurfaceColors {
        if selected {
            return palette.interaction_colors(InteractionRole::NavItem, true, hovered, false);
        }
        if hovered {
            return palette.interaction_colors(InteractionRole::OptionItem, false, true, false);
        }
        if zebra {
            let muted_bg: Color = palette.get_muted().with_alpha(96);
            let comp_bg: Color = blend_over(muted_bg, palette.get_card());
            let fg: Color = palette.readable_foreground_with(palette.get_foreground(), comp_bg);
            SurfaceColors::new(muted_bg, fg, palette.get_border())
        } else {
            palette.surface(SurfaceRole::Card)
        }
    }
}

/// Component rendering implementation for [`EuvDataGrid`].
impl EuvDataGrid {
    /// Renders `EuvDataGrid` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Data grid descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted data grid root node handle.
    pub fn render(&self) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let parts: &EuvPartStyles = self.get_parts();
        let opt_style: Option<Style> = parts.root_override(self.get_style());
        let toolbar_ov: Option<Style> = parts.get(EuvUiPart::Toolbar);
        let header_ov: Option<Style> = parts.get(EuvUiPart::Header);
        let row_ov: Option<Style> = parts.get(EuvUiPart::Row);
        let active_row_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let hover_row_ov: Option<Style> = parts.get(EuvUiPart::ItemHover);
        let cell_ov: Option<Style> = parts.get(EuvUiPart::Cell);
        let footer_ov: Option<Style> = parts.get(EuvUiPart::Footer);
        let empty_ov: Option<Style> = parts.get(EuvUiPart::Empty);
        let Self {
            columns,
            rows,
            page_size,
            selectable,
            searchable,
            filter: filter_opt,
            sorts: sorts_opt,
            selected_rows: sel_opt,
            page: page_opt,
            hidden_columns: hidden_opt,
            ..
        } = self;
        let per_page: usize = page_size.unwrap_or(DATAGRID_DEFAULT_PAGE_SIZE).max(1);
        let selectable: bool = selectable.unwrap_or(true);
        let searchable: bool = searchable.unwrap_or(true);
        let columns_rc: Rc<[EuvDataGridColumn]> = Rc::from(columns.as_slice());
        let rows_rc: Rc<[Vec<String>]> = Rc::from(rows.as_slice());
        let init_hidden: Vec<String> = columns_rc
            .iter()
            .filter(|col: &&EuvDataGridColumn| !col.is_visible_default())
            .map(|col: &EuvDataGridColumn| col.get_key().clone())
            .collect();
        let filter_sig: Signal<String> = filter_opt.unwrap_or_else(|| Signal::new(String::new()));
        let sorts_sig: Signal<Vec<EuvDataGridSort>> =
            sorts_opt.unwrap_or_else(|| Signal::new(Vec::new()));
        let sel_sig: Signal<Vec<usize>> = sel_opt.unwrap_or_else(|| Signal::new(Vec::new()));
        let page_sig: Signal<usize> = page_opt.unwrap_or_else(|| Signal::new(1));
        let hidden_sig: Signal<Vec<String>> =
            hidden_opt.unwrap_or_else(|| Signal::new(init_hidden));
        let multi_sort_sig: Signal<bool> = Signal::new(false);
        let cols_for_memo: Rc<[EuvDataGridColumn]> = Rc::clone(&columns_rc);
        let rows_for_memo: Rc<[Vec<String>]> = Rc::clone(&rows_rc);
        let filtered_indices_memo: Memo<Vec<usize>> = Memo::new(move || -> Vec<usize> {
            filter_sig.with_ref(|query_now: &String| {
                sorts_sig.with_ref(|sorts_now: &Vec<EuvDataGridSort>| {
                    hidden_sig.with_ref(|hidden_now: &Vec<String>| {
                        Self::filter_and_sort_indices(
                            &cols_for_memo,
                            &rows_for_memo,
                            query_now,
                            sorts_now,
                            hidden_now,
                        )
                    })
                })
            })
        });
        let cols_for_vis: Rc<[EuvDataGridColumn]> = Rc::clone(&columns_rc);
        let col_chips_builder = move || -> Vec<NodeId> {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            hidden_sig.with_ref(|hidden_now: &Vec<String>| {
                let mut nodes: Vec<NodeId> = Vec::with_capacity(cols_for_vis.len());
                for col in cols_for_vis.iter() {
                    let is_vis: bool = is_column_visible(col, hidden_now);
                    let col_key: String = col.get_key().clone();
                    let on_toggle_col = move |_: &Event| {
                        let mut cur: Vec<String> = hidden_sig.get_untracked();
                        if let Some(pos) = cur.iter().position(|k: &String| k == &col_key) {
                            let _: String = cur.remove(pos);
                        } else {
                            cur.push(col_key.clone());
                        }
                        let _: bool = hidden_sig.set(cur);
                    };
                    let variant: EuvButtonVariant = if is_vis {
                        EuvButtonVariant::Secondary
                    } else {
                        EuvButtonVariant::Outline
                    };
                    let chip: NodeId = view! {
                        EuvButton {
                            label: col.get_title().clone()
                            variant: variant
                            size: EuvButtonSize::Small
                            tokens: live
                            on_click: on_toggle_col
                        }
                    };
                    nodes.push(chip);
                }
                nodes
            })
        };
        let multi_btn_builder = move || -> Vec<NodeId> {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let is_multi: bool = multi_sort_sig.get();
            let on_toggle_multi = move |_: &Event| {
                let _: bool = multi_sort_sig.set(!multi_sort_sig.get_untracked());
            };
            let label: String = if is_multi {
                DATAGRID_MULTI_SORT_ON.to_string()
            } else {
                DATAGRID_MULTI_SORT_OFF.to_string()
            };
            let variant: EuvButtonVariant = if is_multi {
                EuvButtonVariant::Primary
            } else if searchable {
                EuvButtonVariant::Secondary
            } else {
                EuvButtonVariant::Outline
            };
            let btn_style: Option<Style> = if searchable {
                let geo: ThemeGeometry = live.get_geometry();
                let slot_h: f32 = trailing_slot_button_height(geo.get_control_md());
                let slot_r: f32 = concentric_radius(geo.get_radius_md().max(0.0), CONTROL_INSET);
                Some(style! {
                    Height::Size(Length::Number(slot_h))
                    Paint::Radius(Length::Number(slot_r))
                })
            } else {
                None
            };
            let mut btn: EuvButton = EuvButton::new(label, live)
                .variant(variant)
                .size(EuvButtonSize::Small)
                .on_click(on_toggle_multi);
            let _: &mut EuvButton = btn.set_style(btn_style);
            vec![btn.mount()]
        };
        let sel_summary_builder = move || -> Vec<NodeId> {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let count: usize = sel_sig.with_ref(|list: &Vec<usize>| list.len());
            if !selectable || count == 0 {
                return Vec::new();
            }
            let on_clear = move |_: &Event| {
                let _: bool = sel_sig.set(Vec::new());
            };
            let badge: NodeId = view! {
                EuvBadge {
                    label: format!("{count} selected")
                    tone: EuvTone::Primary
                    tokens: live
                }
            };
            let clear_btn: NodeId = view! {
                EuvButton {
                    label: DATAGRID_CLEAR_SELECTION.to_string()
                    variant: EuvButtonVariant::Outline
                    size: EuvButtonSize::Small
                    tokens: live
                    on_click: on_clear
                }
            };
            vec![badge, clear_btn]
        };
        let cols_body: Rc<[EuvDataGridColumn]> = Rc::clone(&columns_rc);
        let rows_body: Rc<[Vec<String>]> = Rc::clone(&rows_rc);
        let table_content_builder = move || -> Vec<NodeId> {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let pal: ThemePalette = live.get_palette();
            let geo: ThemeGeometry = live.get_geometry();
            let cur_page_raw: usize = page_sig.get();
            let scene_handle: SceneHandle = Context::current().get_scene().clone();
            let mut row_hover_updates: Vec<(NodeId, PaintStyle)> = Vec::new();
            let table_rows: Vec<NodeId> = sorts_sig.with_ref(|sorts_now: &Vec<EuvDataGridSort>| {
                hidden_sig.with_ref(|hidden_now: &Vec<String>| {
                    let hidden_set: HashSet<&str> = hidden_now.iter().map(String::as_str).collect();
                    sel_sig.with_ref(|selected_now: &Vec<usize>| {
                        let selected_set: HashSet<usize> = selected_now.iter().copied().collect();
                        let visible_cols: Vec<(usize, &EuvDataGridColumn)> = cols_body
                            .iter()
                            .enumerate()
                            .filter(|(_, col): &(usize, &EuvDataGridColumn)| {
                                !hidden_set.contains(col.get_key().as_str())
                            })
                            .collect();
                        filtered_indices_memo.with_ref(|filtered_indices: &Vec<usize>| {
                            scene_handle.with_mount_batch(|| {
                                let (_, _, page_slice): (usize, usize, &[usize]) =
                                    Self::paginate_indices(filtered_indices, cur_page_raw, per_page);
                                let total_w: f32 = visible_cols
                                    .iter()
                                    .map(|(_, col): &(usize, &EuvDataGridColumn)| {
                                        effective_column_width(col)
                                    })
                                    .sum::<f32>()
                                    + if selectable {
                                        DATAGRID_CHECK_COL_WIDTH
                                    } else {
                                        0.0
                                    };
                                let mut out_rows: Vec<NodeId> =
                                    Vec::with_capacity(page_slice.len() + 2);
                                let header_surface: SurfaceColors = pal.surface(SurfaceRole::Muted);
                                let mut header_cells: Vec<NodeId> =
                                    Vec::with_capacity(visible_cols.len() + 1);
                                let chk_cell_style: Style = style! {
                                    Flex::Direction(FlexDirection::Row)
                                    Width::Size(Length::Number(DATAGRID_CHECK_COL_WIDTH))
                                    Height::Size(Length::Number(36.0))
                                    Height::Min(Length::Number(36.0))
                                    Flex::Shrink(FlexFactor::None)
                                    Flex::JustifyContent(JustifyContent::Center)
                                    Flex::AlignItems(AlignItems::Center)
                                    Interact::Cursor(CursorIcon::Pointer)
                                };
                                let chk_icon_style: Style = style! {
                                    Width::Size(Length::Number(10.0))
                                    Height::Size(Length::Number(10.0))
                                    Flex::Shrink(FlexFactor::None)
                                };
                                let check_fg: Color = pal.get_primary_foreground();
                                if selectable {
                                    let all_selected: bool = !filtered_indices.is_empty()
                                        && filtered_indices
                                            .iter()
                                            .all(|idx: &usize| selected_set.contains(idx));
                                    let filtered_clone: Vec<usize> = filtered_indices.clone();
                                    let on_select_all = move |_: &Event| {
                                        if all_selected {
                                            let _: bool = sel_sig.set(Vec::new());
                                        } else {
                                            let _: bool = sel_sig.set(filtered_clone.clone());
                                        }
                                    };
                                    let chk_box_style: Style = style! {
                                        Width::Size(Length::Number(16.0))
                                        Height::Size(Length::Number(16.0))
                                        Width::Min(Length::Number(16.0))
                                        Height::Min(Length::Number(16.0))
                                        Flex::JustifyContent(JustifyContent::Center)
                                        Flex::AlignItems(AlignItems::Center)
                                        Paint::Radius(Length::Number(geo.get_radius_sm()))
                                        Paint::Background(if all_selected { pal.get_primary() } else { pal.get_card() })
                                        Paint::Border(Border::new(geo.get_border_width(), if all_selected { pal.get_primary() } else { pal.get_border() }))
                                    };
                                    let paint_header_check = move |bounds: Rect, display_list: &mut DisplayList| {
                                        draw_euv_icon(
                                            EuvIconName::Check,
                                            bounds,
                                            display_list,
                                            check_fg,
                                        );
                                    };
                                    let header_chk: NodeId = view! {
                                        row {
                                            style: chk_cell_style
                                            role: A11yRole::Checkbox
                                            a11y_label: DATAGRID_SELECT_ALL_A11Y.to_string()
                                            on_click: on_select_all
                                            row {
                                                style: chk_box_style
                                                if all_selected {
                                                    canvas {
                                                        style: chk_icon_style
                                                        painter: paint_header_check
                                                    }
                                                }
                                            }
                                        }
                                    };
                                    header_cells.push(header_chk);
                                }
                                for (_, col) in visible_cols.iter() {
                                    let col_w: f32 = effective_column_width(col);
                                    let sort_pos: Option<usize> = sorts_now.iter().position(
                                        |crit: &EuvDataGridSort| {
                                            crit.get_column_key() == col.get_key()
                                        },
                                    );
                                    let header_title: String = match sort_pos {
                                        Some(pos) => {
                                            let arrow: &str = match sorts_now[pos].get_direction() {
                                                EuvDataGridSortDir::Ascending => {
                                                    DATAGRID_SORT_ASC_MARK
                                                }
                                                EuvDataGridSortDir::Descending => {
                                                    DATAGRID_SORT_DESC_MARK
                                                }
                                            };
                                            if sorts_now.len() > 1 {
                                                format!("{} {}#{}", col.get_title(), arrow, pos + 1)
                                            } else {
                                                format!("{} {}", col.get_title(), arrow)
                                            }
                                        }
                                        None => col.get_title().clone(),
                                    };
                                    let can_sort: bool = col.is_sortable();
                                    let key_click: String = col.get_key().clone();
                                    let on_header_click = move |_: &Event| {
                                        if !can_sort {
                                            return;
                                        }
                                        let multi: bool = multi_sort_sig.get_untracked();
                                        let next_sorts: Vec<EuvDataGridSort> =
                                            sorts_sig.with_ref_untracked(
                                                |cur: &Vec<EuvDataGridSort>| {
                                                    Self::toggle_column_sort(cur, &key_click, multi)
                                                },
                                            );
                                        let _: bool = sorts_sig.set(next_sorts);
                                    };
                                    let hdr_cell_style: Style = style! {
                                        Flex::Direction(FlexDirection::Row)
                                        Width::Size(Length::Number(col_w))
                                        Flex::Grow(FlexFactor::One)
                                        Flex::Shrink(FlexFactor::None)
                                        Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
                                        Flex::AlignItems(AlignItems::Center)
                                        Interact::Cursor(if can_sort { CursorIcon::Pointer } else { CursorIcon::Default })
                                    };
                                    let hdr_txt_style: Style = style! {
                                        Text::Size(Length::Number(12.5))
                                        Text::Weight(FontWeight::SemiBold)
                                        Text::Color(header_surface.get_fg())
                                        Text::Overflow(TextOverflow::Ellipsis)
                                    };
                                    let a11y_col: String = format!(
                                        "{DATAGRID_SORT_COL_A11Y_PREFIX} {}",
                                        col.get_title()
                                    );
                                    let hdr_cell: NodeId = view! {
                                        row {
                                            style: hdr_cell_style
                                            role: A11yRole::Button
                                            a11y_label: a11y_col
                                            on_click: on_header_click
                                            text {
                                                style: hdr_txt_style
                                                { header_title }
                                            }
                                        }
                                    };
                                    header_cells.push(hdr_cell);
                                }
                                let header_row_style: Style = style! {
                                    Flex::Direction(FlexDirection::Row)
                                    Width::Size(Length::Percent(100.0))
                                    Width::Min(Length::Number(total_w.max(240.0)))
                                    Flex::AlignItems(AlignItems::Center)
                                    Paint::Background(header_surface.get_bg())
                                    Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
                                    Layout::ZIndex(ZIndex::Layer(Z_INDEX_CONTENT + 1))
                                }
                                .with_overrides(header_ov);
                                let header_row: NodeId = view! {
                                    row {
                                        style: header_row_style
                                        role: A11yRole::Row
                                        ..header_cells
                                    }
                                };
                                out_rows.push(header_row);
                                if page_slice.is_empty() {
                                    let empty_box_style: Style = style! {
                                        Flex::Direction(FlexDirection::Column)
                                        Width::Size(Length::Percent(100.0))
                                        Space::Padding(Edges::all(SPACE_2XL))
                                        Flex::AlignItems(AlignItems::Center)
                                        Flex::JustifyContent(JustifyContent::Center)
                                        Space::Gap(Length::Number(SPACE_XS))
                                        Paint::Background(pal.get_card())
                                    }
                                    .with_overrides(empty_ov);
                                    let empty_title_style: Style = style! {
                                        Text::Size(Length::Number(14.0))
                                        Text::Weight(FontWeight::SemiBold)
                                        Text::Color(pal.get_card_foreground())
                                    };
                                    let empty_desc_style: Style = style! {
                                        Text::Size(Length::Number(12.5))
                                        Text::Color(pal.get_muted_foreground())
                                    };
                                    let empty_row: NodeId = view! {
                                        column {
                                            style: empty_box_style
                                            text {
                                                style: empty_title_style
                                                { DATAGRID_EMPTY_TITLE }
                                            }
                                            text {
                                                style: empty_desc_style
                                                { DATAGRID_EMPTY_DESC }
                                            }
                                        }
                                    };
                                    out_rows.push(empty_row);
                                } else {
                                    let sel_ov_combined: Option<Style> =
                                        EuvPartStyles::combine_optional(row_ov, active_row_ov);
                                    let hov_sel_ov: Option<Style> =
                                        EuvPartStyles::combine_optional(
                                            sel_ov_combined,
                                            hover_row_ov,
                                        );
                                    let hov_unsel_ov: Option<Style> =
                                        EuvPartStyles::combine_optional(row_ov, hover_row_ov);
                                    let chk_box_sel: Style = style! {
                                        Width::Size(Length::Number(16.0))
                                        Height::Size(Length::Number(16.0))
                                        Width::Min(Length::Number(16.0))
                                        Height::Min(Length::Number(16.0))
                                        Flex::JustifyContent(JustifyContent::Center)
                                        Flex::AlignItems(AlignItems::Center)
                                        Paint::Radius(Length::Number(geo.get_radius_sm()))
                                        Paint::Background(pal.get_primary())
                                        Paint::Border(Border::new(geo.get_border_width(), pal.get_primary()))
                                    };
                                    let chk_box_unsel: Style = style! {
                                        Width::Size(Length::Number(16.0))
                                        Height::Size(Length::Number(16.0))
                                        Width::Min(Length::Number(16.0))
                                        Height::Min(Length::Number(16.0))
                                        Flex::JustifyContent(JustifyContent::Center)
                                        Flex::AlignItems(AlignItems::Center)
                                        Paint::Radius(Length::Number(geo.get_radius_sm()))
                                        Paint::Background(pal.get_card())
                                        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
                                    };
                                    for (display_idx, orig_row_idx) in
                                        page_slice.iter().copied().enumerate()
                                    {
                                        let is_selected: bool =
                                            selected_set.contains(&orig_row_idx);
                                        let is_zebra: bool = display_idx % 2 == 1;
                                        let idle_surf: SurfaceColors =
                                            Self::row_colors(pal, is_selected, false, is_zebra);
                                        let hover_surf: SurfaceColors =
                                            Self::row_colors(pal, is_selected, true, is_zebra);
                                        let cur_row_ov: Option<Style> = if is_selected {
                                            sel_ov_combined
                                        } else {
                                            row_ov
                                        };
                                        let cur_hover_ov: Option<Style> = if is_selected {
                                            hov_sel_ov
                                        } else {
                                            hov_unsel_ov
                                        };
                                        let row_idle_style: Style = style! {
                                            Flex::Direction(FlexDirection::Row)
                                            Width::Size(Length::Percent(100.0))
                                            Width::Min(Length::Number(total_w.max(240.0)))
                                            Flex::AlignItems(AlignItems::Center)
                                            Paint::Background(idle_surf.get_bg())
                                            Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
                                        }
                                        .with_overrides(cur_row_ov);
                                        let mut row_hover_paint: PaintStyle =
                                            row_idle_style.get_paint();
                                        let _: &mut PaintStyle = row_hover_paint
                                            .set_background(Some(hover_surf.get_bg()));
                                        EuvPartStyles::reapply_paint_overrides(
                                            &mut row_hover_paint,
                                            cur_hover_ov,
                                        );
                                        let mut row_cells: Vec<NodeId> =
                                            Vec::with_capacity(visible_cols.len() + 1);
                                        if selectable {
                                            let on_toggle_row = move |_: &Event| {
                                                let mut cur: Vec<usize> = sel_sig.get_untracked();
                                                if let Some(pos) = cur
                                                    .iter()
                                                    .position(|r: &usize| *r == orig_row_idx)
                                                {
                                                    let _: usize = cur.remove(pos);
                                                } else {
                                                    cur.push(orig_row_idx);
                                                }
                                                let _: bool = sel_sig.set(cur);
                                            };
                                            let chk_box_style: Style = if is_selected {
                                                chk_box_sel
                                            } else {
                                                chk_box_unsel
                                            };
                                            let draw_check = move |bounds: Rect, list: &mut DisplayList| {
                                                draw_euv_icon(
                                                    EuvIconName::Check,
                                                    bounds,
                                                    list,
                                                    check_fg,
                                                );
                                            };
                                            let row_chk: NodeId = view! {
                                                row {
                                                    style: chk_cell_style
                                                    role: A11yRole::Checkbox
                                                    a11y_label: DATAGRID_SELECT_ROW_A11Y.to_string()
                                                    on_click: on_toggle_row
                                                    row {
                                                        style: chk_box_style
                                                        if is_selected {
                                                            canvas {
                                                                style: chk_icon_style
                                                                painter: draw_check
                                                            }
                                                        }
                                                    }
                                                }
                                            };
                                            row_cells.push(row_chk);
                                        }
                                        let cell_txt_style: Style = style! {
                                            Text::Size(Length::Number(13.0))
                                            Text::Color(idle_surf.get_fg())
                                            Text::Overflow(TextOverflow::Ellipsis)
                                        }
                                        .with_overrides(cell_ov);
                                        for (col_idx, col) in visible_cols.iter().copied() {
                                            let col_w: f32 = effective_column_width(col);
                                            let cell_text: &str = rows_body[orig_row_idx]
                                                .get(col_idx)
                                                .map(String::as_str)
                                                .unwrap_or("");
                                            let cell_wrap_style: Style = style! {
                                                Flex::Direction(FlexDirection::Row)
                                                Width::Size(Length::Number(col_w))
                                                Flex::Grow(FlexFactor::One)
                                                Flex::Shrink(FlexFactor::None)
                                                Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
                                                Flex::AlignItems(AlignItems::Center)
                                            }
                                            .with_overrides(cell_ov);
                                            let cell_node: NodeId = view! {
                                                row {
                                                    style: cell_wrap_style
                                                    text {
                                                        style: cell_txt_style
                                                        { cell_text }
                                                    }
                                                }
                                            };
                                            row_cells.push(cell_node);
                                        }
                                        let row_node: NodeId = view! {
                                            row {
                                                style: row_idle_style
                                                role: A11yRole::Row
                                                a11y_selected: Some(is_selected)
                                                ..row_cells
                                            }
                                        };
                                        row_hover_updates.push((row_node, row_hover_paint));
                                        out_rows.push(row_node);
                                    }
                                }
                                out_rows
                            })
                        })
                    })
                })
            });
            if !row_hover_updates.is_empty() {
                scene_handle.with_write(
                    |tree: &mut SceneTree| {
                        for (row_node, row_hover_paint) in row_hover_updates.into_iter() {
                            if let Some(rn) = tree.get_node_mut(row_node) {
                                let _: &mut SceneNode = rn.set_hover_style(Some(row_hover_paint));
                            }
                        }
                    },
                    (),
                );
            }
            table_rows
        };
        let cols_min_w: Rc<[EuvDataGridColumn]> = columns_rc;
        let pagination_builder = move || -> Vec<NodeId> {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let page_raw: usize = page_sig.get();
            let (cur_page, total_pages, slice_len, total_rows): (usize, usize, usize, usize) =
                filtered_indices_memo.with_ref(|filtered: &Vec<usize>| {
                    let (cp, tp, sl): (usize, usize, &[usize]) =
                        Self::paginate_indices(filtered, page_raw, per_page);
                    (cp, tp, sl.len(), filtered.len())
                });
            let start_num: usize = if total_rows == 0 {
                0
            } else {
                (cur_page - 1) * per_page + 1
            };
            let end_num: usize = if total_rows == 0 {
                0
            } else {
                start_num + slice_len.saturating_sub(1)
            };
            let summary_txt: String = format!(
                "Showing {start_num}-{end_num} of {total_rows} (Page {cur_page}/{total_pages})"
            );
            let summary_style: Style = style! {
                Text::Size(Length::Number(12.5))
                Text::Color(live.get_palette().get_muted_foreground())
            };
            let on_prev = move |_: &Event| {
                let prev: usize = cur_page.saturating_sub(1).max(1);
                let _: bool = page_sig.set_if_changed(prev);
            };
            let on_next = move |_: &Event| {
                let next: usize = (cur_page + 1).min(total_pages);
                let _: bool = page_sig.set_if_changed(next);
            };
            let controls_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
            };
            let summary_node: NodeId = view! {
                text {
                    style: summary_style
                    { summary_txt }
                }
            };
            let nav_node: NodeId = view! {
                row {
                    style: controls_style
                    EuvButton {
                        label: DATAGRID_PREV_PAGE.to_string()
                        variant: EuvButtonVariant::Outline
                        size: EuvButtonSize::Small
                        disabled: cur_page <= 1
                        tokens: live
                        on_click: on_prev
                    }
                    EuvButton {
                        label: DATAGRID_NEXT_PAGE.to_string()
                        variant: EuvButtonVariant::Outline
                        size: EuvButtonSize::Small
                        disabled: cur_page >= total_pages
                        tokens: live
                        on_click: on_next
                    }
                }
            };
            vec![summary_node, nav_node]
        };
        let root_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let pal: ThemePalette = live.get_palette();
            let geo: ThemeGeometry = live.get_geometry();
            let card_s: SurfaceColors = pal.surface(SurfaceRole::Card);
            let st: Style = style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(SPACE_MD))
                Space::Gap(Length::Number(SPACE_SM))
                Paint::Background(card_s.get_bg())
                Paint::Border(Border::new(geo.get_border_width(), card_s.get_border()))
                Paint::Radius(Length::Number(geo.get_radius_lg()))
            };
            st.with_overrides(opt_style)
        };
        let toolbar_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Width::Size(Length::Percent(100.0))
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
        }
        .with_overrides(toolbar_ov);
        let search_box_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Flex::Basis(Length::Number(0.0))
            Width::Min(Length::Number(0.0))
        };
        let chips_row_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let col_lbl_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            style! {
                Text::Size(Length::Number(12.0))
                Text::Weight(FontWeight::Medium)
                Text::Color(live.get_palette().get_muted_foreground())
            }
        };
        let scroll_frame_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let pal: ThemePalette = live.get_palette();
            let geo: ThemeGeometry = live.get_geometry();
            style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Layout::Overflow(Overflow::Scroll)
                Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
                Paint::Radius(Length::Number(geo.get_radius_md()))
            }
        };
        let table_col_style = move || -> Style {
            let total_w: f32 = hidden_sig.with_ref(|hidden_now: &Vec<String>| {
                let hidden_set: HashSet<&str> = hidden_now.iter().map(String::as_str).collect();
                cols_min_w
                    .iter()
                    .filter(|col: &&EuvDataGridColumn| !hidden_set.contains(col.get_key().as_str()))
                    .map(effective_column_width)
                    .sum::<f32>()
                    + if selectable {
                        DATAGRID_CHECK_COL_WIDTH
                    } else {
                        0.0
                    }
            });
            style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(total_w.max(240.0)))
            }
        };
        let footer_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Width::Size(Length::Percent(100.0))
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
        }
        .with_overrides(footer_ov);
        let multi_btn_slot_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::NoWrap)
            Flex::Shrink(FlexFactor::None)
            Flex::AlignItems(AlignItems::Center)
        };
        let multi_btn_host: NodeId = view! {
            row {
                style: multi_btn_slot_style
                bind_children: multi_btn_builder
            }
        };
        let on_grid_key = move |event: &Event| {
            let EventKind::KeyDown(code, _) = event.get_kind() else {
                return;
            };
            let filtered_len: usize =
                filtered_indices_memo.with_ref(|filtered: &Vec<usize>| filtered.len());
            let total_pages: usize = filtered_len.div_ceil(per_page).max(1);
            let cur_page: usize = page_sig.get_untracked().clamp(1, total_pages);
            let next_page: usize = match *code {
                KeyCode::PageDown => (cur_page + 1).min(total_pages),
                KeyCode::PageUp => cur_page.saturating_sub(1).max(1),
                KeyCode::Home => 1,
                KeyCode::End => total_pages,
                _ => cur_page,
            };
            let _: bool = page_sig.set_if_changed(next_page);
        };
        view! {
            column {
                bind_style: root_style
                role: A11yRole::Region
                a11y_label: DATAGRID_A11Y_LABEL.to_string()
                row {
                    style: toolbar_style
                    if searchable {
                        column {
                            style: search_box_style
                            EuvInput {
                                value: filter_sig
                                placeholder: DATAGRID_SEARCH_PLACEHOLDER.to_string()
                                trailing: multi_btn_host
                                tokens: base_tokens
                            }
                        }
                    }
                    row {
                        style: chips_row_style
                        bind_children: sel_summary_builder
                    }
                    if !searchable {
                        { multi_btn_host }
                    }
                }
                row {
                    style: chips_row_style
                    text {
                        bind_style: col_lbl_style
                        { DATAGRID_COLUMNS_LABEL }
                    }
                    row {
                        style: chips_row_style
                        bind_children: col_chips_builder
                    }
                }
                scroll {
                    bind_style: scroll_frame_style
                    column {
                        bind_style: table_col_style
                        role: A11yRole::Grid
                        focusable: true
                        on_key: on_grid_key
                        bind_children: table_content_builder
                    }
                }
                row {
                    style: footer_style
                    bind_children: pagination_builder
                }
            }
        }
    }
}
