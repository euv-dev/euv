use super::*;

/// Mounts a lightweight leaf text node for child slots in UI stress harnesses.
///
/// # Returns
///
/// - `NodeId` - Mounted leaf text node identifier.
#[must_use]
fn ui_stress_leaf() -> NodeId {
    view! {
        text {
            "x"
        }
    }
}

/// Runs a headless 1280x720 software-rendered stress loop for a mounted UI component group.
///
/// # Arguments
///
/// - `&str` - Canonical stress-matrix scenario name.
/// - `usize` - Total widgets mounted in this group.
/// - `usize` - Number of measured steady-state frames.
/// - `MountFn` - Mount closure constructing the component group and returning a reactive update closure.
///
/// # Returns
///
/// - `StressMatrixEntry` - Tail latency (`p50..p99.9`), allocation stats, and verification detail.
#[must_use]
fn run_ui_group_stress<MountFn, StepFn>(
    name: &str,
    widget_count: usize,
    iterations: usize,
    mount_fn: MountFn,
) -> StressMatrixEntry
where
    MountFn: FnOnce(ThemeTokens) -> (NodeId, StepFn),
    StepFn: FnMut(usize, &mut App),
{
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1280, 720).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let Ok(mut app) = App::new(config_spec) else {
        return StressMatrixEntry::new(
            name.to_string(),
            LatencyDistribution::default(),
            STRESS_INIT_FAILED.to_string(),
        );
    };
    app.set_partial_layout_damage(true);
    app.set_telemetry_enabled(true);
    let mut step_fn_slot: Option<StepFn> = None;
    let _: NodeId = app.mount(|| {
        let (root_node, step_fn): (NodeId, StepFn) = mount_fn(tokens);
        step_fn_slot = Some(step_fn);
        root_node
    });
    let wid: WindowId = app.get_window_state().get_id();
    for _ in 0..STRESS_UI_WARMUP_FRAMES {
        app.dispatch_window_event(WindowEvent::RedrawRequested(wid));
        let _: Result<FrameStats, PlatformError> = app.step_frame();
    }
    let mut accum: FrameMeasureAccum = FrameMeasureAccum::with_capacity(count);
    let layout_before: LayoutTelemetry = app.last_frame_telemetry().get_layout_telemetry();
    let mut non_empty_frames: usize = 0;
    for step in 0..count {
        if let Some(step_fn) = step_fn_slot.as_mut() {
            step_fn(step, &mut app);
        }
        app.dispatch_window_event(WindowEvent::RedrawRequested(wid));
        let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
        let frame_start: Instant = Instant::now();
        let step_res: Result<FrameStats, PlatformError> = app.step_frame();
        let elapsed_us: f64 = frame_start.elapsed().as_secs_f64() * 1_000_000.0;
        let alloc_delta: AllocationSnapshot = alloc_guard.elapsed_snapshot();
        drop(alloc_guard);
        accum.record_frame(elapsed_us, alloc_delta);
        accum.record_frame_telemetry(&app.last_frame_telemetry());
        if let Ok(stats) = step_res
            && stats.get_draw_batches() > 0
        {
            non_empty_frames += 1;
        }
    }
    accum.set_layout_delta(
        layout_before,
        app.last_frame_telemetry().get_layout_telemetry(),
    );
    let latency: LatencyDistribution = accum.finish();
    StressMatrixEntry::new(
        name.to_string(),
        latency,
        format!("widgets={widget_count} rendered={non_empty_frames}/{count}"),
    )
}

