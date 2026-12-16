use super::*;

/// Safely slices `source` up to at most `max_chars` Unicode scalar values.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 string.
/// - `usize` - Maximum character count to keep.
///
/// # Returns
///
/// - `String` - UTF-8-safe prefix slice.
#[must_use]
fn take_utf8_prefix(source: &str, max_chars: usize) -> String {
    source.chars().take(max_chars).collect()
}

/// Builds the 10,000 deterministic structured `LogEntry` items powering the virtualized `EuvLogViewer`.
///
/// # Returns
///
/// - `Vec<LogEntry>` - 10,000 structured engine telemetry log entries.
#[must_use]
fn build_virtual_log_entries() -> Vec<LogEntry> {
    let mut entries: Vec<LogEntry> = Vec::with_capacity(AI_LOG_ENTRY_COUNT);
    let sources: [&str; 4] = [
        AI_LOG_SRC_RT,
        AI_LOG_SRC_FLUID,
        AI_LOG_SRC_UI,
        AI_LOG_SRC_ALGO,
    ];
    for idx in 0..AI_LOG_ENTRY_COUNT {
        let level: LogLevel = match idx % 16 {
            0 => LogLevel::Error,
            1 | 2 => LogLevel::Warn,
            3..=5 => LogLevel::Debug,
            6 => LogLevel::Trace,
            _ => LogLevel::Info,
        };
        let sec: usize = (idx / 100) % 60;
        let min: usize = (idx / 6000) % 60;
        let ms: usize = (idx * 7) % 1000;
        let ts: String = format!("14:{min:02}:{sec:02}.{ms:03}");
        let src: &str = sources[idx % sources.len()];
        let msg: String = format!(
            "frame #{idx:05} settled · zero-alloc pass OK · tile_ms={:.2}",
            0.35 + ((idx % 19) as f32) * 0.04
        );
        entries.push(LogEntry::new(
            (idx as u64) + 1,
            ts,
            level,
            src.to_string(),
            msg,
        ));
    }
    entries
}

/// Builds the default citation sources used across `/ai-studio` Markdown and chat examples.
///
/// # Returns
///
/// - `Vec<CitationSource>` - Ordered `[1]` and `[2]` citation metadata entries.
#[must_use]
fn build_ai_citations() -> Vec<CitationSource> {
    vec![
        CitationSource::new(
            1,
            AI_CITE_1_TITLE.to_string(),
            AI_CITE_1_URL.to_string(),
            AI_CITE_1_SNIPPET.to_string(),
        ),
        CitationSource::new(
            2,
            AI_CITE_2_TITLE.to_string(),
            AI_CITE_2_URL.to_string(),
            AI_CITE_2_SNIPPET.to_string(),
        ),
    ]
}

