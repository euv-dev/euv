use super::*;

fn headless_test_app() -> App {
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(800, 640).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    App::new(cfg).unwrap()
}

fn assert_surface_wcag_and_hover_invariant(
    label: &str,
    scheme: DesignScheme,
    mode: ThemeMode,
    parent_bg: Color,
    idle: SurfaceColors,
    hovered: SurfaceColors,
) {
    assert_eq!(
        idle.get_fg(),
        hovered.get_fg(),
        "{label} ({scheme:?} {mode:?}) mutated foreground text color on hover"
    );
    assert_eq!(
        idle.get_border(),
        hovered.get_border(),
        "{label} ({scheme:?} {mode:?}) mutated border color on hover"
    );
    let eff_idle: Color = blend_over(idle.get_bg(), parent_bg);
    let eff_hov: Color = blend_over(hovered.get_bg(), parent_bg);
    let idle_ratio: f32 = contrast_ratio(idle.get_fg(), eff_idle);
    let hov_ratio: f32 = contrast_ratio(hovered.get_fg(), eff_hov);
    assert!(
        idle_ratio >= CONTRAST_MIN_TEXT,
        "{label} ({scheme:?} {mode:?}) idle contrast {idle_ratio:.2} < 4.5"
    );
    assert!(
        hov_ratio >= CONTRAST_MIN_TEXT,
        "{label} ({scheme:?} {mode:?}) hover contrast {hov_ratio:.2} < 4.5"
    );
}

#[test]
fn all_34_themes_enforce_wcag_contrast_and_hover_invariance_across_forms_kit() {
    let schemes: [DesignScheme; 17] = DesignScheme::all();
    let modes: [ThemeMode; 2] = [ThemeMode::Light, ThemeMode::Dark];
    for scheme in schemes.into_iter() {
        for mode in modes.into_iter() {
            let tok: ThemeTokens = ThemeTokens::resolve(scheme, mode);
            let p: ThemePalette = tok.get_palette();
            let card_bg: Color = p.surface(SurfaceRole::Card).get_bg();
            let bg: Color = p.get_background();
            let (lbl_fg, req_fg, hint_fg, err_fg, warn_fg): (Color, Color, Color, Color, Color) =
                EuvFormField::caption_colors(p);
            for (tag, fg) in [
                ("EuvFormField.label", lbl_fg),
                ("EuvFormField.required", req_fg),
                ("EuvFormField.hint", hint_fg),
                ("EuvFormField.error", err_fg),
                ("EuvFormField.warning", warn_fg),
            ] {
                let ratio: f32 = contrast_ratio(fg, card_bg);
                assert!(
                    ratio >= CONTRAST_MIN_TEXT,
                    "{tag} ({scheme:?} {mode:?}) contrast {ratio:.2} < 4.5"
                );
            }
            assert_surface_wcag_and_hover_invariant(
                "EuvDateRangePicker.trigger",
                scheme,
                mode,
                bg,
                EuvDateRangePicker::trigger_colors(p, false),
                EuvDateRangePicker::trigger_colors(p, true),
            );
            for endpoint in [false, true] {
                let idle_cell: SurfaceColors =
                    EuvDateRangePicker::day_cell_colors(p, endpoint, false, false);
                let hov_cell: SurfaceColors =
                    EuvDateRangePicker::day_cell_colors(p, endpoint, false, true);
                assert_surface_wcag_and_hover_invariant(
                    "EuvDateRangePicker.day_cell",
                    scheme,
                    mode,
                    card_bg,
                    idle_cell,
                    hov_cell,
                );
            }
            let in_range_cell: SurfaceColors =
                EuvDateRangePicker::day_cell_colors(p, false, true, false);
            let in_range_ratio: f32 = contrast_ratio(
                in_range_cell.get_fg(),
                blend_over(in_range_cell.get_bg(), card_bg),
            );
            assert!(
                in_range_ratio >= CONTRAST_MIN_TEXT,
                "EuvDateRangePicker.in_range ({scheme:?} {mode:?}) contrast {in_range_ratio:.2} < 4.5"
            );
            let (_, _, thumb_fill, thumb_ring): (Color, Color, Color, Color) =
                EuvRangeSlider::palette_colors(p);
            let slider_ratio: f32 = contrast_ratio(thumb_fill, thumb_ring);
            assert!(
                slider_ratio >= CONTRAST_MIN_TEXT,
                "EuvRangeSlider.thumb ({scheme:?} {mode:?}) contrast {slider_ratio:.2} < 4.5"
            );
            assert_surface_wcag_and_hover_invariant(
                "EuvFileUpload.dropzone",
                scheme,
                mode,
                bg,
                EuvFileUpload::dropzone_colors(p, false),
                EuvFileUpload::dropzone_colors(p, true),
            );
            assert_surface_wcag_and_hover_invariant(
                "EuvMultiSelect.trigger",
                scheme,
                mode,
                bg,
                EuvMultiSelect::trigger_colors(p, false),
                EuvMultiSelect::trigger_colors(p, true),
            );
            assert_surface_wcag_and_hover_invariant(
                "EuvRichSelect.trigger",
                scheme,
                mode,
                bg,
                EuvRichSelect::trigger_colors(p, false),
                EuvRichSelect::trigger_colors(p, true),
            );
            assert_surface_wcag_and_hover_invariant(
                "EuvSearchBar.clear",
                scheme,
                mode,
                bg,
                EuvSearchBar::clear_button_colors(p, false),
                EuvSearchBar::clear_button_colors(p, true),
            );
            for active in [false, true] {
                assert_surface_wcag_and_hover_invariant(
                    "EuvMultiSelect.option",
                    scheme,
                    mode,
                    card_bg,
                    EuvMultiSelect::option_colors(p, active, false),
                    EuvMultiSelect::option_colors(p, active, true),
                );
                assert_surface_wcag_and_hover_invariant(
                    "EuvRichSelect.option",
                    scheme,
                    mode,
                    card_bg,
                    EuvRichSelect::option_colors(p, active, false),
                    EuvRichSelect::option_colors(p, active, true),
                );
                assert_surface_wcag_and_hover_invariant(
                    "EuvCascader.option",
                    scheme,
                    mode,
                    card_bg,
                    EuvCascader::option_colors(p, active, false),
                    EuvCascader::option_colors(p, active, true),
                );
                assert_surface_wcag_and_hover_invariant(
                    "EuvTransfer.row",
                    scheme,
                    mode,
                    card_bg,
                    EuvTransfer::row_colors(p, active, false),
                    EuvTransfer::row_colors(p, active, true),
                );
                assert_surface_wcag_and_hover_invariant(
                    "EuvAutocomplete.option",
                    scheme,
                    mode,
                    card_bg,
                    EuvAutocomplete::option_colors(p, active, false),
                    EuvAutocomplete::option_colors(p, active, true),
                );
                assert_surface_wcag_and_hover_invariant(
                    "EuvMentionInput.candidate",
                    scheme,
                    mode,
                    card_bg,
                    EuvMentionInput::candidate_colors(p, active, false),
                    EuvMentionInput::candidate_colors(p, active, true),
                );
            }
        }
    }
}

#[test]
fn validation_rules_and_multi_field_validator_registry_work_end_to_end() {
    ReactiveRuntime::reset();
    assert!(EuvValidationRule::Required.validate("   ").is_err());
    assert!(EuvValidationRule::Required.validate("ok").is_ok());
    assert!(EuvValidationRule::MinLen(4).validate("abc").is_err());
    assert!(EuvValidationRule::MinLen(4).validate("abcd").is_ok());
    assert!(EuvValidationRule::MaxLen(3).validate("abcd").is_err());
    assert!(EuvValidationRule::MaxLen(3).validate("abc").is_ok());
    assert!(EuvValidationRule::MinLen(1).validate("").is_err());
    assert!(
        EuvValidationRule::MinLen(1)
            .validate("👨\u{200D}👩\u{200D}👧\u{200D}👦")
            .is_ok()
    );
    assert!(
        EuvValidationRule::MinLen(2)
            .validate("👨\u{200D}👩\u{200D}👧\u{200D}👦")
            .is_err()
    );
    assert!(
        EuvValidationRule::MaxLen(1)
            .validate("👨\u{200D}👩\u{200D}👧\u{200D}👦")
            .is_ok()
    );
    assert!(
        EuvValidationRule::MaxLen(1)
            .validate("👨\u{200D}👩\u{200D}👧\u{200D}👦a")
            .is_err()
    );
    assert!(
        EuvValidationRule::MinLen(2)
            .validate("👨\u{200D}👩\u{200D}👧\u{200D}👦a")
            .is_ok()
    );
    assert!(EuvValidationRule::MaxLen(1).validate("e\u{0301}").is_ok());
    assert!(EuvValidationRule::MinLen(2).validate("e\u{0301}").is_err());
    assert!(EuvValidationRule::MaxLen(1).validate("🇨🇳").is_ok());
    assert!(EuvValidationRule::MaxLen(3).validate("a\r\nb").is_ok());
    assert!(EuvValidationRule::MinLen(4).validate("a\r\nb").is_err());
    assert!(EuvValidationRule::MinVal(10.0).validate("9.5").is_err());
    assert!(EuvValidationRule::MinVal(10.0).validate("nan").is_err());
    assert!(EuvValidationRule::MinVal(10.0).validate("10.0").is_ok());
    assert!(EuvValidationRule::MaxVal(100.0).validate("101").is_err());
    assert!(EuvValidationRule::MaxVal(100.0).validate("99.5").is_ok());
    assert!(EuvValidationRule::Email.validate("bad-email").is_err());
    assert!(EuvValidationRule::Email.validate("a@b").is_err());
    assert!(EuvValidationRule::Email.validate("dev@euv.rs").is_ok());
    assert!(EuvValidationRule::Url.validate("ftp://euv.rs").is_err());
    assert!(
        EuvValidationRule::Url
            .validate("https://euv.rs/docs")
            .is_ok()
    );
    let pat_rule: EuvValidationRule =
        EuvValidationRule::pattern("v", ".", "-rc", "Must look like v0.1-rc");
    assert!(pat_rule.validate("v1.0-rc").is_ok());
    assert!(pat_rule.validate("1.0").is_err());
    let custom_rule: EuvValidationRule =
        EuvValidationRule::custom(|val: &str| -> Result<(), String> {
            if val == "rust" {
                Ok(())
            } else {
                Err("Must equal rust".to_string())
            }
        });
    assert!(custom_rule.validate("rust").is_ok());
    assert!(custom_rule.validate("js").is_err());
    let email_sig: Signal<String> = Signal::new(String::new());
    let age_sig: Signal<String> = Signal::new("15".to_string());
    let validator: EuvFormValidator = EuvFormValidator::new();
    let email_err: Signal<Option<String>> = validator.register_field(
        "email",
        email_sig,
        vec![EuvValidationRule::Required, EuvValidationRule::Email],
    );
    let age_err: Signal<Option<String>> = validator.register_field(
        "age",
        age_sig,
        vec![
            EuvValidationRule::MinVal(18.0),
            EuvValidationRule::MaxVal(120.0),
        ],
    );
    assert_eq!(validator.field_count(), 2);
    assert!(!validator.is_valid());
    assert!(!validator.validate_all());
    assert!(email_err.get_untracked().is_some());
    assert!(age_err.get_untracked().is_some());
    let _: bool = email_sig.set("alice@euv.dev".to_string());
    let _: bool = age_sig.set("28".to_string());
    assert!(validator.is_valid());
    assert!(validator.validate_all());
    assert_eq!(email_err.get_untracked(), None);
    assert_eq!(age_err.get_untracked(), None);
    let state_sig: Signal<EuvValidationState> = validator.state_signal("email").unwrap();
    assert!(state_sig.get_untracked().is_valid());
    assert!(validator.set_warning("email", "Using test domain"));
    assert_eq!(
        state_sig.get_untracked().message(),
        Some("Using test domain")
    );
    validator.clear_errors();
    assert_eq!(state_sig.get_untracked(), EuvValidationState::Idle);
}