/// Stresses all 57 Group 1 core primitive, card, display, surface, layout, layout_kit, fullscreen, error boundary, and 2 router widgets (`59` total).
///
/// # Arguments
///
/// - `usize` - Number of measured steady-state frames.
///
/// # Returns
///
/// - `StressMatrixEntry` - Tail latency and allocation telemetry for Group 1 widgets.
#[must_use]
pub(crate) fn stress_ui_core_primitives_240hz(iterations: usize) -> StressMatrixEntry {
    run_ui_group_stress(
        STRESS_UI_CORE_PRIMITIVES_NAME,
        59,
        iterations,
        |tokens: ThemeTokens| {
            let toggle_sig: Signal<bool> = Signal::new(false);
            let scroll_sig: Signal<f32> = Signal::new(0.0);
            let split_sig: Signal<f32> = Signal::new(0.5);
            let resize_sig: Signal<f32> = Signal::new(0.5);
            let anchor_sig: Signal<String> = Signal::new(String::new());
            let router: EuvRouter = EuvRouter::new("/");
            let root: NodeId = Context::current().view(style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Number(1280.0))
                Height::Size(Length::Number(720.0))
                Layout::Overflow(Overflow::Scroll)
                Space::Gap(Length::Number(SPACE_XS))
                Paint::Background(tokens.get_palette().get_background())
            });
            let children: Vec<NodeId> = vec![
                EuvButton::new("Ok".to_string(), tokens).render(),
                EuvCard::new("Card".to_string(), tokens).render(),
                EuvHeader::new(
                    STRESS_UI_SAMPLE_TITLE.to_string(),
                    "Sub".to_string(),
                    tokens,
                )
                .render(),
                EuvStatCard::new(
                    "KPI".to_string(),
                    "42".to_string(),
                    "+5%".to_string(),
                    tokens,
                )
                .render(),
                EuvAlert::new(
                    STRESS_UI_SAMPLE_TITLE.to_string(),
                    "Desc".to_string(),
                    EuvTone::Primary,
                    tokens,
                )
                .render(),
                EuvBadge::new("New".to_string(), EuvTone::Primary, tokens).render(),
                EuvProgress::new(0.5, tokens).render(),
                EuvTable::new(
                    vec!["Col".to_string()],
                    vec![vec!["Val".to_string()]],
                    tokens,
                )
                .render(),
                EuvVirtualList::new(100, 32.0, scroll_sig, tokens)
                    .mount_with(|_: usize| ui_stress_leaf()),
                EuvAvatar::new("AB".to_string(), 32.0, tokens).render(),
                EuvEmpty::new("Empty".to_string(), "None".to_string(), tokens).render(),
                EuvIcon::new("*".to_string(), 16.0).render(),
                EuvKbd::new("Cmd+K".to_string(), tokens).render(),
                EuvList::new(vec!["A".to_string()], tokens).render(),
                EuvSkeleton::new(tokens).render(),
                EuvSpinner::new(24.0, tokens).render(),
                EuvTag::new("Tag".to_string(), EuvTone::Neutral, tokens).render(),
                EuvTimeline::new(Vec::new(), tokens).render(),
                EuvTree::new(Vec::new(), tokens).render(),
                EuvTypography::new(
                    STRESS_UI_SAMPLE_HELLO.to_string(),
                    EuvTypographyVariant::Body,
                    tokens,
                )
                .render(),
                EuvButtonGroup::new(vec![ui_stress_leaf()], tokens).render(),
                EuvFooter::new("Footer".to_string(), tokens).render(),
                EuvGrid::new().render(),
                EuvNavbar::new("Brand".to_string(), tokens).render(),
                EuvPageContainer::new(tokens).render(),
                EuvPanel::new("Panel".to_string(), tokens).render(),
                EuvScrollArea::new(tokens).render(),
                EuvSpace::row(8.0).render(),
                EuvSplitter::new(50.0, ui_stress_leaf(), ui_stress_leaf(), tokens).render(),
                EuvToggle::new(toggle_sig, "Toggle".to_string(), tokens).render(),
                EuvActionRow::new().render(),
                EuvAppShell::new(
                    "App".to_string(),
                    ui_stress_leaf(),
                    ui_stress_leaf(),
                    tokens,
                )
                .render(),
                EuvDivider::horizontal(tokens).render(),
                EuvPage::new("Page".to_string(), "Sub".to_string(), tokens).render(),
                EuvStatGrid::new().render(),
                EuvActionBar::new(tokens).render(),
                EuvAffix::new(ui_stress_leaf(), tokens).render(),
                EuvAnchorNav::new(Vec::new(), anchor_sig, tokens).render(),
                EuvBackToTop::new(scroll_sig, tokens).render(),
                EuvToolbar::new(tokens).render(),
                EuvWatermark::new("Draft".to_string(), tokens).render(),
                EuvMasonry::new(tokens).render(),
                EuvResponsiveGrid::new(tokens).render(),
                EuvSplitPane::new(split_sig, ui_stress_leaf(), ui_stress_leaf(), tokens).render(),
                EuvStack::vertical(tokens).render(),
                EuvGameViewportFrame::new(ui_stress_leaf(), tokens).render(),
                EuvPageScaffold::new("Scaffold".to_string(), tokens).render(),
                EuvSection::new("Section".to_string(), tokens).render(),
                EuvSettingRow::new("Setting".to_string(), ui_stress_leaf(), tokens).render(),
                EuvFullscreenButton::enter(tokens).render(),
                EuvErrorBoundary::new("eb".to_string(), tokens)
                    .content(ui_stress_leaf)
                    .render(),
                EuvAspectRatio::new(16.0 / 9.0, ui_stress_leaf(), tokens).render(),
                EuvDirection::new(EuvTextDirection::Ltr, ui_stress_leaf(), tokens).render(),
                EuvItem::new("Item".to_string(), tokens).render(),
                EuvMarker::new(
                    "M1".to_string(),
                    "Marker".to_string(),
                    EuvTone::Primary,
                    tokens,
                )
                .render(),
                EuvResizable::new(ui_stress_leaf(), ui_stress_leaf(), resize_sig, tokens).render(),
                EuvSeparator::new("OR".to_string(), tokens).render(),
                router.outlet(|_: &EuvRouteMatch| ui_stress_leaf()).render(),
                EuvLink::init_props()
                    .to("/".to_string())
                    .label(STRESS_UI_SAMPLE_HOME.to_string())
                    .router(router.clone())
                    .tokens(tokens)
                    .render(),
            ];
            let mut ctx: Context = Context::current();
            for child in children.into_iter() {
                ctx.append(root, child);
            }
            (root, move |step: usize, _: &mut App| {
                let _: bool = toggle_sig.set(step.is_multiple_of(2));
                let _: bool = scroll_sig.set(((step % 30) as f32) * 12.0);
                let _: bool = split_sig.set(0.4 + ((step % 5) as f32) * 0.05);
            })
        },
    )
}

