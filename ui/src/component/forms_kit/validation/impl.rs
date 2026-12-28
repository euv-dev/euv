use super::*;

/// Construction and evaluation helpers for `EuvValidationRule`.
impl EuvValidationRule {
    /// Creates a `Pattern` validation rule from prefix, substring, suffix, and message strings.
    ///
    /// # Arguments
    ///
    /// - `PrefixText` - Required prefix (`""` to skip).
    /// - `ContainsText` - Required substring (`""` to skip).
    /// - `SuffixText` - Required suffix (`""` to skip).
    /// - `MessageText` - Custom error message (`""` uses default message).
    ///
    /// # Returns
    ///
    /// - `Self` - Configured `Pattern` rule.
    #[must_use]
    pub fn pattern<PrefixText, ContainsText, SuffixText, MessageText>(
        prefix: PrefixText,
        contains: ContainsText,
        suffix: SuffixText,
        message: MessageText,
    ) -> Self
    where
        PrefixText: Into<String>,
        ContainsText: Into<String>,
        SuffixText: Into<String>,
        MessageText: Into<String>,
    {
        Self::Pattern {
            prefix: prefix.into(),
            contains: contains.into(),
            suffix: suffix.into(),
            message: message.into(),
        }
    }

    /// Creates a `Custom` validation rule wrapping a closure predicate.
    ///
    /// # Arguments
    ///
    /// - `PredicateFn` - Validation closure returning `Ok(())` or `Err(String)`.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured `Custom` rule.
    #[must_use]
    pub fn custom<PredicateFn>(predicate: PredicateFn) -> Self
    where
        PredicateFn: Fn(&str) -> Result<(), String> + 'static,
    {
        Self::Custom(Rc::new(predicate))
    }

    /// Evaluates this validation rule against `value`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Field value to validate.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` when valid, or `Err(String)` describing the failure.
    pub fn validate(&self, value: &str) -> Result<(), String> {
        match self {
            Self::Required => {
                if value.trim().is_empty() {
                    Err(ERR_VALIDATION_REQUIRED.to_string())
                } else {
                    Ok(())
                }
            }
            Self::MinLen(min_len) => {
                let count: usize = count_graphemes(value);
                if count < *min_len {
                    Err(format!("Must be at least {min_len} characters."))
                } else {
                    Ok(())
                }
            }
            Self::MaxLen(max_len) => {
                let count: usize = count_graphemes(value);
                if count > *max_len {
                    Err(format!("Must be at most {max_len} characters."))
                } else {
                    Ok(())
                }
            }
            Self::MinVal(min_val) => {
                let parsed: f64 = match value.trim().parse::<f64>() {
                    Ok(num) => num,
                    Err(_) => return Err(ERR_VALIDATION_NUMERIC.to_string()),
                };
                if !parsed.is_finite() {
                    return Err(ERR_VALIDATION_NUMERIC.to_string());
                }
                if parsed < *min_val {
                    Err(format!("Must be at least {min_val}."))
                } else {
                    Ok(())
                }
            }
            Self::MaxVal(max_val) => {
                let parsed: f64 = match value.trim().parse::<f64>() {
                    Ok(num) => num,
                    Err(_) => return Err(ERR_VALIDATION_NUMERIC.to_string()),
                };
                if !parsed.is_finite() {
                    return Err(ERR_VALIDATION_NUMERIC.to_string());
                }
                if parsed > *max_val {
                    Err(format!("Must be at most {max_val}."))
                } else {
                    Ok(())
                }
            }
            Self::Email => {
                if is_valid_email_str(value) {
                    Ok(())
                } else {
                    Err(ERR_VALIDATION_EMAIL.to_string())
                }
            }
            Self::Url => {
                if is_valid_url_str(value) {
                    Ok(())
                } else {
                    Err(ERR_VALIDATION_URL.to_string())
                }
            }
            Self::Pattern {
                prefix,
                contains,
                suffix,
                message,
            } => {
                let prefix_ok: bool = prefix.is_empty() || value.starts_with(prefix.as_str());
                let contains_ok: bool = contains.is_empty() || value.contains(contains.as_str());
                let suffix_ok: bool = suffix.is_empty() || value.ends_with(suffix.as_str());
                if prefix_ok && contains_ok && suffix_ok {
                    Ok(())
                } else if message.is_empty() {
                    Err(ERR_VALIDATION_PATTERN.to_string())
                } else {
                    Err(message.clone())
                }
            }
            Self::Custom(predicate) => predicate(value),
        }
    }
}