#[test]
fn date_range_ordering_presets_and_preview_logic_are_exact() {
    let leap_feb: u8 = EuvCalendarDate::days_in_month(2024, 2);
    let norm_feb: u8 = EuvCalendarDate::days_in_month(2026, 2);
    assert_eq!(leap_feb, 29);
    assert_eq!(norm_feb, 28);
    let anchor: EuvCalendarDate = EuvCalendarDate::new(2026, 3, 5);
    let last_7: EuvDateRange = EuvDateRangePreset::Last7Days.resolve(anchor);
    assert_eq!(last_7.start_date(), Some(EuvCalendarDate::new(2026, 2, 27)));
    assert_eq!(last_7.end_date(), Some(anchor));
    let this_month: EuvDateRange = EuvDateRangePreset::ThisMonth.resolve(anchor);
    assert_eq!(
        this_month.start_date(),
        Some(EuvCalendarDate::new(2026, 3, 1))
    );
    assert_eq!(
        this_month.end_date(),
        Some(EuvCalendarDate::new(2026, 3, 31))
    );
    let today_range: EuvDateRange = EuvDateRangePreset::Today.resolve(anchor);
    assert_eq!(today_range.start_date(), Some(anchor));
    assert_eq!(today_range.end_date(), Some(anchor));
    let last_30: EuvDateRange = EuvDateRangePreset::Last30Days.resolve(anchor);
    assert_eq!(last_30.start_date(), Some(anchor.add_days(-29)));
    let dec_end: EuvCalendarDate = EuvCalendarDate::new(2026, 12, 31);
    assert_eq!(dec_end.next_month(), EuvCalendarDate::new(2027, 1, 31));
    assert_eq!(
        EuvCalendarDate::new(2026, 1, 31).prev_month(),
        EuvCalendarDate::new(2025, 12, 31)
    );
    let mut range: EuvDateRange = EuvDateRange::default();
    let d_late: EuvCalendarDate = EuvCalendarDate::new(2026, 12, 20);
    let d_early: EuvCalendarDate = EuvCalendarDate::new(2026, 12, 10);
    range = range.apply_click(d_late);
    assert_eq!(range.start_date(), Some(d_late));
    assert_eq!(range.end_date(), None);
    assert!(range.contains_with_preview(EuvCalendarDate::new(2026, 12, 15), Some(d_early)));
    range = range.apply_click(d_early);
    assert_eq!(range.start_date(), Some(d_early));
    assert_eq!(range.end_date(), Some(d_late));
    assert_eq!(range.format_summary(), "2026-12-10 -> 2026-12-20");
}

#[test]
fn range_slider_clamping_snapping_and_min_separation_are_strict() {
    let snapped: (f32, f32) =
        EuvRangeSlider::clamp_and_snap(12.4, 77.6, 0.0, 100.0, 5.0, 10.0, true);
    assert_eq!(snapped, (10.0, 80.0));
    let crossed_hi: (f32, f32) =
        EuvRangeSlider::clamp_and_snap(60.0, 55.0, 0.0, 100.0, 1.0, 15.0, true);
    assert!(crossed_hi.1 - crossed_hi.0 >= 15.0);
    assert_eq!(crossed_hi, (60.0, 75.0));
    let crossed_lo: (f32, f32) =
        EuvRangeSlider::clamp_and_snap(60.0, 55.0, 0.0, 100.0, 1.0, 15.0, false);
    assert!(crossed_lo.1 - crossed_lo.0 >= 15.0);
    assert_eq!(crossed_lo, (40.0, 55.0));
    let nan_safe: (f32, f32) =
        EuvRangeSlider::clamp_and_snap(f32::NAN, f32::INFINITY, 10.0, 50.0, 5.0, 5.0, true);
    assert_eq!(nan_safe, (10.0, 15.0));
}

#[test]
fn file_upload_validation_progress_retry_and_remove_work() {
    ReactiveRuntime::reset();
    assert_eq!(EuvUploadFileItem::format_size(512), "512 B");
    assert_eq!(EuvUploadFileItem::format_size(2048), "2.0 KB");
    assert_eq!(EuvUploadFileItem::format_size(2 * 1024 * 1024), "2.0 MB");
    let files: Signal<Vec<EuvUploadFileItem>> = Signal::new(Vec::new());
    let accept: Vec<String> = vec![".png".to_string(), ".pdf".to_string()];
    let bad_ext: EuvUploadFileItem =
        EuvUploadFileItem::new("1".to_string(), "notes.exe".to_string(), 1024);
    assert!(EuvFileUpload::try_add_file(files, bad_ext, &accept, 5000, 2).is_err());
    let too_big: EuvUploadFileItem =
        EuvUploadFileItem::new("2".to_string(), "big.pdf".to_string(), 9000);
    assert!(EuvFileUpload::try_add_file(files, too_big, &accept, 5000, 2).is_err());
    let good_one: EuvUploadFileItem =
        EuvUploadFileItem::new("f1".to_string(), "design.png".to_string(), 1500)
            .progress(65)
            .status(EuvUploadStatus::Uploading);
    assert!(EuvFileUpload::try_add_file(files, good_one, &accept, 5000, 2).is_ok());
    let failed_two: EuvUploadFileItem =
        EuvUploadFileItem::new("f2".to_string(), "spec.pdf".to_string(), 2400)
            .progress(30)
            .status(EuvUploadStatus::Error)
            .error_message("Network timeout");
    assert!(EuvFileUpload::try_add_file(files, failed_two, &accept, 5000, 2).is_ok());
    let third_overflow: EuvUploadFileItem =
        EuvUploadFileItem::new("f3".to_string(), "extra.png".to_string(), 100);
    assert!(EuvFileUpload::try_add_file(files, third_overflow, &accept, 5000, 2).is_err());
    assert!(EuvFileUpload::retry_file(files, "f2"));
    let after_retry: Vec<EuvUploadFileItem> = files.get_untracked();
    assert_eq!(after_retry[1].get_status(), EuvUploadStatus::Uploading);
    assert_eq!(after_retry[1].get_progress(), 0);
    assert!(after_retry[1].get_error_message().is_empty());
    assert!(EuvFileUpload::remove_file(files, "f1"));
    assert_eq!(files.get_untracked().len(), 1);
    assert_eq!(files.get_untracked()[0].get_id().as_str(), "f2");
}

#[test]
fn selectors_state_helpers_multi_select_cascader_and_transfer_work() {
    ReactiveRuntime::reset();
    let sel_sig: Signal<Vec<usize>> = Signal::new(Vec::new());
    EuvMultiSelect::toggle_index(sel_sig, 2);
    EuvMultiSelect::toggle_index(sel_sig, 0);
    assert_eq!(sel_sig.get_untracked(), vec![0, 2]);
    EuvMultiSelect::remove_index(sel_sig, 0);
    assert_eq!(sel_sig.get_untracked(), vec![2]);
    EuvMultiSelect::select_all(sel_sig, 4);
    assert_eq!(sel_sig.get_untracked(), vec![0, 1, 2, 3]);
    EuvMultiSelect::clear_all(sel_sig);
    assert!(sel_sig.get_untracked().is_empty());
    let tree: Vec<EuvCascaderOption> = vec![
        EuvCascaderOption::new("us".to_string(), "United States".to_string()).child(
            EuvCascaderOption::new("ca".to_string(), "California".to_string()).child(
                EuvCascaderOption::new("sf".to_string(), "San Francisco".to_string()),
            ),
        ),
    ];
    let path: Vec<String> = vec!["us".to_string(), "ca".to_string(), "sf".to_string()];
    assert_eq!(
        EuvCascader::resolve_breadcrumb(&tree, &path),
        "United States / California / San Francisco"
    );
    let cols: Vec<&[EuvCascaderOption]> = EuvCascader::columns_for_path(&tree, &path);
    assert_eq!(cols.len(), 3);
    let transfer_items: Vec<EuvTransferItem> = vec![
        EuvTransferItem::new("k1".to_string(), "Alpha".to_string()),
        EuvTransferItem::new("k2".to_string(), "Beta".to_string()).disabled(true),
        EuvTransferItem::new("k3".to_string(), "Gamma".to_string()),
    ];
    let target_keys: Signal<Vec<String>> = Signal::new(Vec::new());
    let checked_src: Signal<Vec<String>> =
        Signal::new(vec!["k1".to_string(), "k2".to_string(), "k3".to_string()]);
    let moved_right: usize = EuvTransfer::move_to_target(target_keys, checked_src, &transfer_items);
    assert_eq!(moved_right, 2);
    assert_eq!(
        target_keys.get_untracked(),
        vec!["k1".to_string(), "k3".to_string()]
    );
    assert!(checked_src.get_untracked().is_empty());
    let checked_tgt: Signal<Vec<String>> = Signal::new(vec!["k1".to_string()]);
    let moved_left: usize = EuvTransfer::move_to_source(target_keys, checked_tgt);
    assert_eq!(moved_left, 1);
    assert_eq!(target_keys.get_untracked(), vec!["k3".to_string()]);
}

#[test]
fn autocomplete_filtering_and_mention_trigger_insertion_are_exact() {
    let suggs: Vec<String> = vec![
        "Rust Compiler".to_string(),
        "WebGPU Renderer".to_string(),
        "Rust UI Forms".to_string(),
        "Audio Engine".to_string(),
    ];
    let matched: Vec<(usize, Option<(usize, usize)>)> =
        EuvAutocomplete::filter_suggestions(&suggs, "rust", 8, false);
    assert_eq!(matched.len(), 2);
    assert_eq!(matched[0], (0, Some((0, 4))));
    assert_eq!(matched[1], (2, Some((0, 4))));
    assert!(EuvAutocomplete::filter_suggestions(&suggs, "", 8, false).is_empty());
    assert_eq!(
        EuvAutocomplete::filter_suggestions(&suggs, "", 2, true).len(),
        2
    );
    assert_eq!(
        EuvMentionInput::detect_active_mention("hello @ali", '@'),
        Some((6, "ali".to_string()))
    );
    assert_eq!(
        EuvMentionInput::detect_active_mention("email@domain.com", '@'),
        None
    );
    assert_eq!(
        EuvMentionInput::detect_active_mention("hi @alice ", '@'),
        None
    );
    assert_eq!(
        EuvMentionInput::insert_mention("Review with @al", '@', "alice"),
        "Review with @alice "
    );
    assert_eq!(EuvMentionInput::insert_mention("@", '@', "bob"), "@bob ");
    let cands: Vec<EuvMentionCandidate> = vec![
        EuvMentionCandidate::new("alice".to_string(), "Alice Chen".to_string()).role("Design"),
        EuvMentionCandidate::new("bob".to_string(), "Bob Lin".to_string()).role("Engine"),
    ];
    assert_eq!(cands[0].display_initials(), "AC");
    let filtered: Vec<(usize, &EuvMentionCandidate)> =
        EuvMentionInput::filter_candidates(&cands, "eng");
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].1.get_handle().as_str(), "bob");
}