/// Stresses all 35 Group 2 form, input, picker, selector, and shadcn form control widgets.
///
/// # Arguments
///
/// - `usize` - Number of measured steady-state frames.
///
/// # Returns
///
/// - `StressMatrixEntry` - Tail latency and allocation telemetry for Group 2 widgets.
#[must_use]
pub(crate) fn stress_ui_forms_inputs_240hz(iterations: usize) -> StressMatrixEntry {
    run_ui_group_stress(
        STRESS_UI_FORMS_INPUTS_NAME,
        35,
        iterations,
        |tokens: ThemeTokens| {
            let check_sig: Signal<bool> = Signal::new(false);
            let switch_sig: Signal<bool> = Signal::new(false);
            let seg_sig: Signal<usize> = Signal::new(0);
            let slider_sig: Signal<f32> = Signal::new(50.0);
            let num_sig: Signal<i64> = Signal::new(0);
            let rating_sig: Signal<usize> = Signal::new(3);
            let text_sig: Signal<String> = Signal::new(String::new());
            let root: NodeId = Context::current().view(style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Number(1280.0))
                Height::Size(Length::Number(720.0))
                Layout::Overflow(Overflow::Scroll)
                Space::Gap(Length::Number(SPACE_XS))
                Paint::Background(tokens.get_palette().get_background())
            });
            let children: Vec<NodeId> = vec![
                EuvCheckbox::new(check_sig, "Accept".to_string(), tokens).render(),
                EuvField::new("Name".to_string(), ui_stress_leaf(), tokens).render(),
                EuvInput::new(text_sig, "Placeholder".to_string(), tokens).render(),
                EuvSegmented::new(vec!["A".to_string(), "B".to_string()], seg_sig, tokens).render(),
                EuvSwitch::new(switch_sig, "Enable".to_string(), tokens).render(),
                EuvColorPicker::new(Signal::new(Color::default()), tokens).render(),
                EuvForm::new(tokens).render(),
                EuvLabel::new("Field".to_string(), false, tokens).render(),
                EuvNumberInput::new(num_sig, tokens).render(),
                EuvRadioGroup::new(
                    vec!["A".to_string(), "B".to_string()],
                    Signal::new(0),
                    tokens,
                )
                .render(),
                EuvRating::new(rating_sig, 5, tokens).render(),
                EuvSelect::new(
                    vec!["A".to_string()],
                    Signal::new(0),
                    Signal::new(false),
                    tokens,
                )
                .render(),
                EuvSlider::new(slider_sig, 0.0, 100.0, tokens).render(),
                EuvTagInput::new(Signal::new(vec![STRESS_UI_SAMPLE_RUST.to_string()]), tokens)
                    .render(),
                EuvTextarea::new(Signal::new(String::new()), "Notes".to_string(), tokens).render(),
                EuvTimePicker::new(Signal::new((9_u8, 30_u8)), tokens).render(),
                EuvAutocomplete::new(
                    Signal::new(String::new()),
                    vec!["Alpha".to_string()],
                    tokens,
                )
                .render(),
                EuvMentionInput::new(Signal::new(String::new()), Vec::new(), tokens).render(),
                EuvSearchBar::new(Signal::new(String::new()), tokens).render(),
                EuvDateRangePicker::new(
                    Signal::new(EuvDateRange::default()),
                    Signal::new(false),
                    tokens,
                )
                .render(),
                EuvFileUpload::new(Signal::new(Vec::new()), tokens).render(),
                EuvRangeSlider::new(Signal::new((20.0_f32, 80.0_f32)), 0.0, 100.0, tokens).render(),
                EuvCascader::new(
                    Vec::new(),
                    Signal::new(Vec::new()),
                    Signal::new(false),
                    tokens,
                )
                .render(),
                EuvMultiSelect::new(
                    vec!["A".to_string()],
                    Signal::new(Vec::new()),
                    Signal::new(false),
                    tokens,
                )
                .render(),
                EuvRichSelect::new(
                    Vec::new(),
                    Signal::new(String::new()),
                    Signal::new(false),
                    tokens,
                )
                .render(),
                EuvTransfer::new(Vec::new(), Signal::new(Vec::new()), tokens).render(),
                EuvFormField::new("Email".to_string(), tokens).render(),
                EuvCalendar::new(
                    STRESS_UI_SAMPLE_MONTH.to_string(),
                    31,
                    Signal::new(1_u32),
                    tokens,
                )
                .render(),
                EuvCombobox::new(
                    vec!["A".to_string()],
                    Signal::new(0),
                    Signal::new(false),
                    tokens,
                )
                .render(),
                EuvDatePicker::new(
                    STRESS_UI_SAMPLE_MONTH.to_string(),
                    Signal::new(1_u32),
                    Signal::new(false),
                    tokens,
                )
                .render(),
                EuvInputGroup::new(Signal::new(String::new()), tokens).render(),
                EuvInputOtp::new(Signal::new(String::new()), 6, tokens).render(),
                EuvNativeSelect::new(vec!["A".to_string()], Signal::new(0), tokens).render(),
                EuvQuestionnaire::new(
                    "Pick one".to_string(),
                    vec!["A".to_string()],
                    Signal::new(None),
                    tokens,
                )
                .render(),
                EuvToggleGroup::new(
                    vec!["A".to_string(), "B".to_string()],
                    Signal::new(0),
                    tokens,
                )
                .render(),
            ];
            let mut ctx: Context = Context::current();
            for child in children.into_iter() {
                ctx.append(root, child);
            }
            (root, move |step: usize, _: &mut App| {
                let _: bool = check_sig.set(step.is_multiple_of(2));
                let _: bool = switch_sig.set(step.is_multiple_of(3));
                let _: bool = seg_sig.set(step % 2);
                let _: bool = slider_sig.set((step % 100) as f32);
                let _: bool = num_sig.set(step as i64);
                let _: bool = rating_sig.set((step % 5) + 1);
            })
        },
    )
}

