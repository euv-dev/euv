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
        let initial_path: String = active_route.get_untracked();
        let router: EuvRouter =
            EuvRouter::new(&initial_path).with_default_retention(PageRetention::Freeze);
        let theme: UiThemeState = UiThemeState::new(tokens.get_scheme(), tokens.get_mode());
        Self {
            site: Rc::new(site),
            theme,
            router,
            active_route,
            search_query,
            active_toc_slug: Signal::new(String::new()),
            cmd_open: Signal::new(false),
            cmd_query: Signal::new(String::new()),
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
            .position(|s: &DesignScheme| *s == current)
            .unwrap_or(0);
        let next: DesignScheme = all[(pos + 1) % all.len()];
        let _: bool = self.get_theme().get_scheme().set_if_changed(next);
    }

    /// Toggles the active theme between Light and Dark modes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    pub fn toggle_theme_mode(&self) {
        let cur: ThemeMode = self.get_theme().get_mode().get_untracked();
        let next: ThemeMode = match cur {
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::Light,
        };
        let _: bool = self.get_theme().get_mode().set_if_changed(next);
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
        if let Some(page) = self
            .get_site()
            .find_by_route(route)
            .or_else(|| self.get_site().get_pages().first())
        {
            if page.get_section().eq_ignore_ascii_case(page.get_title()) {
                return page.get_title().clone();
            }
            return format!("{} / {}", page.get_section(), page.get_title());
        }
        self.get_site().get_title().clone()
    }

    /// Returns all visible page routes in canonical reading order for swipe navigation and pagination.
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
        self.get_site()
            .get_pages()
            .iter()
            .filter(|page: &&DocPage| !page.get_hide_sidebar())
            .map(|page: &DocPage| page.get_route().clone())
            .collect()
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

    /// Resolves the previous and next neighbor pages surrounding `route` in canonical reading order.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    /// - `&str` - Active canonical page route.
    ///
    /// # Returns
    ///
    /// - `(Option<EuvDocPagerLink>, Option<EuvDocPagerLink>)` - Previous and next pager link descriptors.
    #[must_use]
    pub fn pager_links_for_route(
        &self,
        route: &str,
    ) -> (Option<EuvDocPagerLink>, Option<EuvDocPagerLink>) {
        let visible: Vec<&DocPage> = self
            .get_site()
            .get_pages()
            .iter()
            .filter(|p: &&DocPage| !p.get_hide_sidebar())
            .collect();
        let pos: Option<usize> = visible
            .iter()
            .position(|p: &&DocPage| p.get_route().as_str() == route);
        let Some(idx) = pos else {
            return (None, None);
        };
        let prev: Option<EuvDocPagerLink> = if idx > 0 {
            visible.get(idx - 1).map(|p: &&DocPage| {
                EuvDocPagerLink::new(
                    p.get_route().clone(),
                    p.get_title().clone(),
                    p.get_section().clone(),
                )
            })
        } else {
            None
        };
        let next: Option<EuvDocPagerLink> = visible.get(idx + 1).map(|p: &&DocPage| {
            EuvDocPagerLink::new(
                p.get_route().clone(),
                p.get_title().clone(),
                p.get_section().clone(),
            )
        });
        (prev, next)
    }

    /// Builds up to five primary mobile `EuvBottomNav` quick-switch items mirroring showcase navigation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation viewer state reference.
    ///
    /// # Returns
    ///
    /// - `Vec<EuvNavItem>` - Up to five mobile bottom navigation tabs.
    #[must_use]
    pub fn bottom_nav_items(&self) -> Vec<EuvNavItem> {
        let visible: Vec<&DocPage> = self
            .get_site()
            .get_pages()
            .iter()
            .filter(|p: &&DocPage| !p.get_hide_sidebar())
            .collect();
        let mut chosen: Vec<&DocPage> = Vec::with_capacity(5);
        let mut seen_sections: BTreeSet<&str> = BTreeSet::new();
        for page in visible.iter() {
            if chosen.len() >= 5 {
                break;
            }
            let sec: &str = page.get_section().as_str();
            if chosen.is_empty() || seen_sections.insert(sec) {
                chosen.push(*page);
            }
        }
        if chosen.len() < 5 {
            for page in visible.iter() {
                if chosen.len() >= 5 {
                    break;
                }
                if !chosen
                    .iter()
                    .any(|p: &&DocPage| p.get_route() == page.get_route())
                {
                    chosen.push(*page);
                }
            }
        }
        chosen
            .into_iter()
            .enumerate()
            .map(|(idx, page): (usize, &DocPage)| {
                let raw_label: &str = if idx == 0 {
                    page.get_title().as_str()
                } else {
                    page.get_section().as_str()
                };
                let short_lbl: String = raw_label.chars().take(12).collect();
                let icon_name: &str = DOCS_BNAV_ICONS[idx % DOCS_BNAV_ICONS.len()];
                EuvNavItem::new(page.get_route().clone(), short_lbl).section(icon_name)
            })
            .collect()
    }
}