/// Inspection helpers for `EuvValidationState`.
impl EuvValidationState {
    /// Returns `true` when this state represents a blocking validation error.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether this state is `EuvValidationState::Error`.
    #[must_use]
    pub fn is_error(&self) -> bool {
        matches!(self, Self::Error(_))
    }

    /// Returns `true` when this state represents a passed validation check.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether this state is `EuvValidationState::Valid`.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        matches!(self, Self::Valid)
    }

    /// Returns the attached warning or error message, if any.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Caption text for `Warning` or `Error`, else `None`.
    #[must_use]
    pub fn message(&self) -> Option<&str> {
        match self {
            Self::Warning(msg) | Self::Error(msg) => Some(msg.as_str()),
            Self::Idle | Self::Valid => None,
        }
    }
}

/// Field registration and reactive validation operations for `EuvFormValidator`.
impl EuvFormValidator {
    /// Registers a named field with its reactive value signal and rule list, returning its reactive error signal.
    ///
    /// # Arguments
    ///
    /// - `FieldName` - Unique field key name.
    /// - `Signal<String>` - Bound field input value signal.
    /// - `Vec<EuvValidationRule>` - Ordered rules validated against the value.
    ///
    /// # Returns
    ///
    /// - `Signal<Option<String>>` - Reactive error signal ready to bind to `EuvFormField`.
    pub fn register_field<FieldName>(
        &self,
        name: FieldName,
        value: Signal<String>,
        rules: Vec<EuvValidationRule>,
    ) -> Signal<Option<String>>
    where
        FieldName: Into<String>,
    {
        let key: String = name.into();
        let err_sig: Signal<Option<String>> = Signal::new(None);
        let state_sig: Signal<EuvValidationState> = Signal::new(EuvValidationState::Idle);
        let entry: RegisteredValidationField = RegisteredValidationField {
            name: key.clone(),
            value,
            rules,
            error: err_sig,
            state: state_sig,
        };
        let Self { registry } = self;
        if let Ok(mut reg) = registry.try_borrow_mut() {
            if let Some(existing) = reg
                .fields
                .iter_mut()
                .find(|item: &&mut RegisteredValidationField| item.name == key)
            {
                let reused_err: Signal<Option<String>> = existing.error;
                existing.value = value;
                existing.rules = entry.rules;
                return reused_err;
            }
            reg.fields.push(entry);
        }
        err_sig
    }