/// Stresses all 32 Group 3 navigation, doc-kit, overlay, and shadcn overlay/feedback widgets.
///
/// # Arguments
///
/// - `usize` - Number of measured steady-state frames.
///
/// # Returns
///
/// - `StressMatrixEntry` - Tail latency and allocation telemetry for Group 3 widgets.
#[must_use]
pub(crate) fn stress_ui_navigation_overlays_240hz(iterations: usize) -> StressMatrixEntry {
    run_ui_group_stress(
        STRESS_UI_NAV_OVERLAYS_NAME,
        32,
        iterations,
        |tokens: ThemeTokens| {
            let tab_sig: Signal<usize> = Signal::new(0);
            let page_sig: Signal<usize> = Signal::new(1);
            let step_sig: Signal<usize> = Signal::new(0);
            let modal_sig: Signal<bool> = Signal::new(false);
            let drawer_sig: Signal<bool> = Signal::new(false);
            let popover_sig: Signal<bool> = Signal::new(false);
            let collapse_sig: Signal<bool> = Signal::new(false);
            let root: NodeId = Context::current().view(style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Number(1280.0))
                Height::Size(Length::Number(720.0))
                Layout::Overflow(Overflow::Scroll)
                Space::Gap(Length::Number(SPACE_XS))
                Paint::Background(tokens.get_palette().get_background())
            });
            let children: Vec<NodeId> = vec![
                EuvBottomNav::new(Vec::new(), Signal::new("/".to_string()), tokens).render(),
                EuvSidebarNav::new(Vec::new(), Signal::new("/".to_string()), tokens).render(),
                EuvTabs::new(
                    vec!["Tab 1".to_string(), "Tab 2".to_string()],
                    tab_sig,
                    tokens,
                )
                .render(),
                EuvAccordion::new(Vec::new(), Signal::new(None), tokens).render(),
                EuvBreadcrumb::new(
                    vec![
                        STRESS_UI_SAMPLE_HOME.to_string(),
                        STRESS_UI_SAMPLE_DOCS.to_string(),
                    ],
                    tokens,
                )
                .render(),
                EuvPagination::new(page_sig, 5, tokens).render(),
                EuvSteps::new(
                    vec!["Step 1".to_string(), "Step 2".to_string()],
                    step_sig,
                    tokens,
                )
                .render(),
                EuvToc::new(vec!["Intro".to_string()], Signal::new(0), tokens).render(),
                EuvDocMetaBar::new("Guide".to_string(), 3, 600, tokens).render(),
                EuvDocPager::new(None, None, Signal::new("/".to_string()), tokens).render(),
                EuvDocSectionNav::new(Vec::new(), Signal::new("/".to_string()), tokens).render(),
                EuvDocToc::new(Vec::new(), Signal::new(String::new()), tokens).render(),
                EuvModal::new(modal_sig, "Modal".to_string(), ui_stress_leaf(), tokens).render(),
                EuvToast::new(
                    Signal::new(false),
                    "Saved".to_string(),
                    EuvTone::Success,
                    tokens,
                )
                .render(),
                EuvDrawer::new(drawer_sig, "Drawer".to_string(), ui_stress_leaf(), tokens).render(),
                EuvDropdown::new("Menu".to_string(), vec!["Item".to_string()], tokens).render(),
                EuvExternalLink::new(
                    STRESS_UI_SAMPLE_DOCS.to_string(),
                    STRESS_UI_SAMPLE_URL.to_string(),
                    tokens,
                )
                .render(),
                EuvLoading::new(Signal::new(false), "Loading".to_string(), tokens).render(),
                EuvNotification::new(
                    Signal::new(false),
                    "Notice".to_string(),
                    STRESS_UI_SAMPLE_BODY.to_string(),
                    tokens,
                )
                .render(),
                EuvPopover::new(popover_sig, ui_stress_leaf(), ui_stress_leaf(), tokens).render(),
                EuvSheet::new(
                    Signal::new(false),
                    "Sheet".to_string(),
                    ui_stress_leaf(),
                    tokens,
                )
                .render(),
                EuvTooltip::new("Tip".to_string(), ui_stress_leaf(), tokens).render(),
                EuvWebViewSheet::new(
                    Signal::new(false),
                    Signal::new(STRESS_UI_SAMPLE_URL.to_string()),
                    "Web".to_string(),
                    tokens,
                )
                .render(),
                EuvAlertDialog::new(
                    Signal::new(false),
                    "Confirm".to_string(),
                    Signal::new(false),
                    tokens,
                )
                .render(),
                EuvCarousel::new(vec!["Slide 1".to_string()], Signal::new(0), tokens).render(),
                EuvCollapsible::new(collapse_sig, "More".to_string(), ui_stress_leaf(), tokens)
                    .render(),
                EuvCommand::new(vec!["Run".to_string()], Signal::new(None), tokens).render(),
                EuvContextMenu::new("Right-click".to_string(), vec!["Copy".to_string()], tokens)
                    .render(),
                EuvHoverCard::new("Hover".to_string(), "Card".to_string(), tokens).render(),
                EuvMenubar::new(vec!["File".to_string()], Signal::new(None), tokens).render(),
                EuvNavigationMenu::new(
                    vec![(STRESS_UI_SAMPLE_HOME.to_string(), "/".to_string())],
                    Signal::new(None),
                    tokens,
                )
                .render(),
                EuvSonner::new(Signal::new(Vec::new()), tokens).render(),
            ];
            let mut ctx: Context = Context::current();
            for child in children.into_iter() {
                ctx.append(root, child);
            }
            (root, move |step: usize, _: &mut App| {
                let _: bool = tab_sig.set(step % 2);
                let _: bool = page_sig.set((step % 5) + 1);
                let _: bool = step_sig.set(step % 2);
                let _: bool = modal_sig.set(step.is_multiple_of(8));
                let _: bool = drawer_sig.set(step % 8 == 4);
                let _: bool = popover_sig.set(step % 4 == 2);
                let _: bool = collapse_sig.set(step % 2 == 1);
            })
        },
    )
}

