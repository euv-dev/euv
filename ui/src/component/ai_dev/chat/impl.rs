use super::*;

/// Fluent builder helpers for `EuvChatMessage`.
impl EuvChatMessage {
    /// Sets the message identifier forwarded to regenerate and feedback callbacks.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source message component.
    /// - `TextValue` - Message identifier convertible into `String`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated message component.
    #[must_use]
    pub fn message_id<TextValue>(mut self, id: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        let _: &mut Self = self.set_message_id(id.into());
        self
    }

    /// Sets a custom display author name overriding the role default.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source message component.
    /// - `TextValue` - Author label convertible into `String`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated message component.
    #[must_use]
    pub fn author<TextValue>(mut self, author: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        let _: &mut Self = self.set_author(author.into());
        self
    }

    /// Sets the formatted message timestamp string.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source message component.
    /// - `TextValue` - Timestamp string convertible into `String`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated message component.
    #[must_use]
    pub fn timestamp<TextValue>(mut self, ts: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        let _: &mut Self = self.set_timestamp(ts.into());
        self
    }

    /// Binds a reactive citation source registry for embedded `[1]` chips.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source message component.
    /// - `Signal<Vec<CitationSource>>` - Citation source list signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated message component.
    #[must_use]
    pub fn citations(mut self, sources: Signal<Vec<CitationSource>>) -> Self {
        let _: &mut Self = self.set_citations(Some(sources));
        self
    }

    /// Attaches file preview chips to the message.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source message component.
    /// - `Vec<ChatAttachment>` - Attachment entries.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated message component.
    #[must_use]
    pub fn attachments(mut self, items: Vec<ChatAttachment>) -> Self {
        let _: &mut Self = self.set_attachments(items);
        self
    }

    /// Attaches tool execution status pills to the message.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source message component.
    /// - `Vec<ChatToolCall>` - Tool call status descriptors.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated message component.
    #[must_use]
    pub fn tool_calls(mut self, calls: Vec<ChatToolCall>) -> Self {
        let _: &mut Self = self.set_tool_calls(calls);
        self
    }

    /// Sets compact token usage text revealed inside the hover action bar beneath the message.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source message component.
    /// - `TextValue` - Compact token usage label (e.g. `"↑310 ↓532 tok"`).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated message component.
    #[must_use]
    pub fn token_usage<TextValue>(mut self, usage: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        let _: &mut Self = self.set_token_usage(usage.into());
        self
    }

    /// Configures whether fenced `EuvCodeBlock` blocks rendered inside this chat message start collapsed by default (`false` by default).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source message component.
    /// - `bool` - `true` to collapse fenced code blocks by default until expanded.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated message component.
    #[must_use]
    pub fn code_blocks_collapsed_by_default(mut self, collapsed: bool) -> Self {
        let _: &mut Self = self.set_code_blocks_collapsed_by_default(collapsed);
        self
    }

    /// Configures whether the chat message card stretches to `100%` container width for strictly symmetric left and right margins (`false` by default).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source message component.
    /// - `bool` - `true` to stretch the bubble card to `100%` width, `false` to shrink-wrap short messages up to `100%` max width.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated message component.
    #[must_use]
    pub fn full_width_bubble(mut self, enabled: bool) -> Self {
        let _: &mut Self = self.set_full_width_bubble(enabled);
        self
    }

    /// Configures whether the message bubble and action bar indent past the avatar column (`36px`) so both left (assistant/system) and right (user) message edges align vertically with the author name (`false` by default).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source message component.
    /// - `bool` - `true` to align bubbles and action bars with the author name column.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated message component.
    #[must_use]
    pub fn align_with_author(mut self, enabled: bool) -> Self {
        let _: &mut Self = self.set_align_with_author(enabled);
        self
    }

    /// Registers a copy callback invoked with the message Markdown source.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source message component.
    /// - `CallbackFn` - Copy handler closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated message component.
    #[must_use]
    pub fn on_copy<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        let _: &mut Self = self.set_on_copy(Some(Rc::new(handler)));
        self
    }

    /// Registers a regenerate callback invoked with `message_id`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source message component.
    /// - `CallbackFn` - Regenerate handler closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated message component.
    #[must_use]
    pub fn on_regenerate<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        let _: &mut Self = self.set_on_regenerate(Some(Rc::new(handler)));
        self
    }

    /// Registers a feedback callback invoked with `(message_id, ChatFeedbackKind)`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source message component.
    /// - `CallbackFn` - Feedback handler closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated message component.
    #[must_use]
    pub fn on_feedback<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str, ChatFeedbackKind) + 'static,
    {
        let _: &mut Self = self.set_on_feedback(Some(Rc::new(handler)));
        self
    }

    /// Registers a hyperlink click handler forwarded to embedded `EuvStreamingMarkdown`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source message component.
    /// - `CallbackFn` - Link click closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated message component.
    #[must_use]
    pub fn on_link_click<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        let _: &mut Self = self.set_on_link_click(Some(Rc::new(handler)));
        self
    }

    /// Registers a citation click handler forwarded to embedded `EuvStreamingMarkdown`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source message component.
    /// - `CallbackFn` - Citation click closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated message component.
    #[must_use]
    pub fn on_citation_click<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(usize, Option<&CitationSource>) + 'static,
    {
        let _: &mut Self = self.set_on_citation_click(Some(Rc::new(handler)));
        self
    }

    /// Sets the interactive text selection mode for message prose and embedded code blocks while keeping avatars, timestamps, and action buttons non-selectable.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source message component.
    /// - `TextSelectMode` - Selection mode applied to message content.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated message component.
    #[must_use]
    pub fn text_select(mut self, mode: TextSelectMode) -> Self {
        let _: &mut Self = self.set_text_select(Some(mode));
        self
    }

    /// Controls whether message prose and embedded code blocks are selectable and copyable.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source message component.
    /// - `bool` - `true` enables `TextSelectMode::SelectAndCopy`, `false` sets `TextSelectMode::None`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated message component.
    #[must_use]
    pub fn selectable(self, enabled: bool) -> Self {
        let mode: TextSelectMode = if enabled {
            TextSelectMode::SelectAndCopy
        } else {
            TextSelectMode::None
        };
        self.text_select(mode)
    }
}