#[test]
fn all_forms_kit_components_mount_interact_and_switch_light_dark_themes_cleanly() {
    ReactiveRuntime::reset();
    let _: usize = EuvOverlayStack::dismiss_all();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let init_tok: ThemeTokens = theme.current_tokens();
    let name_val: Signal<String> = Signal::new(String::new());
    let validator: EuvFormValidator = EuvFormValidator::new();
    let name_err: Signal<Option<String>> =
        validator.register_field("name", name_val, vec![EuvValidationRule::Required]);
    let date_range_sig: Signal<EuvDateRange> = Signal::new(EuvDateRange::default());
    let date_open_sig: Signal<bool> = Signal::new(true);
    let slider_sig: Signal<(f32, f32)> = Signal::new((20.0, 80.0));
    let files_sig: Signal<Vec<EuvUploadFileItem>> = Signal::new(vec![
        EuvUploadFileItem::new("1".to_string(), "brief.pdf".to_string(), 4096)
            .progress(50)
            .status(EuvUploadStatus::Uploading),
        EuvUploadFileItem::new("2".to_string(), "broken.png".to_string(), 1024)
            .progress(10)
            .status(EuvUploadStatus::Error)
            .error_message("Upload failed"),
    ]);
    let multi_sel: Signal<Vec<usize>> = Signal::new(vec![0, 1, 2, 3]);
    let multi_open: Signal<bool> = Signal::new(true);
    let rich_sel: Signal<String> = Signal::new("shadcn".to_string());
    let rich_open: Signal<bool> = Signal::new(true);
    let casc_path: Signal<Vec<String>> =
        Signal::new(vec!["us".to_string(), "ca".to_string(), "sf".to_string()]);
    let casc_open: Signal<bool> = Signal::new(true);
    let transfer_targets: Signal<Vec<String>> = Signal::new(vec!["k2".to_string()]);
    let auto_val: Signal<String> = Signal::new("Ru".to_string());
    let search_val: Signal<String> = Signal::new("query".to_string());
    let search_loading: Signal<bool> = Signal::new(true);
    let mention_val: Signal<String> = Signal::new("Ping @al".to_string());
    let slider_root_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let slider_root_c: Rc<Cell<NodeId>> = Rc::clone(&slider_root_ref);
    let theme_mount: UiThemeState = theme.clone();
    let mut app: App = headless_test_app();
    let _: NodeId = app.mount(move || {
        provide_theme(theme_mount);
        let input_child: NodeId = view! {
            EuvInput {
                value: name_val
                placeholder: "Your name".to_string()
                tokens: init_tok
            }
        };
        let field_node: NodeId = EuvFormField::new("Full Name".to_string(), init_tok)
            .required(true)
            .hint("Enter your legal name")
            .error(Some(name_err))
            .child(input_child)
            .style(style! { Space::Padding(Edges::all(SPACE_XS)) })
            .mount();
        let date_node: NodeId = view! {
            EuvDateRangePicker {
                range: date_range_sig
                open: date_open_sig
                tokens: init_tok
            }
        };
        let range_slider_node: NodeId = view! {
            EuvRangeSlider {
                range: slider_sig
                min: 0.0
                max: 100.0
                step: 5.0
                min_separation: 10.0
                tokens: init_tok
            }
        };
        slider_root_c.set(range_slider_node);
        let upload_node: NodeId = view! {
            EuvFileUpload {
                files: files_sig
                accept: vec![".pdf".to_string(), ".png".to_string()]
                max_size_bytes: 10_000_000
                max_files: 5
                tokens: init_tok
            }
        };
        let multi_node: NodeId = view! {
            EuvMultiSelect {
                options: vec![
                    "Rust".to_string(),
                    "WebGPU".to_string(),
                    "Metal".to_string(),
                    "Vulkan".to_string(),
                ]
                selected: multi_sel
                open: multi_open
                max_tags: 2
                tokens: init_tok
            }
        };
        let rich_node: NodeId = view! {
            EuvRichSelect {
                options: vec![
                    EuvRichSelectOption::new("shadcn".to_string(), "Shadcn".to_string())
                    .description("Neutral monochrome")
                    .swatch(Color::rgb(24, 24, 27)),
                    EuvRichSelectOption::new("cupertino".to_string(), "Cupertino".to_string())
                    .description("Apple HIG blue")
                    .icon(EuvIconName::Palette),
                    EuvRichSelectOption::new("team".to_string(), "Core Team".to_string())
                    .avatar("CT"),
                ]
                selected: rich_sel
                open: rich_open
                tokens: init_tok
            }
        };
        let casc_node: NodeId = view! {
            EuvCascader {
                options: vec![
                    EuvCascaderOption::new("us".to_string(), "United States".to_string()).child(
                        EuvCascaderOption::new("ca".to_string(), "California".to_string()).child(
                            EuvCascaderOption::new("sf".to_string(), "San Francisco".to_string()),
                        ),
                    ),
                ]
                selected_path: casc_path
                open: casc_open
                tokens: init_tok
            }
        };
        let transfer_node: NodeId = view! {
            EuvTransfer {
                items: vec![
                    EuvTransferItem::new("k1".to_string(), "Item One".to_string()),
                    EuvTransferItem::new("k2".to_string(), "Item Two".to_string()),
                ]
                target_keys: transfer_targets
                tokens: init_tok
            }
        };
        let auto_node: NodeId = view! {
            EuvAutocomplete {
                value: auto_val
                suggestions: vec!["Rust".to_string(), "Runtime".to_string()]
                tokens: init_tok
            }
        };
        let search_node: NodeId = view! {
            EuvSearchBar {
                value: search_val
                loading_signal: Some(search_loading)
                shortcut: "⌘K".to_string()
                tokens: init_tok
            }
        };
        let mention_node: NodeId = view! {
            EuvMentionInput {
                value: mention_val
                candidates: vec![
                    EuvMentionCandidate::new("alice".to_string(), "Alice".to_string())
                    .role("Lead"),
                ]
                multiline: true
                tokens: init_tok
            }
        };
        let container_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: container_style
                { field_node }
                { date_node }
                { range_slider_node }
                { upload_node }
                { multi_node }
                { rich_node }
                { casc_node }
                { transfer_node }
                { auto_node }
                { search_node }
                { mention_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!validator.validate_all());
    let _: FrameStats = app.step_frame().unwrap();
    assert!(EuvOverlayStack::active_count() >= 4);
    let _: usize = EuvOverlayStack::dismiss_all();
    assert!(!date_open_sig.get_untracked());
    assert!(!multi_open.get_untracked());
    assert!(!rich_open.get_untracked());
    assert!(!casc_open.get_untracked());
    let slider_root: NodeId = slider_root_ref.get();
    let slider_canvas_id: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| {
            let children: Vec<NodeId> = tree.children_vec(slider_root);
            children[1]
        },
        NodeId::default(),
    );
    let cmds: Vec<DrawCommand> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let node: &SceneNode = tree.get_node(slider_canvas_id).unwrap();
            let bounds: Rect = node.get_layout_box().get_bounds();
            let mut dl: DisplayList = DisplayList::default();
            if let Some(cb) = node.canvas_callback() {
                cb.borrow_mut()(bounds, &mut dl);
            }
            dl.get_commands().to_vec()
        },
        Vec::new(),
    );
    assert!(cmds.len() >= 5);
    let _: bool = theme.get_mode().set(ThemeMode::Dark);
    let _: bool = search_val.set(String::new());
    let _: bool = search_loading.set(false);
    let _: bool = name_val.set("Ada Lovelace".to_string());
    assert!(validator.validate_all());
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = theme.get_scheme().set(DesignScheme::Supabase);
    let _: FrameStats = app.step_frame().unwrap();
}

fn find_node_by_a11y_label(app: &App, label: &str) -> NodeId {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .enumerate()
                .find_map(|(idx, node): (usize, &SceneNode)| {
                    if !node.get_alive() {
                        return None;
                    }
                    let matched: bool = node
                        .a11y_props_ref()
                        .is_some_and(|props: &A11yProps| props.get_label().as_str() == label);
                    if matched {
                        Some(NodeId::new(idx as u32, node.get_generation()))
                    } else {
                        None
                    }
                })
                .unwrap_or_default()
        },
        NodeId::default(),
    )
}

fn trigger_click_on(app: &App, node_id: NodeId) {
    let kind: EventKind = EventKind::Click(Point::new(0.0, 0.0));
    let handler: Option<EventHandler> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node_id)
                .and_then(|node: &SceneNode| node.get_handlers().handler_for(&kind))
        },
        None,
    );
    let callback: EventHandler = handler.expect("expected click handler on target node");
    let ev: Event = Event::new(node_id, kind);
    callback.borrow_mut()(&ev);
}

fn trigger_key_on(app: &App, node_id: NodeId, code: KeyCode) {
    let kind: EventKind = EventKind::KeyDown(code, Modifiers::default());
    let handler: Option<EventHandler> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node_id)
                .and_then(|node: &SceneNode| node.get_handlers().handler_for(&kind))
        },
        None,
    );
    let callback: EventHandler = handler.expect("expected key_down handler on target node");
    let ev: Event = Event::new(node_id, kind);
    callback.borrow_mut()(&ev);
}