/// Stresses all 36 Group 4 data-kit, AI dev, file explorer, markdown, HTML preview, and streaming markdown widgets.
///
/// # Arguments
///
/// - `usize` - Number of measured steady-state frames.
///
/// # Returns
///
/// - `StressMatrixEntry` - Tail latency and allocation telemetry for Group 4 widgets.
#[must_use]
pub(crate) fn stress_ui_data_ai_dev_240hz(iterations: usize) -> StressMatrixEntry {
    run_ui_group_stress(
        STRESS_UI_DATA_AI_DEV_NAME,
        36,
        iterations,
        |tokens: ThemeTokens| {
            let chat_body_sig: Signal<String> = Signal::new("Initial answer".to_string());
            let stream_md_sig: Signal<String> = Signal::new("# Live Stream\n\nReady.".to_string());
            let details_sig: Signal<bool> = Signal::new(false);
            let root: NodeId = Context::current().view(style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Number(1280.0))
                Height::Size(Length::Number(720.0))
                Layout::Overflow(Overflow::Scroll)
                Space::Gap(Length::Number(SPACE_XS))
                Paint::Background(tokens.get_palette().get_background())
            });
            let children: Vec<NodeId> = vec![
                EuvKanbanBoard::new(Signal::new(Vec::new()), tokens).render(),
                EuvDataGrid::new(Vec::new(), Vec::new(), tokens).render(),
                EuvDescriptions::new(Vec::new(), tokens).render(),
                EuvEmptyState::new("No data".to_string(), tokens).render(),
                EuvNotificationCenter::new(Signal::new(Vec::new()), tokens).render(),
                EuvResult::new(EuvResultStatus::Success, "Done".to_string(), tokens).render(),
                EuvTour::new(Signal::new(false), Signal::new(0), Vec::new(), tokens).render(),
                EuvPropertyInspector::new(Vec::new(), tokens).render(),
                EuvChatComposer::new(Signal::new(String::new()), Signal::new(false), tokens)
                    .render(),
                EuvChatMessage::new(
                    ChatRole::Assistant,
                    chat_body_sig,
                    Signal::new(false),
                    tokens,
                )
                .render(),
                EuvChatThread::new(Signal::new(Vec::new()), tokens).render(),
                EuvDiffViewer::new("a\n".to_string(), "b\n".to_string(), tokens).render(),
                EuvJsonTree::new("{\"k\":1,\"nested\":{\"v\":[1,2,3]}}".to_string(), tokens)
                    .render(),
                EuvLogViewer::new(Signal::new(Vec::new()), tokens).render(),
                EuvRichTextToolbar::new(Signal::new(Vec::new()), tokens).render(),
                EuvAttachment::new(
                    "doc.pdf".to_string(),
                    "12 KB".to_string(),
                    Signal::new(true),
                    tokens,
                )
                .render(),
                EuvBubble::new("AI".to_string(), STRESS_UI_SAMPLE_HELLO.to_string(), tokens)
                    .render(),
                EuvDataTable::new(
                    vec!["Col".to_string()],
                    vec![vec!["Val".to_string()]],
                    tokens,
                )
                .render(),
                EuvTrace::new("Trace".to_string(), Vec::new(), tokens).render(),
                EuvFileExplorer::new(Vec::new(), tokens).render(),
                EuvCodeBlock::new("<p>preview</p>".to_string(), tokens)
                    .language("html")
                    .render(),
                EuvMarkdown::new("# Hello\n\nParagraph.".to_string(), tokens).render(),
                EuvMarkdownDefList::new(Vec::new(), tokens).render(),
                EuvMarkdownDetails::new(
                    "Details".to_string(),
                    vec![STRESS_UI_SAMPLE_BODY.to_string()],
                    details_sig,
                    tokens,
                )
                .render(),
                EuvMarkdownDivider::new(tokens).render(),
                EuvMarkdownFootnotes::new(Vec::new(), tokens).render(),
                EuvMarkdownHeading::new(1, "Heading".to_string(), tokens).render(),
                EuvMarkdownImage::new("Alt".to_string(), String::new(), tokens).render(),
                EuvMarkdownInlineCode::new("x = 1".to_string(), tokens).render(),
                EuvMarkdownList::new(false, Vec::new(), tokens).render(),
                EuvMarkdownMath::new("x^2".to_string(), tokens).render(),
                EuvMarkdownParagraph::new(Vec::new(), tokens).render(),
                EuvMarkdownQuote::new(EuvMarkdownAlertKind::Note, vec!["Note".to_string()], tokens)
                    .render(),
                EuvMarkdownTable::new(
                    vec!["H".to_string()],
                    Vec::new(),
                    vec![vec!["C".to_string()]],
                    tokens,
                )
                .render(),
                EuvMathCanvas::new("a^2 + b^2 = c^2".to_string(), tokens).render(),
                EuvStreamingMarkdown::new(stream_md_sig, Signal::new(false), tokens).render(),
            ];
            let mut ctx: Context = Context::current();
            for child in children.into_iter() {
                ctx.append(root, child);
            }
            (root, move |step: usize, _: &mut App| {
                let _: bool = details_sig.set(step.is_multiple_of(2));
                if step.is_multiple_of(4) {
                    let _: bool = chat_body_sig.set(format!("Streaming reply tick {step}"));
                    let _: bool =
                        stream_md_sig.set(format!("# Live Stream\n\nToken batch {step}."));
                }
            })
        },
    )
}

