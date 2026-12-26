use super::*;

/// Builds the hierarchical option tree for `EuvCascader` in `/kit-gallery`.
///
/// # Returns
///
/// - `Vec<EuvCascaderOption>` - Three-level region/cluster/node hierarchy.
#[must_use]
fn build_kit_cascader_options() -> Vec<EuvCascaderOption> {
    let us_west: EuvCascaderOption =
        EuvCascaderOption::new(KIT_CASC_US_WEST.to_string(), "US West".to_string())
            .child(EuvCascaderOption::new(
                KIT_CASC_SFO_A.to_string(),
                "SFO Metal-A".to_string(),
            ))
            .child(EuvCascaderOption::new(
                "pdx-b".to_string(),
                "PDX Vulkan-B".to_string(),
            ));
    let eu_central: EuvCascaderOption =
        EuvCascaderOption::new("eu-central".to_string(), "EU Central".to_string()).child(
            EuvCascaderOption::new("fra-a".to_string(), "FRA Edge-A".to_string()),
        );
    vec![
        EuvCascaderOption::new(KIT_CASC_AMERICAS.to_string(), "Americas".to_string())
            .child(us_west),
        EuvCascaderOption::new("europe".to_string(), "Europe".to_string()).child(eu_central),
    ]
}

/// Builds the initial enterprise Kanban columns for `EuvKanbanBoard`.
///
/// # Returns
///
/// - `Vec<EuvKanbanColumn>` - Three workflow columns with WIP limits and priority badges.
#[must_use]
fn build_kit_kanban_columns() -> Vec<EuvKanbanColumn> {
    let backlog: EuvKanbanColumn =
        EuvKanbanColumn::new("backlog".to_string(), "Backlog".to_string())
            .wip_limit(Some(4))
            .card(
                EuvKanbanCard::new("k-1".to_string(), "WebGPU Indirect Draw".to_string())
                    .description("Batch meshlet culling passes in unified WGSL compute.")
                    .priority(EuvKanbanPriority::Medium)
                    .assignee("AL")
                    .tags(vec!["GPU".to_string(), "Meshlet".to_string()]),
            );
    let in_prog: EuvKanbanColumn =
        EuvKanbanColumn::new("progress".to_string(), "In Progress".to_string())
            .wip_limit(Some(2))
            .card(
                EuvKanbanCard::new("k-2".to_string(), "SVGF Temporal Reuse".to_string())
                    .description("Edge-stopping A-Trous denoising at 60Hz.")
                    .priority(EuvKanbanPriority::High)
                    .assignee("MK")
                    .tags(vec!["Raytrace".to_string()]),
            );
    let verified: EuvKanbanColumn =
        EuvKanbanColumn::new("verified".to_string(), KIT_STATUS_VERIFIED.to_string())
            .wip_limit(Some(5))
            .card(
                EuvKanbanCard::new("k-3".to_string(), "34-Theme WCAG Audit".to_string())
                    .description("Zero overlap and >= 4.5:1 contrast on 26 routes.")
                    .priority(EuvKanbanPriority::Urgent)
                    .assignee("EV")
                    .tags(vec!["UI".to_string(), "QA".to_string()]),
            );
    vec![backlog, in_prog, verified]
}

/// Builds the initial `EuvDataGrid` column definitions and sample rows.
///
/// # Returns
///
/// - `(Vec<EuvDataGridColumn>, Vec<Vec<String>>)` - Schema columns and matrix rows.
#[must_use]
fn build_kit_datagrid_data() -> (Vec<EuvDataGridColumn>, Vec<Vec<String>>) {
    let columns: Vec<EuvDataGridColumn> = vec![
        EuvDataGridColumn::new("module".to_string(), "Module".to_string()).width(150.0),
        EuvDataGridColumn::new("category".to_string(), "Category".to_string()).width(120.0),
        EuvDataGridColumn::new("tests".to_string(), "Tests".to_string())
            .width(90.0)
            .numeric(true),
        EuvDataGridColumn::new("status".to_string(), "Status".to_string()).width(110.0),
    ];
    let ok_lbl: String = KIT_STATUS_VERIFIED.to_string();
    let rows: Vec<Vec<String>> = vec![
        vec![
            KIT_MOD_FORMS.to_string(),
            "UI Forms".to_string(),
            "10".to_string(),
            ok_lbl.clone(),
        ],
        vec![
            "layout_kit".to_string(),
            "UI Layout".to_string(),
            "10".to_string(),
            ok_lbl.clone(),
        ],
        vec![
            KIT_MOD_DATA.to_string(),
            "Enterprise".to_string(),
            "10".to_string(),
            ok_lbl.clone(),
        ],
        vec![
            "streaming_md".to_string(),
            "AI / Dev".to_string(),
            "8".to_string(),
            ok_lbl.clone(),
        ],
        vec![
            KIT_MOD_RAYTRACE.to_string(),
            "3D Engine".to_string(),
            "9".to_string(),
            ok_lbl.clone(),
        ],
        vec![
            "fluid_kit".to_string(),
            "Physics".to_string(),
            "9".to_string(),
            ok_lbl.clone(),
        ],
        vec![
            "light_rig".to_string(),
            "Atmosphere".to_string(),
            "9".to_string(),
            ok_lbl.clone(),
        ],
        vec![
            "algorithms".to_string(),
            "AI / Nav".to_string(),
            "20".to_string(),
            ok_lbl,
        ],
    ];
    (columns, rows)
}