/// Component rendering implementation for [`EuvChatMessage`].
impl EuvChatMessage {
    /// Renders `EuvChatMessage` with role avatar, timestamp, tool-call pills, attachments, embedded `EuvStreamingMarkdown`, and hover-invariant action buttons.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Chat message descriptor.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted chat message root node handle.
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let palette: ThemePalette = init_tok.get_palette();
        let geom: ThemeGeometry = init_tok.get_geometry();
        let role: ChatRole = self.get_role();
        let content_sig: Signal<String> = self.get_content();
        let streaming_sig: Signal<bool> = self.get_is_streaming();
        let citations_sig: Option<Signal<Vec<CitationSource>>> = self.get_citations();
        let cb_collapsed: bool = self.get_code_blocks_collapsed_by_default();
        let full_width_bubble: bool = self.get_full_width_bubble();
        let align_with_author: bool = self.get_align_with_author();
        let text_select: Option<TextSelectMode> = self.get_text_select();
        let Self {
            message_id,
            author,
            timestamp,
            attachments,
            tool_calls,
            token_usage,
            style,
            parts,
            on_copy,
            on_regenerate,
            on_feedback,
            on_link_click,
            on_citation_click,
            ..
        } = self;
        let header_ov: Option<Style> = parts.get(EuvUiPart::Header);
        let avatar_ov: Option<Style> = parts.get(EuvUiPart::Avatar);
        let author_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Label),
            parts.get(EuvUiPart::Title),
        );
        let ts_ov: Option<Style> = parts.get(EuvUiPart::Subtitle);
        let bubble_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Body),
            parts.get(EuvUiPart::Content),
        );
        let text_ov: Option<Style> = parts.get(EuvUiPart::Text);
        let actions_ov: Option<Style> = parts.get(EuvUiPart::Actions);
        let helper_ov: Option<Style> = parts.get(EuvUiPart::Helper);
        let (default_author, avatar_initials): (&'static str, &'static str) =
            chat_role_identity(role);
        let display_author: String = if author.trim().is_empty() {
            default_author.to_string()
        } else {
            author.clone()
        };
        let is_user: bool = role == ChatRole::User;
        let is_assistant: bool = role == ChatRole::Assistant;
        let avatar_role: SurfaceRole = chat_role_avatar_surface(role);
        let card_surf: SurfaceColors = resolve_chat_bubble_surface(palette, role);
        let avatar_surf: SurfaceColors = palette.surface(avatar_role);
        let a11y_label: String = format!("{display_author} message");
        let root_st: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Flex::AlignItems(if is_user { AlignItems::End } else { AlignItems::Start })
                Space::Gap(Length::Number(6.0))
                Flex::Shrink(FlexFactor::None)
                Paint::Background(COLOR_TRANSPARENT)
            },
            *style,
        );
        let header_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(if is_user { JustifyContent::End } else { JustifyContent::Start })
            Space::Gap(Length::Number(8.0))
            Space::Padding(Edges::new(0.0, 2.0, 0.0, 2.0))
        }
        .with_overrides(header_ov);
        let avatar_st: Style = style! {
            Width::Size(Length::Number(CHAT_AVATAR_SIZE))
            Height::Size(Length::Number(CHAT_AVATAR_SIZE))
            Flex::Direction(FlexDirection::Row)
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Flex::Shrink(FlexFactor::None)
            Paint::Background(avatar_surf.get_bg())
            Paint::Border(Border::new(geom.get_border_width(), avatar_surf.get_border()))
            Paint::Radius(Length::Number(RADIUS_PILL))
        }
        .with_overrides(avatar_ov);
        let avatar_txt_st: Style = style! {
            Text::Size(Length::Number(10.5))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(avatar_surf.get_fg())
        }
        .with_overrides(avatar_ov);
        let author_txt_st: Style = style! {
            Text::Size(Length::Number(12.5))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(palette.get_foreground())
        }
        .with_overrides(author_ov);
        let ts_txt_st: Style = style! {
            Text::Size(Length::Number(11.0))
            Text::Color(palette.get_muted_foreground())
        }
        .with_overrides(ts_ov);
        let bubble_st: Style = if full_width_bubble {
            style! {
                Width::Size(Length::Percent(100.0))
                Width::Max(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Flex::Direction(FlexDirection::Column)
                Flex::AlignItems(AlignItems::Start)
                Space::Gap(Length::Number(SPACE_XS))
                Space::Padding(Edges::new(11.0, 15.0, 11.0, 15.0))
                Flex::Shrink(FlexFactor::None)
                Paint::Background(card_surf.get_bg())
                Paint::Border(Border::new(geom.get_border_width(), card_surf.get_border()))
                Paint::Radius(Length::Number(geom.get_radius_lg()))
            }
            .with_overrides(bubble_ov)
        } else {
            style! {
                Width::Max(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Flex::Direction(FlexDirection::Column)
                Flex::AlignItems(AlignItems::Start)
                Space::Gap(Length::Number(SPACE_XS))
                Space::Padding(Edges::new(11.0, 15.0, 11.0, 15.0))
                Flex::Shrink(FlexFactor::None)
                Paint::Background(card_surf.get_bg())
                Paint::Border(Border::new(geom.get_border_width(), card_surf.get_border()))
                Paint::Radius(Length::Number(geom.get_radius_lg()))
            }
            .with_overrides(bubble_ov)
        };
        let chips_row_st: Style = style! {
            Width::Max(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let actions_pad_x: f32 = if align_with_author {
            CHAT_AVATAR_GUTTER
        } else {
            2.0
        };
        let actions_row_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(CHAT_ACTION_BTN_SIZE))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(if is_user { JustifyContent::End } else { JustifyContent::Start })
            Space::Gap(Length::Number(2.0))
            Space::Padding(Edges::new(0.0, actions_pad_x, 0.0, actions_pad_x))
            Paint::Opacity(Opacity::Transparent)
            Interact::PointerEvents(PointerEvents::None)
        }
        .with_overrides(actions_ov);
        let mut user_txt_node_opt: Option<NodeId> = None;
        let body_node: NodeId = if is_user && citations_sig.is_none() {
            let mut user_txt_st: Style = style! {
                Width::Max(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(14.0))
                Text::LineHeight(LineHeight::Number(1.45))
                Text::Color(card_surf.get_fg())
                Text::Overflow(TextOverflow::Wrap)
            }
            .with_overrides(text_ov);
            if let Some(sel_mode) = text_select {
                let _: &mut TextStyle = user_txt_st.get_mut_text().set_text_select(Some(sel_mode));
            }
            let initial_text: String = content_sig.get_untracked();
            let mut txt_node: NodeId = NodeId::default();
            let node: NodeId = view! {
                text {
                    node_ref: txt_node
                    style: user_txt_st
                    { initial_text }
                }
            };
            user_txt_node_opt = Some(txt_node);
            let h_txt: SceneHandle = ctx.get_scene().clone();
            let (txt_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    content_sig.with_ref(|latest: &String| {
                        h_txt.with_write(
                            |tree: &mut SceneTree| {
                                if let Some(n) = tree.get_node_mut(txt_node) {
                                    let changed: bool =
                                        if let NodeKind::Text(cur) = n.get_mut_kind() {
                                            if cur != latest {
                                                cur.clone_from(latest);
                                                true
                                            } else {
                                                false
                                            }
                                        } else {
                                            let _: &mut SceneNode =
                                                n.set_kind(NodeKind::Text(latest.clone()));
                                            true
                                        };
                                    if changed {
                                        let dirty_text_layout: u16 = DIRTY_TEXT | DIRTY_LAYOUT;
                                        tree.mark_dirty(txt_node, dirty_text_layout | DIRTY_PAINT);
                                    }
                                }
                            },
                            (),
                        );
                    });
                })
            });
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(node, txt_scope);
                },
                (),
            );
            node
        } else {
            let mut md_widget: EuvStreamingMarkdown =
                EuvStreamingMarkdown::new(content_sig, streaming_sig, base_tokens)
                    .code_blocks_collapsed_by_default(cb_collapsed);
            if let Some(sel_mode) = text_select {
                md_widget = md_widget.text_select(sel_mode);
            }
            if let Some(c_sig) = citations_sig {
                md_widget = md_widget.citations(c_sig);
            }
            if let Some(link_cb) = on_link_click {
                let _: &mut EuvStreamingMarkdown =
                    md_widget.set_on_link_click(Some(Rc::clone(link_cb)));
            }
            if let Some(cite_cb) = on_citation_click {
                let _: &mut EuvStreamingMarkdown =
                    md_widget.set_on_citation_click(Some(Rc::clone(cite_cb)));
            }
            if let Some(copy_cb) = on_copy {
                let _: &mut EuvStreamingMarkdown = md_widget.set_on_copy(Some(Rc::clone(copy_cb)));
            }
            md_widget.mount()
        };
        let hovered_sig: Signal<bool> = Signal::new(false);
        let copied_sig: Signal<bool> = Signal::new(false);
        let copy_timer_slot: Rc<Cell<u64>> = Rc::new(Cell::new(0));
        let feedback_sig: Signal<Option<ChatFeedbackKind>> = Signal::new(None);
        let ctx_copy: Context = ctx.clone();
        let copy_timer_click: Rc<Cell<u64>> = Rc::clone(&copy_timer_slot);
        let on_copy_btn: Option<MarkdownStrCallback> = on_copy.as_ref().map(Rc::clone);
        let i18n_chat: UiI18nStrings = UiI18nStrings::current();
        let copy_btn: NodeId = mount_chat_action_icon_btn(
            i18n_chat.get_copy().as_ref(),
            base_tokens,
            move |bounds: Rect, dl: &mut DisplayList, live_tok: ThemeTokens| {
                let lp: ThemePalette = live_tok.get_palette();
                let is_copied: bool = copied_sig.get_untracked();
                let color: Color = if is_copied {
                    lp.get_primary()
                } else {
                    lp.get_muted_foreground()
                };
                let icon_name: EuvIconName = if is_copied {
                    EuvIconName::Check
                } else {
                    EuvIconName::Copy
                };
                draw_euv_icon(icon_name, bounds, dl, color);
            },
            move |_: &Event| {
                let raw: String = content_sig.get_untracked();
                let _: bool = ctx_copy.copy_to_clipboard(raw.as_str());
                let _: bool = copied_sig.set_if_changed(true);
                schedule_copy_feedback_reset(&ctx_copy, &copy_timer_click, move || {
                    let _: bool = copied_sig.set_if_changed(false);
                });
                if let Some(cb) = &on_copy_btn {
                    cb(raw.as_str());
                }
            },
        );
        let msg_id_regen: String = message_id.clone();
        let on_regen_opt: Option<ChatMessageIdCallback> = on_regenerate.as_ref().map(Rc::clone);
        let regen_btn: NodeId = mount_chat_action_icon_btn(
            i18n_chat.get_regenerate().as_ref(),
            base_tokens,
            move |bounds: Rect, dl: &mut DisplayList, live_tok: ThemeTokens| {
                let color: Color = live_tok.get_palette().get_muted_foreground();
                draw_euv_icon(EuvIconName::Refresh, bounds, dl, color);
            },
            move |_: &Event| {
                if let Some(cb) = &on_regen_opt {
                    cb(msg_id_regen.as_str());
                }
            },
        );
        let msg_id_good: String = message_id.clone();
        let on_fb_good: Option<ChatFeedbackCallback> = on_feedback.as_ref().map(Rc::clone);
        let good_btn: NodeId = mount_chat_action_icon_btn(
            i18n_chat.get_helpful().as_ref(),
            base_tokens,
            move |bounds: Rect, dl: &mut DisplayList, live_tok: ThemeTokens| {
                let lp: ThemePalette = live_tok.get_palette();
                let active: bool = feedback_sig.get_untracked() == Some(ChatFeedbackKind::ThumbsUp);
                let color: Color = if active {
                    lp.get_primary()
                } else {
                    lp.get_muted_foreground()
                };
                draw_chat_thumb_icon(true, bounds, dl, color);
            },
            move |_: &Event| {
                let _: bool = feedback_sig.set_if_changed(Some(ChatFeedbackKind::ThumbsUp));
                if let Some(cb) = &on_fb_good {
                    cb(msg_id_good.as_str(), ChatFeedbackKind::ThumbsUp);
                }
            },
        );
        let msg_id_bad: String = message_id.clone();
        let on_fb_bad: Option<ChatFeedbackCallback> = on_feedback.as_ref().map(Rc::clone);
        let bad_btn: NodeId = mount_chat_action_icon_btn(
            i18n_chat.get_unhelpful().as_ref(),
            base_tokens,
            move |bounds: Rect, dl: &mut DisplayList, live_tok: ThemeTokens| {
                let lp: ThemePalette = live_tok.get_palette();
                let active: bool =
                    feedback_sig.get_untracked() == Some(ChatFeedbackKind::ThumbsDown);
                let color: Color = if active {
                    lp.get_destructive()
                } else {
                    lp.get_muted_foreground()
                };
                draw_chat_thumb_icon(false, bounds, dl, color);
            },
            move |_: &Event| {
                let _: bool = feedback_sig.set_if_changed(Some(ChatFeedbackKind::ThumbsDown));
                if let Some(cb) = &on_fb_bad {
                    cb(msg_id_bad.as_str(), ChatFeedbackKind::ThumbsDown);
                }
            },
        );
        let mut tool_nodes: Vec<NodeId> = Vec::with_capacity(tool_calls.len());
        for call in tool_calls.iter() {
            let (status_lbl, tone): (&'static str, EuvTone) =
                chat_tool_status_meta(call.get_status());
            let pill_label: String = if call.get_summary().is_empty() {
                format!("{}: {status_lbl}", call.get_name())
            } else {
                format!("{}: {status_lbl} - {}", call.get_name(), call.get_summary())
            };
            tool_nodes.push(EuvBadge::new(pill_label, tone, base_tokens).mount());
        }
        let mut attach_nodes: Vec<NodeId> = Vec::with_capacity(attachments.len());
        for att in attachments.iter() {
            let chip_lbl: String = if att.get_size_label().is_empty() {
                att.get_name().clone()
            } else {
                format!("{} ({})", att.get_name(), att.get_size_label())
            };
            attach_nodes.push(EuvBadge::new(chip_lbl, EuvTone::Neutral, base_tokens).mount());
        }
        let has_tools: bool = !tool_nodes.is_empty();
        let has_attachments: bool = !attach_nodes.is_empty();
        let has_ts: bool = !timestamp.is_empty();
        let mut root_node: NodeId = NodeId::default();
        let mut bubble_node: NodeId = NodeId::default();
        let mut actions_row_node: NodeId = NodeId::default();
        let mut avatar_node: NodeId = NodeId::default();
        let mut avatar_lbl_node: NodeId = NodeId::default();
        let mut author_lbl_node: NodeId = NodeId::default();
        let mut tools_row: NodeId = NodeId::default();
        let mut attach_row: NodeId = NodeId::default();
        let header_row: NodeId = if is_user {
            view! {
                row {
                    style: header_st
                    if has_ts {
                        text {
                            style: ts_txt_st
                            { timestamp.clone() }
                        }
                    }
                    text {
                        node_ref: author_lbl_node
                        style: author_txt_st
                        { display_author }
                    }
                    row {
                        node_ref: avatar_node
                        style: avatar_st
                        text {
                            node_ref: avatar_lbl_node
                            style: avatar_txt_st
                            { avatar_initials.to_string() }
                        }
                    }
                }
            }
        } else {
            view! {
                row {
                    style: header_st
                    row {
                        node_ref: avatar_node
                        style: avatar_st
                        text {
                            node_ref: avatar_lbl_node
                            style: avatar_txt_st
                            { avatar_initials.to_string() }
                        }
                    }
                    text {
                        node_ref: author_lbl_node
                        style: author_txt_st
                        { display_author }
                    }
                    if has_ts {
                        text {
                            style: ts_txt_st
                            { timestamp.clone() }
                        }
                    }
                }
            }
        };
        let has_token_usage: bool = !token_usage.trim().is_empty();
        let token_usage_txt_st: Style = style! {
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(11.0))
            Text::Color(palette.get_muted_foreground())
            Space::Padding(Edges::new(0.0, 4.0, 0.0, 4.0))
            Flex::Shrink(FlexFactor::None)
        }
        .with_overrides(helper_ov);
        let bubble_host_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Flex::AlignItems(if is_user { AlignItems::End } else { AlignItems::Start })
            Space::Padding(Edges::new(0.0, CHAT_AVATAR_GUTTER, 0.0, CHAT_AVATAR_GUTTER))
            Flex::Shrink(FlexFactor::None)
            Paint::Background(COLOR_TRANSPARENT)
        };
        let bubble_slot: NodeId = if align_with_author {
            view! {
                column {
                    style: bubble_host_st
                    column {
                        node_ref: bubble_node
                        style: bubble_st
                        if has_tools {
                            row {
                                node_ref: tools_row
                                style: chips_row_st
                            }
                        }
                        if has_attachments {
                            row {
                                node_ref: attach_row
                                style: chips_row_st
                            }
                        }
                        { body_node }
                    }
                }
            }
        } else {
            view! {
                column {
                    node_ref: bubble_node
                    style: bubble_st
                    if has_tools {
                        row {
                            node_ref: tools_row
                            style: chips_row_st
                        }
                    }
                    if has_attachments {
                        row {
                            node_ref: attach_row
                            style: chips_row_st
                        }
                    }
                    { body_node }
                }
            }
        };
        let mounted: NodeId = view! {
            column {
                node_ref: root_node
                style: root_st
                role: A11yRole::Region
                a11y_label: a11y_label
                { header_row }
                { bubble_slot }
                row {
                    node_ref: actions_row_node
                    style: actions_row_st
                    if is_user && has_token_usage {
                        text {
                            style: token_usage_txt_st
                            { token_usage.clone() }
                        }
                    }
                    { copy_btn }
                    if is_assistant {
                        { regen_btn }
                        { good_btn }
                        { bad_btn }
                    }
                    if !is_user && has_token_usage {
                        text {
                            style: token_usage_txt_st
                            { token_usage.clone() }
                        }
                    }
                }
            }
        };
        if has_tools {
            ctx.append_many(tools_row, tool_nodes.as_slice());
        }
        if has_attachments {
            ctx.append_many(attach_row, attach_nodes.as_slice());
        }
        ctx.on_hover(root_node, move |ev: &Event| match ev.get_kind() {
            EventKind::PointerEnter => {
                let _: bool = hovered_sig.set_if_changed(true);
            }
            EventKind::PointerLeave => {
                let _: bool = hovered_sig.set_if_changed(false);
            }
            _ => {}
        });
        let handle: SceneHandle = ctx.get_scene().clone();
        let handle_vis: SceneHandle = ctx.get_scene().clone();
        let handle_icons: SceneHandle = ctx.get_scene().clone();
        let ctx_cleanup: Context = ctx.clone();
        let timer_cleanup: Rc<Cell<u64>> = Rc::clone(&copy_timer_slot);
        let prev_key: Cell<ThemeKey> = Cell::new(init_tok.key());
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            ReactiveRuntime::on_cleanup(move || {
                let pending_id: u64 = timer_cleanup.replace(0);
                if pending_id != 0 {
                    ctx_cleanup.cancel_timeout(pending_id);
                }
            });
            let _: Effect = Effect::new(move || {
                let is_copied: bool = copied_sig.get();
                let fb_val: Option<ChatFeedbackKind> = feedback_sig.get();
                let show_actions: bool = is_copied || hovered_sig.get() || fb_val.is_some();
                handle_vis.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(actions_row_node) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_opacity(if show_actions { 1.0 } else { 0.0 })
                                .set_pointer_events(if show_actions {
                                    PointerEvents::Auto
                                } else {
                                    PointerEvents::None
                                });
                            tree.mark_dirty(actions_row_node, DIRTY_PAINT);
                        }
                    },
                    (),
                );
                handle_icons.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(copy_btn) {
                            let cur_i18n: UiI18nStrings = UiI18nStrings::current();
                            let next_a11y: String = if is_copied {
                                cur_i18n.get_copied().to_string()
                            } else {
                                cur_i18n.get_copy().to_string()
                            };
                            if let Some(a11y) = node.get_mut_a11y() {
                                let _: &mut A11yProps = a11y.set_label(next_a11y);
                            }
                        }
                        tree.mark_dirty(copy_btn, DIRTY_PAINT);
                        if is_assistant {
                            tree.mark_dirty(good_btn, DIRTY_PAINT);
                            tree.mark_dirty(bad_btn, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            Effect::new(move || {
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                if prev_key.replace(tok.key()) == tok.key() {
                    return;
                }
                let pal: ThemePalette = tok.get_palette();
                let gm: ThemeGeometry = tok.get_geometry();
                let next_card: SurfaceColors = resolve_chat_bubble_surface(pal, role);
                let next_avatar: SurfaceColors = pal.surface(avatar_role);
                handle.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(bubble_node) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(next_card.get_bg()))
                                .set_border(Border::new(
                                    gm.get_border_width(),
                                    next_card.get_border(),
                                ));
                            EuvPartStyles::reapply_paint_overrides(
                                node.get_mut_style().get_mut_paint(),
                                bubble_ov,
                            );
                            tree.mark_dirty(bubble_node, DIRTY_PAINT);
                        }
                        if let Some(txt_id) = user_txt_node_opt
                            && let Some(node) = tree.get_node_mut(txt_id)
                        {
                            let _: &mut TextStyle = node
                                .get_mut_style()
                                .get_mut_text()
                                .set_color(next_card.get_fg());
                            EuvPartStyles::reapply_text_overrides(
                                node.get_mut_style().get_mut_text(),
                                text_ov,
                            );
                            tree.mark_dirty(txt_id, DIRTY_PAINT);
                        }
                        if let Some(node) = tree.get_node_mut(avatar_node) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(next_avatar.get_bg()))
                                .set_border(Border::new(
                                    gm.get_border_width(),
                                    next_avatar.get_border(),
                                ));
                            EuvPartStyles::reapply_paint_overrides(
                                node.get_mut_style().get_mut_paint(),
                                avatar_ov,
                            );
                            tree.mark_dirty(avatar_node, DIRTY_PAINT);
                        }
                        if let Some(node) = tree.get_node_mut(avatar_lbl_node) {
                            let _: &mut TextStyle = node
                                .get_mut_style()
                                .get_mut_text()
                                .set_color(next_avatar.get_fg());
                            EuvPartStyles::reapply_text_overrides(
                                node.get_mut_style().get_mut_text(),
                                avatar_ov,
                            );
                            tree.mark_dirty(avatar_lbl_node, DIRTY_PAINT);
                        }
                        if let Some(node) = tree.get_node_mut(author_lbl_node) {
                            let _: &mut TextStyle = node
                                .get_mut_style()
                                .get_mut_text()
                                .set_color(pal.get_foreground());
                            EuvPartStyles::reapply_text_overrides(
                                node.get_mut_style().get_mut_text(),
                                author_ov,
                            );
                            tree.mark_dirty(author_lbl_node, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let mut owned: Vec<NodeId> =
                    vec![bubble_node, avatar_node, avatar_lbl_node, author_lbl_node];
                if let Some(txt_id) = user_txt_node_opt {
                    owned.push(txt_id);
                }
                mark_theme_owned(tree, owned.as_slice());
                tree.attach_scope(mounted, scope);
            },
            (),
        );
        mounted
    }
}

