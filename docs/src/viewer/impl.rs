use super::*;

/// Lifecycle, theme cycling, search grouping, and navigation helpers for `DocsViewerState`.
impl DocsViewerState {
    /// Creates a new reactive `DocsViewerState` from `site`, route/search signals, and initial `tokens`.
    ///
    /// # Arguments
    ///
    /// - `DocSite` - Loaded documentation site.
    /// - `Signal<String>` - Active canonical route signal.
    /// - `Signal<String>` - Live sidebar search query signal.
    /// - `ThemeTokens` - Initial design scheme and Light/Dark theme tokens.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized reactive documentation viewer state.
    #[must_use]
    pub fn new(
        site: DocSite,
        active_route: Signal<String>,
        search_query: Signal<String>,
        tokens: ThemeTokens,
    ) -> Self {
        let initial_raw: String = active_route.get_untracked();
        let initial_path: String = if initial_raw == DOCS_DIRECTORY_ROUTE {
            initial_raw
        } else {
            site.resolve_readable_route(&initial_raw)
                .unwrap_or(initial_raw)
        };
        let _: bool = active_route.set_if_changed(initial_path.clone());
        let initial_toc_slug: String = site
            .find_by_route(&initial_path)
            .and_then(|point_val: &DocPage| point_val.get_toc().first())
            .map(|it: &DocTocItem| it.get_slug().clone())
            .unwrap_or_default();
        let router: EuvRouter =
            EuvRouter::new(&initial_path).with_default_retention(PageRetention::Freeze);
        let theme: UiThemeState = UiThemeState::new(tokens.get_scheme(), tokens.get_mode());
        let catalog_tree: Rc<Vec<DocCatalogNode>> = Rc::new(site.catalog_tree());
        let mut route_index_map: HashMap<String, usize> =
            HashMap::with_capacity(site.get_pages().len());
        for (idx, page) in site.get_pages().iter().enumerate() {
            let _: Option<usize> = route_index_map.insert(page.get_route().clone(), idx);
        }
        let mut ordered_routes_vec: Vec<String> = Vec::with_capacity(site.get_pages().len());
        let mut seen_ordered: HashSet<String> = HashSet::with_capacity(site.get_pages().len());
        for node in catalog_tree.iter() {
            node.collect_readable_routes_unique(&mut seen_ordered, &mut ordered_routes_vec);
        }
        if ordered_routes_vec.is_empty() {
            for page in site.get_pages().iter() {
                if !page.get_hide_sidebar() && seen_ordered.insert(page.get_route().clone()) {
                    ordered_routes_vec.push(page.get_route().clone());
                }
            }
        }
        Self {
            site: Rc::new(site),
            theme,
            router,
            active_route,
            search_query,
            active_toc_slug: Signal::new(initial_toc_slug),
            cmd_open: Signal::new(false),
            cmd_query: Signal::new(String::new()),
            catalog_drawer_open: Signal::new(false),
            locale_menu_open: Signal::new(false),
            scheme_menu_open: Signal::new(false),
            last_locale_href: Signal::new(String::new()),
            last_opened_url: Signal::new(String::new()),
            unlocked_passwords: Signal::new(load_persisted_unlocked_passwords()),
            scroll_tick: Signal::new(0),
            pending_anchor_scroll: Signal::new(None),
            pending_scroll_restore: Signal::new(None),
            toc_click_lock: Rc::new(RefCell::new(None)),
            catalog_row_nodes: Rc::new(RefCell::new(HashMap::new())),
            sidebar_root: Rc::new(Cell::new(NodeId::default())),
            outlet_root: Rc::new(Cell::new(NodeId::default())),
            pending_post_layout_sync: Rc::new(Cell::new(true)),
            catalog_tree,
            route_index: Rc::new(route_index_map),
            ordered_routes_cache: Rc::new(ordered_routes_vec),
            hooked_page_scrolls: Rc::new(RefCell::new(Vec::new())),
            last_persisted_scroll: Rc::new(RefCell::new((String::new(), -1000.0, String::new()))),
            catalog_items: Signal::new(Vec::new()),
            catalog_loading: Signal::new(false),
            catalog_error: Signal::new(false),
            router_ready: Rc::new(Cell::new(false)),
        }
    }