/// Mounts the `/ai-studio` Streaming Markdown & AI/Dev Studio showcase page composed 100% from `euv-ui` components.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted `/ai-studio` showcase scaffold node.
pub(crate) fn mount_ai_studio_page(_state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let total_chars: usize = AI_STREAM_FULL_MARKDOWN.chars().count();
    let stream_cursor: Signal<usize> = Signal::new(total_chars);
    let stream_content: Signal<String> = Signal::new(AI_STREAM_FULL_MARKDOWN.to_string());
    let is_streaming: Signal<bool> = Signal::new(false);
    let thinking_ms: Signal<u64> = Signal::new(1420);
    let citations_sig: Signal<Vec<CitationSource>> = Signal::new(build_ai_citations());
    let last_cite_sig: Signal<String> = Signal::new(AI_DESC_CITE_INIT.to_string());
    let on_step_stream = move |_: &Event| {
        let cur: usize = stream_cursor.get_untracked();
        let next: usize = if cur >= total_chars {
            AI_STREAM_PARTIAL_CHARS.min(total_chars)
        } else {
            (cur + AI_STREAM_STEP_CHARS).min(total_chars)
        };
        let _: bool = stream_cursor.set_if_changed(next);
        let _: bool =
            stream_content.set_if_changed(take_utf8_prefix(AI_STREAM_FULL_MARKDOWN, next));
        let _: bool = is_streaming.set_if_changed(next < total_chars);
        let _: bool = thinking_ms.set_if_changed(480 + (next as u64) * 2);
    };
    let on_complete_stream = move |_: &Event| {
        let _: bool = stream_cursor.set_if_changed(total_chars);
        let _: bool = stream_content.set_if_changed(AI_STREAM_FULL_MARKDOWN.to_string());
        let _: bool = is_streaming.set_if_changed(false);
    };
    let on_reset_stream = move |_: &Event| {
        let partial: usize = AI_STREAM_PARTIAL_CHARS.min(total_chars);
        let _: bool = stream_cursor.set_if_changed(partial);
        let _: bool =
            stream_content.set_if_changed(take_utf8_prefix(AI_STREAM_FULL_MARKDOWN, partial));
        let _: bool = is_streaming.set_if_changed(false);
    };
    let step_btn: NodeId = view! {
        EuvButton {
            label: AI_BTN_STEP_STREAM.to_string()
            tokens: tokens
            small()
            on_click: on_step_stream
        }
    };
    let complete_btn: NodeId = view! {
        EuvButton {
            label: AI_BTN_COMPLETE_STREAM.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_complete_stream
        }
    };
    let reset_btn: NodeId = view! {
        EuvButton {
            label: AI_BTN_RESET_STREAM.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_reset_stream
        }
    };
    let stream_badge: NodeId = view! {
        EuvBadge {
            label: AI_STREAM_BADGE_READY.to_string()
            tone: EuvTone::Primary
            tokens: tokens
        }
    };
    let stream_toolbar: NodeId = EuvToolbar::new(tokens)
        .surface(true)
        .left_item(step_btn)
        .left_item(complete_btn)
        .left_item(reset_btn)
        .right_item(stream_badge)
        .mount();
    let streaming_md_node: NodeId = EuvStreamingMarkdown::new(stream_content, is_streaming, tokens)
        .citations(citations_sig)
        .thinking_elapsed_ms(thinking_ms)
        .max_height(460.0)
        .on_citation_click(move |index: usize, source: Option<&CitationSource>| {
            let label: String = match source {
                Some(src) => format!("[{index}] {}", src.get_title()),
                None => format!("[{index}]"),
            };
            let _: bool = last_cite_sig.set_if_changed(label);
        })
        .mount();
    let stream_section: NodeId = EuvSection::new(AI_SEC_STREAM_TITLE.to_string(), tokens)
        .subtitle(AI_SEC_STREAM_SUB)
        .child(stream_toolbar)
        .child(streaming_md_node)
        .mount();
    let mut assistant_msg: ChatMessageData = ChatMessageData::new(
        AI_MSG_ID_2.to_string(),
        ChatRole::Assistant,
        AI_AUTHOR_ASSISTANT.to_string(),
        AI_TS_2.to_string(),
        AI_MSG_ASST_TEXT.to_string(),
    );
    assistant_msg.set_citations(build_ai_citations());
    assistant_msg.set_tool_calls(vec![ChatToolCall::new(
        AI_TOOL_ID_1.to_string(),
        AI_TOOL_NAME_1.to_string(),
        AI_TOOL_SUMMARY_1.to_string(),
        ChatToolStatus::Succeeded,
    )]);
    assistant_msg.set_attachments(vec![ChatAttachment::new(
        AI_ATTACH_NAME.to_string(),
        AI_ATTACH_MIME.to_string(),
        AI_ATTACH_SIZE.to_string(),
    )]);
    let initial_messages: Vec<ChatMessageData> = vec![
        ChatMessageData::new(
            AI_MSG_ID_1.to_string(),
            ChatRole::User,
            AI_AUTHOR_USER.to_string(),
            AI_TS_1.to_string(),
            AI_MSG_USER_TEXT.to_string(),
        ),
        assistant_msg,
    ];
    let messages_sig: Signal<Vec<ChatMessageData>> = Signal::new(initial_messages);
    let composer_draft: Signal<String> = Signal::new(String::new());
    let composer_streaming: Signal<bool> = Signal::new(false);
    let selected_model_sig: Signal<usize> = Signal::new(0);
    let chat_thread_node: NodeId = EuvChatThread::new(messages_sig, tokens)
        .max_height(340.0)
        .empty_title(AI_CHAT_EMPTY_TITLE)
        .empty_subtitle(AI_CHAT_EMPTY_SUB)
        .mount();
    let spotlight_content: Signal<String> = Signal::new(AI_MSG_SPOTLIGHT_TEXT.to_string());
    let spotlight_streaming: Signal<bool> = Signal::new(false);
    let spotlight_msg_node: NodeId = EuvChatMessage::new(
        ChatRole::Assistant,
        spotlight_content,
        spotlight_streaming,
        tokens,
    )
    .message_id(AI_MSG_ID_SPOTLIGHT)
    .author(AI_AUTHOR_ASSISTANT)
    .timestamp(AI_TS_2)
    .citations(citations_sig)
    .tool_calls(vec![ChatToolCall::new(
        AI_TOOL_ID_1.to_string(),
        AI_TOOL_NAME_1.to_string(),
        AI_TOOL_SUMMARY_1.to_string(),
        ChatToolStatus::Succeeded,
    )])
    .mount();
    let models_list: Vec<String> = vec![
        AI_MODEL_REASONER.to_string(),
        AI_MODEL_CODER.to_string(),
        AI_MODEL_FAST.to_string(),
    ];
    let composer_node: NodeId = EuvChatComposer::new(composer_draft, composer_streaming, tokens)
        .placeholder(AI_CHAT_PLACEHOLDER)
        .models(models_list)
        .selected_model(selected_model_sig)
        .on_send(move |prompt: &str| {
            let trimmed: &str = prompt.trim();
            if trimmed.is_empty() {
                return;
            }
            let mut next_list: Vec<ChatMessageData> = messages_sig.get_untracked();
            let turn: usize = next_list.len() + 1;
            next_list.push(ChatMessageData::new(
                format!("msg-user-{turn}"),
                ChatRole::User,
                AI_AUTHOR_USER.to_string(),
                AI_TS_2.to_string(),
                trimmed.to_string(),
            ));
            next_list.push(ChatMessageData::new(
                format!("msg-asst-{}", turn + 1),
                ChatRole::Assistant,
                AI_AUTHOR_ASSISTANT.to_string(),
                AI_TS_2.to_string(),
                format!("{AI_AUTO_REPLY_PREFIX}`{trimmed}`"),
            ));
            let _: bool = messages_sig.set(next_list);
        })
        .mount();
    let chat_section: NodeId = EuvSection::new(AI_SEC_CHAT_TITLE.to_string(), tokens)
        .subtitle(AI_SEC_CHAT_SUB)
        .child(chat_thread_node)
        .child(composer_node)
        .child(spotlight_msg_node)
        .mount();
    let active_formats_sig: Signal<Vec<RichFormatAction>> =
        Signal::new(vec![RichFormatAction::Bold, RichFormatAction::Code]);
    let can_undo_sig: Signal<bool> = Signal::new(true);
    let can_redo_sig: Signal<bool> = Signal::new(false);
    let toolbar_status_sig: Signal<String> = Signal::new(AI_TOOLBAR_STATUS_INIT.to_string());
    let rich_toolbar_node: NodeId = EuvRichTextToolbar::new(active_formats_sig, tokens)
        .can_undo(can_undo_sig)
        .can_redo(can_redo_sig)
        .on_action(move |action: RichFormatAction| {
            let mut active: Vec<RichFormatAction> = active_formats_sig.get_untracked();
            if let Some(pos) = active
                .iter()
                .position(|item: &RichFormatAction| *item == action)
            {
                let _: RichFormatAction = active.remove(pos);
            } else {
                active.push(action);
            }
            let _: bool = active_formats_sig.set(active);
            let _: bool = toolbar_status_sig.set_if_changed(format!("Toggled {action:?}"));
        })
        .mount();
    let diff_node: NodeId = EuvDiffViewer::new(
        AI_DIFF_OLD_SNIPPET.to_string(),
        AI_DIFF_NEW_SNIPPET.to_string(),
        tokens,
    )
    .old_title(AI_DIFF_OLD_TITLE)
    .new_title(AI_DIFF_NEW_TITLE)
    .mode(DiffViewMode::Auto)
    .selectable(true)
    .mount();
    let json_node: NodeId = EuvJsonTree::new(AI_JSON_SAMPLE.to_string(), tokens)
        .title(AI_JSON_TITLE)
        .default_expand_depth(2)
        .show_search(true)
        .mount();
    let log_entries_sig: Signal<Vec<LogEntry>> = Signal::new(build_virtual_log_entries());
    let log_viewer_node: NodeId = EuvLogViewer::new(log_entries_sig, tokens)
        .title(AI_LOG_TITLE)
        .viewport_height(280.0)
        .follow_tail(false)
        .mount();
    let telemetry_desc: NodeId = EuvDescriptions::new(
        vec![
            EuvDescriptionItem::new(
                AI_DESC_STREAM_KEY.to_string(),
                format!("{total_chars} chars · 10,000 log rows"),
            ),
            EuvDescriptionItem::new(
                AI_DESC_TOOLBAR_KEY.to_string(),
                toolbar_status_sig.get_untracked(),
            ),
            EuvDescriptionItem::new(AI_DESC_CITE_KEY.to_string(), last_cite_sig.get_untracked()),
        ],
        tokens,
    )
    .columns(3)
    .bordered(true)
    .mount();
    let dev_section: NodeId = EuvSection::new(AI_SEC_DEV_TITLE.to_string(), tokens)
        .subtitle(AI_SEC_DEV_SUB)
        .child(rich_toolbar_node)
        .child(telemetry_desc)
        .child(diff_node)
        .child(json_node)
        .child(log_viewer_node)
        .mount();
    EuvPageScaffold::new(AI_STUDIO_TITLE.to_string(), tokens)
        .subtitle(AI_STUDIO_SUBTITLE)
        .eyebrow(AI_STUDIO_EYEBROW)
        .badge(AI_STUDIO_BADGE)
        .child(stream_section)
        .child(chat_section)
        .child(dev_section)
        .mount()
}