/// Fluent builder helpers for `EuvChatThread`.
impl EuvChatThread {
    /// Sets the maximum scroll viewport height in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source chat thread.
    /// - `f32` - Maximum viewport height in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated chat thread.
    #[must_use]
    pub fn max_height(mut self, height: f32) -> Self {
        let _: &mut Self = self.set_max_height(height);
        self
    }

    /// Enables vertical auto-height expansion without an internal vertical scroll container.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source chat thread.
    /// - `bool` - `true` to expand vertically inside an outer scroll container.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated chat thread.
    #[must_use]
    pub fn auto_height(mut self, enabled: bool) -> Self {
        let _: &mut Self = self.set_auto_height(enabled);
        self
    }

    /// Sets custom empty-state heading text.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source chat thread.
    /// - `TextValue` - Empty-state heading string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated chat thread.
    #[must_use]
    pub fn empty_title<TextValue>(mut self, title: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        let _: &mut Self = self.set_empty_title(title.into());
        self
    }

    /// Sets custom empty-state subtitle text.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source chat thread.
    /// - `TextValue` - Empty-state subtitle string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated chat thread.
    #[must_use]
    pub fn empty_subtitle<TextValue>(mut self, subtitle: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        let _: &mut Self = self.set_empty_subtitle(subtitle.into());
        self
    }

