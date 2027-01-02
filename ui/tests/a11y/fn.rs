use super::*;

#[test]
fn ui_i18n_strings_high_contrast_and_component_a11y_semantics_work() {
    ReactiveRuntime::reset();
    UiI18nStrings::reset_default();
    let defaults: UiI18nStrings = UiI18nStrings::current();
    assert_eq!(defaults.get_copy(), "Copy");
    assert_eq!(defaults.get_diff_unified(), "Unified");
    assert_eq!(defaults.get_show_password(), "Show password");

    let mut zh: UiI18nStrings = UiI18nStrings::default();
    let _: &mut UiI18nStrings = zh
        .set_copy(Cow::Borrowed("复制"))
        .set_copied(Cow::Borrowed("已复制"))
        .set_regenerate(Cow::Borrowed("重新生成"))
        .set_helpful(Cow::Borrowed("有帮助"))
        .set_unhelpful(Cow::Borrowed("无帮助"))
        .set_diff_unified(Cow::Borrowed("统一视图"))
        .set_diff_side_by_side(Cow::Borrowed("并排视图"))
        .set_log_title(Cow::Borrowed("日志控制台"))
        .set_show_password(Cow::Borrowed("显示密码"))
        .set_hide_password(Cow::Borrowed("隐藏密码"))
        .set_error_title(Cow::Borrowed("运行时隔离错误"))
        .set_error_retry(Cow::Borrowed("重试"));
    UiI18nStrings::set_global(zh);
    assert_eq!(UiI18nStrings::current().get_copy(), "复制");

    let prefs: A11yPreferences = A11yPreferences::new(true, true, true, 1.0);
    ThemeTokens::apply_a11y_preferences(&prefs);
    assert!(ThemeTokens::is_reduced_motion());
    assert!(ThemeTokens::is_high_contrast());
    assert!(ThemeTokens::use_high_contrast().get_untracked());

    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 640).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let modal_open: Signal<bool> = Signal::new(true);
    let toast_vis: Signal<bool> = Signal::new(true);
    let tab_sig: Signal<usize> = Signal::new(1);
    let acc_sig: Signal<Option<usize>> = Signal::new(Some(0));
    let pw_sig: Signal<String> = Signal::new("s3cr3t".to_string());
    let logs_sig: Signal<Vec<LogEntry>> = Signal::new(Vec::new());
    let _: NodeId = app.mount(move || {
        let alert_ok: NodeId = EuvAlert::new(
            "Saved".to_string(),
            "All changes persisted".to_string(),
            EuvTone::Primary,
            tokens,
        )
        .mount();
        let alert_err: NodeId = EuvAlert::new(
            "Error".to_string(),
            "Disk full".to_string(),
            EuvTone::Destructive,
            tokens,
        )
        .mount();
        let prog: NodeId = EuvProgress::new(0.5, tokens).mount();
        let div: NodeId = EuvDivider::new(false, tokens).mount();
        let skel: NodeId = EuvSkeleton::new(tokens).mount();
        let tabs: NodeId =
            EuvTabs::new(vec!["One".to_string(), "Two".to_string()], tab_sig, tokens).mount();
        let acc: NodeId = EuvAccordion::new(
            vec![EuvAccordionItem::new("Q1".to_string(), "A1".to_string())],
            acc_sig,
            tokens,
        )
        .mount();
        let pw: NodeId = EuvInput::new(pw_sig, String::new(), tokens)
            .password(true)
            .mount();
        let diff: NodeId = EuvDiffViewer::new("a\n".to_string(), "b\n".to_string(), tokens).mount();
        let logv: NodeId = EuvLogViewer::new(logs_sig, tokens).mount();
        let modal_body: NodeId = view! { text { "Body" } };
        let modal: NodeId =
            EuvModal::new(modal_open, "Dialog Title".to_string(), modal_body, tokens).mount();
        let toast: NodeId =
            EuvToast::new(toast_vis, "Saved!".to_string(), EuvTone::Primary, tokens).mount();
        let root_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
        };
        view! {
            column {
                style: root_st
                { alert_ok }
                { alert_err }
                { prog }
                { div }
                { skel }
                { tabs }
                { acc }
                { pw }
                { diff }
                { logv }
                { modal }
                { toast }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let tree: A11yTree = app.a11y_tree();
    assert!(tree.get_nodes().iter().any(|n: &A11yNode| {
        n.get_props().get_role() == A11yRole::Alert
            && n.get_props().get_live_region() == A11yLiveRegion::Assertive
    }));
    assert!(tree.get_nodes().iter().any(|n: &A11yNode| {
        n.get_props().get_role() == A11yRole::ProgressBar
            && n.get_props().value_range() == (Some(0.0), Some(100.0), Some(50.0))
    }));
    assert!(tree.get_nodes().iter().any(|n: &A11yNode| {
        n.get_props().get_role() == A11yRole::Dialog && n.get_props().get_modal()
    }));
    assert!(tree.get_nodes().iter().any(|n: &A11yNode| {
        n.get_props().get_role() == A11yRole::Tab && n.get_props().selected_state() == Some(true)
    }));
    assert!(
        tree.get_nodes()
            .iter()
            .any(|n: &A11yNode| { n.get_props().expanded_state() == Some(true) })
    );
    assert!(
        tree.get_nodes()
            .iter()
            .any(|n: &A11yNode| { n.get_props().get_label() == "显示密码" })
    );
    assert!(tree.get_nodes().iter().any(|n: &A11yNode| {
        n.get_props().get_label().contains("统一视图")
            || n.get_props().get_label().contains("日志控制台")
    }));
    assert!(
        !tree
            .get_nodes()
            .iter()
            .any(|n: &A11yNode| n.get_props().get_role() == A11yRole::Separator)
    );

    let _: bool = tab_sig.set(0);
    let _: FrameStats = app.step_frame().unwrap();
    let tree_after: A11yTree = app.a11y_tree();
    assert!(tree_after.get_nodes().iter().any(|n: &A11yNode| {
        n.get_props().get_role() == A11yRole::Tab
            && n.get_props().get_label() == "One"
            && n.get_props().selected_state() == Some(true)
    }));

    UiI18nStrings::reset_default();
    ThemeTokens::set_reduced_motion(false);
    ThemeTokens::set_high_contrast(false);
}

#[test]
fn ui_i18n_markdown_streaming_and_alert_live_regions_work() {
    ReactiveRuntime::reset();
    let mut ja: UiI18nStrings = UiI18nStrings::default();
    let _: &mut UiI18nStrings = ja
        .set_copy(Cow::Borrowed("コピー"))
        .set_copied(Cow::Borrowed("コピー済み"))
        .set_expand(Cow::Borrowed("展開"))
        .set_collapse(Cow::Borrowed("折りたたむ"))
        .set_preview(Cow::Borrowed("プレビュー"))
        .set_code(Cow::Borrowed("コード"))
        .set_fullscreen(Cow::Borrowed("全画面"))
        .set_close(Cow::Borrowed("閉じる"))
        .set_jump_to_latest(Cow::Borrowed("最新へ移動"));
    UiI18nStrings::set_global(ja);

    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(900, 720).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let md_sig: Signal<String> = Signal::new("```rust\nfn demo() {}\n```".to_string());
    let streaming_sig: Signal<bool> = Signal::new(false);
    let notif_vis: Signal<bool> = Signal::new(true);
    let form_err: Signal<Option<String>> = Signal::new(Some("Required field".to_string()));
    let _: NodeId = app.mount(move || {
        let code_blk: NodeId = EuvCodeBlock::new("fn main() {}".to_string(), tokens)
            .language("rust")
            .show_collapse_button(true)
            .mount();
        let table: NodeId = EuvMarkdownTable::new(
            vec!["Col".to_string()],
            vec![EuvMarkdownAlign::Left],
            vec![vec!["Val".to_string()]],
            tokens,
        )
        .mount();
        let smd: NodeId = EuvStreamingMarkdown::new(md_sig, streaming_sig, tokens)
            .max_height(240.0)
            .mount();
        let res_card: NodeId = EuvResult::new(
            EuvResultStatus::Success,
            "Operation Complete".to_string(),
            tokens,
        )
        .mount();
        let notif: NodeId = EuvNotification::new(
            notif_vis,
            "Sync Notice".to_string(),
            "Background sync finished".to_string(),
            tokens,
        )
        .mount();
        let field_child: NodeId = view! { text { "Input" } };
        let form_field: NodeId = EuvFormField::new("Email".to_string(), tokens)
            .error(Some(form_err))
            .children(vec![field_child])
            .mount();
        let root_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
        };
        view! {
            column {
                style: root_st
                { code_blk }
                { table }
                { smd }
                { res_card }
                { notif }
                { form_field }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let tree: A11yTree = app.a11y_tree();
    assert!(
        tree.get_nodes()
            .iter()
            .any(|n: &A11yNode| n.get_props().get_label() == "コピー")
    );
    assert!(
        tree.get_nodes()
            .iter()
            .any(|n: &A11yNode| n.get_props().get_label() == "全画面")
    );
    assert!(
        tree.get_nodes()
            .iter()
            .any(|n: &A11yNode| n.get_props().get_label() == "折りたたむ")
    );
    assert!(tree.get_nodes().iter().any(|n: &A11yNode| {
        n.get_props().get_role() == A11yRole::Alert
            && n.get_props().get_label() == "Operation Complete"
            && n.get_props().get_live_region() == A11yLiveRegion::Polite
    }));
    assert!(tree.get_nodes().iter().any(|n: &A11yNode| {
        n.get_props().get_role() == A11yRole::Alert
            && n.get_props().get_label() == "Sync Notice"
            && n.get_props().get_live_region() == A11yLiveRegion::Polite
    }));
    assert!(tree.get_nodes().iter().any(|n: &A11yNode| {
        n.get_props().get_role() == A11yRole::Alert
            && n.get_props().get_label() == "Required field"
            && n.get_props().get_live_region() == A11yLiveRegion::Assertive
    }));
    UiI18nStrings::reset_default();
}

#[test]
fn a11y_inferred_button_derives_label_from_descendant_text_without_focus_live_chatter() {
    ReactiveRuntime::reset();
    let mut app: App = App::new({
        let mut headless_cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = headless_cfg.set_mode(AppMode::Headless);
        headless_cfg
    })
    .unwrap();
    app.mount(|| {
        let mut ctx: Context = Context::current();
        let btn_node: NodeId = view! {
            row {
                text { "Launch Mission" }
            }
        };
        ctx.on_click(btn_node, |_: &Event| {});
        btn_node
    });
    let _: FrameStats = app.step_frame().unwrap();
    let tree: A11yTree = app.a11y_tree();
    let inferred_btn: &A11yNode = tree
        .get_nodes()
        .iter()
        .find(|n: &&A11yNode| {
            n.get_props().get_role() == A11yRole::Button
                && n.get_props().get_label() == "Launch Mission"
        })
        .expect("inferred clickable button should derive accessible label from text child");
    assert_eq!(
        inferred_btn.get_props().get_live_region(),
        A11yLiveRegion::Off
    );
}