fn dispatch_keyboard_event(app: &mut App, code: KeyCode) {
    let window_id: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::KeyDown(
        window_id,
        KeyEvent::new(code, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().unwrap();
}

fn point_at_node_center(app: &App, node_id: NodeId) -> Point {
    let bounds: Rect = node_screen_bounds(app, node_id);
    Point::new(
        bounds.get_x() + bounds.get_width() * 0.5,
        bounds.get_y() + bounds.get_height() * 0.5,
    )
}

fn move_pointer_to_node(app: &mut App, node_id: NodeId) {
    let window_id: WindowId = app.get_window_state().get_id();
    let point: Point = point_at_node_center(app, node_id);
    app.dispatch_window_event(WindowEvent::PointerMove(
        window_id,
        PointerEvent::mouse(point.get_x(), point.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
}

fn click_node_with_pointer(app: &mut App, node_id: NodeId) {
    let window_id: WindowId = app.get_window_state().get_id();
    let point: Point = point_at_node_center(app, node_id);
    app.dispatch_window_event(WindowEvent::PointerMove(
        window_id,
        PointerEvent::mouse(point.get_x(), point.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        window_id,
        PointerEvent::mouse(point.get_x(), point.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        window_id,
        PointerEvent::mouse(point.get_x(), point.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
}

fn focused_node(app: &App) -> Option<NodeId> {
    app.get_scene()
        .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None)
}

fn node_screen_bounds(app: &App, node_id: NodeId) -> Rect {
    app.get_scene().with_read(
        |tree: &SceneTree| tree.node_screen_bounds(node_id).unwrap_or_default(),
        Rect::default(),
    )
}

fn scroll_offset_y(app: &App, node_id: NodeId) -> f32 {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node_id)
                .map(|node: &SceneNode| node.get_layout_box().get_scroll_offset().get_y())
                .unwrap_or_default()
        },
        0.0,
    )
}

fn scroll_content_height(app: &App, node_id: NodeId) -> f32 {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node_id)
                .map(|node: &SceneNode| node.get_layout_box().get_content_size().get_height())
                .unwrap_or_default()
        },
        0.0,
    )
}

#[test]
fn rich_select_cascader_and_date_range_picker_interactive_handlers_work() {
    ReactiveRuntime::reset();
    let _: usize = EuvOverlayStack::dismiss_all();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let rich_sel: Signal<String> = Signal::new("shadcn".to_string());
    let rich_open: Signal<bool> = Signal::new(true);
    let changed_val: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let changed_val_c: Rc<RefCell<String>> = Rc::clone(&changed_val);
    let casc_path: Signal<Vec<String>> = Signal::new(Vec::new());
    let casc_open: Signal<bool> = Signal::new(true);
    let range_sig: Signal<EuvDateRange> = Signal::new(EuvDateRange::default());
    let date_open: Signal<bool> = Signal::new(true);
    let mut app: App = headless_test_app();
    let _: NodeId = app.mount(move || {
        let rich_node: NodeId = EuvRichSelect::new(
            vec![
                EuvRichSelectOption::new("shadcn".to_string(), "Shadcn".to_string())
                    .swatch(Color::rgb(24, 24, 27)),
                EuvRichSelectOption::new("linear".to_string(), "Linear".to_string())
                    .description("Indigo craft")
                    .swatch(Color::rgb(79, 91, 196)),
            ],
            rich_sel,
            rich_open,
            tok,
        )
        .on_change(move |val: &str| {
            *changed_val_c.borrow_mut() = val.to_string();
        })
        .mount();
        let casc_node: NodeId = view! {
            EuvCascader {
                options: vec![
                    EuvCascaderOption::new("jp".to_string(), "Japan".to_string()).child(
                        EuvCascaderOption::new("tyo".to_string(), "Tokyo".to_string()),
                    ),
                ]
                selected_path: casc_path
                open: casc_open
                tokens: tok
            }
        };
        let date_node: NodeId = view! {
            EuvDateRangePicker {
                range: range_sig
                open: date_open
                anchor_today: EuvCalendarDate::new(2026, 12, 10)
                tokens: tok
            }
        };
        let wrap_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: wrap_style
                { rich_node }
                { casc_node }
                { date_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let linear_row: NodeId = find_node_by_a11y_label(&app, "Linear");
    assert_ne!(linear_row, NodeId::default());
    trigger_click_on(&app, linear_row);
    assert_eq!(rich_sel.get_untracked(), "linear");
    assert_eq!(changed_val.borrow().as_str(), "linear");
    assert!(!rich_open.get_untracked());
    let japan_row: NodeId = find_node_by_a11y_label(&app, "Japan");
    assert_ne!(japan_row, NodeId::default());
    trigger_click_on(&app, japan_row);
    let _: FrameStats = app.step_frame().unwrap();
    let tokyo_row: NodeId = find_node_by_a11y_label(&app, "Tokyo");
    assert_ne!(tokyo_row, NodeId::default());
    trigger_click_on(&app, tokyo_row);
    assert_eq!(
        casc_path.get_untracked(),
        vec!["jp".to_string(), "tyo".to_string()]
    );
    assert!(!casc_open.get_untracked());
    let clear_casc: NodeId = find_node_by_a11y_label(&app, "Clear selection");
    trigger_click_on(&app, clear_casc);
    assert!(casc_path.get_untracked().is_empty());
    let preset_7: NodeId = find_node_by_a11y_label(&app, "Last 7 Days");
    assert_ne!(preset_7, NodeId::default());
    trigger_click_on(&app, preset_7);
    assert_eq!(
        range_sig.get_untracked().start_date(),
        Some(EuvCalendarDate::new(2026, 12, 4))
    );
    assert_eq!(
        range_sig.get_untracked().end_date(),
        Some(EuvCalendarDate::new(2026, 12, 10))
    );
    assert!(!date_open.get_untracked());
    let _: bool = date_open.set(true);
    let date_trig: NodeId = find_node_by_a11y_label(&app, "Date range picker");
    trigger_key_on(&app, date_trig, KeyCode::Escape);
    assert!(!date_open.get_untracked());
    let clear_date: NodeId = find_node_by_a11y_label(&app, "Clear date range");
    trigger_click_on(&app, clear_date);
    assert!(range_sig.get_untracked().is_empty());
}

#[test]
fn search_bar_autocomplete_and_mention_input_interactive_handlers_work() {
    ReactiveRuntime::reset();
    let _: usize = EuvOverlayStack::dismiss_all();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Cupertino, ThemeMode::Dark);
    let search_sig: Signal<String> = Signal::new("metal".to_string());
    let submitted: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let submitted_c: Rc<RefCell<String>> = Rc::clone(&submitted);
    let cleared_count: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let cleared_c: Rc<Cell<usize>> = Rc::clone(&cleared_count);
    let auto_sig: Signal<String> = Signal::new("ru".to_string());
    let auto_chosen: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let auto_chosen_c: Rc<RefCell<String>> = Rc::clone(&auto_chosen);
    let mention_sig: Signal<String> = Signal::new("Assign @bo".to_string());
    let mentioned_handle: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let mentioned_c: Rc<RefCell<String>> = Rc::clone(&mentioned_handle);
    let mut app: App = headless_test_app();
    let _: NodeId = app.mount(move || {
        let search_node: NodeId = EuvSearchBar::new(search_sig, tok)
            .placeholder("Search docs")
            .shortcut("⌘K")
            .on_submit(move |val: &str| {
                *submitted_c.borrow_mut() = val.to_string();
            })
            .on_clear(move |_: &Event| {
                cleared_c.set(cleared_c.get() + 1);
            })
            .mount();
        let auto_node: NodeId = EuvAutocomplete::new(
            auto_sig,
            vec!["Rust Core".to_string(), "Runtime Pool".to_string()],
            tok,
        )
        .placeholder("Find crate")
        .on_select(move |val: &str| {
            *auto_chosen_c.borrow_mut() = val.to_string();
        })
        .mount();
        let mention_node: NodeId = EuvMentionInput::new(
            mention_sig,
            vec![
                EuvMentionCandidate::new("alice".to_string(), "Alice".to_string()),
                EuvMentionCandidate::new("bob".to_string(), "Bob".to_string()),
            ],
            tok,
        )
        .placeholder("Write comment")
        .on_mention(move |handle: &str| {
            *mentioned_c.borrow_mut() = handle.to_string();
        })
        .mount();
        let wrap_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: wrap_style
                { search_node }
                { auto_node }
                { mention_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let search_input: NodeId = find_node_by_a11y_label(&app, "Search docs");
    trigger_key_on(&app, search_input, KeyCode::Enter);
    assert_eq!(submitted.borrow().as_str(), "metal");
    let clear_btn: NodeId = find_node_by_a11y_label(&app, "Clear search");
    trigger_click_on(&app, clear_btn);
    assert_eq!(search_sig.get_untracked(), "");
    assert_eq!(cleared_count.get(), 1);
    let auto_input: NodeId = find_node_by_a11y_label(&app, "Find crate");
    trigger_key_on(&app, auto_input, KeyCode::ArrowDown);
    trigger_key_on(&app, auto_input, KeyCode::Enter);
    assert_eq!(auto_sig.get_untracked(), "Runtime Pool");
    assert_eq!(auto_chosen.borrow().as_str(), "Runtime Pool");
    let mention_input: NodeId = find_node_by_a11y_label(&app, "Write comment");
    trigger_key_on(&app, mention_input, KeyCode::Enter);
    assert_eq!(mention_sig.get_untracked(), "Assign @bob ");
    assert_eq!(mentioned_handle.borrow().as_str(), "bob");
}

#[test]
fn select_and_dropdown_arrow_navigation_keeps_scrollable_parent_stationary() {
    ReactiveRuntime::reset();
    let _: usize = EuvOverlayStack::dismiss_all();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let select_selected: Signal<usize> = Signal::new(0);
    let select_open: Signal<bool> = Signal::new(false);
    let dropdown_selected: Signal<Option<usize>> = Signal::new(None);
    let dropdown_open: Signal<bool> = Signal::new(false);
    let scroll_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let mut scroll_capture: Rc<Cell<NodeId>> = Rc::clone(&scroll_ref);
    let mut app: App = headless_test_app();
    let _: NodeId = app.mount(move || {
        let select: NodeId = EuvSelect::new(
            vec!["Alpha".to_string(), "Beta".to_string(), "Gamma".to_string()],
            select_selected,
            select_open,
            tokens,
        )
        .mount();
        let dropdown: NodeId = EuvDropdown::new(
            "Actions".to_string(),
            vec![
                "Edit".to_string(),
                "Duplicate".to_string(),
                "Archive".to_string(),
            ],
            tokens,
        )
        .open(dropdown_open)
        .selected(dropdown_selected)
        .mount();
        let outside: NodeId = EuvButton::new("Outside".to_string(), tokens).mount();
        let scroll_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(180.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(SPACE_SM))
        };
        let filler_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(420.0))
            Flex::Shrink(FlexFactor::None)
        };
        let scroll: NodeId = view! {
            scroll {
                node_ref: scroll_capture
                style: scroll_style
                { select }
                { dropdown }
                { outside }
                row {
                    style: filler_style
                    text { "Filler" }
                }
            }
        };
        scroll
    });
    let _: FrameStats = app.step_frame().unwrap();
    let scroll: NodeId = scroll_ref.get();
    let select_trigger: NodeId = find_node_by_a11y_label(&app, "Select");
    let dropdown_trigger: NodeId = find_node_by_a11y_label(&app, "Actions");
    let outside: NodeId = find_node_by_a11y_label(&app, "Outside");
    let select_bounds: Rect = node_screen_bounds(&app, select_trigger);
    let dropdown_bounds: Rect = node_screen_bounds(&app, dropdown_trigger);
    assert!(
        scroll_content_height(&app, scroll) > 180.0,
        "scroll {scroll:?} content height {}",
        scroll_content_height(&app, scroll)
    );
    assert_eq!(scroll_offset_y(&app, scroll), 0.0);
    move_pointer_to_node(&mut app, select_trigger);
    dispatch_keyboard_event(&mut app, KeyCode::Tab);
    assert_eq!(focused_node(&app), Some(select_trigger));
    dispatch_keyboard_event(&mut app, KeyCode::ArrowDown);
    assert!(select_open.get_untracked());
    assert_eq!(select_selected.get_untracked(), 0);
    assert_eq!(scroll_offset_y(&app, scroll), 0.0);
    assert_eq!(node_screen_bounds(&app, select_trigger), select_bounds);
    dispatch_keyboard_event(&mut app, KeyCode::Enter);
    assert_eq!(select_selected.get_untracked(), 1);
    assert!(!select_open.get_untracked());
    assert_eq!(scroll_offset_y(&app, scroll), 0.0);
    assert_eq!(node_screen_bounds(&app, select_trigger), select_bounds);
    click_node_with_pointer(&mut app, dropdown_trigger);
    assert_eq!(focused_node(&app), Some(dropdown_trigger));
    assert!(dropdown_open.get_untracked());
    dispatch_keyboard_event(&mut app, KeyCode::ArrowUp);
    assert!(dropdown_open.get_untracked());
    assert_eq!(dropdown_selected.get_untracked(), None);
    assert_eq!(scroll_offset_y(&app, scroll), 0.0);
    assert_eq!(node_screen_bounds(&app, dropdown_trigger), dropdown_bounds);
    dispatch_keyboard_event(&mut app, KeyCode::Enter);
    assert_eq!(dropdown_selected.get_untracked(), Some(2));
    assert!(!dropdown_open.get_untracked());
    assert_eq!(scroll_offset_y(&app, scroll), 0.0);
    assert_eq!(node_screen_bounds(&app, dropdown_trigger), dropdown_bounds);
    click_node_with_pointer(&mut app, outside);
    assert_eq!(focused_node(&app), Some(outside));
    dispatch_keyboard_event(&mut app, KeyCode::ArrowDown);
    assert!((scroll_offset_y(&app, scroll) - 48.0).abs() < 0.01);
}

#[test]
fn disabled_autocomplete_and_mention_are_skipped_by_tab_focus() {
    ReactiveRuntime::reset();
    let _: usize = EuvOverlayStack::dismiss_all();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let autocomplete_value: Signal<String> = Signal::new("auto".to_string());
    let mention_value: Signal<String> = Signal::new("mention".to_string());
    let mut app: App = headless_test_app();
    let _: NodeId = app.mount(move || {
        let autocomplete: NodeId = EuvAutocomplete::new(
            autocomplete_value,
            vec!["Alpha".to_string(), "Beta".to_string()],
            tokens,
        )
        .placeholder("Disabled autocomplete".to_string())
        .disabled(true)
        .mount();
        let mention: NodeId = EuvMentionInput::new(
            mention_value,
            vec![EuvMentionCandidate::new(
                "alice".to_string(),
                "Alice".to_string(),
            )],
            tokens,
        )
        .placeholder("Disabled mention".to_string())
        .disabled(true)
        .mount();
        let button: NodeId = EuvButton::new("Enabled".to_string(), tokens).mount();
        let column_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: column_style
                { autocomplete }
                { mention }
                { button }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let autocomplete: NodeId = find_node_by_a11y_label(&app, "Disabled autocomplete");
    let mention: NodeId = find_node_by_a11y_label(&app, "Disabled mention");
    let button: NodeId = find_node_by_a11y_label(&app, "Enabled");
    click_node_with_pointer(&mut app, autocomplete);
    assert_ne!(focused_node(&app), Some(autocomplete));
    click_node_with_pointer(&mut app, mention);
    assert_ne!(focused_node(&app), Some(mention));
    dispatch_keyboard_event(&mut app, KeyCode::Tab);
    assert_eq!(focused_node(&app), Some(button));
    assert_eq!(autocomplete_value.get_untracked(), "auto");
    assert_eq!(mention_value.get_untracked(), "mention");
}

#[test]
fn disabled_suggestion_panels_are_hidden_and_not_focusable_with_initial_matches() {
    ReactiveRuntime::reset();
    let _: usize = EuvOverlayStack::dismiss_all();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut app: App = headless_test_app();
    let _: NodeId = app.mount(move || {
        let autocomplete: NodeId = EuvAutocomplete::new(
            Signal::new("Al".to_string()),
            vec!["Alpha".to_string()],
            tokens,
        )
        .disabled(true)
        .mount();
        let mention: NodeId = EuvMentionInput::new(
            Signal::new("Assign @al".to_string()),
            vec![EuvMentionCandidate::new(
                "alice".to_string(),
                "Alice".to_string(),
            )],
            tokens,
        )
        .disabled(true)
        .mount();
        view! {
            column {
                { autocomplete }
                { mention }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    for label in ["MentionInput", "Autocomplete"] {
        let panel: NodeId = find_node_by_a11y_label(&app, label);
        let info: Option<(Display, bool)> = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(panel).map(|node: &SceneNode| {
                    (
                        node.style_ref().get_layout().get_display(),
                        node.get_interaction().get_focusable(),
                    )
                })
            },
            None,
        );
        assert_eq!(info, Some((Display::None, false)), "{label}");
    }
    assert_eq!(EuvOverlayStack::dismiss_all(), 0);
}

#[test]
fn range_slider_keyboard_step_and_file_upload_actions_work() {
    ReactiveRuntime::reset();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Material, ThemeMode::Light);
    let range_sig: Signal<(f32, f32)> = Signal::new((20.0, 50.0));
    let files_sig: Signal<Vec<EuvUploadFileItem>> = Signal::new(vec![
        EuvUploadFileItem::new("err-1".to_string(), "archive.pdf".to_string(), 2048)
            .progress(25)
            .status(EuvUploadStatus::Error)
            .error_message("Timeout"),
    ]);
    let retried_id: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let retried_c: Rc<RefCell<String>> = Rc::clone(&retried_id);
    let removed_id: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let removed_c: Rc<RefCell<String>> = Rc::clone(&removed_id);
    let mut app: App = headless_test_app();
    let _: NodeId = app.mount(move || {
        let slider_node: NodeId = view! {
            EuvRangeSlider {
                range: range_sig
                min: 0.0
                max: 100.0
                step: 5.0
                min_separation: 10.0
                tokens: tok
            }
        };
        let upload_node: NodeId = EuvFileUpload::new(files_sig, tok)
            .on_retry(move |id: &str| {
                *retried_c.borrow_mut() = id.to_string();
            })
            .on_remove(move |id: &str| {
                *removed_c.borrow_mut() = id.to_string();
            })
            .mount();
        let wrap_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: wrap_style
                { slider_node }
                { upload_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let slider_track: NodeId = find_node_by_a11y_label(&app, "Range slider");
    assert_ne!(slider_track, NodeId::default());
    trigger_key_on(&app, slider_track, KeyCode::ArrowRight);
    assert_eq!(range_sig.get_untracked(), (25.0, 50.0));
    trigger_key_on(&app, slider_track, KeyCode::Tab);
    trigger_key_on(&app, slider_track, KeyCode::ArrowRight);
    assert_eq!(range_sig.get_untracked(), (25.0, 55.0));
    let retry_btn: NodeId = find_node_by_a11y_label(&app, "Retry");
    assert_ne!(retry_btn, NodeId::default());
    trigger_click_on(&app, retry_btn);
    assert_eq!(retried_id.borrow().as_str(), "err-1");
    assert_eq!(
        files_sig.get_untracked()[0].get_status(),
        EuvUploadStatus::Uploading
    );
    let _: FrameStats = app.step_frame().unwrap();
    let remove_btn: NodeId = find_node_by_a11y_label(&app, "Remove");
    assert_ne!(remove_btn, NodeId::default());
    trigger_click_on(&app, remove_btn);
    assert_eq!(removed_id.borrow().as_str(), "err-1");
    assert!(files_sig.get_untracked().is_empty());
}

fn dispatch_pointer_on(app: &App, node_id: NodeId, kind: EventKind) {
    let handler: Option<EventHandler> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node_id)
                .and_then(|node: &SceneNode| node.get_handlers().handler_for(&kind))
        },
        None,
    );
    let callback: EventHandler = handler.expect("expected pointer handler on target node");
    let ev: Event = Event::new(node_id, kind);
    (callback.borrow_mut())(&ev);
}

#[test]
fn range_slider_overlap_visual_geometry_z_order_cutout_and_zero_width_bar() {
    let bounds: Rect = Rect::new(10.0, 20.0, 223.0, 40.0);
    let (track_x, track_w): (f32, f32) = EuvRangeSlider::track_span(bounds);
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        let palette: ThemePalette = ThemeTokens::resolve(DesignScheme::Shadcn, mode).get_palette();
        let (track_color, fill_color, thumb_fill, thumb_ring): (Color, Color, Color, Color) =
            EuvRangeSlider::palette_colors(palette);
        let cutout_bg: Color = palette.get_background();
        for stacked_val in [0.0_f32, 50.0_f32, 100.0_f32] {
            let mut dl: DisplayList = DisplayList::default();
            EuvRangeSlider::paint_slider_commands(
                &mut dl,
                bounds,
                (stacked_val, stacked_val),
                (0.0, 100.0),
                (false, false),
                palette,
            );
            let cmds: &[DrawCommand] = dl.get_commands();
            let has_clip: bool = cmds
                .iter()
                .any(|cmd: &DrawCommand| matches!(cmd, DrawCommand::PushRoundedClip { .. }));
            assert!(!has_clip);
            let mut full_track_hits: usize = 0;
            let mut active_bar_hits: usize = 0;
            let mut ringed_thumbs: Vec<Rect> = Vec::new();
            let mut grip_ticks: usize = 0;
            for cmd in cmds {
                if let DrawCommand::FillRoundedRect {
                    rect,
                    color,
                    border,
                    ..
                } = *cmd
                {
                    assert!(rect.get_width() > 0.0 && rect.get_height() > 0.0);
                    assert!(rect.get_x() >= bounds.get_x() - 0.01);
                    assert!(rect.right() <= bounds.right() + 0.01);
                    let is_grip: bool = border.get_width() == 0.0
                        && color == thumb_ring
                        && (rect.get_width() - 1.5).abs() < 0.05
                        && (rect.get_height() - 6.0).abs() < 0.05;
                    if is_grip {
                        grip_ticks += 1;
                    } else if (rect.get_height() - 6.0).abs() < 0.05 && color == track_color {
                        full_track_hits += 1;
                    } else if (rect.get_height() - 6.0).abs() < 0.05 && color == fill_color {
                        active_bar_hits += 1;
                    } else if border.get_width() > 0.0
                        && border.get_color() == thumb_ring
                        && color == thumb_fill
                    {
                        ringed_thumbs.push(rect);
                    }
                }
            }
            assert_eq!(full_track_hits, 1);
            assert_eq!(active_bar_hits, 0);
            assert_eq!(ringed_thumbs.len(), 1);
            assert_eq!(grip_ticks, 2);
            let expected_cx: f32 = track_x + track_w * (stacked_val / 100.0);
            let actual_cx: f32 = ringed_thumbs[0].get_x() + ringed_thumbs[0].get_width() * 0.5;
            assert!((actual_cx - expected_cx).abs() < 0.05);
        }
        let expected_lo_cx: f32 = track_x + track_w * 0.48;
        let expected_hi_cx: f32 = track_x + track_w * 0.52;
        assert!(expected_hi_cx - expected_lo_cx < 18.0);
        for active_is_high in [false, true] {
            let mut dl: DisplayList = DisplayList::default();
            EuvRangeSlider::paint_slider_commands(
                &mut dl,
                bounds,
                (48.0, 52.0),
                (0.0, 100.0),
                (active_is_high, true),
                palette,
            );
            let mut thumb_indices: Vec<(usize, f32)> = Vec::new();
            let mut cutout_indices: Vec<(usize, f32)> = Vec::new();
            for (idx, cmd) in dl.get_commands().iter().enumerate() {
                if let DrawCommand::FillRoundedRect {
                    rect,
                    color,
                    border,
                    ..
                } = *cmd
                {
                    let cx: f32 = rect.get_x() + rect.get_width() * 0.5;
                    if border.get_width() > 0.0
                        && border.get_color() == thumb_ring
                        && color == thumb_fill
                    {
                        thumb_indices.push((idx, cx));
                    } else if border.get_width() == 0.0
                        && color == cutout_bg
                        && (rect.get_width() - 21.0).abs() < 0.05
                    {
                        cutout_indices.push((idx, cx));
                    }
                }
            }
            assert_eq!(thumb_indices.len(), 2);
            assert_eq!(cutout_indices.len(), 1);
            let (back_idx, back_cx): (usize, f32) = thumb_indices[0];
            let (front_idx, front_cx): (usize, f32) = thumb_indices[1];
            let (cut_idx, cut_cx): (usize, f32) = cutout_indices[0];
            assert!(back_idx < cut_idx && cut_idx < front_idx);
            let (want_back, want_front): (f32, f32) = if active_is_high {
                (expected_lo_cx, expected_hi_cx)
            } else {
                (expected_hi_cx, expected_lo_cx)
            };
            assert!((back_cx - want_back).abs() < 0.05);
            assert!((front_cx - want_front).abs() < 0.05);
            assert!((cut_cx - want_front).abs() < 0.05);
        }
        let mut sep_dl: DisplayList = DisplayList::default();
        EuvRangeSlider::paint_slider_commands(
            &mut sep_dl,
            bounds,
            (20.0, 80.0),
            (0.0, 100.0),
            (true, false),
            palette,
        );
        let sep_cutouts: usize = sep_dl
            .get_commands()
            .iter()
            .filter(|cmd: &&DrawCommand| {
                matches!(
                    **cmd,
                    DrawCommand::FillRoundedRect {
                        rect,
                        color,
                        border,
                        ..
                    } if border.get_width() == 0.0
                        && color == cutout_bg
                        && (rect.get_width() - 21.0).abs() < 0.05
                )
            })
            .count();
        assert_eq!(sep_cutouts, 0);
        let mut full_dl: DisplayList = DisplayList::default();
        EuvRangeSlider::paint_slider_commands(
            &mut full_dl,
            bounds,
            (0.0, 100.0),
            (0.0, 100.0),
            (false, true),
            palette,
        );
        for cmd in full_dl.get_commands() {
            if let DrawCommand::FillRoundedRect { rect, .. } = *cmd {
                assert!(rect.get_x() >= bounds.get_x() - 0.01);
                assert!(rect.right() <= bounds.right() + 0.01);
            }
        }
    }
}

#[test]
fn range_slider_overlap_pointer_and_keyboard_disambiguation_at_min_mid_max() {
    assert_eq!(
        EuvRangeSlider::pick_thumb_on_press((0.0, 0.0), (0.0, 100.0), 0.0, 10.0, 10.0),
        EuvRangeThumbPick::High
    );
    assert_eq!(
        EuvRangeSlider::pick_thumb_on_press((100.0, 100.0), (0.0, 100.0), 100.0, 210.0, 210.0),
        EuvRangeThumbPick::Low
    );
    assert_eq!(
        EuvRangeSlider::pick_thumb_on_press((50.0, 50.0), (0.0, 100.0), 50.0, 110.0, 110.0),
        EuvRangeThumbPick::PendingSplit
    );
    assert_eq!(
        EuvRangeSlider::pick_thumb_on_press((50.0, 50.0), (0.0, 100.0), 70.0, 150.0, 110.0),
        EuvRangeThumbPick::High
    );
    assert_eq!(
        EuvRangeSlider::pick_thumb_on_press((50.0, 50.0), (0.0, 100.0), 30.0, 70.0, 110.0),
        EuvRangeThumbPick::Low
    );
    assert_eq!(EuvRangeSlider::resolve_pending_split(100.0, 100.2), None);
    assert_eq!(
        EuvRangeSlider::resolve_pending_split(100.0, 101.0),
        Some(true)
    );
    assert_eq!(
        EuvRangeSlider::resolve_pending_split(100.0, 99.0),
        Some(false)
    );
    ReactiveRuntime::reset();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let range_sig: Signal<(f32, f32)> = Signal::new((0.0, 0.0));
    let root_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let root_c: Rc<Cell<NodeId>> = Rc::clone(&root_ref);
    let mut app: App = headless_test_app();
    let _: NodeId = app.mount(move || {
        let slider_node: NodeId = view! {
            EuvRangeSlider {
                range: range_sig
                min: 0.0
                max: 100.0
                step: 1.0
                min_separation: 0.0
                tokens: tok
            }
        };
        root_c.set(slider_node);
        let wrap_style: Style = style! {
            Width::Size(Length::Number(360.0))
        };
        view! {
            column {
                style: wrap_style
                { slider_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let slider_root: NodeId = root_ref.get();
    let (lo_badge_id, slider_track, hi_badge_id): (NodeId, NodeId, NodeId) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let children: Vec<NodeId> = tree.children_vec(slider_root);
                (children[0], children[1], children[2])
            },
            (NodeId::default(), NodeId::default(), NodeId::default()),
        );
    let lo_b: Rect = app.get_scene().node_screen_bounds(lo_badge_id).unwrap();
    let hi_b: Rect = app.get_scene().node_screen_bounds(hi_badge_id).unwrap();
    assert!(lo_b.right() < hi_b.get_x());
    let bounds: Rect = app.get_scene().node_screen_bounds(slider_track).unwrap();
    let (track_x, track_w): (f32, f32) = EuvRangeSlider::track_span(bounds);
    let mid_y: f32 = bounds.get_y() + bounds.get_height() * 0.5;
    dispatch_pointer_on(
        &app,
        slider_track,
        EventKind::PointerDown(Point::new(track_x, mid_y)),
    );
    dispatch_pointer_on(
        &app,
        slider_track,
        EventKind::PointerMove(Point::new(track_x + track_w * 0.35, mid_y)),
    );
    dispatch_pointer_on(
        &app,
        slider_track,
        EventKind::PointerUp(Point::new(track_x + track_w * 0.35, mid_y)),
    );
    let (lo_min, hi_min): (f32, f32) = range_sig.get_untracked();
    assert_eq!(lo_min, 0.0);
    assert!((hi_min - 35.0).abs() <= 1.0);
    let _: bool = range_sig.set((100.0, 100.0));
    let _: FrameStats = app.step_frame().unwrap();
    dispatch_pointer_on(
        &app,
        slider_track,
        EventKind::PointerDown(Point::new(track_x + track_w, mid_y)),
    );
    dispatch_pointer_on(
        &app,
        slider_track,
        EventKind::PointerMove(Point::new(track_x + track_w * 0.65, mid_y)),
    );
    dispatch_pointer_on(
        &app,
        slider_track,
        EventKind::PointerUp(Point::new(track_x + track_w * 0.65, mid_y)),
    );
    let (lo_max, hi_max): (f32, f32) = range_sig.get_untracked();
    assert!((lo_max - 65.0).abs() <= 1.0);
    assert_eq!(hi_max, 100.0);
    let _: bool = range_sig.set((50.0, 50.0));
    let _: FrameStats = app.step_frame().unwrap();
    let mid_x: f32 = track_x + track_w * 0.5;
    dispatch_pointer_on(
        &app,
        slider_track,
        EventKind::PointerDown(Point::new(mid_x, mid_y)),
    );
    assert_eq!(range_sig.get_untracked(), (50.0, 50.0));
    dispatch_pointer_on(
        &app,
        slider_track,
        EventKind::PointerMove(Point::new(mid_x + track_w * 0.2, mid_y)),
    );
    dispatch_pointer_on(
        &app,
        slider_track,
        EventKind::PointerUp(Point::new(mid_x + track_w * 0.2, mid_y)),
    );
    let (lo_r, hi_r): (f32, f32) = range_sig.get_untracked();
    assert_eq!(lo_r, 50.0);
    assert!((hi_r - 70.0).abs() <= 1.0);
    let _: bool = range_sig.set((50.0, 50.0));
    let _: FrameStats = app.step_frame().unwrap();
    dispatch_pointer_on(
        &app,
        slider_track,
        EventKind::PointerDown(Point::new(mid_x, mid_y)),
    );
    assert_eq!(range_sig.get_untracked(), (50.0, 50.0));
    dispatch_pointer_on(
        &app,
        slider_track,
        EventKind::PointerMove(Point::new(mid_x - track_w * 0.2, mid_y)),
    );
    dispatch_pointer_on(
        &app,
        slider_track,
        EventKind::PointerUp(Point::new(mid_x - track_w * 0.2, mid_y)),
    );
    let (lo_l, hi_l): (f32, f32) = range_sig.get_untracked();
    assert!((lo_l - 30.0).abs() <= 1.0);
    assert_eq!(hi_l, 50.0);
    let _: bool = range_sig.set((0.0, 0.0));
    trigger_key_on(&app, slider_track, KeyCode::ArrowRight);
    assert_eq!(range_sig.get_untracked(), (0.0, 1.0));
    let _: bool = range_sig.set((100.0, 100.0));
    trigger_key_on(&app, slider_track, KeyCode::ArrowLeft);
    assert_eq!(range_sig.get_untracked(), (99.0, 100.0));
    let _: bool = range_sig.set((50.0, 50.0));
    trigger_key_on(&app, slider_track, KeyCode::ArrowRight);
    assert_eq!(range_sig.get_untracked(), (50.0, 51.0));
    let _: bool = range_sig.set((50.0, 50.0));
    trigger_key_on(&app, slider_track, KeyCode::ArrowLeft);
    assert_eq!(range_sig.get_untracked(), (49.0, 50.0));
}

#[test]
fn floating_portal_dropdowns_never_displace_siblings_or_leave_collapse_blanks() {
    ReactiveRuntime::reset();
    let _: usize = EuvOverlayStack::dismiss_all();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let range_sig: Signal<EuvDateRange> = Signal::new(EuvDateRange::default());
    let date_open: Signal<bool> = Signal::new(false);
    let auto_val: Signal<String> = Signal::new(String::new());
    let mention_val: Signal<String> = Signal::new(String::new());
    let nav_active: Signal<Option<usize>> = Signal::new(None);
    let sib_after_date: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sib_after_auto: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sib_after_mention: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sib_after_nav: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let s1: Rc<Cell<NodeId>> = Rc::clone(&sib_after_date);
    let s2: Rc<Cell<NodeId>> = Rc::clone(&sib_after_auto);
    let s3: Rc<Cell<NodeId>> = Rc::clone(&sib_after_mention);
    let s4: Rc<Cell<NodeId>> = Rc::clone(&sib_after_nav);
    let mut app: App = headless_test_app();
    let mount_fn = move || -> NodeId {
        let date_node: NodeId = EuvDateRangePicker::new(range_sig, date_open, tok).mount();
        let auto_node: NodeId = EuvAutocomplete::new(
            auto_val,
            vec!["Alpha".to_string(), "Beta".to_string(), "Gamma".to_string()],
            tok,
        )
        .placeholder("Auto query")
        .mount();
        let mention_node: NodeId = EuvMentionInput::new(
            mention_val,
            vec![
                EuvMentionCandidate::new("alice".to_string(), "Alice".to_string()),
                EuvMentionCandidate::new("bob".to_string(), "Bob".to_string()),
            ],
            tok,
        )
        .placeholder("Mention box")
        .mount();
        let nav_node: NodeId = EuvNavigationMenu::new(
            vec![
                ("Core".to_string(), "Core runtime details.".to_string()),
                ("UI".to_string(), "Floating portal UI.".to_string()),
            ],
            nav_active,
            tok,
        )
        .mount();
        let marker_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(24.0))
        };
        let wrap_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
        };
        let mut m1: NodeId = NodeId::default();
        let mut m2: NodeId = NodeId::default();
        let mut m3: NodeId = NodeId::default();
        let mut m4: NodeId = NodeId::default();
        let root: NodeId = view! {
            column {
                style: wrap_st
                { date_node }
                view { node_ref: m1 style: marker_st text { "After Date" } }
                { auto_node }
                view { node_ref: m2 style: marker_st text { "After Auto" } }
                { mention_node }
                view { node_ref: m3 style: marker_st text { "After Mention" } }
                { nav_node }
                view { node_ref: m4 style: marker_st text { "After Nav" } }
            }
        };
        s1.set(m1);
        s2.set(m2);
        s3.set(m3);
        s4.set(m4);
        root
    };
    let _: NodeId = app.mount(mount_fn);
    let _: FrameStats = app.step_frame().expect("baseline frame");
    fn read_y(a: &App, id: NodeId) -> f32 {
        a.get_scene().with_read(
            |tree: &SceneTree| tree.node_screen_bounds(id).unwrap_or_default().get_y(),
            0.0,
        )
    }
    let y0: [f32; 4] = [
        read_y(&app, sib_after_date.get()),
        read_y(&app, sib_after_auto.get()),
        read_y(&app, sib_after_mention.get()),
        read_y(&app, sib_after_nav.get()),
    ];
    let _: bool = date_open.set(true);
    let _: FrameStats = app.step_frame().expect("date open frame");
    assert!((read_y(&app, sib_after_date.get()) - y0[0]).abs() <= 0.5);
    let _: bool = date_open.set(false);
    let _: FrameStats = app
        .step_game_frame(1.0 / 60.0)
        .expect("date mid-close frame");
    assert!((read_y(&app, sib_after_date.get()) - y0[0]).abs() <= 0.5);
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("date close settle");
    }
    assert!((read_y(&app, sib_after_date.get()) - y0[0]).abs() <= 0.5);
    let auto_input: NodeId = find_node_by_a11y_label(&app, "Auto query");
    trigger_key_on(&app, auto_input, KeyCode::ArrowDown);
    let _: FrameStats = app.step_frame().expect("auto open frame");
    assert!((read_y(&app, sib_after_auto.get()) - y0[1]).abs() <= 0.5);
    trigger_key_on(&app, auto_input, KeyCode::Escape);
    let _: FrameStats = app
        .step_game_frame(1.0 / 60.0)
        .expect("auto mid-close frame");
    assert!((read_y(&app, sib_after_auto.get()) - y0[1]).abs() <= 0.5);
    let mention_input: NodeId = find_node_by_a11y_label(&app, "Mention box");
    dispatch_pointer_on(&app, mention_input, EventKind::Change("Hi @al".to_string()));
    let _: FrameStats = app.step_frame().expect("mention open frame");
    assert!((read_y(&app, sib_after_mention.get()) - y0[2]).abs() <= 0.5);
    trigger_key_on(&app, mention_input, KeyCode::Escape);
    let _: FrameStats = app
        .step_game_frame(1.0 / 60.0)
        .expect("mention mid-close frame");
    assert!((read_y(&app, sib_after_mention.get()) - y0[2]).abs() <= 0.5);
    let _: bool = nav_active.set(Some(0));
    let _: FrameStats = app.step_frame().expect("nav open frame");
    assert!((read_y(&app, sib_after_nav.get()) - y0[3]).abs() <= 0.5);
    let _: bool = nav_active.set(None);
    let _: FrameStats = app
        .step_game_frame(1.0 / 60.0)
        .expect("nav mid-close frame");
    assert!((read_y(&app, sib_after_nav.get()) - y0[3]).abs() <= 0.5);
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("nav close settle");
    }
    assert!((read_y(&app, sib_after_nav.get()) - y0[3]).abs() <= 0.5);
    let _: usize = EuvOverlayStack::dismiss_all();
    ReactiveRuntime::reset();
}

#[test]
fn input_otp_uses_real_input_for_typing_paste_backspace_arrows_and_ime() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let otp_sig: Signal<String> = Signal::new("12".to_string());
    let otp_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sib_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let otp_cap: Rc<Cell<NodeId>> = Rc::clone(&otp_ref);
    let sib_cap: Rc<Cell<NodeId>> = Rc::clone(&sib_ref);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(400, 300).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("otp app");
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(move || {
        let otp_node: NodeId = EuvInputOtp::new(otp_sig, 6, tokens).mount();
        let sib_st: Style = style! {
            Width::Size(Length::Number(120.0))
            Height::Size(Length::Number(32.0))
        };
        let sib_node: NodeId = view! {
            row {
                style: sib_st
                text { "After OTP" }
            }
        };
        otp_cap.set(otp_node);
        sib_cap.set(sib_node);
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(12.0))
            Space::Gap(Length::Number(SPACE_MD))
        };
        view! {
            column {
                style: col_st
                { otp_node }
                { sib_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("otp frame 1");
    let otp_root: NodeId = otp_ref.get();
    let (otp_input, slot_nodes, otp_bounds, sib_bounds, inp_bounds): (
        NodeId,
        Vec<NodeId>,
        Rect,
        Rect,
        Rect,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let kids: Vec<NodeId> = tree.children_vec(otp_root);
            let input_id: NodeId = *kids.last().unwrap();
            let slots: Vec<NodeId> = kids[..kids.len() - 1].to_vec();
            assert!(matches!(
                tree.get_node(input_id).unwrap().get_kind(),
                NodeKind::Input(_)
            ));
            assert!(tree.is_node_visible(input_id));
            (
                input_id,
                slots,
                tree.node_screen_bounds(otp_root).unwrap(),
                tree.node_screen_bounds(sib_ref.get()).unwrap(),
                tree.node_screen_bounds(input_id).unwrap(),
            )
        },
        (
            NodeId::default(),
            Vec::new(),
            Rect::default(),
            Rect::default(),
            Rect::default(),
        ),
    );
    assert_eq!(slot_nodes.len(), 6);
    assert!(inp_bounds.bottom() <= sib_bounds.get_y() + 0.5);
    assert_eq!(
        tokens
            .get_palette()
            .get_ring()
            .multiply_alpha(OTP_INPUT_OPACITY)
            .get_alpha(),
        0
    );
    let click_pt: Point = Point::new(
        otp_bounds.get_x() + 16.0,
        otp_bounds.get_y() + otp_bounds.get_height() * 0.5,
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(click_pt.get_x(), click_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(click_pt.get_x(), click_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().expect("otp focus");
    app.get_scene().with_read(
        |tree: &SceneTree| {
            assert_eq!(tree.get_focus().focused_node(), Some(otp_input));
            let active_border: Color = tree
                .get_node(slot_nodes[2])
                .unwrap()
                .style_ref()
                .get_paint()
                .get_border()
                .get_color();
            assert_eq!(active_border, tokens.get_palette().get_ring());
            let caret_now: usize = match tree.get_node(otp_input).unwrap().get_kind() {
                NodeKind::Input(inp) => inp.get_caret(),
                _ => 0,
            };
            assert_eq!(caret_now, 2);
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::TextInput(wid, "a3".to_string()));
    let _: FrameStats = app.step_frame().expect("otp type");
    assert_eq!(otp_sig.get_untracked(), "123");
    app.dispatch_window_event(WindowEvent::TextInput(wid, "x".to_string()));
    let _: FrameStats = app.step_frame().expect("otp invalid char");
    assert_eq!(otp_sig.get_untracked(), "123");
    let raw_after_invalid: String = app.get_scene().with_read(
        |tree: &SceneTree| match tree.get_node(otp_input).unwrap().get_kind() {
            NodeKind::Input(inp) => inp.get_value().clone(),
            _ => String::new(),
        },
        String::new(),
    );
    assert_eq!(raw_after_invalid, "123");
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowLeft, Modifiers::default(), false),
    ));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Backspace, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().expect("otp arrow backspace");
    assert_eq!(otp_sig.get_untracked(), "13");
    let reclick_pt: Point = Point::new(
        otp_bounds.get_x() + 56.0,
        otp_bounds.get_y() + otp_bounds.get_height() * 0.5,
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(reclick_pt.get_x(), reclick_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(reclick_pt.get_x(), reclick_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().expect("otp reclick");
    let caret_reclick: usize = app.get_scene().with_read(
        |tree: &SceneTree| match tree.get_node(otp_input).unwrap().get_kind() {
            NodeKind::Input(inp) => inp.get_caret(),
            _ => 0,
        },
        0,
    );
    assert_eq!(caret_reclick, 2);
    let ctrl_mod: Modifiers = Modifiers::new(false, true, false, false);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('a'), ctrl_mod, false),
    ));
    app.dispatch_window_event(WindowEvent::TextInput(wid, "98-76 54 32".to_string()));
    let _: FrameStats = app.step_frame().expect("otp paste");
    assert_eq!(otp_sig.get_untracked(), "987654");
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Backspace, Modifiers::default(), false),
    ));
    app.dispatch_window_event(WindowEvent::Ime(
        wid,
        ImeEvent::Preedit("0".to_string(), Some((1, 1))),
    ));
    app.dispatch_window_event(WindowEvent::Ime(wid, ImeEvent::Commit("0".to_string())));
    let _: FrameStats = app.step_frame().expect("otp ime commit");
    assert_eq!(otp_sig.get_untracked(), "987650");
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(380.0, 280.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(380.0, 280.0),
    ));
    let _: FrameStats = app.step_frame().expect("otp blur");
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let blurred_border: Color = tree
                .get_node(slot_nodes[5])
                .unwrap()
                .style_ref()
                .get_paint()
                .get_border()
                .get_color();
            assert_eq!(blurred_border, tokens.get_palette().get_border());
        },
        (),
    );
    ReactiveRuntime::reset();
}

#[test]
fn number_input_uses_real_input_for_typing_validation_keys_blur_and_steppers() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let pos_sig: Signal<i64> = Signal::new(5);
    let neg_sig: Signal<i64> = Signal::new(0);
    let pos_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let neg_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let pos_cap: Rc<Cell<NodeId>> = Rc::clone(&pos_ref);
    let neg_cap: Rc<Cell<NodeId>> = Rc::clone(&neg_ref);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(400, 300).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("number app");
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(move || {
        let pos_node: NodeId = EuvNumberInput::new(pos_sig, tokens)
            .range(0, 20)
            .step(2)
            .mount();
        let neg_node: NodeId = EuvNumberInput::new(neg_sig, tokens)
            .range(-10, 10)
            .step(1)
            .mount();
        pos_cap.set(pos_node);
        neg_cap.set(neg_node);
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(12.0))
            Space::Gap(Length::Number(SPACE_MD))
        };
        view! {
            column {
                style: col_st
                { pos_node }
                { neg_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("num frame 1");
    fn read_input_str(app: &App, nid: NodeId) -> String {
        app.get_scene().with_read(
            |tree: &SceneTree| match tree.get_node(nid).unwrap().get_kind() {
                NodeKind::Input(inp) => inp.get_value().clone(),
                _ => String::new(),
            },
            String::new(),
        )
    }
    fn click_center(app: &mut App, wid: WindowId, nid: NodeId) {
        let b: Rect = app.get_scene().with_read(
            |tree: &SceneTree| tree.node_screen_bounds(nid).unwrap(),
            Rect::default(),
        );
        let cx: f32 = b.get_x() + b.get_width() * 0.5;
        let cy: f32 = b.get_y() + b.get_height() * 0.5;
        app.dispatch_window_event(WindowEvent::PointerDown(wid, PointerEvent::mouse(cx, cy)));
        app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(cx, cy)));
        let _: FrameStats = app.step_frame().expect("click frame");
    }
    let (pos_kids, neg_input): (Vec<NodeId>, NodeId) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let pk: Vec<NodeId> = tree.children_vec(pos_ref.get());
            let nk: Vec<NodeId> = tree.children_vec(neg_ref.get());
            assert!(matches!(
                tree.get_node(pk[1]).unwrap().get_kind(),
                NodeKind::Input(_)
            ));
            (pk, nk[1])
        },
        (Vec::new(), NodeId::default()),
    );
    let ctrl_mod: Modifiers = Modifiers::new(false, true, false, false);
    click_center(&mut app, wid, pos_kids[1]);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('a'), ctrl_mod, false),
    ));
    app.dispatch_window_event(WindowEvent::TextInput(wid, "-1a4".to_string()));
    let _: FrameStats = app.step_frame().expect("num type");
    assert_eq!(pos_sig.get_untracked(), 14);
    assert_eq!(read_input_str(&app, pos_kids[1]), "14");
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowUp, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().expect("num up");
    assert_eq!(pos_sig.get_untracked(), 16);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowDown, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().expect("num down");
    assert_eq!(pos_sig.get_untracked(), 14);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('a'), ctrl_mod, false),
    ));
    app.dispatch_window_event(WindowEvent::TextInput(wid, "99".to_string()));
    let _: FrameStats = app.step_frame().expect("num clamp");
    assert_eq!(pos_sig.get_untracked(), 20);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Enter, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().expect("num enter");
    assert_eq!(read_input_str(&app, pos_kids[1]), "20");
    click_center(&mut app, wid, pos_kids[0]);
    assert_eq!(pos_sig.get_untracked(), 18);
    assert_eq!(read_input_str(&app, pos_kids[1]), "18");
    click_center(&mut app, wid, pos_kids[2]);
    assert_eq!(pos_sig.get_untracked(), 20);
    click_center(&mut app, wid, pos_kids[1]);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('a'), ctrl_mod, false),
    ));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Backspace, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().expect("num clear");
    assert_eq!(pos_sig.get_untracked(), 20);
    click_center(&mut app, wid, neg_input);
    assert_eq!(read_input_str(&app, pos_kids[1]), "20");
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('a'), ctrl_mod, false),
    ));
    app.dispatch_window_event(WindowEvent::TextInput(wid, "-".to_string()));
    let _: FrameStats = app.step_frame().expect("num minus draft");
    assert_eq!(neg_sig.get_untracked(), 0);
    assert_eq!(read_input_str(&app, neg_input), "-");
    app.dispatch_window_event(WindowEvent::TextInput(wid, "7".to_string()));
    let _: FrameStats = app.step_frame().expect("num negative");
    assert_eq!(neg_sig.get_untracked(), -7);
    assert_eq!(read_input_str(&app, neg_input), "-7");
    ReactiveRuntime::reset();
}