    /// Returns the reactive error message signal for a registered field by `name`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Registered field name.
    ///
    /// # Returns
    ///
    /// - `Option<Signal<Option<String>>>` - Matching error signal, or `None` if unregistered.
    #[must_use]
    pub fn error_signal(&self, name: &str) -> Option<Signal<Option<String>>> {
        let Self { registry } = self;
        registry
            .try_borrow()
            .ok()
            .and_then(|reg: Ref<'_, FormValidatorRegistry>| {
                reg.fields
                    .iter()
                    .find(|item: &&RegisteredValidationField| item.name == name)
                    .map(|item: &RegisteredValidationField| item.error)
            })
    }

    /// Returns the reactive validation state signal for a registered field by `name`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Registered field name.
    ///
    /// # Returns
    ///
    /// - `Option<Signal<EuvValidationState>>` - Matching state signal, or `None` if unregistered.
    #[must_use]
    pub fn state_signal(&self, name: &str) -> Option<Signal<EuvValidationState>> {
        let Self { registry } = self;
        registry
            .try_borrow()
            .ok()
            .and_then(|reg: Ref<'_, FormValidatorRegistry>| {
                reg.fields
                    .iter()
                    .find(|item: &&RegisteredValidationField| item.name == name)
                    .map(|item: &RegisteredValidationField| item.state)
            })
    }

    /// Assigns a non-blocking advisory warning state to a registered field.
    ///
    /// # Arguments
    ///
    /// - `&str` - Registered field name.
    /// - `MessageText` - Warning message string.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if the field was found and updated.
    pub fn set_warning<MessageText>(&self, name: &str, message: MessageText) -> bool
    where
        MessageText: Into<String>,
    {
        let target: Option<(Signal<Option<String>>, Signal<EuvValidationState>)> = {
            let Self { registry } = self;
            registry
                .try_borrow()
                .ok()
                .and_then(|reg: Ref<'_, FormValidatorRegistry>| {
                    reg.fields
                        .iter()
                        .find(|item: &&RegisteredValidationField| item.name == name)
                        .map(|item: &RegisteredValidationField| (item.error, item.state))
                })
        };
        let Some((err_sig, state_sig)) = target else {
            return false;
        };
        let _: bool = err_sig.set_if_changed(None);
        let _: bool = state_sig.set_if_changed(EuvValidationState::Warning(message.into()));
        true
    }

    /// Validates a single registered field, updating its reactive error and state signals.
    ///
    /// # Arguments
    ///
    /// - `&str` - Registered field name.
    ///
    /// # Returns
    ///
    /// - `EuvValidationState` - Computed field validation state (`Idle` if unregistered).
    pub fn validate_field(&self, name: &str) -> EuvValidationState {
        let snapshot: Option<RegisteredValidationField> = {
            let Self { registry } = self;
            registry
                .try_borrow()
                .ok()
                .and_then(|reg: Ref<'_, FormValidatorRegistry>| {
                    reg.fields
                        .iter()
                        .find(|item: &&RegisteredValidationField| item.name == name)
                        .cloned()
                })
        };
        let Some(field) = snapshot else {
            return EuvValidationState::Idle;
        };
        let current_value: String = field.value.get_untracked();
        let next_state: EuvValidationState = evaluate_rules(&field.rules, &current_value);
        let next_err: Option<String> = match &next_state {
            EuvValidationState::Error(msg) => Some(msg.clone()),
            EuvValidationState::Idle
            | EuvValidationState::Valid
            | EuvValidationState::Warning(_) => None,
        };
        let _: bool = field.error.set_if_changed(next_err);
        let _: bool = field.state.set_if_changed(next_state.clone());
        next_state
    }

    /// Validates every registered field, updating all error and state signals.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when every registered field satisfies its rules.
    pub fn validate_all(&self) -> bool {
        let snapshots: Vec<RegisteredValidationField> = {
            let Self { registry } = self;
            registry
                .try_borrow()
                .map(|reg: Ref<'_, FormValidatorRegistry>| reg.fields.clone())
                .unwrap_or_default()
        };
        let mut all_valid: bool = true;
        for field in snapshots.iter() {
            let current_value: String = field.value.get_untracked();
            let next_state: EuvValidationState = evaluate_rules(&field.rules, &current_value);
            let next_err: Option<String> = match &next_state {
                EuvValidationState::Error(msg) => {
                    all_valid = false;
                    Some(msg.clone())
                }
                EuvValidationState::Idle
                | EuvValidationState::Valid
                | EuvValidationState::Warning(_) => None,
            };
            let _: bool = field.error.set_if_changed(next_err);
            let _: bool = field.state.set_if_changed(next_state);
        }
        all_valid
    }

    /// Checks whether all registered fields currently pass their rules without mutating error signals.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when every registered field currently satisfies its rules.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        let snapshots: Vec<RegisteredValidationField> = {
            let Self { registry } = self;
            registry
                .try_borrow()
                .map(|reg: Ref<'_, FormValidatorRegistry>| reg.fields.clone())
                .unwrap_or_default()
        };
        for field in snapshots.iter() {
            let current_value: String = field.value.get_untracked();
            if evaluate_rules(&field.rules, &current_value).is_error() {
                return false;
            }
        }
        true
    }

    /// Clears all error and warning messages across every registered field, resetting states to `Idle`.
    pub fn clear_errors(&self) {
        let targets: Vec<(Signal<Option<String>>, Signal<EuvValidationState>)> = {
            let Self { registry } = self;
            registry
                .try_borrow()
                .map(|reg: Ref<'_, FormValidatorRegistry>| {
                    reg.fields
                        .iter()
                        .map(|item: &RegisteredValidationField| (item.error, item.state))
                        .collect::<Vec<(Signal<Option<String>>, Signal<EuvValidationState>)>>()
                })
                .unwrap_or_default()
        };
        for (err_sig, state_sig) in targets.into_iter() {
            let _: bool = err_sig.set_if_changed(None);
            let _: bool = state_sig.set_if_changed(EuvValidationState::Idle);
        }
    }

    /// Returns the number of registered fields in this validator.
    ///
    /// # Returns
    ///
    /// - `usize` - Total count of registered fields.
    #[must_use]
    pub fn field_count(&self) -> usize {
        let Self { registry } = self;
        registry
            .try_borrow()
            .map(|reg: Ref<'_, FormValidatorRegistry>| reg.fields.len())
            .unwrap_or(0)
    }
}

