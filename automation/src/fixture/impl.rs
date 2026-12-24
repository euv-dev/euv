use super::*;

/// Default construction for [`OrderFixtureConfig`].
impl Default for OrderFixtureConfig {
    /// Creates the default clean Order List & Editor configuration with zero injected faults.
    ///
    /// # Returns
    ///
    /// - `Self` - Default configuration.
    fn default() -> Self {
        Self {
            save_button_test_id: ORDER_TEST_ID_EDITOR_SAVE.to_string(),
            break_save: false,
            occlude_save_button: false,
            load_delay_frames: 0,
            save_delay_frames: 0,
            duplicate_row_button: false,
            total_virtual_rows: ORDER_DEFAULT_VIRTUAL_ROWS,
            secret_api_token: ORDER_SECRET_DEFAULT_VALUE.to_string(),
        }
    }
}

/// Inherent implementation of [`OrderFixtureConfig`].
impl OrderFixtureConfig {
    /// Overrides the Save button `test_id` to test renamed-locator migration flows.
    ///
    /// # Arguments
    ///
    /// - `Self` - Builder configuration.
    /// - `&str` - Replacement `test_id` string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated configuration.
    #[must_use]
    pub fn with_save_button_test_id(mut self, test_id: &str) -> Self {
        let _: &mut Self = self.set_save_button_test_id(test_id.to_string());
        self
    }

    /// Enables or disables broken save persistence for regression testing.
    ///
    /// # Arguments
    ///
    /// - `Self` - Builder configuration.
    /// - `bool` - `true` to make clicking Save a no-op.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated configuration.
    #[must_use]
    pub fn with_break_save(mut self, broken: bool) -> Self {
        let _: &mut Self = self.set_break_save(broken);
        self
    }

    /// Enables or disables a high-z-index occlusion portal covering the Save button.
    ///
    /// # Arguments
    ///
    /// - `Self` - Builder configuration.
    /// - `bool` - `true` to occlude the Save button.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated configuration.
    #[must_use]
    pub fn with_occlude_save_button(mut self, occluded: bool) -> Self {
        let _: &mut Self = self.set_occlude_save_button(occluded);
        self
    }

    /// Configures how many rendered frames the initial `/orders` list remains in loading state.
    ///
    /// # Arguments
    ///
    /// - `Self` - Builder configuration.
    /// - `u32` - Delay frames before order rows mount.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated configuration.
    #[must_use]
    pub fn with_load_delay_frames(mut self, frames: u32) -> Self {
        let _: &mut Self = self.set_load_delay_frames(frames);
        self
    }

    /// Configures how many rendered frames an asynchronous save takes before committing.
    ///
    /// # Arguments
    ///
    /// - `Self` - Builder configuration.
    /// - `u32` - Delay frames before save commits and displays `"Saved"`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated configuration.
    #[must_use]
    pub fn with_save_delay_frames(mut self, frames: u32) -> Self {
        let _: &mut Self = self.set_save_delay_frames(frames);
        self
    }

    /// Enables or disables a duplicate `orders.row.demo-001.open` button for `AMBIGUOUS_LOCATOR` testing.
    ///
    /// # Arguments
    ///
    /// - `Self` - Builder configuration.
    /// - `bool` - `true` to duplicate the first row Edit button.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated configuration.
    #[must_use]
    pub fn with_duplicate_row_button(mut self, duplicate: bool) -> Self {
        let _: &mut Self = self.set_duplicate_row_button(duplicate);
        self
    }

    /// Overrides the secret API token loaded into `orders.api_token`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Builder configuration.
    /// - `&str` - Secret token string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated configuration.
    #[must_use]
    pub fn with_secret_api_token(mut self, secret: &str) -> Self {
        let _: &mut Self = self.set_secret_api_token(secret.to_string());
        self
    }
}

/// Inherent implementation of [`OrderStoreHandle`].
impl OrderStoreHandle {
    /// Returns the authoritative persisted quantity for `order_id`, if present.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store handle reference.
    /// - `&str` - Order business key (e.g. `"demo-001"`).
    ///
    /// # Returns
    ///
    /// - `Option<u32>` - Persisted quantity when the order exists.
    #[must_use]
    pub fn quantity_of(&self, order_id: &str) -> Option<u32> {
        let Self { inner } = self;
        inner
            .borrow()
            .records
            .iter()
            .find(|rec: &&OrderRecord| rec.get_id().as_str() == order_id)
            .map(OrderRecord::get_quantity)
    }

    /// Returns the total number of committed save operations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store handle reference.
    ///
    /// # Returns
    ///
    /// - `u32` - Committed save count.
    #[must_use]
    pub fn save_count(&self) -> u32 {
        let Self { inner } = self;
        inner.borrow().save_count
    }