#[test]
fn autocomplete_mention_backdrop_and_scroll_containers_enforce_scroll_containment() {
    ReactiveRuntime::reset();
    let _: usize = EuvOverlayStack::dismiss_all();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut app: App = headless_test_app();
    let wid: WindowId = app.get_window_state().get_id();
    let page_scroll_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let area_default_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let vlist_default_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let area_contained_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let vlist_contained_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let page_out: Rc<Cell<NodeId>> = Rc::clone(&page_scroll_cell);
    let area_def_out: Rc<Cell<NodeId>> = Rc::clone(&area_default_cell);
    let vlist_def_out: Rc<Cell<NodeId>> = Rc::clone(&vlist_default_cell);
    let area_con_out: Rc<Cell<NodeId>> = Rc::clone(&area_contained_cell);
    let vlist_con_out: Rc<Cell<NodeId>> = Rc::clone(&vlist_contained_cell);
    let auto_val: Signal<String> = Signal::new("Al".to_string());
    let mention_val: Signal<String> = Signal::new("Ping @al".to_string());
    let vlist_def_scroll: Signal<f32> = Signal::new(0.0);
    let vlist_con_scroll: Signal<f32> = Signal::new(0.0);
    let _: NodeId = app.mount(move || {
        let auto_node: NodeId = EuvAutocomplete::new(
            auto_val,
            vec!["Alpha".to_string(), "Alpine".to_string()],
            tokens,
        )
        .open_on_empty(true)
        .mount();
        let mention_node: NodeId = EuvMentionInput::new(
            mention_val,
            vec![EuvMentionCandidate::new(
                "alice".to_string(),
                "Alice".to_string(),
            )],
            tokens,
        )
        .mount();
        let spacer_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(1200.0))
        };
        let area_child_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(480.0))
        };
        let area_def_child: NodeId = view! {
            column {
                style: area_child_st
            }
        };
        let area_con_child: NodeId = view! {
            column {
                style: area_child_st
            }
        };
        let area_default: NodeId = EuvScrollArea::new(tokens)
            .style(style! {
                Height::Size(Length::Number(60.0))
            })
            .children(vec![area_def_child])
            .render();
        let area_contained: NodeId = EuvScrollArea::new(tokens)
            .contain_scroll(true)
            .style(style! {
                Height::Size(Length::Number(120.0))
            })
            .children(vec![area_con_child])
            .render();
        let vlist_def_handle: EuvVirtualListHandle =
            EuvVirtualList::new(20, 24.0, vlist_def_scroll, tokens)
                .viewport_height(60.0)
                .mount_with_handle(|idx: usize| {
                    let row_st: Style = style! {
                        Height::Size(Length::Number(24.0))
                    };
                    view! {
                        row {
                            style: row_st
                            text { { format!("Def {idx}") } }
                        }
                    }
                });
        let vlist_con_handle: EuvVirtualListHandle =
            EuvVirtualList::new(40, 24.0, vlist_con_scroll, tokens)
                .viewport_height(120.0)
                .contain_scroll(true)
                .mount_with_handle(|idx: usize| {
                    let row_st: Style = style! {
                        Height::Size(Length::Number(24.0))
                    };
                    view! {
                        row {
                            style: row_st
                            text { { format!("Item {idx}") } }
                        }
                    }
                });
        let vlist_default: NodeId = vlist_def_handle.root();
        let vlist_contained: NodeId = vlist_con_handle.root();
        let page_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(800.0))
            Height::Size(Length::Number(640.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        let mut page_scroll: NodeId = NodeId::default();
        let root: NodeId = view! {
            scroll {
                node_ref: page_scroll
                style: page_st
                { auto_node }
                { mention_node }
                { area_default }
                { vlist_default }
                { area_contained }
                { vlist_contained }
                column {
                    style: spacer_st
                }
            }
        };
        page_out.set(page_scroll);
        area_def_out.set(area_default);
        vlist_def_out.set(vlist_default);
        area_con_out.set(area_contained);
        vlist_con_out.set(vlist_contained);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let page_scroll: NodeId = page_scroll_cell.get();
    let area_default: NodeId = area_default_cell.get();
    let vlist_default: NodeId = vlist_default_cell.get();
    let area_contained: NodeId = area_contained_cell.get();
    let vlist_contained: NodeId = vlist_contained_cell.get();
    let (area_def_stops, vlist_def_stops, area_con_stops, vlist_con_stops): (
        bool,
        bool,
        bool,
        bool,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let ad: bool = tree.get_node(area_default).is_some_and(|n: &SceneNode| {
                n.style_ref().get_paint().get_stop_scroll_propagation()
            });
            let vd: bool = tree.get_node(vlist_default).is_some_and(|n: &SceneNode| {
                n.style_ref().get_paint().get_stop_scroll_propagation()
            });
            let ac: bool = tree.get_node(area_contained).is_some_and(|n: &SceneNode| {
                n.style_ref().get_paint().get_stop_scroll_propagation()
            });
            let vc: bool = tree.get_node(vlist_contained).is_some_and(|n: &SceneNode| {
                n.style_ref().get_paint().get_stop_scroll_propagation()
            });
            (ad, vd, ac, vc)
        },
        (true, true, false, false),
    );
    assert!(!area_def_stops);
    assert!(!vlist_def_stops);
    assert!(area_con_stops);
    assert!(vlist_con_stops);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(720.0, 560.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 120.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let page_y_mention_open: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(page_scroll)
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                .unwrap_or(-1.0)
        },
        -1.0,
    );
    assert!(page_y_mention_open.abs() <= 0.01);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(720.0, 560.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(720.0, 560.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let auto_input: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut stack: Vec<NodeId> = vec![tree.get_root()];
            while let Some(id) = stack.pop() {
                if let Some(n) = tree.get_node(id) {
                    if matches!(n.get_kind(), NodeKind::Input(s) if s.get_value() == "Al") {
                        return id;
                    }
                    for child in tree.children_iter(id) {
                        stack.push(child);
                    }
                }
            }
            NodeId::default()
        },
        NodeId::default(),
    );
    click_node_with_pointer(&mut app, auto_input);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowDown, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(720.0, 560.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 120.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let page_y_auto_open: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(page_scroll)
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                .unwrap_or(-1.0)
        },
        -1.0,
    );
    assert!(page_y_auto_open.abs() <= 0.01);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(720.0, 560.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(720.0, 560.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let (area_rect, vlist_rect): (Rect, Rect) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.node_screen_bounds(area_contained).unwrap_or_default(),
                tree.node_screen_bounds(vlist_contained).unwrap_or_default(),
            )
        },
        (Rect::default(), Rect::default()),
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(
            area_rect.get_x() + area_rect.get_width() * 0.5,
            area_rect.get_y() + area_rect.get_height() * 0.5,
        ),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 1000.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let (area_con_y, page_y_after_area): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let ay: f32 = tree
                .get_node(area_contained)
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                .unwrap_or(-1.0);
            let py: f32 = tree
                .get_node(page_scroll)
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                .unwrap_or(-1.0);
            (ay, py)
        },
        (-1.0, -1.0),
    );
    assert!(area_con_y > 100.0);
    assert!(page_y_after_area.abs() <= 0.01);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(
            vlist_rect.get_x() + vlist_rect.get_width() * 0.5,
            vlist_rect.get_y() + vlist_rect.get_height() * 0.5,
        ),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 1500.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let page_y_after_vlist: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(page_scroll)
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                .unwrap_or(-1.0)
        },
        -1.0,
    );
    assert!(vlist_con_scroll.get_untracked() > 100.0);
    assert!(page_y_after_vlist.abs() <= 0.01);
    ReactiveRuntime::reset();
}

