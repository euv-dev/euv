use super::*;

/// Parsing, fluent callback binding, and native scene rendering for `EuvPermissionPrompt`.
impl EuvPermissionPrompt {
    /// Parses a case-insensitive permission identifier string into a `SystemPermission`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Permission identifier (for example `"camera"`, `"microphone"`, `"notifications"`).
    ///
    /// # Returns
    ///
    /// - `SystemPermission` - Resolved permission enum (defaults to `Notifications`).
    #[must_use]
    pub fn parse_permission(raw: &str) -> SystemPermission {
        match raw.trim().to_ascii_lowercase().as_str() {
            PERM_TOK_CAMERA => SystemPermission::Camera,
            PERM_TOK_MICROPHONE => SystemPermission::Microphone,
            PERM_TOK_LOCATION => SystemPermission::LocationWhenInUse,
            PERM_TOK_LOCATION_ALWAYS => SystemPermission::LocationAlways,
            PERM_TOK_NOTIFICATIONS => SystemPermission::Notifications,
            PERM_TOK_PHOTOS => SystemPermission::Photos,
            PERM_TOK_CONTACTS => SystemPermission::Contacts,
            PERM_TOK_CALENDAR => SystemPermission::Calendar,
            PERM_TOK_BLUETOOTH => SystemPermission::Bluetooth,
            PERM_TOK_BIOMETRICS => SystemPermission::Biometrics,
            PERM_TOK_FILES => SystemPermission::FileStorage,
            PERM_TOK_CLIPBOARD => SystemPermission::ClipboardRead,
            PERM_TOK_MOTION => SystemPermission::MotionSensors,
            PERM_TOK_LOCAL_NET => SystemPermission::LocalNetwork,
            _ => SystemPermission::Notifications,
        }
    }

    /// Parses a case-insensitive authorization status string into a `PermissionStatus`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Status label (`"granted"`, `"denied"`, `"restricted"`, `"limited"`, `"unsupported"`, or pending).
    ///
    /// # Returns
    ///
    /// - `PermissionStatus` - Resolved status (`NotDetermined` by default).
    #[must_use]
    pub fn parse_status(raw: &str) -> PermissionStatus {
        match raw.trim().to_ascii_lowercase().as_str() {
            PERM_STAT_GRANTED => PermissionStatus::Granted,
            PERM_STAT_DENIED => PermissionStatus::Denied,
            PERM_STAT_RESTRICTED => PermissionStatus::Restricted,
            PERM_STAT_LIMITED => PermissionStatus::Limited,
            PERM_STAT_UNSUPPORTED => PermissionStatus::Unsupported,
            _ => PermissionStatus::NotDetermined,
        }
    }