    /// Registers a copy callback forwarded to every message in the thread.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source chat thread.
    /// - `CallbackFn` - Copy handler closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated chat thread.
    #[must_use]
    pub fn on_copy<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        let _: &mut Self = self.set_on_copy(Some(Rc::new(handler)));
        self
    }

    /// Registers a regenerate callback forwarded to assistant messages in the thread.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source chat thread.
    /// - `CallbackFn` - Regenerate handler closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated chat thread.
    #[must_use]
    pub fn on_regenerate<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        let _: &mut Self = self.set_on_regenerate(Some(Rc::new(handler)));
        self
    }

    /// Registers a feedback callback forwarded to assistant messages in the thread.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source chat thread.
    /// - `CallbackFn` - Feedback handler closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated chat thread.
    #[must_use]
    pub fn on_feedback<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str, ChatFeedbackKind) + 'static,
    {
        let _: &mut Self = self.set_on_feedback(Some(Rc::new(handler)));
        self
    }

    /// Registers a link click handler forwarded to every message in the thread.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source chat thread.
    /// - `CallbackFn` - Link click closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated chat thread.
    #[must_use]
    pub fn on_link_click<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        let _: &mut Self = self.set_on_link_click(Some(Rc::new(handler)));
        self
    }

    /// Registers a citation click handler forwarded to every message in the thread.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source chat thread.
    /// - `CallbackFn` - Citation click closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated chat thread.
    #[must_use]
    pub fn on_citation_click<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(usize, Option<&CitationSource>) + 'static,
    {
        let _: &mut Self = self.set_on_citation_click(Some(Rc::new(handler)));
        self
    }

    /// Configures whether fenced `EuvCodeBlock` blocks inside every message in this thread start collapsed by default (`false` by default).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source chat thread.
    /// - `bool` - `true` to collapse fenced code blocks by default across thread messages.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated chat thread.
    #[must_use]
    pub fn code_blocks_collapsed_by_default(mut self, collapsed: bool) -> Self {
        let _: &mut Self = self.set_code_blocks_collapsed_by_default(collapsed);
        self
    }
}