/// Stresses all 16 Group 5 chart, mermaid, media, 3D viewport, scene studio, and AI dynamic/OpenUI/VM widgets.
///
/// # Arguments
///
/// - `usize` - Number of measured steady-state frames.
///
/// # Returns
///
/// - `StressMatrixEntry` - Tail latency and allocation telemetry for Group 5 widgets.
#[must_use]
pub(crate) fn stress_ui_visual_media_dynamic_240hz(iterations: usize) -> StressMatrixEntry {
    run_ui_group_stress(
        STRESS_UI_VISUAL_MEDIA_DYN_NAME,
        16,
        iterations,
        |tokens: ThemeTokens| {
            let dyn_stream_sig: Signal<String> = Signal::new(String::new());
            let root: NodeId = Context::current().view(style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Number(1280.0))
                Height::Size(Length::Number(720.0))
                Layout::Overflow(Overflow::Scroll)
                Space::Gap(Length::Number(SPACE_XS))
                Paint::Background(tokens.get_palette().get_background())
            });
            let children: Vec<NodeId> = vec![
                EuvEChart::new(EuvChartOption::default(), tokens).render(),
                EuvChart::new("Sales".to_string(), EuvChartKind::Bar, Vec::new(), tokens).render(),
                EuvMermaid::new("graph TD; A-->B".to_string(), tokens).render(),
                EuvAudioPlayer::new(Signal::new(AudioTrack::default()), tokens).render(),
                EuvGifPlayer::new(Signal::new(GifAnimation::default()), tokens).render(),
                EuvHtmlView::new(HtmlDocument::default(), tokens).render(),
                EuvImage::new(ImageAsset::default(), tokens).render(),
                EuvLivePhoto::new(Signal::new(LivePhotoAsset::default()), tokens).render(),
                EuvPdfViewer::new(Signal::new(PdfDocument::default()), tokens).render(),
                EuvSvgView::new(SvgDocument::default(), "SVG".to_string(), tokens).render(),
                EuvVideoPlayer::new(Signal::new(VideoTrack::default()), tokens).render(),
                EuvViewport3D::new(tokens).render(),
                EuvFluidViewport::new(tokens).render(),
                EuvRaytraceViewport::new(tokens).render(),
                EuvSceneStudio::new("Studio".to_string(), ui_stress_leaf(), tokens).render(),
                EuvAiDynamicUi::from_spec(AiDynamicSpec::default(), tokens).render(),
                EuvAiDynamicUi::from_stream_signal(dyn_stream_sig, tokens).render(),
                EuvPermissionPrompt::new(
                    SystemPermission::Camera,
                    STRESS_UI_SAMPLE_BODY.to_string(),
                    tokens,
                )
                .render(),
                EuvDevInspectorHud::new(EuvInspectorSnapshot::default(), tokens).render(),
            ];
            let mut ctx: Context = Context::current();
            for child in children.into_iter() {
                ctx.append(root, child);
            }
            (root, move |step: usize, _: &mut App| {
                if step.is_multiple_of(6) {
                    let _: bool = dyn_stream_sig.set(format!("tick={step}"));
                }
            })
        },
    )
}