/// Fluent helpers and contrast-safe color resolution for `EuvFormField`.
impl EuvFormField {
    /// Appends a single mounted control node into the field body.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Mounted control node handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated form field descriptor.
    #[must_use]
    pub fn child(mut self, child: NodeId) -> Self {
        self.get_mut_children().push(child);
        self
    }

    /// Resolves contrast-safe `(label_fg, required_fg, hint_fg, error_fg, warning_fg)` colors against the card surface.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Active theme palette.
    ///
    /// # Returns
    ///
    /// - `(Color, Color, Color, Color, Color)` - Contrast-safe label, required mark, hint, error, and warning foreground colors.
    #[must_use]
    pub fn caption_colors(palette: ThemePalette) -> (Color, Color, Color, Color, Color) {
        let card_surface: SurfaceColors = palette.surface(SurfaceRole::Card);
        let card_bg: Color = card_surface.get_bg();
        let label_fg: Color = card_surface.get_fg();
        let required_fg: Color =
            palette.readable_foreground_with(palette.get_destructive(), card_bg);
        let hint_fg: Color =
            palette.readable_foreground_with(palette.get_muted_foreground(), card_bg);
        let error_fg: Color = palette.readable_foreground_with(palette.get_destructive(), card_bg);
        let warning_fg: Color = palette.readable_foreground_with(palette.get_warning(), card_bg);
        (label_fg, required_fg, hint_fg, error_fg, warning_fg)
    }
}