    /// Returns the current active route path recorded in host state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store handle reference.
    ///
    /// # Returns
    ///
    /// - `String` - Active route path (`"/orders"` or `"/orders/edit"`).
    #[must_use]
    pub fn active_route(&self) -> String {
        let Self { inner } = self;
        inner.borrow().active_route.clone()
    }

    /// Clones all authoritative order records.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store handle reference.
    ///
    /// # Returns
    ///
    /// - `Vec<OrderRecord>` - Snapshot of all stored orders.
    #[must_use]
    pub fn records(&self) -> Vec<OrderRecord> {
        let Self { inner } = self;
        inner.borrow().records.clone()
    }
}

/// Implements [`GameScene`] for [`OrderAsyncTickerScene`].
impl GameScene for OrderAsyncTickerScene {
    /// No-op fixed simulation hook; countdowns advance once per rendered frame in `update`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable ticker scene.
    /// - `f32` - Fixed simulation timestep.
    /// - `&InputState` - Active input snapshot.
    fn fixed_update(&mut self, _dt: f32, _input: &InputState) {}

    /// Advances deterministic async load and save countdowns by one rendered frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable ticker scene.
    /// - `f32` - Frame delta time in seconds.
    /// - `&InputState` - Active input snapshot.
    fn update(&mut self, _dt: f32, _input: &InputState) {
        let Self {
            store,
            loaded_sig,
            status_sig,
            revision_sig,
        } = self;
        let mut became_loaded: bool = false;
        let mut completed_save: bool = false;
        if let Ok(mut guard) = store.try_borrow_mut() {
            if guard.load_remaining > 0 {
                guard.load_remaining = guard.load_remaining.saturating_sub(1);
                if guard.load_remaining == 0 {
                    became_loaded = true;
                }
            }
            if let Some(pending) = guard.pending_save.as_mut() {
                if pending.remaining_frames > 0 {
                    pending.remaining_frames = pending.remaining_frames.saturating_sub(1);
                }
                if pending.remaining_frames == 0 {
                    let target_id: String = pending.order_id.clone();
                    let target_qty: u32 = pending.quantity;
                    guard.pending_save = None;
                    for rec in guard.records.iter_mut() {
                        if rec.get_id().as_str() == target_id.as_str() {
                            let _: &mut OrderRecord = rec.set_quantity(target_qty);
                        }
                    }
                    guard.save_count = guard.save_count.saturating_add(1);
                    completed_save = true;
                }
            }
        }
        if became_loaded {
            let _: bool = loaded_sig.set_if_changed(true);
        }
        if completed_save {
            let _: bool = status_sig.set_if_changed(ORDER_STATUS_SAVED.to_string());
            let _: bool = {
                if let Some(mut updated_value) = revision_sig.try_get_untracked() {
                    {
                        let item_val: &mut u64 = &mut updated_value;
                        *item_val = item_val.saturating_add(1);
                    }
                    revision_sig.set(updated_value)
                } else {
                    false
                }
            };
        }
        if became_loaded || completed_save {
            ReactiveRuntime::flush_effects();
        }
    }

    /// Renders a minimal 2x2 transparent canvas pulse so `GameEngineHost` stays active across frames.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable ticker scene.
    /// - `f32` - Interpolation alpha.
    /// - `&mut GameRenderContext<'_>` - Viewport render context.
    fn render(&mut self, _alpha: f32, _ctx: &mut GameRenderContext<'_>) {}
}

/// Inherent implementation of [`OrderWorkspaceFixture`].
impl OrderWorkspaceFixture {
    /// Builds deterministic initial order records for a fresh isolated fixture instance.
    ///
    /// # Returns
    ///
    /// - `Vec<OrderRecord>` - Seeded order records (`demo-001` .. `demo-006`).
    #[must_use]
    pub fn seed_records() -> Vec<OrderRecord> {
        let mut records: Vec<OrderRecord> = Vec::with_capacity(ORDER_SEED_ROWS.len());
        for (id, title, qty) in ORDER_SEED_ROWS.iter() {
            records.push(OrderRecord::new(
                (*id).to_string(),
                (*title).to_string(),
                *qty,
            ));
        }
        records
    }

    /// Formats a structured semicolon-delimited AI Schema v2 accessibility hint string.
    ///
    /// # Arguments
    ///
    /// - `&str` - Stable `test_id`.
    /// - `&str` - Component name (`component_key`).
    /// - `Option<&str>` - Optional stable business `row_key`.
    /// - `bool` - Whether to append `virtual:unmounted` so the node reports `Unmeasured`.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted `a11y.hint` payload.
    fn format_hint(
        test_id: &str,
        component: &str,
        row_key: Option<&str>,
        unmounted: bool,
    ) -> String {
        let mut out: String =
            format!("test_id:{test_id};component:{component};src:{ORDER_SOURCE_LOC}");
        if let Some(rk) = row_key {
            out.push_str(&format!(";row_key:{rk}"));
        }
        if unmounted {
            out.push_str(";virtual:unmounted");
        }
        out
    }