/// Builds a realistic 2,500-line Rust source payload for `EuvCodeBlock` virtual-scroll and fullscreen toggle stress tests.
///
/// # Returns
///
/// - `String` - Multi-thousand-line syntax-highlightable Rust source code.
#[must_use]
fn build_large_codeblock_source() -> String {
    let mut out: String = String::with_capacity(STRESS_CODEBLOCK_LINE_COUNT * 48);
    for idx in 0..STRESS_CODEBLOCK_LINE_COUNT {
        let _: fmt::Result = writeln!(
            out,
            "pub fn render_tile_{idx:04}(frame: u64, alpha: f32) -> f32 {{ (frame as f32) * alpha + {idx}.0 }}"
        );
    }
    out
}

/// Locates the first scrollable code-block viewport node and the fullscreen trigger button inside `tree`.
///
/// # Arguments
///
/// - `&SceneTree` - Mounted scene tree containing an `EuvCodeBlock`.
///
/// # Returns
///
/// - `(Option<(NodeId, EventHandler)>, Option<Point>)` - `(scroll_viewport_node_and_handler, fullscreen_button_center)`.
#[must_use]
fn find_codeblock_scroll_and_fullscreen_nodes(
    tree: &SceneTree,
) -> (Option<(NodeId, EventHandler)>, Option<Point>) {
    let scroll_probe: EventKind = EventKind::Scroll(Point::default());
    let mut scroll_pair: Option<(NodeId, EventHandler)> = None;
    let mut fullscreen_btn: Option<Point> = None;
    for (idx, node) in tree.get_nodes().iter().enumerate() {
        if !node.get_alive() {
            continue;
        }
        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
        if scroll_pair.is_none()
            && let Some(handler) = node.get_handlers().handler_for(&scroll_probe)
        {
            scroll_pair = Some((nid, handler));
        }
        if fullscreen_btn.is_none()
            && node.a11y_props_ref().is_some_and(|props: &A11yProps| {
                let lbl: &str = props.get_label().as_str();
                lbl.contains("Fullscreen") || lbl.contains("fullscreen")
            })
            && let Some(rect) = tree.node_screen_bounds(nid)
        {
            fullscreen_btn = Some(Point::new(
                rect.get_x() + rect.get_width() * 0.5,
                rect.get_y() + rect.get_height() * 0.5,
            ));
        }
    }
    (scroll_pair, fullscreen_btn)
}