/// Component rendering implementation for [`EuvFormField`].
impl EuvFormField {
    /// Renders `EuvFormField` into the ambient framework-managed `Context`.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let init_palette: ThemePalette = init_tok.get_palette();
        let required: bool = self.get_required();
        let disabled: bool = self.get_disabled();
        let Self {
            label,
            hint,
            error,
            validation_state,
            children,
            style,
            parts,
            ..
        } = self;
        let label_owned: String = label.clone();
        let hint_owned: String = hint.clone();
        let error_sig_opt: Option<Signal<Option<String>>> = *error;
        let state_sig_opt: Option<Signal<EuvValidationState>> = *validation_state;
        let child_nodes: Vec<NodeId> = children.clone();
        let label_ov: Option<Style> = parts.get(EuvUiPart::Label);
        let req_ov: Option<Style> = parts.get(EuvUiPart::Indicator);
        let helper_ov: Option<Style> = parts.get(EuvUiPart::Helper);
        let error_ov: Option<Style> = parts.get(EuvUiPart::Error);
        let (label_fg, required_fg, hint_fg, error_fg, warning_fg): (
            Color,
            Color,
            Color,
            Color,
            Color,
        ) = Self::caption_colors(init_palette);
        let root_base_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_XS))
            if disabled { Paint::Opacity(Opacity::Number(FORM_FIELD_DISABLED_OPACITY)) } else { Paint::Opacity(Opacity::Opaque) }
            Interact::PointerEvents(if disabled { PointerEvents::None } else { PointerEvents::Auto })
        };
        let root_style: Style = parts.apply_root(root_base_style, *style);
        let label_row_style: Style = parts.apply(
            EuvUiPart::Header,
            style! {
                Width::Size(Length::Percent(100.0))
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
            },
        );
        let label_text_style: Style = parts.apply(
            EuvUiPart::Label,
            style! {
                Text::Size(Length::Number(FORM_FIELD_LABEL_FONT_SIZE))
                Text::Weight(FontWeight::Medium)
                Text::Color(label_fg)
            },
        );
        let req_text_style: Style = parts.apply(
            EuvUiPart::Indicator,
            style! {
                Text::Size(Length::Number(FORM_FIELD_LABEL_FONT_SIZE))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(required_fg)
            },
        );
        let body_col_style: Style = parts.apply(
            EuvUiPart::Body,
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_XS))
            },
        );
        let init_caption_state: (String, Color, bool) = {
            let active_err: Option<String> = error_sig_opt
                .and_then(|sig: Signal<Option<String>>| sig.get_untracked())
                .filter(|msg: &String| !msg.trim().is_empty());
            if let Some(err_msg) = active_err {
                (err_msg, error_fg, true)
            } else if let Some(state_val) =
                state_sig_opt.map(|sig: Signal<EuvValidationState>| sig.get_untracked())
            {
                match state_val {
                    EuvValidationState::Error(msg) if !msg.trim().is_empty() => {
                        (msg, error_fg, true)
                    }
                    EuvValidationState::Warning(msg) if !msg.trim().is_empty() => {
                        (msg, warning_fg, false)
                    }
                    _ => (hint_owned.clone(), hint_fg, false),
                }
            } else {
                (hint_owned.clone(), hint_fg, false)
            }
        };
        let init_caption_visible: bool = !init_caption_state.0.trim().is_empty();
        let init_cap_ov: Option<Style> = if init_caption_state.2 {
            EuvPartStyles::combine_optional(helper_ov, error_ov)
        } else {
            helper_ov
        };
        let caption_style: Style = style! {
            Layout::Display(if init_caption_visible { Display::Flex } else { Display::None })
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(FORM_FIELD_CAPTION_FONT_SIZE))
            Text::Color(init_caption_state.1)
        }
        .with_overrides(init_cap_ov);
        let a11y_group_label: String = if label_owned.trim().is_empty() {
            FORM_FIELD_A11Y_FALLBACK.to_string()
        } else {
            label_owned.clone()
        };
        let init_caption_a11y: String = init_caption_state.0.clone();
        let mut label_node: NodeId = NodeId::default();
        let mut req_node: NodeId = NodeId::default();
        let mut body_node: NodeId = NodeId::default();
        let mut caption_node: NodeId = NodeId::default();
        let root: NodeId = view! {
            column {
                style: root_style
                role: A11yRole::Group
                a11y_label: a11y_group_label.clone()
                a11y_disabled: disabled
                if !label_owned.is_empty() {
                    row {
                        style: label_row_style
                        text {
                            node_ref: label_node
                            style: label_text_style
                            { label_owned.clone() }
                        }
                        if required {
                            text {
                                node_ref: req_node
                                style: req_text_style
                                { FORM_FIELD_REQUIRED_MARK }
                            }
                        }
                    }
                }
                column {
                    node_ref: body_node
                    style: body_col_style
                }
                text {
                    node_ref: caption_node
                    style: caption_style
                    role: if init_caption_state.2 { A11yRole::Alert } else { A11yRole::Text }
                    a11y_label: init_caption_a11y
                    a11y_live_region: if init_caption_state.2 {
                        A11yLiveRegion::Assertive
                    } else {
                        A11yLiveRegion::Off
                    }
                    { init_caption_state.0 }
                }
            }
        };
        let handle: SceneHandle = ctx.get_scene().clone();
        let hint_for_fx: String = hint_owned;
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let live_palette: ThemePalette = use_live_tokens(base_tokens).get_palette();
                let (l_fg, r_fg, h_fg, e_fg, w_fg): (Color, Color, Color, Color, Color) =
                    Self::caption_colors(live_palette);
                let live_err: Option<String> = error_sig_opt
                    .and_then(|sig: Signal<Option<String>>| sig.get())
                    .filter(|msg: &String| !msg.trim().is_empty());
                let live_state: Option<EuvValidationState> =
                    state_sig_opt.map(|sig: Signal<EuvValidationState>| sig.get());
                let (next_text, next_color, is_alert): (String, Color, bool) =
                    if let Some(err_msg) = live_err {
                        (err_msg, e_fg, true)
                    } else if let Some(state_val) = live_state {
                        match state_val {
                            EuvValidationState::Error(msg) if !msg.trim().is_empty() => {
                                (msg, e_fg, true)
                            }
                            EuvValidationState::Warning(msg) if !msg.trim().is_empty() => {
                                (msg, w_fg, false)
                            }
                            _ => (hint_for_fx.clone(), h_fg, false),
                        }
                    } else {
                        (hint_for_fx.clone(), h_fg, false)
                    };
                let visible: bool = !next_text.trim().is_empty();
                let cap_ov: Option<Style> = if is_alert {
                    EuvPartStyles::combine_optional(helper_ov, error_ov)
                } else {
                    helper_ov
                };
                handle.with_write(
                    |tree: &mut SceneTree| {
                        if label_node != NodeId::default()
                            && let Some(lbl) = tree.get_node_mut(label_node)
                        {
                            let _: &mut TextStyle =
                                lbl.get_mut_style().get_mut_text().set_color(l_fg);
                            EuvPartStyles::reapply_text_overrides(
                                lbl.get_mut_style().get_mut_text(),
                                label_ov,
                            );
                            tree.mark_dirty(label_node, DIRTY_PAINT);
                        }
                        if req_node != NodeId::default()
                            && let Some(req_n) = tree.get_node_mut(req_node)
                        {
                            let _: &mut TextStyle =
                                req_n.get_mut_style().get_mut_text().set_color(r_fg);
                            EuvPartStyles::reapply_text_overrides(
                                req_n.get_mut_style().get_mut_text(),
                                req_ov,
                            );
                            tree.mark_dirty(req_node, DIRTY_PAINT);
                        }
                        if let Some(cap) = tree.get_node_mut(caption_node) {
                            let st: &mut Style = cap.get_mut_style();
                            let _: &mut LayoutStyle = st.get_mut_layout().set_display(if visible {
                                Display::Flex
                            } else {
                                Display::None
                            });
                            let _: &mut TextStyle = st.get_mut_text().set_color(next_color);
                            EuvPartStyles::reapply_visual_overrides(st, cap_ov);
                            if let NodeKind::Text(ref mut txt) = *cap.get_mut_kind() {
                                *txt = next_text.clone();
                            }
                            let mut next_a11y: A11yProps = A11yProps::new(
                                if is_alert {
                                    A11yRole::Alert
                                } else {
                                    A11yRole::Text
                                },
                                next_text,
                            );
                            if is_alert {
                                let _: &mut A11yProps =
                                    next_a11y.set_live_region(A11yLiveRegion::Assertive);
                            }
                            let _: &mut SceneNode = cap.set_a11y(Some(next_a11y));
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(caption_node, dirty_l | DIRTY_PAINT);
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if !child_nodes.is_empty() {
                    tree.append_children(body_node, &child_nodes);
                }
                let mut owned: Vec<NodeId> = vec![caption_node];
                if label_node != NodeId::default() {
                    owned.push(label_node);
                }
                if req_node != NodeId::default() {
                    owned.push(req_node);
                }
                mark_theme_owned(tree, &owned);
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}