/// Component rendering implementation for [`EuvChatThread`].
impl EuvChatThread {
    /// Renders `EuvChatThread` with sticky auto-scroll, Jump-to-latest pill, and reactive message rendering.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Chat thread descriptor.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted chat thread root node handle.
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let messages_sig: Signal<Vec<ChatMessageData>> = self.get_messages();
        let auto_h: bool = self.get_auto_height();
        let cb_collapsed: bool = self.get_code_blocks_collapsed_by_default();
        let max_h: f32 = if self.get_max_height() > 0.0 {
            self.get_max_height()
        } else {
            440.0
        };
        let Self {
            empty_title,
            empty_subtitle,
            style,
            parts,
            on_copy,
            on_regenerate,
            on_feedback,
            on_link_click,
            on_citation_click,
            ..
        } = self;
        let list_ov: Option<Style> = parts.get(EuvUiPart::List);
        let empty_ov: Option<Style> = parts.get(EuvUiPart::Empty);
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let subtitle_ov: Option<Style> = parts.get(EuvUiPart::Subtitle);
        let resolved_empty_title: String = if empty_title.is_empty() {
            CHAT_DEFAULT_EMPTY_TITLE.to_string()
        } else {
            empty_title.clone()
        };
        let resolved_empty_sub: String = if empty_subtitle.is_empty() {
            CHAT_DEFAULT_EMPTY_SUBTITLE.to_string()
        } else {
            empty_subtitle.clone()
        };
        let sticky_bottom: Signal<bool> = Signal::new(true);
        let show_jump_pill: Signal<bool> = Signal::new(false);
        let root_st: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_SM))
            },
            *style,
        );
        let scroll_st: Style = if auto_h {
            style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_SM))
            }
            .with_overrides(list_ov)
        } else {
            style! {
                Width::Size(Length::Percent(100.0))
                Height::Max(Length::Number(max_h))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_SM))
                Layout::Overflow(Overflow::Scroll)
            }
            .with_overrides(list_ov)
        };
        let host_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(SPACE_SM))
        };
        let anchor_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(1.0))
        };
        let jump_row_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Layout::Display(Display::None)
            Flex::Direction(FlexDirection::Row)
            Flex::JustifyContent(JustifyContent::End)
        };
        let mut scroll_node: NodeId = NodeId::default();
        let mut list_host: NodeId = NodeId::default();
        let mut bottom_anchor: NodeId = NodeId::default();
        let mut jump_row_node: NodeId = NodeId::default();
        let handle_jump: WeakSceneHandle = ctx.get_scene().downgrade();
        let jump_btn: NodeId = EuvButton::new(CHAT_BTN_JUMP_LATEST.to_string(), base_tokens)
            .small()
            .on_click(move |_: &Event| {
                let _: bool = sticky_bottom.set_if_changed(true);
                let _: bool = show_jump_pill.set_if_changed(false);
                handle_jump.with_write(
                    |tree: &mut SceneTree| {
                        tree.request_scroll_into_view(bottom_anchor);
                    },
                    (),
                );
            })
            .mount();
        let root: NodeId = if auto_h {
            view! {
                column {
                    style: root_st
                    role: A11yRole::List
                    a11y_label: CHAT_A11Y_THREAD.to_string()
                    column {
                        node_ref: scroll_node
                        style: scroll_st
                        column {
                            node_ref: list_host
                            style: host_st
                        }
                        view {
                            node_ref: bottom_anchor
                            style: anchor_st
                        }
                    }
                    row {
                        node_ref: jump_row_node
                        style: jump_row_st
                        { jump_btn }
                    }
                }
            }
        } else {
            view! {
                column {
                    style: root_st
                    role: A11yRole::List
                    a11y_label: CHAT_A11Y_THREAD.to_string()
                    scroll {
                        node_ref: scroll_node
                        style: scroll_st
                        column {
                            node_ref: list_host
                            style: host_st
                        }
                        view {
                            node_ref: bottom_anchor
                            style: anchor_st
                        }
                    }
                    row {
                        node_ref: jump_row_node
                        style: jump_row_st
                        { jump_btn }
                    }
                }
            }
        };
        if !auto_h {
            ctx.on_scroll(scroll_node, move |ui_event: &Event| {
                if let EventKind::Scroll(delta) = ui_event.get_kind()
                    && delta.get_y() < CHAT_SCROLL_UNPIN_THRESHOLD
                {
                    let _: bool = sticky_bottom.set_if_changed(false);
                    let _: bool = show_jump_pill.set_if_changed(true);
                }
            });
        }
        let handle_list: SceneHandle = ctx.get_scene().clone();
        let handle_jump_vis: SceneHandle = ctx.get_scene().clone();
        let ctx_list: Context = ctx.clone();
        let on_copy_opt: Option<MarkdownStrCallback> = on_copy.as_ref().map(Rc::clone);
        let on_regen_opt: Option<ChatMessageIdCallback> = on_regenerate.as_ref().map(Rc::clone);
        let on_fb_opt: Option<ChatFeedbackCallback> = on_feedback.as_ref().map(Rc::clone);
        let on_link_opt: Option<MarkdownStrCallback> = on_link_click.as_ref().map(Rc::clone);
        let on_cite_opt: Option<StreamingCitationCallback> =
            on_citation_click.as_ref().map(Rc::clone);
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = Effect::new(move || {
                let show_pill: bool = show_jump_pill.get();
                handle_jump_vis.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(jump_row_node) {
                            let _: &mut LayoutStyle = node
                                .get_mut_style()
                                .get_mut_layout()
                                .set_display(if show_pill {
                                    Display::Flex
                                } else {
                                    Display::None
                                });
                            let dirty_layout_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(jump_row_node, dirty_layout_sub | DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            Effect::new(move || {
                let items: Vec<ChatMessageData> = messages_sig.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let built: Vec<NodeId> = Context::with(ctx_list.clone(), || {
                    if items.is_empty() {
                        let pal: ThemePalette = tok.get_palette();
                        let gm: ThemeGeometry = tok.get_geometry();
                        let surf: SurfaceColors = pal.surface(SurfaceRole::Card);
                        let empty_st: Style = style! {
                            Width::Size(Length::Percent(100.0))
                            Flex::Direction(FlexDirection::Column)
                            Space::Gap(Length::Number(SPACE_XS))
                            Space::Padding(Edges::all(SPACE_LG))
                            Paint::Background(surf.get_bg())
                            Paint::Border(Border::new(gm.get_border_width(), surf.get_border()))
                            Paint::Radius(Length::Number(gm.get_radius_lg()))
                        }
                        .with_overrides(empty_ov);
                        let head_row_st: Style = style! {
                            Width::Size(Length::Percent(100.0))
                            Flex::Direction(FlexDirection::Row)
                            Flex::AlignItems(AlignItems::Stretch)
                            Space::Gap(Length::Number(SPACE_SM))
                        };
                        let bar_st: Style = style! {
                            Width::Size(Length::Number(CHAT_ACCENT_BAR_WIDTH))
                            Flex::AlignSelf(AlignSelf::Stretch)
                            Flex::Shrink(FlexFactor::None)
                            Paint::Background(pal.get_primary())
                            Paint::Radius(Length::Number(RADIUS_PILL))
                        };
                        let title_st: Style = style! {
                            Text::Size(Length::Number(15.0))
                            Text::Weight(FontWeight::SemiBold)
                            Text::Color(surf.get_fg())
                        }
                        .with_overrides(title_ov);
                        let sub_st: Style = style! {
                            Text::Size(Length::Number(13.0))
                            Text::Color(pal.get_muted_foreground())
                            Text::Overflow(TextOverflow::Wrap)
                        }
                        .with_overrides(subtitle_ov);
                        let empty_node: NodeId = view! {
                            column {
                                style: empty_st
                                row {
                                    style: head_row_st
                                    view {
                                        style: bar_st
                                    }
                                    text {
                                        style: title_st
                                        { resolved_empty_title.clone() }
                                    }
                                }
                                text {
                                    style: sub_st
                                    { resolved_empty_sub.clone() }
                                }
                            }
                        };
                        return vec![empty_node];
                    }
                    items
                        .iter()
                        .map(|msg: &ChatMessageData| {
                            let msg_content_sig: Signal<String> =
                                Signal::new(msg.get_content().clone());
                            let msg_stream_sig: Signal<bool> = Signal::new(msg.get_is_streaming());
                            let mut comp: EuvChatMessage = EuvChatMessage::new(
                                msg.get_role(),
                                msg_content_sig,
                                msg_stream_sig,
                                tok,
                            )
                            .message_id(msg.get_id().clone())
                            .author(msg.get_author().clone())
                            .timestamp(msg.get_timestamp().clone())
                            .attachments(msg.get_attachments().clone())
                            .tool_calls(msg.get_tool_calls().clone())
                            .token_usage(msg.get_token_usage().clone())
                            .code_blocks_collapsed_by_default(cb_collapsed);
                            if !msg.get_citations().is_empty() {
                                let cite_sig: Signal<Vec<CitationSource>> =
                                    Signal::new(msg.get_citations().clone());
                                comp = comp.citations(cite_sig);
                            }
                            if let Some(cb) = &on_copy_opt {
                                let _: &mut EuvChatMessage = comp.set_on_copy(Some(Rc::clone(cb)));
                            }
                            if let Some(cb) = &on_regen_opt {
                                let _: &mut EuvChatMessage =
                                    comp.set_on_regenerate(Some(Rc::clone(cb)));
                            }
                            if let Some(cb) = &on_fb_opt {
                                let _: &mut EuvChatMessage =
                                    comp.set_on_feedback(Some(Rc::clone(cb)));
                            }
                            if let Some(cb) = &on_link_opt {
                                let _: &mut EuvChatMessage =
                                    comp.set_on_link_click(Some(Rc::clone(cb)));
                            }
                            if let Some(cb) = &on_cite_opt {
                                let _: &mut EuvChatMessage =
                                    comp.set_on_citation_click(Some(Rc::clone(cb)));
                            }
                            comp.mount()
                        })
                        .collect()
                });
                handle_list.replace_children_safe(list_host, &built);
                if sticky_bottom.get_untracked() {
                    handle_list.with_write(
                        |tree: &mut SceneTree| {
                            tree.request_scroll_into_view(bottom_anchor);
                        },
                        (),
                    );
                }
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}

/// Fluent builder helpers for `EuvChatComposer`.
impl EuvChatComposer {
    /// Sets custom placeholder hint text inside the composer textarea.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source composer.
    /// - `TextValue` - Placeholder hint string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated composer.
    #[must_use]
    pub fn placeholder<TextValue>(mut self, hint: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        let _: &mut Self = self.set_placeholder(hint.into());
        self
    }

    /// Configures selectable model or mode labels shown in the composer model selector slot.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source composer.
    /// - `Vec<String>` - Ordered model or mode display labels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated composer.
    #[must_use]
    pub fn models(mut self, models: Vec<String>) -> Self {
        let _: &mut Self = self.set_models(models);
        self
    }

    /// Binds an external reactive selected-model index signal.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source composer.
    /// - `Signal<usize>` - Selected model index signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated composer.
    #[must_use]
    pub fn selected_model(mut self, selected: Signal<usize>) -> Self {
        let _: &mut Self = self.set_selected_model(Some(selected));
        self
    }

    /// Sets pending attachment preview chips displayed above the composer input.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source composer.
    /// - `Vec<ChatAttachment>` - Pending attachments.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated composer.
    #[must_use]
    pub fn attachments(mut self, items: Vec<ChatAttachment>) -> Self {
        let _: &mut Self = self.set_attachments(items);
        self
    }

    /// Enables or disables composer submission controls.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source composer.
    /// - `bool` - Whether the composer is disabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated composer.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        let _: &mut Self = self.set_disabled(disabled);
        self
    }

    /// Registers a submit callback invoked with trimmed non-empty message text.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source composer.
    /// - `CallbackFn` - Send callback closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated composer.
    #[must_use]
    pub fn on_send<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        let _: &mut Self = self.set_on_send(Some(Rc::new(handler)));
        self
    }

    /// Registers a stop-streaming callback invoked when Stop is clicked while streaming.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source composer.
    /// - `CallbackFn` - Stop callback closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated composer.
    #[must_use]
    pub fn on_stop<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn() + 'static,
    {
        let _: &mut Self = self.set_on_stop(Some(Rc::new(handler)));
        self
    }

    /// Binds a reactive compact status/telemetry text signal displayed directly to the left of the Send/Stop button.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source composer.
    /// - `Signal<String>` - Reactive telemetry string (e.g. elapsed time, token usage, and context occupancy).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated composer.
    #[must_use]
    pub fn status_text(mut self, text_sig: Signal<String>) -> Self {
        let _: &mut Self = self.set_status_text(Some(text_sig));
        self
    }

    /// Registers an attachment trigger callback invoked when Attach is clicked.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source composer.
    /// - `CallbackFn` - Attachment trigger closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated composer.
    #[must_use]
    pub fn on_attach<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn() + 'static,
    {
        let _: &mut Self = self.set_on_attach(Some(Rc::new(handler)));
        self
    }

    /// Binds a reactive flag allowing submission with empty draft text (e.g. when attachments are queued).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source composer.
    /// - `Signal<bool>` - Reactive empty-send allowance signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated composer.
    #[must_use]
    pub fn allow_empty_send(mut self, allow_sig: Signal<bool>) -> Self {
        let _: &mut Self = self.set_allow_empty_send(Some(allow_sig));
        self
    }
}

/// Component rendering implementation for [`EuvChatComposer`].
impl EuvChatComposer {
    /// Renders `EuvChatComposer` with auto-growing multiline input, Enter-to-send/Shift+Enter newline handling, Send/Stop toggle, model selector, and attachment trigger.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Composer component descriptor.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted composer root node handle.
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let palette: ThemePalette = init_tok.get_palette();
        let geom: ThemeGeometry = init_tok.get_geometry();
        let card_surf: SurfaceColors = palette.surface(SurfaceRole::Card);
        let value_sig: Signal<String> = self.get_value();
        let streaming_sig: Signal<bool> = self.get_is_streaming();
        let disabled: bool = self.get_disabled();
        let allow_empty_sig: Option<Signal<bool>> = self.get_allow_empty_send();
        let Self {
            placeholder,
            models,
            selected_model,
            status_text,
            attachments,
            style,
            parts,
            on_send,
            on_stop,
            on_attach,
            ..
        } = self;
        let root_ov: Option<Style> = parts.root_override(*style);
        let input_ov: Option<Style> = parts.get(EuvUiPart::Input);
        let footer_ov: Option<Style> = parts.get(EuvUiPart::Footer);
        let toolbar_ov: Option<Style> = parts.get(EuvUiPart::Toolbar);
        let actions_ov: Option<Style> = parts.get(EuvUiPart::Actions);
        let action_ov: Option<Style> = parts.get(EuvUiPart::Action);
        let helper_ov: Option<Style> = parts.get(EuvUiPart::Helper);
        let badge_ov: Option<Style> = parts.get(EuvUiPart::Badge);
        let hint: String = if placeholder.is_empty() {
            CHAT_DEFAULT_PLACEHOLDER.to_string()
        } else {
            placeholder.clone()
        };
        let initial_val: String = value_sig.get_untracked();
        let initial_h: f32 = compute_composer_height(initial_val.as_str());
        let root_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(6.0))
            Space::Padding(Edges::new(10.0, 12.0, 8.0, 12.0))
            Paint::Background(card_surf.get_bg())
            Paint::Border(Border::new(geom.get_border_width(), card_surf.get_border()))
            Paint::Radius(Length::Number(geom.get_radius_xl().max(16.0)))
        }
        .with_overrides(root_ov);
        let input_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Auto)
            Height::Min(Length::Number(initial_h))
            Height::Max(Length::Number(CHAT_COMPOSER_MAX_HEIGHT))
            Space::Padding(Edges::new(2.0, 2.0, 2.0, 2.0))
            Paint::Background(COLOR_TRANSPARENT)
            Paint::Border(Border::new(0.0, COLOR_TRANSPARENT))
            Layout::Overflow(Overflow::Scroll)
            Text::Color(card_surf.get_fg())
            Text::Size(Length::Number(geom.get_font_body()))
        }
        .with_overrides(input_ov);
        let footer_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::new(2.0, 0.0, 0.0, 0.0))
        }
        .with_overrides(footer_ov);
        let left_tools_st: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::Wrap(FlexWrap::Wrap)
            Space::Gap(Length::Number(SPACE_XS))
        }
        .with_overrides(toolbar_ov);
        let right_tools_st: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Flex::Shrink(FlexFactor::None)
        }
        .with_overrides(actions_ov);
        let status_txt_st: Style = style! {
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(11.0))
            Text::Color(palette.get_muted_foreground())
            Flex::Shrink(FlexFactor::None)
        }
        .with_overrides(helper_ov);
        let status_sig_opt: Option<Signal<String>> = *status_text;
        let init_status_text: String = status_sig_opt
            .map(|sig: Signal<String>| sig.get_untracked())
            .unwrap_or_default();
        let has_status_sig: bool = status_sig_opt.is_some();
        let mut status_text_node: NodeId = NodeId::default();
        let action_host_st: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
            Flex::Shrink(FlexFactor::None)
        };
        let chips_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let on_change_cb = move |ui_event: &Event| {
            if let EventKind::Change(next_text) = ui_event.get_kind() {
                let _: bool = value_sig.set_if_changed(next_text.clone());
            }
        };
        let send_cb_key: Option<ChatSendCallback> = on_send.as_ref().map(Rc::clone);
        let mut input_node: NodeId = NodeId::default();
        let mut root_node: NodeId = NodeId::default();
        let mut action_host: NodeId = NodeId::default();
        let mut attach_row: NodeId = NodeId::default();
        let has_models: bool = !models.is_empty();
        let has_attach_cb: bool = on_attach.is_some();
        let model_sig: Signal<usize> = selected_model.unwrap_or_else(|| Signal::new(0));
        let model_list: Rc<Vec<String>> = Rc::new(models.clone());
        let init_model_idx: usize = if model_list.is_empty() {
            0
        } else {
            model_sig.get_untracked() % model_list.len()
        };
        let init_model_label: String = model_list.get(init_model_idx).cloned().unwrap_or_default();
        let model_list_click: Rc<Vec<String>> = Rc::clone(&model_list);
        let muted_surf: SurfaceColors = palette.surface(SurfaceRole::Muted);
        let model_pill_st: Style = style! {
            Height::Size(Length::Number(26.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Space::Padding(Edges::new(0.0, 10.0, 0.0, 10.0))
            Paint::Radius(Length::Number(RADIUS_PILL))
            Paint::Background(muted_surf.get_bg())
            if disabled { Paint::Opacity(Opacity::Number(0.45)) } else { Paint::Opacity(Opacity::Opaque) }
            Interact::Cursor(if disabled { CursorIcon::NotAllowed } else { CursorIcon::Pointer })
        }
        .with_overrides(badge_ov);
        let model_pill_txt_st: Style = style! {
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::Medium)
            Text::Color(palette.get_muted_foreground())
            Interact::PointerEvents(PointerEvents::None)
        }
        .with_overrides(badge_ov);
        let model_btn: NodeId = view! {
            row {
                style: model_pill_st
                role: A11yRole::Button
                a11y_label: init_model_label.clone()
                a11y_disabled: disabled
                on_click: move |_: &Event| {
                    if !disabled && !model_list_click.is_empty() {
                        let next_idx: usize =
                        (model_sig.get_untracked() + 1) % model_list_click.len();
                        let _: bool = model_sig.set_if_changed(next_idx);
                    }
                }
                text {
                    style: model_pill_txt_st
                    { init_model_label }
                }
            }
        };
        let attach_cb_opt: Option<ChatActionCallback> = on_attach.as_ref().map(Rc::clone);
        let attach_btn: NodeId = mount_chat_action_icon_btn(
            CHAT_BTN_ATTACH,
            base_tokens,
            move |bounds: Rect, dl: &mut DisplayList, live_tok: ThemeTokens| {
                let color: Color = live_tok.get_palette().get_muted_foreground();
                draw_chat_attach_icon(bounds, dl, color);
            },
            move |_: &Event| {
                if !disabled && let Some(cb) = &attach_cb_opt {
                    cb();
                }
            },
        );
        if disabled {
            ctx.get_scene().mutate(move |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(attach_btn) {
                    let _: &mut PaintStyle = node
                        .get_mut_style()
                        .get_mut_paint()
                        .set_opacity(0.45)
                        .set_cursor(CursorIcon::NotAllowed);
                    if let Some(a11y) = node.get_mut_a11y().as_mut() {
                        let _: &mut A11yProps = a11y.set_disabled(true);
                    }
                }
            });
        }
        let mut attach_chips: Vec<NodeId> = Vec::with_capacity(attachments.len());
        for att in attachments.iter() {
            let lbl: String = if att.get_size_label().is_empty() {
                att.get_name().clone()
            } else {
                format!("{} ({})", att.get_name(), att.get_size_label())
            };
            attach_chips.push(EuvBadge::new(lbl, EuvTone::Neutral, base_tokens).mount());
        }
        let has_attach: bool = !attach_chips.is_empty();
        let caret_pos: usize = initial_val.len();
        let mounted: NodeId = view! {
            column {
                node_ref: root_node
                style: root_st
                role: A11yRole::Group
                a11y_label: CHAT_A11Y_COMPOSER.to_string()
                if has_attach {
                    row {
                        node_ref: attach_row
                        style: chips_st
                    }
                }
                input {
                    node_ref: input_node
                    value: initial_val.clone()
                    placeholder: hint.clone()
                    caret: caret_pos
                    multiline: true
                    disabled: disabled
                    focusable: !disabled
                    style: input_st
                    role: A11yRole::TextInput
                    a11y_label: hint
                    a11y_value: initial_val
                    a11y_disabled: disabled
                    on_change: on_change_cb
                }
                row {
                    style: footer_st
                    row {
                        style: left_tools_st
                        if has_attach_cb {
                            { attach_btn }
                        }
                        if has_models {
                            { model_btn }
                        }
                    }
                    row {
                        style: right_tools_st
                        if has_status_sig {
                            text {
                                node_ref: status_text_node
                                style: status_txt_st
                                { init_status_text }
                            }
                        }
                        row {
                            node_ref: action_host
                            style: action_host_st
                        }
                    }
                }
            }
        };
        if has_attach {
            ctx.append_many(attach_row, attach_chips.as_slice());
        }
        attach_input_context_menu(input_node, base_tokens);
        let handle_btn_clear: WeakSceneHandle = ctx.get_scene().downgrade();
        if !disabled {
            let handle_key: WeakSceneHandle = ctx.get_scene().downgrade();
            ctx.on_key(input_node, move |ui_event: &Event| {
                if let EventKind::KeyDown(KeyCode::Enter, mods) = ui_event.get_kind() {
                    let is_composing: bool = handle_key.with_read(
                        |tree: &SceneTree| {
                            tree.get_node(input_node).is_some_and(|node: &SceneNode| {
                                matches!(node.get_kind(), NodeKind::Input(inp) if !inp.get_preedit().is_empty())
                            })
                        },
                        false,
                    );
                    if is_composing {
                        return;
                    }
                    if mods.get_shift() {
                        let mut next_val: String = value_sig.get_untracked();
                        let next_from_tree: Option<String> = handle_key.with_write(
                            |tree: &mut SceneTree| {
                                if let Some(node) = tree.get_node_mut(input_node) {
                                    let content_w: f32 =
                                        node.get_layout_box().get_content_bounds().get_width();
                                    let next_info: Option<(String, usize)> =
                                        if let NodeKind::Input(inp) = node.get_mut_kind() {
                                            inp.insert_str("\n");
                                            Some((inp.get_value().clone(), inp.get_caret()))
                                        } else {
                                            None
                                        };
                                    if let Some((updated, caret_b)) = next_info {
                                        let next_h: f32 = compute_composer_height_with_layout(
                                            updated.as_str(),
                                            "",
                                            caret_b,
                                            content_w,
                                        );
                                        let _: &mut LayoutStyle = node
                                            .get_mut_style()
                                            .get_mut_layout()
                                            .set_min_height(Length::Number(next_h));
                                        let dirty_mask: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                        let dirty_all: u16 = dirty_mask | DIRTY_PAINT;
                                        tree.mark_dirty(input_node, dirty_all | DIRTY_TEXT);
                                        return Some(updated);
                                    }
                                }
                                None
                            },
                            None,
                        );
                        if let Some(updated) = next_from_tree {
                            next_val = updated;
                        } else {
                            next_val.push('\n');
                        }
                        let _: bool = value_sig.set_if_changed(next_val);
                    } else {
                        let cur: String = handle_key.with_read(
                            |tree: &SceneTree| {
                                tree.get_node(input_node)
                                    .and_then(|node: &SceneNode| match node.get_kind() {
                                        NodeKind::Input(inp) => Some(inp.get_value().clone()),
                                        _ => None,
                                    })
                                    .unwrap_or_else(|| value_sig.get_untracked())
                            },
                            value_sig.get_untracked(),
                        );
                        let trimmed: &str = cur.trim();
                        let allow_empty_now: bool =
                            allow_empty_sig.is_some_and(|sig: Signal<bool>| sig.get_untracked());
                        if !trimmed.is_empty() || allow_empty_now {
                            if let Some(cb) = &send_cb_key {
                                cb(trimmed);
                            }
                            let _: bool = value_sig.set(String::new());
                            let empty_h: f32 = compute_composer_height("");
                            handle_key.with_write(
                                |tree: &mut SceneTree| {
                                    if let Some(node) = tree.get_node_mut(input_node) {
                                        let _: &mut LayoutStyle = node
                                            .get_mut_style()
                                            .get_mut_layout()
                                            .set_min_height(Length::Number(empty_h));
                                        if let NodeKind::Input(inp) = node.get_mut_kind() {
                                            let _: &mut InputNodeState = inp.set_value(String::new());
                                        }
                                        if let Some(a11y) = node.get_mut_a11y().as_mut() {
                                            let _: &mut A11yProps = a11y.set_value(String::new());
                                        }
                                        let dirty_mask: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                        let dirty_all: u16 = dirty_mask | DIRTY_PAINT;
                                        tree.mark_dirty(input_node, dirty_all | DIRTY_TEXT);
                                    }
                                },
                                (),
                            );
                        }
                    }
                }
            });
        }
        let handle_val: SceneHandle = ctx.get_scene().clone();
        let handle_btn: SceneHandle = ctx.get_scene().clone();
        let handle_model: SceneHandle = ctx.get_scene().clone();
        let handle_status: SceneHandle = ctx.get_scene().clone();
        let handle_theme: SceneHandle = ctx.get_scene().clone();
        let ctx_btn: Context = ctx.clone();
        let send_cb_btn: Option<ChatSendCallback> = on_send.as_ref().map(Rc::clone);
        let stop_cb_btn: Option<ChatActionCallback> = on_stop.as_ref().map(Rc::clone);
        let prev_key: Cell<ThemeKey> = Cell::new(init_tok.key());
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = Effect::new(move || {
                let next_val: String = value_sig.get();
                handle_val.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(input_node) {
                            let content_w: f32 =
                                node.get_layout_box().get_content_bounds().get_width();
                            let (live_preedit, live_caret): (String, usize) =
                                if let NodeKind::Input(inp) = node.get_mut_kind() {
                                    let clear_pe: bool =
                                        next_val.is_empty() && !inp.get_preedit().is_empty();
                                    if inp.get_value() != &next_val || clear_pe {
                                        let _: &mut InputNodeState =
                                            inp.set_value(next_val.clone());
                                    }
                                    (inp.get_preedit().clone(), inp.get_caret())
                                } else {
                                    (String::new(), next_val.len())
                                };
                            let next_h: f32 = compute_composer_height_with_layout(
                                next_val.as_str(),
                                live_preedit.as_str(),
                                live_caret,
                                content_w,
                            );
                            let _: &mut LayoutStyle = node
                                .get_mut_style()
                                .get_mut_layout()
                                .set_min_height(Length::Number(next_h));
                            if let Some(a11y) = node.get_mut_a11y().as_mut() {
                                let _: &mut A11yProps = a11y.set_value(next_val);
                            }
                            let dirty_layout_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            let dirty_all: u16 = dirty_layout_sub | DIRTY_PAINT;
                            tree.mark_dirty(input_node, dirty_all | DIRTY_TEXT);
                        }
                    },
                    (),
                );
            });
            let has_draft_memo: Memo<bool> = Memo::new(move || {
                let has_text: bool = !value_sig.get().trim().is_empty();
                let allow_empty: bool = allow_empty_sig.is_some_and(|sig: Signal<bool>| sig.get());
                has_text || allow_empty
            });
            let _: Effect = Effect::new(move || {
                let is_stream: bool = streaming_sig.get();
                let has_sendable_payload: bool = has_draft_memo.get();
                let show_send_during_stream: bool = is_stream && has_sendable_payload;
                let can_send_now: bool = !disabled && has_sendable_payload;
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let send_cb_local: Option<ChatSendCallback> = send_cb_btn.as_ref().map(Rc::clone);
                let stop_cb_local: Option<ChatActionCallback> = stop_cb_btn.as_ref().map(Rc::clone);
                let handle_btn_local: WeakSceneHandle = handle_btn_clear.clone();
                let btn_nodes: Vec<NodeId> = Context::with(ctx_btn.clone(), || {
                    let live_pal: ThemePalette = tok.get_palette();
                    let icon_st: Style = style! {
                        Width::Size(Length::Number(15.0))
                        Height::Size(Length::Number(15.0))
                        Interact::PointerEvents(PointerEvents::None)
                    };
                    let mut out: Vec<NodeId> = Vec::with_capacity(2);
                    if is_stream {
                        let stop_surf: SurfaceColors = live_pal.surface(SurfaceRole::Destructive);
                        let stop_fg: Color = stop_surf.get_fg();
                        let stop_st: Style = style! {
                            Width::Size(Length::Number(CHAT_COMPOSER_SEND_SIZE))
                            Height::Size(Length::Number(CHAT_COMPOSER_SEND_SIZE))
                            Flex::Direction(FlexDirection::Row)
                            Flex::AlignItems(AlignItems::Center)
                            Flex::JustifyContent(JustifyContent::Center)
                            Paint::Radius(Length::Number(RADIUS_PILL))
                            Paint::Background(stop_surf.get_bg())
                            Interact::Cursor(CursorIcon::Pointer)
                            Flex::Shrink(FlexFactor::None)
                        }
                        .with_overrides(action_ov);
                        let stop_btn: NodeId = view! {
                            row {
                                style: stop_st
                                role: A11yRole::Button
                                a11y_label: CHAT_BTN_STOP.to_string()
                                on_click: move |_: &Event| {
                                    if let Some(cb) = &stop_cb_local {
                                        cb();
                                    }
                                }
                                canvas {
                                    style: icon_st
                                    painter: move |bounds: Rect, dl: &mut DisplayList| {
                                        draw_chat_stop_icon(bounds, dl, stop_fg);
                                    }
                                }
                            }
                        };
                        out.push(stop_btn);
                    }
                    if !is_stream || show_send_during_stream {
                        let send_surf: SurfaceColors = live_pal.surface(SurfaceRole::Primary);
                        let send_fg: Color = send_surf.get_fg();
                        let send_st: Style = style! {
                            Width::Size(Length::Number(CHAT_COMPOSER_SEND_SIZE))
                            Height::Size(Length::Number(CHAT_COMPOSER_SEND_SIZE))
                            Flex::Direction(FlexDirection::Row)
                            Flex::AlignItems(AlignItems::Center)
                            Flex::JustifyContent(JustifyContent::Center)
                            Paint::Radius(Length::Number(RADIUS_PILL))
                            Paint::Background(send_surf.get_bg())
                            if !can_send_now { Paint::Opacity(Opacity::Number(0.45)) } else { Paint::Opacity(Opacity::Opaque) }
                            Interact::Cursor(if can_send_now { CursorIcon::Pointer } else { CursorIcon::NotAllowed })
                            Flex::Shrink(FlexFactor::None)
                        }
                        .with_overrides(action_ov);
                        let send_btn: NodeId = view! {
                            row {
                                style: send_st
                                role: A11yRole::Button
                                a11y_label: CHAT_BTN_SEND.to_string()
                                a11y_disabled: !can_send_now
                                on_click: move |_: &Event| {
                                    if disabled {
                                        return;
                                    }
                                    let cur: String = handle_btn_local.with_read(
                                        |tree: &SceneTree| {
                                            tree.get_node(input_node)
                                            .and_then(|node: &SceneNode| match node.get_kind() {
                                                NodeKind::Input(inp) => {
                                                    Some(inp.get_value().clone())
                                                }
                                                _ => None,
                                            })
                                            .unwrap_or_else(|| value_sig.get_untracked())
                                        },
                                        value_sig.get_untracked(),
                                    );
                                    let trimmed: &str = cur.trim();
                                    let allow_empty_now: bool = allow_empty_sig
                                    .is_some_and(|sig: Signal<bool>| sig.get_untracked());
                                    if !trimmed.is_empty() || allow_empty_now {
                                        if let Some(cb) = &send_cb_local {
                                            cb(trimmed);
                                        }
                                        let _: bool = value_sig.set(String::new());
                                        let empty_h: f32 = compute_composer_height("");
                                        handle_btn_local.with_write(
                                            |tree: &mut SceneTree| {
                                                if let Some(node) = tree.get_node_mut(input_node) {
                                                    let _: &mut LayoutStyle = node
                                                    .get_mut_style()
                                                    .get_mut_layout()
                                                    .set_min_height(Length::Number(empty_h));
                                                    if let NodeKind::Input(inp) =
                                                    node.get_mut_kind()
                                                    {
                                                        let _: &mut InputNodeState =
                                                        inp.set_value(String::new());
                                                    }
                                                    if let Some(a11y) = node.get_mut_a11y().as_mut()
                                                    {
                                                        let _: &mut A11yProps =
                                                        a11y.set_value(String::new());
                                                    }
                                                    let dirty_mask: u16 =
                                                    DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                                    let dirty_all: u16 = dirty_mask | DIRTY_PAINT;
                                                    tree.mark_dirty(
                                                        input_node,
                                                        dirty_all | DIRTY_TEXT,
                                                    );
                                                }
                                            },
                                            (),
                                        );
                                    }
                                }
                                canvas {
                                    style: icon_st
                                    painter: move |bounds: Rect, dl: &mut DisplayList| {
                                        draw_chat_send_icon(bounds, dl, send_fg);
                                    }
                                }
                            }
                        };
                        out.push(send_btn);
                    }
                    out
                });
                handle_btn.replace_children_safe(action_host, &btn_nodes);
            });
            let _: Effect = Effect::new(move || {
                if !has_models {
                    return;
                }
                let idx: usize = model_sig.get();
                let next_lbl: String = model_list
                    .get(idx % model_list.len())
                    .cloned()
                    .unwrap_or_default();
                handle_model.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(child_id) = tree.first_child(model_btn)
                            && let Some(node) = tree.get_node_mut(child_id)
                        {
                            let _: &mut SceneNode = node.set_kind(NodeKind::Text(next_lbl));
                            tree.mark_dirty(child_id, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            let _: Effect = Effect::new(move || {
                let Some(sig) = status_sig_opt else {
                    return;
                };
                let next_status: String = sig.get();
                handle_status.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(status_text_node) {
                            let _: &mut SceneNode = node.set_kind(NodeKind::Text(next_status));
                            tree.mark_dirty(status_text_node, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            Effect::new(move || {
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                if prev_key.replace(tok.key()) == tok.key() {
                    return;
                }
                let pal: ThemePalette = tok.get_palette();
                let gm: ThemeGeometry = tok.get_geometry();
                let surf: SurfaceColors = pal.surface(SurfaceRole::Card);
                handle_theme.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(root_node) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(surf.get_bg()))
                                .set_border(Border::new(gm.get_border_width(), surf.get_border()));
                            EuvPartStyles::reapply_paint_overrides(
                                node.get_mut_style().get_mut_paint(),
                                root_ov,
                            );
                            tree.mark_dirty(root_node, DIRTY_PAINT);
                        }
                        if let Some(node) = tree.get_node_mut(input_node) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(COLOR_TRANSPARENT))
                                .set_border(Border::new(0.0, COLOR_TRANSPARENT));
                            let _: &mut TextStyle =
                                node.get_mut_style().get_mut_text().set_color(surf.get_fg());
                            EuvPartStyles::reapply_visual_overrides(node.get_mut_style(), input_ov);
                            tree.mark_dirty(input_node, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(tree, &[root_node, input_node]);
                tree.attach_scope(mounted, scope);
            },
            (),
        );
        mounted
    }
}