/// Stresses 2,500-line virtualized `EuvCodeBlock` smooth scrolling and warm fullscreen modal toggling at full Eva Bold visual quality.
///
/// # Arguments
///
/// - `usize` - Number of measured scroll + fullscreen toggle frames.
///
/// # Returns
///
/// - `StressMatrixEntry` - Tail latency and allocation telemetry for `EuvCodeBlock` scrolling and fullscreen toggling.
#[must_use]
pub(crate) fn stress_ui_codeblock_scroll_fullscreen_240hz(iterations: usize) -> StressMatrixEntry {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let source: String = build_large_codeblock_source();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1280, 720).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let Ok(mut app) = App::new(config_spec) else {
        return StressMatrixEntry::new(
            STRESS_UI_CODEBLOCK_SCROLL_FS_NAME.to_string(),
            LatencyDistribution::default(),
            STRESS_INIT_FAILED.to_string(),
        );
    };
    app.set_partial_layout_damage(true);
    app.set_telemetry_enabled(true);
    let _: NodeId = app.mount(|| {
        let root: NodeId = Context::current().view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(1280.0))
            Height::Size(Length::Number(720.0))
            Space::Padding(Edges::all(SPACE_MD))
            Paint::Background(tokens.get_palette().get_background())
        });
        let block: NodeId = EuvCodeBlock::new(source, tokens)
            .language(STRESS_UI_SAMPLE_RUST)
            .size_mode(EuvCodeBlockSizeMode::Fixed)
            .max_height(420.0)
            .show_line_numbers(true)
            .render();
        let mut ctx: Context = Context::current();
        ctx.append(root, block);
        root
    });
    let wid: WindowId = app.get_window_state().get_id();
    for _ in 0..STRESS_UI_WARMUP_FRAMES {
        app.dispatch_window_event(WindowEvent::RedrawRequested(wid));
        let _: Result<FrameStats, PlatformError> = app.step_frame();
    }
    let (scroll_pair_opt, fs_btn_opt): (Option<(NodeId, EventHandler)>, Option<Point>) = app
        .get_scene()
        .with_read(find_codeblock_scroll_and_fullscreen_nodes, (None, None));
    if let Some(btn_pt) = fs_btn_opt {
        let ptr: PointerEvent = PointerEvent::mouse(btn_pt.get_x(), btn_pt.get_y());
        app.dispatch_window_event(WindowEvent::PointerMove(wid, ptr));
        app.dispatch_window_event(WindowEvent::PointerDown(wid, ptr));
        app.dispatch_window_event(WindowEvent::PointerUp(wid, ptr));
        app.dispatch_window_event(WindowEvent::RedrawRequested(wid));
        let _: Result<FrameStats, PlatformError> = app.step_frame();
        app.dispatch_window_event(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
        ));
        app.dispatch_window_event(WindowEvent::RedrawRequested(wid));
        let _: Result<FrameStats, PlatformError> = app.step_frame();
    }
    let mut accum: FrameMeasureAccum = FrameMeasureAccum::with_capacity(count);
    let layout_before: LayoutTelemetry = app.last_frame_telemetry().get_layout_telemetry();
    let mut fs_toggles: usize = 0;
    let mut is_fs_open: bool = false;
    let mut scroll_step: usize = 0;
    for step in 0..count {
        if step % 16 == 8
            && let Some(btn_pt) = fs_btn_opt
        {
            let ptr: PointerEvent = PointerEvent::mouse(btn_pt.get_x(), btn_pt.get_y());
            app.dispatch_window_event(WindowEvent::PointerMove(wid, ptr));
            app.dispatch_window_event(WindowEvent::PointerDown(wid, ptr));
            app.dispatch_window_event(WindowEvent::PointerUp(wid, ptr));
            fs_toggles += 1;
            is_fs_open = true;
        } else if step % 16 == 12 {
            app.dispatch_window_event(WindowEvent::KeyDown(
                wid,
                KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
            ));
            fs_toggles += 1;
            is_fs_open = false;
        } else if !is_fs_open && let Some((sc_id, scroll_handler)) = scroll_pair_opt.as_ref() {
            scroll_step += 1;
            let target_y: f32 = (scroll_step as f32) * 28.0;
            app.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.set_scroll_offset(*sc_id, Point::new(0.0, target_y));
                },
                (),
            );
            let scroll_ev: Event = Event::new(*sc_id, EventKind::Scroll(Point::new(0.0, target_y)));
            if let Ok(mut guard) = scroll_handler.try_borrow_mut() {
                (guard)(&scroll_ev);
            }
        }
        app.dispatch_window_event(WindowEvent::RedrawRequested(wid));
        let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
        let frame_start: Instant = Instant::now();
        let _: Result<FrameStats, PlatformError> = app.step_frame();
        let elapsed_us: f64 = frame_start.elapsed().as_secs_f64() * 1_000_000.0;
        let alloc_delta: AllocationSnapshot = alloc_guard.elapsed_snapshot();
        drop(alloc_guard);
        accum.record_frame(elapsed_us, alloc_delta);
        accum.record_frame_telemetry(&app.last_frame_telemetry());
    }
    accum.set_layout_delta(
        layout_before,
        app.last_frame_telemetry().get_layout_telemetry(),
    );
    let latency: LatencyDistribution = accum.finish();
    StressMatrixEntry::new(
        STRESS_UI_CODEBLOCK_SCROLL_FS_NAME.to_string(),
        latency,
        format!("lines={STRESS_CODEBLOCK_LINE_COUNT} fs_toggles={fs_toggles}"),
    )
}

/// Standard release benchmark measuring 2,500-line `EuvCodeBlock` virtual scroll and warm fullscreen modal toggle latency.
///
/// # Arguments
///
/// - `usize` - Number of measured scroll/toggle iterations.
///
/// # Returns
///
/// - `BenchMetric` - Measured latency, ops/sec throughput, and allocation telemetry.
#[must_use]
pub(crate) fn bench_ui_codeblock_scroll_fullscreen(iterations: usize) -> BenchMetric {
    let count: usize = iterations.max(1);
    let entry: StressMatrixEntry = stress_ui_codeblock_scroll_fullscreen_240hz(count);
    let lat: LatencyDistribution = entry.get_latency();
    let total_ns: f64 = lat.get_mean_us() * 1_000.0 * (count as f64);
    let elapsed: Duration = Duration::from_nanos(total_ns.max(1.0) as u64);
    let alloc_snap: AllocationSnapshot = AllocationSnapshot::new(
        lat.get_alloc_count_total(),
        lat.get_free_count_total(),
        lat.get_bytes_allocated_total(),
        0,
        0,
        0,
        lat.get_peak_live_bytes(),
    );
    BenchMetric::from_elapsed(
        BENCH_UI_CODEBLOCK_SCROLL_FS_NAME,
        count,
        elapsed,
        entry.get_detail().clone(),
    )
    .with_allocations(alloc_snap)
}