    /// Mounts an isolated Order List & Editor headless `App` paired with an authoritative `OrderStoreHandle`.
    ///
    /// # Arguments
    ///
    /// - `OrderFixtureConfig` - Fault-injection and async timing configuration.
    ///
    /// # Returns
    ///
    /// - `Result<(App, OrderStoreHandle), PlatformError>` - Mounted headless application and host-side store handle.
    pub fn mount(config: OrderFixtureConfig) -> Result<(App, OrderStoreHandle), PlatformError> {
        ReactiveRuntime::reset();
        let initial_loaded: bool = config.get_load_delay_frames() == 0;
        let store: Rc<RefCell<OrderStoreState>> = Rc::new(RefCell::new(OrderStoreState {
            records: Self::seed_records(),
            active_route: ORDER_ROUTE_LIST.to_string(),
            save_count: 0,
            load_remaining: config.get_load_delay_frames(),
            pending_save: None,
        }));
        let signals: OrderRouteSignals = OrderRouteSignals {
            route: Signal::new(ORDER_ROUTE_LIST.to_string()),
            selected_id: Signal::new(ORDER_DEMO_KEY_001.to_string()),
            draft_qty: Signal::new(String::new()),
            status: Signal::new(ORDER_STATUS_IDLE.to_string()),
            revision: Signal::new(0),
        };
        let loaded_sig: Signal<bool> = Signal::new(initial_loaded);
        let ticker_scene: OrderAsyncTickerScene = OrderAsyncTickerScene {
            store: Rc::clone(&store),
            loaded_sig,
            status_sig: signals.status,
            revision_sig: signals.revision,
        };
        let ticker_host: GameEngineHost = GameEngineHost::new(ticker_scene, 1.0 / 60.0);
        let mut win: WindowConfig = WindowConfig::default();
        let _: &mut WindowConfig = win
            .set_size(ORDER_VIEWPORT_WIDTH, ORDER_VIEWPORT_HEIGHT)
            .set_render(RenderConfig::software());
        let mut app_cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = app_cfg.set_window(win);
        let mut app: App = App::new(app_cfg.with_headless(true))?;
        app.attach_game_host(ticker_host.clone());
        let store_mount: Rc<RefCell<OrderStoreState>> = Rc::clone(&store);
        let cfg_mount: OrderFixtureConfig = config;
        let _: NodeId = app.mount(move || {
            let mut ctx: Context = Context::current();
            let root: NodeId = ctx.view(style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(16.0))
                Space::Gap(Length::Number(10.0))
                Paint::Background(COLOR_WHITE)
            });
            let route_host: NodeId = ctx.view(style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Flex::Grow(FlexFactor::One)
                Space::Gap(Length::Number(10.0))
            });
            let store_builder: Rc<RefCell<OrderStoreState>> = Rc::clone(&store_mount);
            let cfg_builder: OrderFixtureConfig = cfg_mount.clone();
            ctx.bind_children(route_host, move || {
                let active_route: String = signals.route.get();
                let is_loaded: bool = loaded_sig.get();
                let _rev: u64 = signals.revision.get();
                if active_route.as_str() == ORDER_ROUTE_EDIT {
                    Self::build_editor_route(&store_builder, &cfg_builder, signals)
                } else {
                    Self::build_list_route(&store_builder, &cfg_builder, is_loaded, signals)
                }
            });
            let pulse: NodeId = ticker_host.mount_viewport(style! {
                Width::Size(Length::Number(2.0))
                Height::Size(Length::Number(2.0))
            });
            ctx.append(root, route_host);
            ctx.append(root, pulse);
            root
        });
        let _: FrameStats = app.step_frame()?;
        Ok((app, OrderStoreHandle { inner: store }))
    }

    /// Builds the `/orders` route subtree (loading indicator or virtualized order list).
    ///
    /// # Arguments
    ///
    /// - `&Rc<RefCell<OrderStoreState>>` - Shared order store.
    /// - `&OrderFixtureConfig` - Fixture configuration.
    /// - `bool` - Whether initial loading has completed.
    /// - `OrderRouteSignals` - Grouped route and editor signals.
    ///
    /// # Returns
    ///
    /// - `Vec<NodeId>` - Top-level child nodes for the `/orders` route.
    fn build_list_route(
        store: &Rc<RefCell<OrderStoreState>>,
        config: &OrderFixtureConfig,
        is_loaded: bool,
        signals: OrderRouteSignals,
    ) -> Vec<NodeId> {
        let mut ctx: Context = Context::current();
        let heading_label: String = if is_loaded {
            ORDER_HEADING_READY.to_string()
        } else {
            ORDER_HEADING_LOADING.to_string()
        };
        let heading: NodeId = ctx.text(
            heading_label,
            style! {
                Height::Size(Length::Number(28.0))
                Text::Size(Length::Number(18.0))
                Text::Color(Color::hex(0x18181B))
            },
        );
        let mut head_a11y: A11yProps =
            A11yProps::new(A11yRole::Heading, ORDER_A11Y_HEADING.to_string());
        let _: &mut A11yProps = head_a11y.set_hint(Self::format_hint(
            ORDER_TEST_ID_HEADING,
            ORDER_COMPONENT_LIST,
            None,
            false,
        ));
        ctx.set_a11y(heading, head_a11y);
        if !is_loaded {
            return vec![heading];
        }
        let token_input: NodeId = ctx.input(
            InputNodeState::new(
                config.get_secret_api_token().clone(),
                ORDER_PLACEHOLDER_TOKEN.to_string(),
                config.get_secret_api_token().len(),
                true,
                false,
                false,
            ),
            style! {
                Width::Size(Length::Number(260.0))
                Height::Size(Length::Number(32.0))
                Space::Padding(Edges::symmetric(4.0, 8.0))
                Paint::Border(Border::new(1.0, Color::hex(0xD4D4D8)))
            },
        );
        let mut token_a11y: A11yProps =
            A11yProps::new(A11yRole::TextInput, ORDER_A11Y_API_TOKEN.to_string());
        let _: &mut A11yProps = token_a11y.set_hint(Self::format_hint(
            ORDER_TEST_ID_API_TOKEN,
            ORDER_COMPONENT_LIST,
            None,
            false,
        ));
        ctx.set_a11y(token_input, token_a11y);
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(token_input) {
                    let _: &mut SceneNode = node.set_key(Some(ORDER_TEST_ID_API_TOKEN.to_string()));
                }
            },
            (),
        );
        let list: NodeId = ctx.scroll_view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(340.0))
            Space::Gap(Length::Number(8.0))
            Space::Padding(Edges::all(8.0))
            Paint::Border(Border::new(1.0, Color::hex(0xE4E4E7)))
        });
        let mut list_a11y: A11yProps = A11yProps::new(A11yRole::List, ORDER_A11Y_LIST.to_string());
        let _: &mut A11yProps = list_a11y.set_hint(Self::format_hint(
            ORDER_TEST_ID_LIST,
            ORDER_COMPONENT_LIST,
            None,
            false,
        ));
        ctx.set_a11y(list, list_a11y);
        let virtual_height: f32 = (config.get_total_virtual_rows() as f32) * ORDER_ROW_HEIGHT_PX;
        ctx.set_virtual_scroll(list, 0.0, virtual_height);
        let records: Vec<OrderRecord> = store.borrow().records.clone();
        for rec in records.iter() {
            let row: NodeId = Self::build_order_row(
                &mut ctx,
                rec,
                store,
                config.get_duplicate_row_button(),
                signals,
            );
            ctx.append(list, row);
        }
        let unmounted_row: NodeId = ctx.view(style! {
            Layout::Display(Display::None)
        });
        let mut unmounted_a11y: A11yProps =
            A11yProps::new(A11yRole::ListItem, ORDER_LABEL_UNMOUNTED.to_string());
        let _: &mut A11yProps = unmounted_a11y.set_hint(Self::format_hint(
            ORDER_TEST_ID_ROW_UNMOUNTED,
            ORDER_COMPONENT_ROW,
            Some(ORDER_DEMO_KEY_UNMOUNTED),
            true,
        ));
        ctx.set_a11y(unmounted_row, unmounted_a11y);
        ctx.append(list, unmounted_row);
        vec![heading, token_input, list]
    }

    /// Builds a single visible order row with stable business `row_key` and Edit action.
    ///
    /// # Arguments
    ///
    /// - `&mut Context` - Active UI build context.
    /// - `&OrderRecord` - Order record to display.
    /// - `&Rc<RefCell<OrderStoreState>>` - Shared order store.
    /// - `bool` - Whether to duplicate the `demo-001` Edit button for ambiguity tests.
    /// - `OrderRouteSignals` - Grouped route and editor signals.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Constructed row container node.
    fn build_order_row(
        ctx: &mut Context,
        rec: &OrderRecord,
        store: &Rc<RefCell<OrderStoreState>>,
        duplicate_first_btn: bool,
        signals: OrderRouteSignals,
    ) -> NodeId {
        let row_id: &str = rec.get_id().as_str();
        let row_test_id: String = format!("orders.row.{row_id}");
        let title_test_id: String = format!("orders.row.{row_id}.title");
        let qty_test_id: String = format!("orders.row.{row_id}.qty");
        let open_test_id: String = format!("orders.row.{row_id}.open");
        let row: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(40.0))
            Space::Padding(Edges::symmetric(6.0, 10.0))
            Space::Gap(Length::Number(12.0))
            Paint::Background(Color::hex(0xF4F4F5))
        });
        let mut row_a11y: A11yProps = A11yProps::new(A11yRole::ListItem, row_test_id.clone());
        let _: &mut A11yProps = row_a11y.set_hint(Self::format_hint(
            &row_test_id,
            ORDER_COMPONENT_ROW,
            Some(row_id),
            false,
        ));
        ctx.set_a11y(row, row_a11y);
        let title_node: NodeId = ctx.text(
            format!("{} — {}", rec.get_id(), rec.get_title()),
            style! {
                Text::Size(Length::Number(14.0))
                Text::Color(Color::hex(0x18181B))
            },
        );
        let mut title_a11y: A11yProps = A11yProps::new(A11yRole::Text, title_test_id.clone());
        let _: &mut A11yProps = title_a11y.set_hint(Self::format_hint(
            &title_test_id,
            ORDER_COMPONENT_ROW,
            Some(row_id),
            false,
        ));
        ctx.set_a11y(title_node, title_a11y);
        let qty_node: NodeId = ctx.text(
            format!("Qty: {}", rec.get_quantity()),
            style! {
                Text::Size(Length::Number(14.0))
                Text::Color(Color::hex(0x27272A))
            },
        );
        let mut qty_a11y: A11yProps = A11yProps::new(A11yRole::Text, qty_test_id.clone());
        let _: &mut A11yProps = qty_a11y.set_hint(Self::format_hint(
            &qty_test_id,
            ORDER_COMPONENT_ROW,
            Some(row_id),
            false,
        ));
        ctx.set_a11y(qty_node, qty_a11y);
        let open_btn: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Row)
            Space::Padding(Edges::symmetric(4.0, 12.0))
            Paint::Background(Color::hex(0x18181B))
            Interact::Cursor(CursorIcon::Pointer)
        });
        let open_lbl: NodeId = ctx.text(
            ORDER_LABEL_EDIT.to_string(),
            style! {
                Text::Size(Length::Number(13.0))
                Text::Color(COLOR_WHITE)
            },
        );
        ctx.append(open_btn, open_lbl);
        let mut open_a11y: A11yProps =
            A11yProps::new(A11yRole::Button, ORDER_A11Y_EDIT_BTN.to_string());
        let _: &mut A11yProps = open_a11y.set_hint(Self::format_hint(
            &open_test_id,
            ORDER_COMPONENT_EDIT_BTN,
            Some(row_id),
            false,
        ));
        ctx.set_a11y(open_btn, open_a11y);
        let store_click: Rc<RefCell<OrderStoreState>> = Rc::clone(store);
        let click_id: String = row_id.to_string();
        ctx.on_click(open_btn, move |_: &Event| {
            let cur_qty: u32 = store_click
                .borrow()
                .records
                .iter()
                .find(|red_val: &&OrderRecord| red_val.get_id().as_str() == click_id.as_str())
                .map(OrderRecord::get_quantity)
                .unwrap_or(1);
            store_click.borrow_mut().active_route = ORDER_ROUTE_EDIT.to_string();
            let _: bool = signals.selected_id.set_if_changed(click_id.clone());
            let _: bool = signals.draft_qty.set_if_changed(cur_qty.to_string());
            let _: bool = signals.status.set_if_changed(ORDER_STATUS_IDLE.to_string());
            let _: bool = signals.route.set_if_changed(ORDER_ROUTE_EDIT.to_string());
        });
        ctx.append(row, title_node);
        ctx.append(row, qty_node);
        ctx.append(row, open_btn);
        if duplicate_first_btn && row_id == ORDER_DEMO_KEY_001 {
            let dup_btn: NodeId = ctx.view(style! {
                Flex::Direction(FlexDirection::Row)
                Space::Padding(Edges::symmetric(4.0, 12.0))
                Paint::Background(Color::hex(0x3F3F46))
                Interact::Cursor(CursorIcon::Pointer)
            });
            let dup_lbl: NodeId = ctx.text(
                ORDER_LABEL_EDIT.to_string(),
                style! {
                    Text::Size(Length::Number(13.0))
                    Text::Color(COLOR_WHITE)
                },
            );
            ctx.append(dup_btn, dup_lbl);
            let mut dup_a11y: A11yProps =
                A11yProps::new(A11yRole::Button, ORDER_A11Y_EDIT_BTN.to_string());
            let _: &mut A11yProps = dup_a11y.set_hint(Self::format_hint(
                &open_test_id,
                ORDER_COMPONENT_EDIT_BTN,
                Some(row_id),
                false,
            ));
            ctx.set_a11y(dup_btn, dup_a11y);
            ctx.append(row, dup_btn);
        }
        row
    }

    /// Builds the `/orders/edit` route subtree with quantity input, Save/Back buttons, status, and optional occlusion portal.
    ///
    /// # Arguments
    ///
    /// - `&Rc<RefCell<OrderStoreState>>` - Shared order store.
    /// - `&OrderFixtureConfig` - Fixture fault/timing configuration.
    /// - `OrderRouteSignals` - Grouped route and editor signals.
    ///
    /// # Returns
    ///
    /// - `Vec<NodeId>` - Top-level child nodes for the `/orders/edit` route.
    fn build_editor_route(
        store: &Rc<RefCell<OrderStoreState>>,
        config: &OrderFixtureConfig,
        signals: OrderRouteSignals,
    ) -> Vec<NodeId> {
        let mut ctx: Context = Context::current();
        let active_id: String = signals.selected_id.get_untracked();
        let initial_draft: String = signals.draft_qty.get_untracked();
        let heading: NodeId = ctx.text(
            format!("Edit Order {active_id}"),
            style! {
                Height::Size(Length::Number(32.0))
                Text::Size(Length::Number(18.0))
                Text::Color(Color::hex(0x18181B))
            },
        );
        let mut head_a11y: A11yProps =
            A11yProps::new(A11yRole::Heading, ORDER_A11Y_HEADING.to_string());
        let _: &mut A11yProps = head_a11y.set_hint(Self::format_hint(
            ORDER_TEST_ID_EDITOR_HEADING,
            ORDER_COMPONENT_QTY_INPUT,
            Some(&active_id),
            false,
        ));
        ctx.set_a11y(heading, head_a11y);
        let qty_input: NodeId = ctx.input(
            InputNodeState::new(
                initial_draft.clone(),
                ORDER_PLACEHOLDER_QTY.to_string(),
                initial_draft.len(),
                false,
                false,
                false,
            ),
            style! {
                Width::Size(Length::Number(240.0))
                Height::Size(Length::Number(36.0))
                Space::Padding(Edges::symmetric(6.0, 10.0))
                Paint::Border(Border::new(1.0, Color::hex(0xD4D4D8)))
            },
        );
        let mut qty_a11y: A11yProps =
            A11yProps::new(A11yRole::TextInput, ORDER_A11Y_QTY_INPUT.to_string());
        let _: &mut A11yProps = qty_a11y.set_hint(Self::format_hint(
            ORDER_TEST_ID_EDITOR_QTY_INPUT,
            ORDER_COMPONENT_QTY_INPUT,
            Some(&active_id),
            false,
        ));
        ctx.set_a11y(qty_input, qty_a11y);
        ctx.on_change(qty_input, move |ui_event: &Event| {
            if let EventKind::Change(val) = ui_event.get_kind() {
                let _: bool = signals.draft_qty.set_if_changed(val.clone());
            }
        });
        let save_btn: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Number(180.0))
            Height::Size(Length::Number(40.0))
            Space::Padding(Edges::symmetric(8.0, 14.0))
            Paint::Background(Color::hex(0x18181B))
            Interact::Cursor(CursorIcon::Pointer)
        });
        let save_lbl: NodeId = ctx.text(
            ORDER_LABEL_SAVE.to_string(),
            style! {
                Text::Size(Length::Number(14.0))
                Text::Color(COLOR_WHITE)
            },
        );
        ctx.append(save_btn, save_lbl);
        let mut save_a11y: A11yProps =
            A11yProps::new(A11yRole::Button, ORDER_LABEL_SAVE.to_string());
        let _: &mut A11yProps = save_a11y.set_hint(Self::format_hint(
            config.get_save_button_test_id(),
            ORDER_COMPONENT_SAVE_BTN,
            Some(&active_id),
            false,
        ));
        ctx.set_a11y(save_btn, save_a11y);
        let store_save: Rc<RefCell<OrderStoreState>> = Rc::clone(store);
        let break_save: bool = config.get_break_save();
        let save_delay: u32 = config.get_save_delay_frames();
        ctx.on_click(save_btn, move |_: &Event| {
            if break_save {
                return;
            }
            let target_id: String = signals.selected_id.get_untracked();
            let raw_qty: String = signals.draft_qty.get_untracked();
            let Ok(new_qty) = raw_qty.trim().parse::<u32>() else {
                let _: bool = signals
                    .status
                    .set_if_changed(ORDER_STATUS_INVALID.to_string());
                return;
            };
            if new_qty == 0 {
                let _: bool = signals
                    .status
                    .set_if_changed(ORDER_STATUS_INVALID.to_string());
                return;
            }
            if save_delay == 0 {
                {
                    let mut guard: RefMut<'_, OrderStoreState> = store_save.borrow_mut();
                    for rec in guard.records.iter_mut() {
                        if rec.get_id().as_str() == target_id.as_str() {
                            let _: &mut OrderRecord = rec.set_quantity(new_qty);
                        }
                    }
                    guard.save_count = guard.save_count.saturating_add(1);
                }
                let _: bool = signals
                    .status
                    .set_if_changed(ORDER_STATUS_SAVED.to_string());
                let _: bool = {
                    if let Some(mut updated_value) = (signals.revision).try_get_untracked() {
                        {
                            let item_val: &mut u64 = &mut updated_value;
                            *item_val = item_val.saturating_add(1);
                        }
                        (signals.revision).set(updated_value)
                    } else {
                        false
                    }
                };
            } else {
                store_save.borrow_mut().pending_save = Some(OrderPendingSave {
                    order_id: target_id,
                    quantity: new_qty,
                    remaining_frames: save_delay,
                });
                let _: bool = signals
                    .status
                    .set_if_changed(ORDER_STATUS_SAVING.to_string());
            }
        });
        let back_btn: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Number(180.0))
            Height::Size(Length::Number(36.0))
            Space::Padding(Edges::symmetric(6.0, 12.0))
            Paint::Background(Color::hex(0x52525B))
            Interact::Cursor(CursorIcon::Pointer)
        });
        let back_lbl: NodeId = ctx.text(
            ORDER_LABEL_BACK.to_string(),
            style! {
                Text::Size(Length::Number(14.0))
                Text::Color(COLOR_WHITE)
            },
        );
        ctx.append(back_btn, back_lbl);
        let mut back_a11y: A11yProps =
            A11yProps::new(A11yRole::Button, ORDER_LABEL_BACK.to_string());
        let _: &mut A11yProps = back_a11y.set_hint(Self::format_hint(
            ORDER_TEST_ID_EDITOR_BACK,
            ORDER_COMPONENT_BACK_BTN,
            Some(&active_id),
            false,
        ));
        ctx.set_a11y(back_btn, back_a11y);
        let store_back: Rc<RefCell<OrderStoreState>> = Rc::clone(store);
        ctx.on_click(back_btn, move |_: &Event| {
            store_back.borrow_mut().active_route = ORDER_ROUTE_LIST.to_string();
            let _: bool = signals.route.set_if_changed(ORDER_ROUTE_LIST.to_string());
        });
        let status_node: NodeId = ctx.text(
            signals.status.get_untracked(),
            style! {
                Text::Size(Length::Number(14.0))
                Text::Color(Color::hex(0x0F766E))
            },
        );
        let mut status_a11y: A11yProps =
            A11yProps::new(A11yRole::Text, ORDER_A11Y_STATUS.to_string());
        let _: &mut A11yProps = status_a11y.set_hint(Self::format_hint(
            ORDER_TEST_ID_EDITOR_STATUS,
            ORDER_COMPONENT_SAVE_BTN,
            Some(&active_id),
            false,
        ));
        ctx.set_a11y(status_node, status_a11y);
        let scene_h: SceneHandle = ctx.get_scene().clone();
        let status_sig: Signal<String> = signals.status;
        let (scope, _): (Scope, Effect) =
            Scope::run(|_: Scope| scene_h.bind_text(status_node, move || status_sig.get()));
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(status_node, scope);
            },
            (),
        );
        let mut out: Vec<NodeId> = vec![heading, qty_input, save_btn, back_btn, status_node];
        if config.get_occlude_save_button() {
            let blocker: NodeId = ctx.portal(style! {
                Layout::Position(Position::Absolute)
                Space::Inset(Inset::new(Some(96.0), None, None, Some(0.0)))
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(56.0))
                Layout::ZIndex(ZIndex::Layer(100))
                Paint::Background(Color::rgba(15, 23, 42, 180))
            });
            let blocker_lbl: NodeId = ctx.text(
                ORDER_LABEL_BLOCKER.to_string(),
                style! {
                    Text::Size(Length::Number(13.0))
                    Text::Color(COLOR_WHITE)
                },
            );
            ctx.append(blocker, blocker_lbl);
            let mut blk_a11y: A11yProps =
                A11yProps::new(A11yRole::Dialog, ORDER_A11Y_BLOCKER.to_string());
            let _: &mut A11yProps = blk_a11y.set_hint(Self::format_hint(
                ORDER_TEST_ID_MODAL_BLOCKER,
                ORDER_COMPONENT_BLOCKER,
                None,
                false,
            ));
            ctx.set_a11y(blocker, blk_a11y);
            out.push(blocker);
        }
        out
    }

    /// Returns the default `UiE2eTargetV1` matching `OrderWorkspaceFixture`.
    ///
    /// # Returns
    ///
    /// - `UiE2eTargetV1` - Target metadata (`800x640@1x`, headless).
    #[must_use]
    pub fn default_target() -> UiE2eTargetV1 {
        UiE2eTargetV1::new(
            ORDER_ENTRY_NAME.to_string(),
            ORDER_ADAPTER_HEADLESS.to_string(),
            ORDER_VIEWPORT_WIDTH,
            ORDER_VIEWPORT_HEIGHT,
            1.0,
        )
    }

    /// Returns the canonical `UiE2eFixtureMeta` seed/reset/cleanup contract.
    ///
    /// # Returns
    ///
    /// - `UiE2eFixtureMeta` - Fixture metadata.
    #[must_use]
    pub fn fixture_meta() -> UiE2eFixtureMeta {
        UiE2eFixtureMeta::new(
            ORDER_FIXTURE_NAME.to_string(),
            1,
            20_261_129,
            ORDER_FIXTURE_RESET.to_string(),
            ORDER_FIXTURE_CLEANUP.to_string(),
        )
    }

    /// Builds the canonical closed-loop Order List & Editor E2E flow with default timeouts (`2000ms`).
    ///
    /// # Returns
    ///
    /// - `UiE2eFlowV1` - End-to-end flow opening `demo-001`, setting quantity to `"7"`, saving, returning, and verifying `"Qty: 7"`.
    #[must_use]
    pub fn happy_path_flow() -> UiE2eFlowV1 {
        Self::happy_path_flow_with_load_timeout(2_000)
    }

    /// Builds the canonical Order List & Editor E2E flow with a configurable initial load wait timeout.
    ///
    /// # Arguments
    ///
    /// - `u64` - Timeout in milliseconds for waiting on `orders.row.demo-001` to become visible.
    ///
    /// # Returns
    ///
    /// - `UiE2eFlowV1` - Versioned `euv.ui-e2e.v1` flow carrying fixture isolation metadata.
    #[must_use]
    pub fn happy_path_flow_with_load_timeout(load_timeout_ms: u64) -> UiE2eFlowV1 {
        UiE2eFlowV1::new(
            ORDER_FLOW_ID_EDIT_QTY,
            1,
            Self::default_target(),
            vec![
                UiE2eStepV1::do_launch(ORDER_STEP_LAUNCH),
                UiE2eStepV1::wait_visible(
                    ORDER_STEP_WAIT_LIST,
                    UiE2eLocator::TestId(ORDER_TEST_ID_ROW_DEMO_001.to_string()),
                    load_timeout_ms,
                ),
                UiE2eStepV1::do_click(
                    ORDER_STEP_OPEN_ROW,
                    UiE2eLocator::TestId(ORDER_TEST_ID_ROW_DEMO_001_OPEN.to_string()),
                ),
                UiE2eStepV1::wait_visible(
                    ORDER_STEP_WAIT_EDITOR,
                    UiE2eLocator::TestId(ORDER_TEST_ID_EDITOR_QTY_INPUT.to_string()),
                    2_000,
                ),
                UiE2eStepV1::do_clear_input(
                    ORDER_STEP_CLEAR_QTY,
                    UiE2eLocator::TestId(ORDER_TEST_ID_EDITOR_QTY_INPUT.to_string()),
                ),
                UiE2eStepV1::do_type_text(
                    ORDER_STEP_TYPE_QTY,
                    UiE2eLocator::TestId(ORDER_TEST_ID_EDITOR_QTY_INPUT.to_string()),
                    ORDER_NEW_QTY_STR,
                ),
                UiE2eStepV1::do_click(
                    ORDER_STEP_SAVE,
                    UiE2eLocator::TestId(ORDER_TEST_ID_EDITOR_SAVE.to_string()),
                ),
                UiE2eStepV1::wait_text_equals(
                    ORDER_STEP_WAIT_SAVED,
                    UiE2eLocator::TestId(ORDER_TEST_ID_EDITOR_STATUS.to_string()),
                    ORDER_STATUS_SAVED,
                    2_000,
                ),
                UiE2eStepV1::assert_text_equals(
                    ORDER_STEP_ASSERT_SAVED,
                    UiE2eLocator::TestId(ORDER_TEST_ID_EDITOR_STATUS.to_string()),
                    ORDER_STATUS_SAVED,
                ),
                UiE2eStepV1::do_click(
                    ORDER_STEP_BACK,
                    UiE2eLocator::TestId(ORDER_TEST_ID_EDITOR_BACK.to_string()),
                ),
                UiE2eStepV1::wait_visible(
                    ORDER_STEP_WAIT_ROW_BACK,
                    UiE2eLocator::TestId(ORDER_TEST_ID_ROW_DEMO_001_QTY.to_string()),
                    2_000,
                ),
                UiE2eStepV1::assert_text_equals(
                    ORDER_STEP_ASSERT_ROW_QTY,
                    UiE2eLocator::TestId(ORDER_TEST_ID_ROW_DEMO_001_QTY.to_string()),
                    ORDER_EXPECTED_ROW_QTY_STR,
                ),
            ],
        )
        .with_fixture(Self::fixture_meta())
    }
}