    /// Cycles to the next `DesignScheme` across all 17 built-in `euv-ui` schemes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    pub fn next_scheme(&self) {
        let all: [DesignScheme; 17] = DesignScheme::all();
        let current: DesignScheme = self.get_theme().get_scheme().get_untracked();
        let pos: usize = all
            .iter()
            .position(|source_val: &DesignScheme| *source_val == current)
            .unwrap_or(0);
        let next: DesignScheme = all[(pos + 1) % all.len()];
        let _: bool = self.get_theme().get_scheme().set_if_changed(next);
    }

    /// Toggles the active theme between explicit Light and Dark modes, updating persisted preference state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    pub fn toggle_theme_mode(&self) {
        self.get_theme().toggle_mode();
    }

    /// Sets the documentation viewer appearance preference (`System`, `Light`, or `Dark`) and resolves effective mode immediately.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    /// - `ThemeModePreference` - Desired appearance mode preference.
    /// - `bool` - Current host OS dark-mode preference flag.
    pub fn set_theme_mode_preference(&self, pref: ThemeModePreference, system_prefers_dark: bool) {
        self.get_theme()
            .set_mode_preference(pref, system_prefers_dark);
    }

    /// Cycles the documentation viewer appearance preference across `System -> Light -> Dark -> System`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    /// - `bool` - Current host OS dark-mode preference flag.
    pub fn cycle_theme_mode_preference(&self, system_prefers_dark: bool) {
        self.get_theme().cycle_mode_preference(system_prefers_dark);
    }

    /// Looks up a page by canonical route in O(1) via `route_index`, falling back to normalized lookup on `site`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    /// - `&str` - Canonical or normalized route string.
    ///
    /// # Returns
    ///
    /// - `Option<&DocPage>` - Matching documentation page if present.
    #[must_use]
    pub fn find_page_fast(&self, route: &str) -> Option<&DocPage> {
        if let Some(&idx) = self.get_route_index().get(route) {
            return self.get_site().get_pages().get(idx);
        }
        self.get_site().find_by_route(route)
    }

    /// Returns whether `route` should display a non-empty left sidebar without cloning catalog subtrees.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    /// - `&str` - Active canonical route path.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the scoped left sidebar has at least one visible entry on `route`.
    #[must_use]
    pub fn has_scoped_sidebar(&self, route: &str) -> bool {
        if self.is_sidebar_hidden_route(route) {
            return false;
        }
        if self.active_project_key(route).is_some() {
            return true;
        }
        let home_path: String = self.home_route();
        self.get_catalog_tree().iter().any(|node: &DocCatalogNode| {
            !node.get_is_dir() && node.try_get_route().as_deref() != Some(home_path.as_str())
        })
    }

    /// Formats the persistent top-bar context breadcrumb string for `route`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    /// - `&str` - Active canonical route path.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted `"Section / Page Title"` breadcrumb string.
    #[must_use]
    pub fn breadcrumb_for_route(&self, route: &str) -> String {
        if route == DOCS_DIRECTORY_ROUTE {
            return self.directory_page_title().to_string();
        }
        if let Some(page) = self
            .find_page_fast(route)
            .or_else(|| self.get_site().get_pages().first())
        {
            if page.get_section().eq_ignore_ascii_case(page.get_title()) {
                return page.get_title().clone();
            }
            return format!("{} / {}", page.get_section(), page.get_title());
        }
        self.get_site().get_title().clone()
    }

    /// Recursively collects the ancestor `(title, navigable_route)` chain for `target_route` inside `nodes`.
    ///
    /// # Arguments
    ///
    /// - `&[DocCatalogNode]` - Current sibling level of the documentation catalog tree.
    /// - `&str` - Active canonical target route.
    /// - `&mut Vec<(String, String)>` - Accumulator populated with ordered ancestor `(label, route)` pairs on match.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `target_route` was located within `nodes`.
    fn collect_catalog_trail(
        nodes: &[DocCatalogNode],
        target_route: &str,
        out: &mut Vec<(String, String)>,
    ) -> bool {
        for node in nodes.iter() {
            let direct_ok: Option<String> = node
                .try_get_route()
                .as_ref()
                .filter(|_: &&String| !node.get_is_dir() || !node.get_index_disabled())
                .cloned();
            let nav_route: String = direct_ok
                .clone()
                .or_else(|| node.click_target_route().map(str::to_string))
                .or_else(|| node.try_get_first_child_route().clone())
                .or_else(|| node.try_get_route().clone())
                .unwrap_or_default();
            if node.try_get_route().as_deref() == Some(target_route) {
                out.push((node.get_title().clone(), nav_route));
                return true;
            }
            if !node.get_children().is_empty() {
                let mark: usize = out.len();
                out.push((node.get_title().clone(), nav_route));
                if Self::collect_catalog_trail(node.get_children(), target_route, out) {
                    return true;
                }
                out.truncate(mark);
            }
        }
        false
    }

    /// Builds an ordered clickable `(label, target_route)` breadcrumb trail for `route` from the catalog hierarchy.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    /// - `&str` - Active canonical route path.
    ///
    /// # Returns
    ///
    /// - `Vec<(String, String)>` - Ordered `(label, route)` segments for desktop top-bar and article breadcrumbs (empty on the home page).
    #[must_use]
    pub fn breadcrumb_trail_for_route(&self, route: &str) -> Vec<(String, String)> {
        if route == DOCS_DIRECTORY_ROUTE {
            return vec![(
                self.directory_page_title().to_string(),
                DOCS_DIRECTORY_ROUTE.to_string(),
            )];
        }
        let home_path: String = self.home_route();
        if route == home_path {
            return Vec::new();
        }
        let mut trail: Vec<(String, String)> = Vec::new();
        if Self::collect_catalog_trail(self.get_catalog_tree(), route, &mut trail) {
            return trail;
        }
        if let Some(page) = self.find_page_fast(route) {
            if !page.get_section().is_empty()
                && !page.get_section().eq_ignore_ascii_case(page.get_title())
            {
                let sec_route: String = self
                    .get_catalog_tree()
                    .iter()
                    .find(|n: &&DocCatalogNode| {
                        n.get_title().eq_ignore_ascii_case(page.get_section())
                    })
                    .and_then(|n: &DocCatalogNode| {
                        n.click_target_route()
                            .map(str::to_string)
                            .or_else(|| n.try_get_first_child_route().clone())
                            .or_else(|| n.try_get_route().clone())
                    })
                    .unwrap_or_else(|| home_path.clone());
                trail.push((page.get_section().clone(), sec_route));
            }
            trail.push((page.get_title().clone(), page.get_route().clone()));
        }
        trail
    }

    /// Returns all visible readable page routes in canonical directory-tree order.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Ordered canonical route strings.
    #[must_use]
    pub fn ordered_routes(&self) -> Vec<String> {
        self.get_ordered_routes_cache().as_ref().clone()
    }

    /// Returns ordered readable routes strictly scoped to the top-level directory owning `route`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    /// - `&str` - Active canonical route path.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Section-scoped canonical routes that never cross major directory boundaries.
    #[must_use]
    pub fn section_ordered_routes(&self, route: &str) -> Vec<String> {
        self.get_site()
            .section_ordered_routes_from_tree(self.get_catalog_tree(), route)
    }

    /// Builds horizontal swipe route sequence with empty-string barriers between top-level projects so swipes never cross major directories.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Ordered swipe route list partitioned by empty-string section barriers.
    #[must_use]
    pub fn swipe_routes_with_section_barriers(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        let home_path: String = self.home_route();
        for top_node in self.get_catalog_tree().iter() {
            if !top_node.get_is_dir() {
                continue;
            }
            let start_len: usize = out.len();
            top_node.collect_readable_routes_unique(&mut seen, &mut out);
            if out.len() > start_len {
                out.push(String::new());
            }
        }
        let standalone_start: usize = out.len();
        for top_node in self.get_catalog_tree().iter() {
            if !top_node.get_is_dir()
                && top_node.try_get_route().as_deref() != Some(home_path.as_str())
            {
                top_node.collect_readable_routes_unique(&mut seen, &mut out);
            }
        }
        if out.len() > standalone_start {
            out.push(String::new());
        }
        if out.last().is_some_and(|entry: &String| entry.is_empty()) {
            let _: Option<String> = out.pop();
        }
        out
    }

    /// Returns localized heading label for the homepage highlights section.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized highlights section title.
    #[must_use]
    pub fn home_features_title(&self) -> &'static str {
        let lang_lower: String = self.get_site().resolved_lang().to_ascii_lowercase();
        if lang_lower.starts_with(DOCS_LANG_PREFIX_ZH) {
            DOCS_HOME_FEATURES_TITLE_ZH
        } else if lang_lower.starts_with(DOCS_LANG_PREFIX_JA) {
            DOCS_HOME_FEATURES_TITLE_JA
        } else if lang_lower.starts_with(DOCS_LANG_PREFIX_KO) {
            DOCS_HOME_FEATURES_TITLE_KO
        } else {
            DOCS_HOME_FEATURES_TITLE
        }
    }

    /// Returns localized heading label for the homepage documentation projects hub.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized projects hub heading.
    #[must_use]
    pub fn home_projects_title(&self) -> &'static str {
        let lang_lower: String = self.get_site().resolved_lang().to_ascii_lowercase();
        if lang_lower.starts_with(DOCS_LANG_PREFIX_ZH) {
            DOCS_HOME_PROJECTS_TITLE_ZH
        } else if lang_lower.starts_with(DOCS_LANG_PREFIX_JA) {
            DOCS_HOME_PROJECTS_TITLE_JA
        } else if lang_lower.starts_with(DOCS_LANG_PREFIX_KO) {
            DOCS_HOME_PROJECTS_TITLE_KO
        } else {
            DOCS_HOME_PROJECTS_TITLE_EN
        }
    }

    /// Returns localized heading label for child-page grids on directory index (`README.md`) pages.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized section index heading.
    #[must_use]
    pub fn section_index_title(&self) -> &'static str {
        let lang_lower: String = self.get_site().resolved_lang().to_ascii_lowercase();
        if lang_lower.starts_with(DOCS_LANG_PREFIX_ZH) {
            DOCS_SECTION_INDEX_TITLE_ZH
        } else if lang_lower.starts_with(DOCS_LANG_PREFIX_JA) {
            DOCS_SECTION_INDEX_TITLE_JA
        } else if lang_lower.starts_with(DOCS_LANG_PREFIX_KO) {
            DOCS_SECTION_INDEX_TITLE_KO
        } else {
            DOCS_SECTION_INDEX_TITLE_EN
        }
    }

    /// Returns localized `(projects, articles, languages)` metric labels for auto-generated homepage stat tiles.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    ///
    /// # Returns
    ///
    /// - `[&'static str; 3]` - Localized homepage stat labels.
    #[must_use]
    pub fn home_stat_labels(&self) -> [&'static str; 3] {
        let lang_lower: String = self.get_site().resolved_lang().to_ascii_lowercase();
        if lang_lower.starts_with(DOCS_LANG_PREFIX_ZH) {
            [
                DOCS_HOME_STAT_PROJECTS_ZH,
                DOCS_HOME_STAT_PAGES_ZH,
                DOCS_HOME_STAT_LOCALES_ZH,
            ]
        } else if lang_lower.starts_with(DOCS_LANG_PREFIX_JA) {
            [
                DOCS_HOME_STAT_PROJECTS_JA,
                DOCS_HOME_STAT_PAGES_JA,
                DOCS_HOME_STAT_LOCALES_JA,
            ]
        } else if lang_lower.starts_with(DOCS_LANG_PREFIX_KO) {
            [
                DOCS_HOME_STAT_PROJECTS_KO,
                DOCS_HOME_STAT_PAGES_KO,
                DOCS_HOME_STAT_LOCALES_KO,
            ]
        } else {
            [
                DOCS_HOME_STAT_PROJECTS_EN,
                DOCS_HOME_STAT_PAGES_EN,
                DOCS_HOME_STAT_LOCALES_EN,
            ]
        }
    }

    /// Returns whether `secret` has already been unlocked in this viewer session.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    /// - `&str` - Required password string.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `secret` is unlocked.
    #[must_use]
    pub fn is_password_unlocked(&self, secret: &str) -> bool {
        self.get_unlocked_passwords()
            .get()
            .iter()
            .any(|pw: &String| pw.as_str() == secret)
    }

    /// Attempts to unlock a password-protected page/directory with `attempt`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    /// - `&str` - Required password string.
    /// - `&str` - User-submitted password attempt.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `attempt` matches `secret`.
    pub fn try_unlock_password(&self, secret: &str, attempt: &str) -> bool {
        if attempt.trim() != secret.trim() {
            return false;
        }
        let target: String = secret.to_string();
        let _: bool = {
            if let Some(mut updated_value) = (self.get_unlocked_passwords()).try_get_untracked() {
                {
                    let list: &mut Vec<String> = &mut updated_value;
                    if !list.iter().any(|existing: &String| existing == &target) {
                        list.push(target);
                    }
                }
                (self.get_unlocked_passwords()).set(updated_value)
            } else {
                false
            }
        };
        let snapshot: Vec<String> = self.get_unlocked_passwords().get_untracked();
        persist_unlocked_passwords(&snapshot);
        true
    }

    /// Returns the localized top-navbar search button label matching the active site language.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized compact search label.
    #[must_use]
    pub fn search_button_label(&self) -> &'static str {
        let lang_lower: String = self.get_site().resolved_lang().to_ascii_lowercase();
        if lang_lower.starts_with(DOCS_LANG_PREFIX_ZH) {
            DOCS_SEARCH_BTN_ZH
        } else if lang_lower.starts_with(DOCS_LANG_PREFIX_JA) {
            DOCS_SEARCH_BTN_JA
        } else if lang_lower.starts_with(DOCS_LANG_PREFIX_KO) {
            DOCS_SEARCH_BTN_KO
        } else {
            DOCS_SEARCH_BTN_EN
        }
    }

    /// Returns the localized top-navbar directory entry button label.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized compact directory button label.
    #[must_use]
    pub fn directory_button_label(&self) -> &'static str {
        let lang_lower: String = self.get_site().resolved_lang().to_ascii_lowercase();
        if lang_lower.starts_with(DOCS_LANG_PREFIX_ZH) {
            DOCS_DIR_BTN_ZH
        } else if lang_lower.starts_with(DOCS_LANG_PREFIX_JA) {
            DOCS_DIR_BTN_JA
        } else if lang_lower.starts_with(DOCS_LANG_PREFIX_KO) {
            DOCS_DIR_BTN_KO
        } else {
            DOCS_DIR_BTN_EN
        }
    }

    /// Returns the localized heading title for the dedicated full-directory page.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized directory page title.
    #[must_use]
    pub fn directory_page_title(&self) -> &'static str {
        let lang_lower: String = self.get_site().resolved_lang().to_ascii_lowercase();
        if lang_lower.starts_with(DOCS_LANG_PREFIX_ZH) {
            DOCS_DIR_TITLE_ZH
        } else if lang_lower.starts_with(DOCS_LANG_PREFIX_JA) {
            DOCS_DIR_TITLE_JA
        } else if lang_lower.starts_with(DOCS_LANG_PREFIX_KO) {
            DOCS_DIR_TITLE_KO
        } else {
            DOCS_DIR_TITLE_EN
        }
    }

    /// Returns the localized subtitle for the dedicated full-directory page.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized directory page subtitle.
    #[must_use]
    pub fn directory_page_subtitle(&self) -> &'static str {
        let lang_lower: String = self.get_site().resolved_lang().to_ascii_lowercase();
        if lang_lower.starts_with(DOCS_LANG_PREFIX_ZH) {
            DOCS_DIR_SUBTITLE_ZH
        } else if lang_lower.starts_with(DOCS_LANG_PREFIX_JA) {
            DOCS_DIR_SUBTITLE_JA
        } else if lang_lower.starts_with(DOCS_LANG_PREFIX_KO) {
            DOCS_DIR_SUBTITLE_KO
        } else {
            DOCS_DIR_SUBTITLE_EN
        }
    }

    /// Returns the localized filter placeholder for the dedicated full-directory page.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized directory search placeholder.
    #[must_use]
    pub fn directory_search_placeholder(&self) -> &'static str {
        let lang_lower: String = self.get_site().resolved_lang().to_ascii_lowercase();
        if lang_lower.starts_with(DOCS_LANG_PREFIX_ZH) {
            DOCS_DIR_SEARCH_ZH
        } else if lang_lower.starts_with(DOCS_LANG_PREFIX_JA) {
            DOCS_DIR_SEARCH_JA
        } else if lang_lower.starts_with(DOCS_LANG_PREFIX_KO) {
            DOCS_DIR_SEARCH_KO
        } else {
            DOCS_DIR_SEARCH_EN
        }
    }

    /// Returns localized `(projects_label, pages_label, standalone_label, empty_label)` strings for the full-directory page.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    ///
    /// # Returns
    ///
    /// - `[&'static str; 4]` - Localized directory metadata labels.
    #[must_use]
    pub fn directory_meta_labels(&self) -> [&'static str; 4] {
        let lang_lower: String = self.get_site().resolved_lang().to_ascii_lowercase();
        if lang_lower.starts_with(DOCS_LANG_PREFIX_ZH) {
            [
                DOCS_DIR_PROJECTS_ZH,
                DOCS_DIR_PAGES_ZH,
                DOCS_DIR_STANDALONE_ZH,
                DOCS_DIR_EMPTY_ZH,
            ]
        } else if lang_lower.starts_with(DOCS_LANG_PREFIX_JA) {
            [
                DOCS_DIR_PROJECTS_JA,
                DOCS_DIR_PAGES_JA,
                DOCS_DIR_STANDALONE_JA,
                DOCS_DIR_EMPTY_JA,
            ]
        } else if lang_lower.starts_with(DOCS_LANG_PREFIX_KO) {
            [
                DOCS_DIR_PROJECTS_KO,
                DOCS_DIR_PAGES_KO,
                DOCS_DIR_STANDALONE_KO,
                DOCS_DIR_EMPTY_KO,
            ]
        } else {
            [
                DOCS_DIR_PROJECTS_EN,
                DOCS_DIR_PAGES_EN,
                DOCS_DIR_STANDALONE_EN,
                DOCS_DIR_EMPTY_EN,
            ]
        }
    }

    /// Returns localized `(all_label, clear_label, expand_all_label, collapse_all_label)` control labels for the full-directory page.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    ///
    /// # Returns
    ///
    /// - `[&'static str; 4]` - Localized directory toolbar control labels.
    #[must_use]
    pub fn directory_action_labels(&self) -> [&'static str; 4] {
        let lang_lower: String = self.get_site().resolved_lang().to_ascii_lowercase();
        if lang_lower.starts_with(DOCS_LANG_PREFIX_ZH) {
            [
                DOCS_DIR_ALL_ZH,
                DOCS_DIR_CLEAR_ZH,
                DOCS_DIR_EXPAND_ALL_ZH,
                DOCS_DIR_COLLAPSE_ALL_ZH,
            ]
        } else if lang_lower.starts_with(DOCS_LANG_PREFIX_JA) {
            [
                DOCS_DIR_ALL_JA,
                DOCS_DIR_CLEAR_JA,
                DOCS_DIR_EXPAND_ALL_JA,
                DOCS_DIR_COLLAPSE_ALL_JA,
            ]
        } else if lang_lower.starts_with(DOCS_LANG_PREFIX_KO) {
            [
                DOCS_DIR_ALL_KO,
                DOCS_DIR_CLEAR_KO,
                DOCS_DIR_EXPAND_ALL_KO,
                DOCS_DIR_COLLAPSE_ALL_KO,
            ]
        } else {
            [
                DOCS_DIR_ALL_EN,
                DOCS_DIR_CLEAR_EN,
                DOCS_DIR_EXPAND_ALL_EN,
                DOCS_DIR_COLLAPSE_ALL_EN,
            ]
        }
    }

    /// Returns whether the left sidebar must be hidden on `route` (the landing home page and the full directory page).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    /// - `&str` - Active canonical route path.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the left sidebar should stay hidden on `route`.
    #[must_use]
    pub fn is_sidebar_hidden_route(&self, route: &str) -> bool {
        if route == DOCS_DIRECTORY_ROUTE {
            return true;
        }
        let home_path: String = self.home_route();
        if route == home_path {
            return true;
        }
        self.find_page_fast(route)
            .is_some_and(|page: &DocPage| page.get_is_home())
    }

    /// Resolves the top-level project directory key owning `route`, or `None` for root-level standalone pages.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    /// - `&str` - Active canonical route path.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Top-level project directory key when `route` belongs to a project directory.
    #[must_use]
    pub fn active_project_key(&self, route: &str) -> Option<String> {
        if self.is_sidebar_hidden_route(route) {
            return None;
        }
        let first_segment: Option<&str> = route
            .trim_start_matches('/')
            .split('/')
            .next()
            .filter(|seg: &&str| !seg.is_empty());
        for node in self.get_catalog_tree().iter() {
            if !node.get_is_dir() {
                continue;
            }
            let seg_matched: bool =
                first_segment.is_some_and(|seg: &str| seg == node.get_key().as_str());
            if node.contains_route(route) || seg_matched {
                return Some(node.get_key().clone());
            }
        }
        None
    }

    /// Returns the sidebar catalog entries scoped strictly to the active project on `route`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    /// - `&str` - Active canonical route path.
    ///
    /// # Returns
    ///
    /// - `Vec<DocCatalogNode>` - Empty on home/directory routes, single matching project tree inside a project, or standalone root pages.
    #[must_use]
    pub fn project_scoped_catalog_nodes(&self, route: &str) -> Vec<DocCatalogNode> {
        if self.is_sidebar_hidden_route(route) {
            return Vec::new();
        }
        if let Some(project_key) = self.active_project_key(route) {
            return self
                .get_catalog_tree()
                .iter()
                .filter(|node: &&DocCatalogNode| {
                    node.get_is_dir() && node.get_key().as_str() == project_key.as_str()
                })
                .cloned()
                .collect();
        }
        let home_path: String = self.home_route();
        let standalone_nodes: Vec<DocCatalogNode> = self
            .get_catalog_tree()
            .iter()
            .filter(|node: &&DocCatalogNode| {
                !node.get_is_dir() && node.try_get_route().as_deref() != Some(home_path.as_str())
            })
            .cloned()
            .collect();
        standalone_nodes
    }

    /// Groups search-filtered sidebar pages into collapsible `EuvDocSectionGroup` entries.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    /// - `&str` - Current search filter query.
    ///
    /// # Returns
    ///
    /// - `(usize, Vec<EuvDocSectionGroup>)` - Total matched page count and ordered section groups.
    #[must_use]
    pub fn filtered_section_groups(&self, query: &str) -> (usize, Vec<EuvDocSectionGroup>) {
        let matched: Vec<&DocPage> = self
            .get_site()
            .search(query)
            .into_iter()
            .filter(|page: &&DocPage| !page.get_hide_sidebar())
            .collect();
        let match_count: usize = matched.len();
        let mut group_order: Vec<String> = Vec::new();
        let mut buckets: HashMap<String, Vec<EuvNavItem>> = HashMap::new();
        for page in matched.into_iter() {
            let sec: String = page.get_section().clone();
            if !buckets.contains_key(&sec) {
                group_order.push(sec.clone());
            }
            let nav_item: EuvNavItem =
                EuvNavItem::new(page.get_route().clone(), page.get_title().clone()).section(&sec);
            buckets.entry(sec).or_default().push(nav_item);
        }
        let groups: Vec<EuvDocSectionGroup> = group_order
            .into_iter()
            .filter_map(|sec: String| {
                buckets
                    .remove(&sec)
                    .map(|items: Vec<EuvNavItem>| EuvDocSectionGroup::new(sec, items))
            })
            .collect();
        (match_count, groups)
    }

    /// Resolves previous and next neighbor pages surrounding `route` strictly within the active top-level directory.
    ///
    /// Returns `(None, None)` on home, directory, or single-page sections, hides Previous on the first page of a directory, and hides Next on the last page so pagination never crosses major directory boundaries.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    /// - `&str` - Active canonical page route.
    ///
    /// # Returns
    ///
    /// - `(Option<EuvDocPagerLink>, Option<EuvDocPagerLink>)` - Section-scoped previous and next pager link descriptors.
    #[must_use]
    pub fn pager_links_for_route(
        &self,
        route: &str,
    ) -> (Option<EuvDocPagerLink>, Option<EuvDocPagerLink>) {
        let ordered: Vec<String> = self.section_ordered_routes(route);
        let pos: Option<usize> = ordered
            .iter()
            .position(|text_value: &String| text_value.as_str() == route);
        let Some(idx) = pos else {
            return (None, None);
        };
        let prev: Option<EuvDocPagerLink> = if idx > 0 {
            ordered.get(idx - 1).and_then(|label_str: &String| {
                self.find_page_fast(label_str).map(|point_val: &DocPage| {
                    EuvDocPagerLink::new(
                        point_val.get_route().clone(),
                        point_val.get_title().clone(),
                        point_val.get_section().clone(),
                    )
                })
            })
        } else {
            None
        };
        let next: Option<EuvDocPagerLink> =
            ordered.get(idx + 1).and_then(|content_text: &String| {
                self.find_page_fast(content_text)
                    .map(|palette_val: &DocPage| {
                        EuvDocPagerLink::new(
                            palette_val.get_route().clone(),
                            palette_val.get_title().clone(),
                            palette_val.get_section().clone(),
                        )
                    })
            });
        (prev, next)
    }

    /// Returns the relative site-root asset base prefix (`"./"` for root locale, `"../"` for `/en/`, etc.).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    ///
    /// # Returns
    ///
    /// - `String` - Relative site-root prefix for static assets and images.
    #[must_use]
    pub fn asset_base(&self) -> String {
        asset_base_for_locale_prefix(self.get_site().get_locale_prefix().as_str())
    }

    /// Returns the canonical home route for this documentation site (`"/"` when present, else first page).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    ///
    /// # Returns
    ///
    /// - `String` - Canonical home route path.
    #[must_use]
    pub fn home_route(&self) -> String {
        self.find_page_fast("/")
            .or_else(|| {
                self.get_site()
                    .get_pages()
                    .iter()
                    .find(|point_val: &&DocPage| point_val.get_is_home())
            })
            .or_else(|| self.get_site().get_pages().first())
            .map(|palette_val: &DocPage| palette_val.get_route().clone())
            .unwrap_or_else(|| "/".to_string())
    }

    /// Builds the strictly two-item mobile `EuvBottomNav` tabs (`Home` and `Catalog`) localized for the active site language.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    ///
    /// # Returns
    ///
    /// - `Vec<EuvNavItem>` - Exactly two mobile bottom navigation tabs (`Home` and `Catalog`).
    #[must_use]
    pub fn bottom_nav_items(&self) -> Vec<EuvNavItem> {
        let lang_lower: String = self.get_site().resolved_lang().to_ascii_lowercase();
        let (home_lbl, catalog_lbl): (&str, &str) = if lang_lower.starts_with(DOCS_LANG_PREFIX_ZH) {
            (DOCS_BNAV_HOME_ZH, DOCS_BNAV_CATALOG_ZH)
        } else if lang_lower.starts_with(DOCS_LANG_PREFIX_JA) {
            (DOCS_BNAV_HOME_JA, DOCS_BNAV_CATALOG_JA)
        } else if lang_lower.starts_with(DOCS_LANG_PREFIX_KO) {
            (DOCS_BNAV_HOME_KO, DOCS_BNAV_CATALOG_KO)
        } else {
            (DOCS_BNAV_HOME_EN, DOCS_BNAV_CATALOG_EN)
        };
        vec![
            EuvNavItem::new(self.home_route(), home_lbl.to_string()).section(DOCS_BNAV_ICON_HOME),
            EuvNavItem::new(DOCS_BNAV_CATALOG_ROUTE.to_string(), catalog_lbl.to_string())
                .section(DOCS_BNAV_ICON_CATALOG),
        ]
    }

    /// Synchronizes post-layout scroll alignment for the active left-sidebar catalog item, pending heading anchors, and right-hand sticky TOC / ScrollSpy state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    /// - `&SceneHandle` - Active scene graph handle whose layout bounds are already computed.
    pub fn sync_post_layout_positions(&self, scene: &SceneHandle) {
        sync_docs_post_layout_positions(self, scene);
    }
}
