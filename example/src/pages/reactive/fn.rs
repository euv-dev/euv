use super::*;

/// Mounts the fine-grained reactivity showcase demonstrating `Signal`, `computed!`, `batch`, and `view!`.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted reactivity page node.
pub fn mount_reactive_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let p: ThemePalette = tokens.get_palette();
    let counter: Signal<i32> = state.get_counter();
    let doubled: Memo<i32> = state.get_doubled();
    view! {
        EuvPage {
            title: REACTIVE_TITLE.to_string()
            subtitle: REACTIVE_SUBTITLE.to_string()
            tokens: tokens
            EuvCard {
                title: REACTIVE_CARD_TITLE.to_string()
                tokens: tokens
                subtitle: REACTIVE_CARD_SUB
                column {
                    style: {
                        gap: SPACE_MD
                    }
                    text {
                        style: {
                            font_size: 18.0
                            font_weight: FontWeight::Bold
                            color: p.get_foreground()
                        }
                        { move || format!("{PREFIX_COUNTER}{}", counter.get()) }
                    }
                    text {
                        style: {
                            font_size: 15.0
                            color: p.get_primary()
                        }
                        { move || format!("{PREFIX_DOUBLED}{}", doubled.get()) }
                    }
                    EuvActionRow {
                        EuvButton {
                            label: BTN_INCREMENT.to_string()
                            tokens: tokens
                            on_click: move |_: &UiEvent| {
                                let _: bool = counter.update(|v: &mut i32| *v += 1);
                            }
                        }
                        EuvButton {
                            label: BTN_BATCH_TEN.to_string()
                            tokens: tokens
                            secondary()
                            on_click: move |_: &UiEvent| {
                                batch(|| {
                                    for _ in 0..10 {
                                        let _: bool = counter.update(|v: &mut i32| *v += 1);
                                    }
                                });
                            }
                        }
                        EuvButton {
                            label: BTN_RESET.to_string()
                            tokens: tokens
                            outline()
                            on_click: move |_: &UiEvent| {
                                let _: bool = counter.set_if_changed(0);
                            }
                        }
                    }
                }
            }
        }
    }
}