#[test]
fn transfer_select_all_and_bidirectional_move_handlers_cover_disabled_and_empty_paths() {
    ReactiveRuntime::reset();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let target_keys: Signal<Vec<String>> = Signal::new(vec!["k3".to_string()]);
    let mut app: App = headless_test_app();
    let root_id: NodeId = app.mount(move || {
        view! {
            EuvTransfer {
                items: vec![
                    EuvTransferItem::new("k1".to_string(), "Alpha".to_string()),
                    EuvTransferItem::new("k2".to_string(), "Beta".to_string()),
                    EuvTransferItem::new("k3".to_string(), "Gamma".to_string()),
                    EuvTransferItem::new("k4".to_string(), "Locked".to_string()).disabled(true),
                ]
                target_keys: target_keys
                source_title: "SourcePane".to_string()
                target_title: "TargetPane".to_string()
                tokens: tok
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let src_all: NodeId = find_node_by_a11y_label(&app, "SourcePane");
    let tgt_all: NodeId = find_node_by_a11y_label(&app, "TargetPane");
    let (move_right, move_left): (NodeId, NodeId) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let cols: Vec<NodeId> = tree.children_vec(root_id);
            let btns: Vec<NodeId> = tree.children_vec(cols[1]);
            (btns[0], btns[1])
        },
        (NodeId::default(), NodeId::default()),
    );
    assert_ne!(src_all, NodeId::default());
    assert_ne!(tgt_all, NodeId::default());
    assert_ne!(move_right, NodeId::default());
    assert_ne!(move_left, NodeId::default());
    trigger_click_on(&app, src_all);
    let _: FrameStats = app.step_frame().unwrap();
    trigger_click_on(&app, src_all);
    let _: FrameStats = app.step_frame().unwrap();
    trigger_click_on(&app, src_all);
    trigger_click_on(&app, move_right);
    let _: FrameStats = app.step_frame().unwrap();
    let after_right: Vec<String> = target_keys.get_untracked();
    assert!(after_right.contains(&"k1".to_string()));
    assert!(after_right.contains(&"k2".to_string()));
    assert!(after_right.contains(&"k3".to_string()));
    assert!(!after_right.contains(&"k4".to_string()));
    trigger_click_on(&app, src_all);
    let _: FrameStats = app.step_frame().unwrap();
    trigger_click_on(&app, tgt_all);
    let _: FrameStats = app.step_frame().unwrap();
    trigger_click_on(&app, tgt_all);
    let _: FrameStats = app.step_frame().unwrap();
    trigger_click_on(&app, tgt_all);
    trigger_click_on(&app, move_left);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(target_keys.get_untracked().is_empty());
    trigger_click_on(&app, tgt_all);
    let _: FrameStats = app.step_frame().unwrap();
    ReactiveRuntime::reset();
}