/// Mounts the `/kit-gallery` Enterprise UI Component Gallery composed 100% from `euv-ui` components.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted `/kit-gallery` showcase page handle.
pub(crate) fn mount_kit_gallery_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let validator: EuvFormValidator = EuvFormValidator::new();
    let email_sig: Signal<String> = Signal::new(KIT_FIELD_EMAIL_INIT.to_string());
    let slug_sig: Signal<String> = Signal::new(KIT_FIELD_SLUG_INIT.to_string());
    let _: Signal<Option<String>> = validator.register_field(
        KIT_FIELD_EMAIL_KEY,
        email_sig,
        vec![EuvValidationRule::Required, EuvValidationRule::Email],
    );
    let _: Signal<Option<String>> = validator.register_field(
        KIT_FIELD_SLUG_KEY,
        slug_sig,
        vec![
            EuvValidationRule::Required,
            EuvValidationRule::MinLen(4),
            EuvValidationRule::pattern(KIT_SLUG_PREFIX, "", "", KIT_SLUG_PATTERN_ERR),
        ],
    );
    let email_input: NodeId = view! {
        EuvInput {
            value: email_sig
            placeholder: KIT_FIELD_EMAIL_INIT.to_string()
            tokens: tokens
        }
    };
    let slug_input: NodeId = view! {
        EuvInput {
            value: slug_sig
            placeholder: KIT_FIELD_SLUG_INIT.to_string()
            tokens: tokens
        }
    };
    let email_field: NodeId = EuvFormField::new(KIT_FIELD_EMAIL_LABEL.to_string(), tokens)
        .required(true)
        .hint(KIT_FIELD_EMAIL_HINT)
        .error(validator.error_signal(KIT_FIELD_EMAIL_KEY))
        .validation_state(validator.state_signal(KIT_FIELD_EMAIL_KEY))
        .child(email_input)
        .mount();
    let slug_field: NodeId = EuvFormField::new(KIT_FIELD_SLUG_LABEL.to_string(), tokens)
        .required(true)
        .hint(KIT_FIELD_SLUG_HINT)
        .error(validator.error_signal(KIT_FIELD_SLUG_KEY))
        .validation_state(validator.state_signal(KIT_FIELD_SLUG_KEY))
        .child(slug_input)
        .mount();
    let validator_click: EuvFormValidator = validator.clone();
    let validate_btn: NodeId = view! {
        EuvButton {
            label: KIT_BTN_VALIDATE.to_string()
            tokens: tokens
            small()
            on_click: move |_: &Event| {
                let _: bool = validator_click.validate_all();
            }
        }
    };
    let form_card: NodeId = view! {
        EuvCard {
            title: KIT_SEC_FORMS_TITLE.to_string()
            tokens: tokens
            { email_field }
            { slug_field }
            EuvActionRow {
                { validate_btn }
            }
        }
    };
    let date_range_sig: Signal<EuvDateRange> = Signal::new(EuvDateRange::normalized(
        EuvCalendarDate::new(2026, 12, 1),
        EuvCalendarDate::new(2026, 12, 7),
    ));
    let date_open_sig: Signal<bool> = Signal::new(false);
    let date_picker: NodeId = EuvDateRangePicker::new(date_range_sig, date_open_sig, tokens)
        .anchor_today(EuvCalendarDate::new(2026, 12, 5))
        .mount();
    let range_slider_sig: Signal<(f32, f32)> = Signal::new((20.0, 80.0));
    let range_slider: NodeId = EuvRangeSlider::new(range_slider_sig, 0.0, 100.0, tokens)
        .step(5.0)
        .min_separation(10.0)
        .mount();
    let pickers_card: NodeId = view! {
        EuvCard {
            title: KIT_CARD_PICKERS_TITLE.to_string()
            tokens: tokens
            { date_picker }
            { range_slider }
        }
    };
    let upload_files_sig: Signal<Vec<EuvUploadFileItem>> = Signal::new(vec![
        EuvUploadFileItem::new(
            KIT_FILE_1_ID.to_string(),
            KIT_FILE_1_NAME.to_string(),
            4_280_320,
        )
        .progress(100)
        .status(EuvUploadStatus::Done),
        EuvUploadFileItem::new(
            KIT_FILE_2_ID.to_string(),
            KIT_FILE_2_NAME.to_string(),
            524_288,
        )
        .progress(64)
        .status(EuvUploadStatus::Uploading),
    ]);
    let file_upload_node: NodeId = EuvFileUpload::new(upload_files_sig, tokens)
        .prompt(KIT_UPLOAD_PROMPT)
        .on_retry(move |id: &str| {
            let _: bool = EuvFileUpload::retry_file(upload_files_sig, id);
        })
        .on_remove(move |id: &str| {
            let _: bool = EuvFileUpload::remove_file(upload_files_sig, id);
        })
        .mount();
    let upload_card: NodeId = view! {
        EuvCard {
            title: KIT_CARD_UPLOAD_TITLE.to_string()
            tokens: tokens
            { file_upload_node }
        }
    };
    let forms_grid: NodeId = EuvResponsiveGrid::new(tokens)
        .cols_compact(1)
        .cols_medium(2)
        .cols_expanded(2)
        .child(form_card)
        .child(pickers_card)
        .child(upload_card)
        .mount();
    let forms_section: NodeId = EuvSection::new(KIT_SEC_FORMS_TITLE.to_string(), tokens)
        .subtitle(KIT_SEC_FORMS_SUB)
        .child(forms_grid)
        .mount();
    let multi_sel: Signal<Vec<usize>> = Signal::new(vec![0, 1]);
    let multi_open: Signal<bool> = Signal::new(false);
    let multi_node: NodeId = EuvMultiSelect::new(
        KIT_PLATFORMS
            .iter()
            .map(|p: &&str| (*p).to_string())
            .collect(),
        multi_sel,
        multi_open,
        tokens,
    )
    .placeholder(KIT_MULTI_PLACEHOLDER)
    .mount();
    let rich_sel: Signal<String> = Signal::new(KIT_BACKEND_METAL.to_string());
    let rich_open: Signal<bool> = Signal::new(false);
    let rich_options: Vec<EuvRichSelectOption> = vec![
        EuvRichSelectOption::new(KIT_BACKEND_METAL.to_string(), "Apple Metal".to_string())
            .description("Direct macOS & iOS GPU command queue")
            .swatch(Color::hex(0x0EA5E9)),
        EuvRichSelectOption::new("vulkan".to_string(), "Vulkan 1.3".to_string())
            .description("Linux, Android & HarmonyOS hardware path")
            .swatch(Color::hex(0xEF4444)),
        EuvRichSelectOption::new("webgpu".to_string(), "WebGPU / WASM".to_string())
            .description("Zero-JS browser GPU pipeline")
            .swatch(Color::hex(0x8B5CF6)),
    ];
    let rich_node: NodeId = EuvRichSelect::new(rich_options, rich_sel, rich_open, tokens)
        .placeholder(KIT_RICH_PLACEHOLDER)
        .mount();
    let sel_card_1: NodeId = view! {
        EuvCard {
            title: KIT_CARD_SELECTORS_1.to_string()
            tokens: tokens
            { multi_node }
            { rich_node }
        }
    };
    let cascader_path: Signal<Vec<String>> = Signal::new(vec![
        KIT_CASC_AMERICAS.to_string(),
        KIT_CASC_US_WEST.to_string(),
        KIT_CASC_SFO_A.to_string(),
    ]);
    let cascader_open: Signal<bool> = Signal::new(false);
    let cascader_node: NodeId = EuvCascader::new(
        build_kit_cascader_options(),
        cascader_path,
        cascader_open,
        tokens,
    )
    .placeholder(KIT_CASCADER_PLACEHOLDER)
    .mount();
    let auto_val: Signal<String> = Signal::new(String::new());
    let auto_node: NodeId = EuvAutocomplete::new(
        auto_val,
        KIT_SUGGESTIONS
            .iter()
            .map(|s: &&str| (*s).to_string())
            .collect(),
        tokens,
    )
    .placeholder(KIT_AUTO_PLACEHOLDER)
    .mount();
    let search_val: Signal<String> = Signal::new(String::new());
    let search_node: NodeId = EuvSearchBar::new(search_val, tokens)
        .placeholder(KIT_SEARCH_PLACEHOLDER)
        .shortcut(KIT_SEARCH_SHORTCUT)
        .mount();
    let mention_val: Signal<String> = Signal::new(KIT_MENTION_INIT.to_string());
    let mention_candidates: Vec<EuvMentionCandidate> = vec![
        EuvMentionCandidate::new(
            KIT_MENTION_ALICE_ID.to_string(),
            KIT_MENTION_ALICE_NAME.to_string(),
        )
        .role(KIT_MENTION_ALICE_ROLE)
        .avatar(KIT_MENTION_ALICE_AVATAR),
        EuvMentionCandidate::new(
            KIT_MENTION_BOB_ID.to_string(),
            KIT_MENTION_BOB_NAME.to_string(),
        )
        .role(KIT_MENTION_BOB_ROLE)
        .avatar(KIT_MENTION_BOB_AVATAR),
        EuvMentionCandidate::new(
            KIT_MENTION_BOT_ID.to_string(),
            KIT_MENTION_BOT_NAME.to_string(),
        )
        .role(KIT_MENTION_BOT_ROLE)
        .avatar(KIT_MENTION_BOT_AVATAR),
    ];
    let mention_node: NodeId = EuvMentionInput::new(mention_val, mention_candidates, tokens)
        .placeholder(KIT_MENTION_PLACEHOLDER)
        .mount();
    let sel_card_2: NodeId = view! {
        EuvCard {
            title: KIT_CARD_SELECTORS_2.to_string()
            tokens: tokens
            { cascader_node }
            { auto_node }
            { search_node }
            { mention_node }
        }
    };
    let transfer_items: Vec<EuvTransferItem> = vec![
        EuvTransferItem::new(KIT_XFER_FORMS.to_string(), KIT_MOD_FORMS.to_string())
            .description("Validation, pickers & selectors"),
        EuvTransferItem::new("data".to_string(), KIT_MOD_DATA.to_string())
            .description("DataGrid, Kanban & Inspector"),
        EuvTransferItem::new("stream".to_string(), "streaming_md".to_string())
            .description("Incremental Markdown & Math"),
        EuvTransferItem::new("rt".to_string(), KIT_MOD_RAYTRACE.to_string())
            .description("PBR Path Tracing & SVGF"),
    ];
    let transfer_target: Signal<Vec<String>> =
        Signal::new(vec![KIT_XFER_FORMS.to_string(), "stream".to_string()]);
    let transfer_node: NodeId = EuvTransfer::new(transfer_items, transfer_target, tokens)
        .source_title(KIT_TRANSFER_SRC)
        .target_title(KIT_TRANSFER_DST)
        .mount();
    let transfer_card: NodeId = view! {
        EuvCard {
            title: KIT_CARD_TRANSFER_TITLE.to_string()
            tokens: tokens
            { transfer_node }
        }
    };
    let selectors_grid: NodeId = EuvResponsiveGrid::new(tokens)
        .cols_compact(1)
        .cols_medium(2)
        .cols_expanded(2)
        .child(sel_card_1)
        .child(sel_card_2)
        .mount();
    let selectors_section: NodeId = EuvSection::new(KIT_SEC_SELECTORS_TITLE.to_string(), tokens)
        .subtitle(KIT_SEC_SELECTORS_SUB)
        .child(selectors_grid)
        .child(transfer_card)
        .mount();
    let split_ratio: Signal<f32> = Signal::new(0.5);
    let split_left: NodeId = view! {
        EuvCard {
            title: KIT_SPLIT_LEFT_TITLE.to_string()
            subtitle: KIT_SPLIT_LEFT_SUB
            tokens: tokens
        }
    };
    let split_right: NodeId = view! {
        EuvCard {
            title: KIT_SPLIT_RIGHT_TITLE.to_string()
            subtitle: KIT_SPLIT_RIGHT_SUB
            tokens: tokens
        }
    };
    let split_pane_node: NodeId = EuvSplitPane::new(split_ratio, split_left, split_right, tokens)
        .orientation(EuvSplitOrientation::Horizontal)
        .mount();
    let masonry_node: NodeId = EuvMasonry::new(tokens)
        .cols_compact(1)
        .cols_medium(2)
        .cols_expanded(3)
        .child(view! {
            EuvCard {
                title: KIT_MASONRY_1_TITLE.to_string()
                subtitle: KIT_MASONRY_1_SUB
                tokens: tokens
            }
        })
        .child(view! {
            EuvCard {
                title: KIT_MASONRY_2_TITLE.to_string()
                subtitle: KIT_MASONRY_2_SUB
                tokens: tokens
            }
        })
        .child(view! {
            EuvCard {
                title: KIT_MASONRY_3_TITLE.to_string()
                subtitle: KIT_MASONRY_3_SUB
                tokens: tokens
            }
        })
        .mount();
    let watermark_overlay: NodeId = EuvWatermark::new(KIT_WATERMARK_TEXT.to_string(), tokens)
        .opacity(0.14)
        .mount();
    let watermark_card_style: Style = style! {
        Layout::Position(Position::Relative)
    };
    let watermark_card: NodeId = view! {
        EuvCard {
            title: KIT_WATERMARK_CARD_TITLE.to_string()
            subtitle: KIT_WATERMARK_CARD_SUB
            tokens: tokens
            style: watermark_card_style
            { watermark_overlay }
        }
    };
    let layout_section: NodeId = EuvSection::new(KIT_SEC_LAYOUT_TITLE.to_string(), tokens)
        .subtitle(KIT_SEC_LAYOUT_SUB)
        .child(split_pane_node)
        .child(masonry_node)
        .child(watermark_card)
        .mount();
    let (grid_cols, grid_rows): (Vec<EuvDataGridColumn>, Vec<Vec<String>>) =
        build_kit_datagrid_data();
    let datagrid_node: NodeId = EuvDataGrid::new(grid_cols, grid_rows, tokens)
        .page_size(5)
        .selectable(true)
        .searchable(true)
        .mount();
    let kanban_cols_sig: Signal<Vec<EuvKanbanColumn>> = Signal::new(build_kit_kanban_columns());
    let kanban_node: NodeId = EuvKanbanBoard::new(kanban_cols_sig, tokens).mount();
    let insp_bool: Signal<bool> = Signal::new(true);
    let insp_num: Signal<i64> = Signal::new(60);
    let insp_slider: Signal<f32> = Signal::new(1.5);
    let insp_text: Signal<String> = Signal::new("euv-v0.56".to_string());
    let insp_enum: Signal<usize> = Signal::new(0);
    let insp_color: Signal<Color> = Signal::new(Color::hex(0x0EA5E9));
    let inspector_node: NodeId = EuvPropertyInspector::new(
        vec![
            EuvPropertyGroup::new("Surface Controls".to_string())
                .field(EuvPropertyField::bool_field("Strict WCAG AA", insp_bool))
                .field(EuvPropertyField::number_field(
                    "Target Hz",
                    insp_num,
                    Some(30),
                    Some(480),
                    30,
                ))
                .field(EuvPropertyField::slider_field(
                    "Scale Factor",
                    insp_slider,
                    1.0,
                    3.0,
                    "x",
                ))
                .field(EuvPropertyField::text_field("Tag", insp_text, "tag"))
                .field(EuvPropertyField::enum_field(
                    "Density",
                    vec!["Comfortable".to_string(), "Compact".to_string()],
                    insp_enum,
                ))
                .field(EuvPropertyField::color_field(
                    "Accent",
                    insp_color,
                    Vec::new(),
                ))
                .field(EuvPropertyField::read_only(
                    "Build",
                    "Rust 2024 Zero-WebView",
                )),
        ],
        tokens,
    )
    .title(KIT_INSPECTOR_TITLE)
    .mount();
    let data_section: NodeId = EuvSection::new(KIT_SEC_DATA_TITLE.to_string(), tokens)
        .subtitle(KIT_SEC_DATA_SUB)
        .child(datagrid_node)
        .child(kanban_node)
        .child(inspector_node)
        .mount();
    let desc_node: NodeId = EuvDescriptions::new(
        vec![
            EuvDescriptionItem::new("Release".to_string(), "v0.56.0".to_string()).copyable(true),
            EuvDescriptionItem::new(
                "Theme Matrix".to_string(),
                "17 Schemes x Light/Dark".to_string(),
            ),
            EuvDescriptionItem::new("Accessibility".to_string(), "WCAG AA >= 4.5:1".to_string()),
            EuvDescriptionItem::new("Idle CPU".to_string(), "0.0% Settled".to_string()),
        ],
        tokens,
    )
    .title(KIT_DESC_TITLE)
    .columns(2)
    .bordered(true)
    .mount();
    let result_action: NodeId = view! {
        EuvButton {
            label: KIT_BTN_VIEW_REPORT.to_string()
            tokens: tokens
            small()
        }
    };
    let result_node: NodeId = EuvResult::new(
        EuvResultStatus::Success,
        KIT_RESULT_TITLE.to_string(),
        tokens,
    )
    .subtitle(KIT_RESULT_SUB)
    .primary_action(result_action)
    .mount();
    let empty_action: NodeId = view! {
        EuvButton {
            label: KIT_BTN_CREATE_ITEM.to_string()
            tokens: tokens
            outline()
            small()
        }
    };
    let empty_node: NodeId = EuvEmptyState::new(KIT_EMPTY_TITLE.to_string(), tokens)
        .description(KIT_EMPTY_DESC)
        .action(empty_action)
        .mount();
    let notif_entries: Signal<Vec<EuvNotificationEntry>> = Signal::new(vec![
        EuvNotificationEntry::new(
            "n-1".to_string(),
            "Wave-1 Kits Integrated".to_string(),
            "8/8 independent feature branches merged cleanly with zero regressions.".to_string(),
        )
        .timestamp("2m ago")
        .tone(EuvTone::Success)
        .target_route(ROUTE_DYNAMIC),
        EuvNotificationEntry::new(
            "n-2".to_string(),
            "Raytrace & Fluid Studios Ready".to_string(),
            "Interactive viewports mounted with single-button fullscreen framing.".to_string(),
        )
        .timestamp("Just now")
        .tone(EuvTone::Primary)
        .target_route(ROUTE_WATER),
    ]);
    let notif_route: Signal<String> = state.get_route();
    let notif_node: NodeId = EuvNotificationCenter::new(notif_entries, tokens)
        .title(KIT_NOTIF_TITLE)
        .on_select(move |entry: &EuvNotificationEntry| {
            let target: &str = entry.get_target_route().trim();
            if !target.is_empty() {
                let _: bool = notif_route.set_if_changed(target.to_string());
                EuvFullscreenContext::request_shell_chrome_reveal();
            }
        })
        .mount();
    let tour_open: Signal<bool> = Signal::new(false);
    let tour_step: Signal<usize> = Signal::new(0);
    let tour_node: NodeId = EuvTour::new(
        tour_open,
        tour_step,
        vec![
            EuvTourStep::new(KIT_TOUR_1_TITLE.to_string(), KIT_TOUR_1_DESC.to_string())
                .target_label(KIT_TOUR_1_TARGET),
            EuvTourStep::new(KIT_TOUR_2_TITLE.to_string(), KIT_TOUR_2_DESC.to_string())
                .target_label(KIT_TOUR_2_TARGET),
            EuvTourStep::new(KIT_TOUR_3_TITLE.to_string(), KIT_TOUR_3_DESC.to_string())
                .target_label(KIT_TOUR_3_TARGET),
        ],
        tokens,
    )
    .mount();
    let start_tour_btn: NodeId = view! {
        EuvButton {
            label: KIT_BTN_START_TOUR.to_string()
            tokens: tokens
            outline()
            small()
            on_click: move |_: &Event| {
                let _: bool = tour_step.set_if_changed(0);
                let _: bool = tour_open.set_if_changed(true);
            }
        }
    };
    let outcome_grid: NodeId = EuvResponsiveGrid::new(tokens)
        .cols_compact(1)
        .cols_medium(2)
        .cols_expanded(2)
        .child(result_node)
        .child(empty_node)
        .mount();
    let feedback_section: NodeId = EuvSection::new(KIT_SEC_FEEDBACK_TITLE.to_string(), tokens)
        .subtitle(KIT_SEC_FEEDBACK_SUB)
        .trailing_action(start_tour_btn)
        .child(desc_node)
        .child(outcome_grid)
        .child(notif_node)
        .child(tour_node)
        .mount();
    EuvPageScaffold::new(KIT_TITLE.to_string(), tokens)
        .subtitle(KIT_SUBTITLE)
        .eyebrow(KIT_EYEBROW)
        .badge(KIT_BADGE)
        .child(forms_section)
        .child(selectors_section)
        .child(layout_section)
        .child(data_section)
        .child(feedback_section)
        .mount()
}
