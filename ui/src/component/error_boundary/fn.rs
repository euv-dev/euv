use super::*;

/// Maps a `FaultOrigin` enum variant to its human-readable badge label.
///
/// # Arguments
///
/// - `FaultOrigin` - Intercepted fault origin phase.
///
/// # Returns
///
/// - `&'static str` - Concise phase label.
#[must_use]
pub(crate) fn fault_origin_label(origin: FaultOrigin) -> &'static str {
    match origin {
        FaultOrigin::ComponentMount => ERROR_BOUNDARY_ORIGIN_MOUNT,
        FaultOrigin::ReactiveEffect => ERROR_BOUNDARY_ORIGIN_EFFECT,
        FaultOrigin::UserCallback => ERROR_BOUNDARY_ORIGIN_EVENT,
        FaultOrigin::RenderHook => ERROR_BOUNDARY_ORIGIN_PAINT,
        FaultOrigin::DispatcherTask => ERROR_BOUNDARY_ORIGIN_DISPATCHER,
        FaultOrigin::AssetLoader => ERROR_BOUNDARY_ORIGIN_ASSET,
    }
}

/// Builds the built-in WCAG-compliant adaptive fallback card for `EuvErrorBoundary`.
///
/// # Arguments
///
/// - `&FaultRecord` - Latest intercepted fault record.
/// - `ErrorBoundaryTelemetry` - Cumulative boundary fault and recovery telemetry.
/// - `ErrorBoundaryRetryHandle` - Handle enabling retry or circuit-breaker reset.
/// - `ThemeTokens` - Base theme tokens (resolved live against ambient theme switches).
/// - `Option<Edges>` - Optional custom padding applied inside the fallback card body.
/// - `&EuvPartStyles` - Per-sub-part style overrides applied to fallback regions.
///
/// # Returns
///
/// - `NodeId` - Mounted fallback card node.
#[must_use]
pub(crate) fn render_default_error_boundary_fallback(
    record: &FaultRecord,
    telemetry: ErrorBoundaryTelemetry,
    retry: ErrorBoundaryRetryHandle,
    base_tokens: ThemeTokens,
    fallback_padding: Option<Edges>,
    parts: &EuvPartStyles,
) -> NodeId {
    let live_tokens: ThemeTokens = use_live_tokens(base_tokens);
    let palette: ThemePalette = live_tokens.get_palette();
    let geometry: ThemeGeometry = live_tokens.get_geometry();
    let card_surf: SurfaceColors = palette.surface(SurfaceRole::Card);
    let muted_surf: SurfaceColors = palette.surface(SurfaceRole::Muted);
    let destructive_color: Color = palette.get_destructive();
    let warning_color: Color = palette.get_warning();
    let is_tripped: bool = retry.is_tripped();
    let accent_color: Color = if is_tripped {
        destructive_color
    } else {
        warning_color
    };
    let origin_text: &'static str = fault_origin_label(record.get_origin());
    let i18n_err: UiI18nStrings = UiI18nStrings::current();
    let title_text: String = if is_tripped {
        ERROR_BOUNDARY_TITLE_TRIPPED.to_string()
    } else {
        i18n_err.get_error_title().to_string()
    };
    let subtitle_text: &'static str = if is_tripped {
        ERROR_BOUNDARY_SUBTITLE_TRIPPED
    } else {
        ERROR_BOUNDARY_SUBTITLE_ISOLATED
    };
    let action_label: String = if is_tripped {
        i18n_err.get_error_reset().to_string()
    } else {
        i18n_err.get_error_retry().to_string()
    };
    let a11y_label: String = format!(
        "{ERROR_BOUNDARY_A11Y_PREFIX}{} ({origin_text})",
        record.get_scope()
    );
    let details_open: Signal<bool> = Signal::new(false);
    let wrapper_style: Style = parts.apply(
        EuvUiPart::Container,
        style! {
            Width::Size(Length::Percent(100.0))
            Height::Max(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Layout::Overflow(Overflow::Scroll)
        },
    );
    let card_style: Style = parts.apply(
        EuvUiPart::Panel,
        style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Stretch)
            Flex::Shrink(FlexFactor::None)
            Paint::Background(card_surf.get_bg())
            Paint::Border(Border::new(geometry.get_border_width(), accent_color.multiply_alpha(0.55)))
            Paint::Radius(Length::Number(geometry.get_radius_lg()))
            Layout::Overflow(Overflow::Hidden)
        },
    );
    let accent_bar_style: Style = parts.apply(
        EuvUiPart::Indicator,
        style! {
            Width::Size(Length::Number(ERROR_BOUNDARY_ACCENT_BAR_WIDTH))
            Flex::Shrink(FlexFactor::None)
            Paint::Background(accent_color)
        },
    );
    let resolved_padding: Edges = fallback_padding.unwrap_or_else(|| Edges::all(SPACE_MD));
    let body_style: Style = parts.apply(
        EuvUiPart::Body,
        style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Flex::Direction(FlexDirection::Column)
            Space::Padding(resolved_padding)
            Space::Gap(Length::Number(ERROR_BOUNDARY_CARD_GAP))
            Width::Min(Length::Number(0.0))
        },
    );
    let header_row_style: Style = parts.apply(
        EuvUiPart::Header,
        style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(ERROR_BOUNDARY_HEADER_GAP))
        },
    );
    let title_style: Style = parts.apply(
        EuvUiPart::Title,
        style! {
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Text::Size(Length::Number(ERROR_BOUNDARY_FONT_TITLE))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(card_surf.get_fg())
            Text::Overflow(TextOverflow::Wrap)
        },
    );
    let subtitle_style: Style = parts.apply(
        EuvUiPart::Subtitle,
        style! {
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Text::Size(Length::Number(ERROR_BOUNDARY_FONT_BODY))
            Text::Color(palette.get_muted_foreground())
            Text::Overflow(TextOverflow::Wrap)
        },
    );
    let msg_box_style: Style = parts.apply(
        EuvUiPart::Error,
        style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Padding(Edges::all(ERROR_BOUNDARY_MSG_PADDING))
            Paint::Background(muted_surf.get_bg())
            Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
            Paint::Radius(Length::Number(geometry.get_radius_md()))
        },
    );
    let msg_text_style: Style = parts.apply(
        EuvUiPart::Code,
        style! {
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Text::Size(Length::Number(ERROR_BOUNDARY_FONT_MONO))
            Text::Weight(FontWeight::Medium)
            Text::Color(card_surf.get_fg())
            Text::Overflow(TextOverflow::Wrap)
        },
    );
    let details_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
    };
    let actions_row_style: Style = parts.apply(
        EuvUiPart::Actions,
        style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(ERROR_BOUNDARY_HEADER_GAP))
        },
    );
    let badge_tone: EuvTone = if is_tripped {
        EuvTone::Destructive
    } else {
        EuvTone::Warning
    };
    let origin_badge: NodeId =
        EuvBadge::new(origin_text.to_string(), badge_tone, live_tokens).mount();
    let scope_badge: NodeId = EuvBadge::new(
        format!("{} #{}", record.get_scope(), record.get_sequence()),
        EuvTone::Neutral,
        live_tokens,
    )
    .mount();
    let retry_for_btn: ErrorBoundaryRetryHandle = retry.clone();
    let on_action_click = move |_: &Event| {
        if is_tripped {
            let _: bool = retry_for_btn.reset_all();
        } else {
            let _: bool = retry_for_btn.retry();
        }
    };
    let action_variant: EuvButtonVariant = if is_tripped {
        EuvButtonVariant::Destructive
    } else {
        EuvButtonVariant::Primary
    };
    let retry_btn: NodeId = EuvButton::new(action_label.to_string(), live_tokens)
        .variant(action_variant)
        .size(EuvButtonSize::Small)
        .on_click(on_action_click)
        .mount();
    let on_toggle_details = move |_: &Event| {
        let next_open: bool = !details_open.get_untracked();
        details_open.set(next_open);
    };
    let details_btn_host: NodeId = view! {
        row {}
    };
    let mut ctx: Context = Context::current();
    ctx.bind_children(details_btn_host, move || {
        let label: &'static str = if details_open.get() {
            ERROR_BOUNDARY_DETAILS_HIDE
        } else {
            ERROR_BOUNDARY_DETAILS_SHOW
        };
        let toggle_btn: NodeId = EuvButton::new(label.to_string(), live_tokens)
            .variant(EuvButtonVariant::Outline)
            .size(EuvButtonSize::Small)
            .on_click(on_toggle_details)
            .mount();
        vec![toggle_btn]
    });
    let details_summary: String = format!(
        "scope={} · phase={} · seq=#{} · faults={} (consecutive={}) · recoveries={} · ts={}ms",
        record.get_scope(),
        origin_text,
        record.get_sequence(),
        telemetry.get_total_faults(),
        telemetry.get_consecutive_faults(),
        telemetry.get_recoveries(),
        record.get_timestamp_ms(),
    );
    let details_host: NodeId = view! {
        column {
            style: details_host_style
        }
    };
    let details_box_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Padding(Edges::all(ERROR_BOUNDARY_MSG_PADDING))
        Paint::Background(muted_surf.get_bg())
        Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
        Paint::Radius(Length::Number(geometry.get_radius_sm()))
    };
    let details_text_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Text::Size(Length::Number(ERROR_BOUNDARY_FONT_MONO))
        Text::Color(palette.get_muted_foreground())
        Text::Overflow(TextOverflow::Wrap)
    };
    ctx.bind_children(details_host, move || {
        if !details_open.get() {
            return Vec::new();
        }
        let line: String = details_summary.clone();
        let panel: NodeId = view! {
            column {
                style: details_box_style
                text {
                    style: details_text_style
                    { line }
                }
            }
        };
        vec![panel]
    });
    let error_msg: String = record.get_message().clone();
    view! {
        column {
            style: wrapper_style
            row {
                style: card_style
                role: A11yRole::Alert
                a11y_label: a11y_label
                a11y_live_region: A11yLiveRegion::Assertive
                column {
                    style: accent_bar_style
                    a11y_hidden: true
                }
                column {
                    style: body_style
                    row {
                        style: header_row_style
                        { origin_badge }
                        { scope_badge }
                    }
                    text {
                        style: title_style
                        { title_text }
                    }
                    text {
                        style: subtitle_style
                        { subtitle_text }
                    }
                    column {
                        style: msg_box_style
                        text {
                            style: msg_text_style
                            { error_msg }
                        }
                    }
                    { details_host }
                    row {
                        style: actions_row_style
                        { retry_btn }
                        { details_btn_host }
                    }
                }
            }
        }
    }
}
