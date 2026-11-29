use super::*;

/// Mounts the 17-scheme live design token gallery where every scheme button switches the active app theme live.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted themes page node.
pub fn mount_themes_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let p: ThemePalette = tokens.get_palette();
    let scheme_sig: Signal<DesignScheme> = state.get_theme().get_scheme();
    let mode_sig: Signal<ThemeMode> = state.get_theme().get_mode();
    let state_for_cycle: ShowcaseState = state.clone();
    let state_for_mode: ShowcaseState = state.clone();
    let scheme_cols: u16 = match use_breakpoint().get_untracked() {
        Breakpoint::Compact => 2,
        Breakpoint::Medium => 3,
        Breakpoint::Expanded => 4,
    };
    let all_schemes: [DesignScheme; 17] = DesignScheme::all();
    let cur_mode: ThemeMode = mode_sig.get_untracked();
    view! {
        EuvPage {
            title: THEMES_TITLE.to_string()
            subtitle: THEMES_SUBTITLE.to_string()
            tokens: tokens
            EuvCard {
                title: THEMES_CARD_TITLE.to_string()
                tokens: tokens
                subtitle: THEMES_CARD_SUB
                column {
                    style: {
                        gap: SPACE_MD
                    }
                    text {
                        style: {
                            font_size: 15.0
                            font_weight: FontWeight::SemiBold
                            color: p.get_foreground()
                        }
                        { move || format!("{PREFIX_ACTIVE_SCHEME}{} ({:?})", scheme_sig.get().as_str(), mode_sig.get()) }
                    }
                    EuvActionRow {
                        EuvButton {
                            label: BTN_NEXT_SCHEME.to_string()
                            tokens: tokens
                            on_click: move |_: &UiEvent| {
                                state_for_cycle.next_scheme();
                            }
                        }
                        EuvButton {
                            label: BTN_TOGGLE_MODE.to_string()
                            tokens: tokens
                            outline()
                            on_click: move |_: &UiEvent| {
                                state_for_mode.toggle_theme_mode();
                            }
                        }
                    }
                    grid {
                        style: {
                            c_scheme_grid()
                            columns: scheme_cols
                        }
                        for scheme in all_schemes.iter().copied() {
                            EuvButton {
                                label: scheme.as_str().to_string()
                                tokens: ThemeTokens::resolve(scheme, cur_mode)
                                sm()
                                on_click: move |_: &UiEvent| {
                                    let _: bool = scheme_sig.set_if_changed(scheme);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