    /// Returns the default human-readable title for `permission`.
    ///
    /// # Arguments
    ///
    /// - `SystemPermission` - Target permission category.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Default display title.
    #[must_use]
    pub const fn default_title(permission: SystemPermission) -> &'static str {
        match permission {
            SystemPermission::Camera => PERM_TITLE_CAMERA,
            SystemPermission::Microphone => PERM_TITLE_MICROPHONE,
            SystemPermission::LocationWhenInUse => PERM_TITLE_LOCATION,
            SystemPermission::LocationAlways => PERM_TITLE_LOCATION_ALWAYS,
            SystemPermission::Notifications => PERM_TITLE_NOTIFICATIONS,
            SystemPermission::Photos => PERM_TITLE_PHOTOS,
            SystemPermission::Contacts => PERM_TITLE_CONTACTS,
            SystemPermission::Calendar => PERM_TITLE_CALENDAR,
            SystemPermission::Bluetooth => PERM_TITLE_BLUETOOTH,
            SystemPermission::Biometrics => PERM_TITLE_BIOMETRICS,
            SystemPermission::FileStorage => PERM_TITLE_FILES,
            SystemPermission::ClipboardRead => PERM_TITLE_CLIPBOARD,
            SystemPermission::MotionSensors => PERM_TITLE_MOTION,
            SystemPermission::LocalNetwork => PERM_TITLE_LOCAL_NET,
        }
    }

    /// Maps a `PermissionStatus` into its badge label and semantic `EuvTone`.
    ///
    /// # Arguments
    ///
    /// - `PermissionStatus` - Current authorization status.
    ///
    /// # Returns
    ///
    /// - `(&'static str, EuvTone)` - Badge text and tone pair.
    #[must_use]
    pub const fn status_badge_spec(status: PermissionStatus) -> (&'static str, EuvTone) {
        match status {
            PermissionStatus::NotDetermined => (PERM_STATUS_LABEL_NOT_DETERMINED, EuvTone::Warning),
            PermissionStatus::Granted => (PERM_STATUS_LABEL_GRANTED, EuvTone::Success),
            PermissionStatus::Denied => (PERM_STATUS_LABEL_DENIED, EuvTone::Destructive),
            PermissionStatus::Restricted => (PERM_STATUS_LABEL_RESTRICTED, EuvTone::Destructive),
            PermissionStatus::Limited => (PERM_STATUS_LABEL_LIMITED, EuvTone::Primary),
            PermissionStatus::Unsupported => (PERM_STATUS_LABEL_UNSUPPORTED, EuvTone::Neutral),
        }
    }

    /// Attaches an allow confirmation click callback.
    ///
    /// # Arguments
    ///
    /// - `Self` - Prompt descriptor.
    /// - `CallbackFn` - Click callback invoked on Allow.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated prompt descriptor.
    #[must_use]
    pub fn on_allow<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let _: &mut Self = self.set_on_allow(Some(Rc::new(RefCell::new(callback))));
        self
    }

    /// Attaches a decline / dismiss click callback.
    ///
    /// # Arguments
    ///
    /// - `Self` - Prompt descriptor.
    /// - `CallbackFn` - Click callback invoked on Not Now.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated prompt descriptor.
    #[must_use]
    pub fn on_deny<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let _: &mut Self = self.set_on_deny(Some(Rc::new(RefCell::new(callback))));
        self
    }

    /// Renders `EuvPermissionPrompt` into the active `Context` with single-row header/actions and full accessibility semantics.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Permission prompt descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root card node handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let pal: ThemePalette = tokens.get_palette();
        let geom: ThemeGeometry = tokens.get_geometry();
        let card_surface: SurfaceColors = pal.surface(SurfaceRole::Card);
        let muted_surface: SurfaceColors = pal.surface(SurfaceRole::Muted);
        let perm: SystemPermission = self.get_permission();
        let plat: PlatformKind = self.get_platform();
        let status: PermissionStatus = self.get_status();
        let Self {
            title,
            rationale,
            allow_label,
            deny_label,
            style,
            parts,
            on_allow,
            on_deny,
            ..
        } = self;
        let heading: String = if title.trim().is_empty() {
            Self::default_title(perm).to_string()
        } else {
            title.clone()
        };
        let allow_text: String = if allow_label.trim().is_empty() {
            PERMISSION_PROMPT_DEFAULT_ALLOW.to_string()
        } else {
            allow_label.clone()
        };
        let deny_text: String = if deny_label.trim().is_empty() {
            PERMISSION_PROMPT_DEFAULT_DENY.to_string()
        } else {
            deny_label.clone()
        };
        let (badge_label, badge_tone): (&'static str, EuvTone) = Self::status_badge_spec(status);
        let native_key: &'static str = perm.native_key(plat);
        let caption_size: f32 = (geom.get_font_body() - 2.0).max(11.0);
        let mut root_st: Style = tokens.card_style();
        let _: &mut LayoutStyle = root_st
            .get_mut_layout()
            .set_width(Length::Percent(100.0))
            .set_min_width(Length::Number(0.0))
            .set_row_gap(10.0)
            .set_column_gap(10.0)
            .set_flex_shrink(0.0);
        root_st = parts.apply_root(root_st, *style);
        let header_st: Style = parts.apply(
            EuvUiPart::Header,
            style! {
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Space::Gap(Length::Number(8.0))
            },
        );
        let title_st: Style = parts.apply(
            EuvUiPart::Title,
            style! {
                Flex::Grow(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(geom.get_font_heading()))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(card_surface.get_fg())
                Text::Overflow(TextOverflow::Ellipsis)
            },
        );
        let rationale_st: Style = parts.apply(
            EuvUiPart::Description,
            style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(geom.get_font_body()))
                Text::LineHeight(LineHeight::Number(1.45))
                Text::Color(pal.get_muted_foreground())
                Text::Overflow(TextOverflow::Wrap)
            },
        );
        let key_chip_st: Style = parts.apply(
            EuvUiPart::Code,
            style! {
                Paint::Background(muted_surface.get_bg())
                Space::Padding(Edges::new(4.0, 8.0, 4.0, 8.0))
                Paint::Radius(Length::Number(geom.get_radius_sm()))
                Paint::Border(Border::new(geom.get_border_width(), pal.get_border()))
                Flex::AlignSelf(AlignSelf::Start)
            },
        );
        let key_txt_st: Style = parts.apply(
            EuvUiPart::Code,
            style! {
                Text::Family(FontFamily::Monospace)
                Text::Size(Length::Number(caption_size))
                Text::Color(muted_surface.get_fg())
                Text::Overflow(TextOverflow::Ellipsis)
            },
        );
        let actions_st: Style = parts.apply(
            EuvUiPart::Actions,
            style! {
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::End)
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(8.0))
            },
        );
        let mut badge_desc: EuvBadge = EuvBadge::new(badge_label.to_string(), badge_tone, tokens);
        let _: &mut EuvBadge = badge_desc.set_style(parts.get(EuvUiPart::Badge));
        let status_badge: NodeId = badge_desc.mount();
        let mut deny_btn_spec: EuvButton = EuvButton::new(deny_text, tokens)
            .variant(EuvButtonVariant::Secondary)
            .size(EuvButtonSize::Small);
        if let Some(cb) = on_deny.clone() {
            let _: &mut EuvButton = deny_btn_spec.set_on_click(Some(cb));
        }
        let deny_btn: NodeId = deny_btn_spec.render();
        let mut allow_btn_spec: EuvButton = EuvButton::new(allow_text, tokens)
            .variant(EuvButtonVariant::Primary)
            .size(EuvButtonSize::Small)
            .disabled(matches!(
                status,
                PermissionStatus::Granted | PermissionStatus::Unsupported
            ));
        if let Some(cb) = on_allow.clone() {
            let _: &mut EuvButton = allow_btn_spec.set_on_click(Some(cb));
        }
        let allow_btn: NodeId = allow_btn_spec.render();
        let a11y_label: String = format!("{heading} ({badge_label})");
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let root: NodeId = tree.create_view(root_st);
                let mut a11y: A11yProps = A11yProps::new(A11yRole::Dialog, a11y_label);
                let _: &mut A11yProps = a11y.set_hint(rationale.clone());
                if let Some(node) = tree.get_node_mut(root) {
                    let _: &mut SceneNode = node.set_a11y(Some(a11y));
                }
                let header: NodeId = tree.create_view(header_st);
                let title_node: NodeId = tree.create_text(heading, title_st);
                tree.append_child(header, title_node);
                tree.append_child(header, status_badge);
                tree.append_child(root, header);
                if !rationale.trim().is_empty() {
                    let body_node: NodeId = tree.create_text(rationale.clone(), rationale_st);
                    tree.append_child(root, body_node);
                }
                let chip: NodeId = tree.create_view(key_chip_st);
                let key_node: NodeId = tree.create_text(native_key.to_string(), key_txt_st);
                tree.append_child(chip, key_node);
                tree.append_child(root, chip);
                let actions: NodeId = tree.create_view(actions_st);
                tree.append_child(actions, deny_btn);
                tree.append_child(actions, allow_btn);
                tree.append_child(root, actions);
                root
            },
            NodeId::default(),
        )
    }
}
