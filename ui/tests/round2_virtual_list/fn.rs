use super::*;

fn mount_plain_virtual_list() -> (App, Signal<f32>) {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let scroll_y: Signal<f32> = Signal::new(0.0);
    let mut window: WindowConfig = WindowConfig::default();
    window
        .set_size(400, 720)
        .set_render(RenderConfig::software());
    let mut config: AppConfig = AppConfig::default();
    config.set_window(window);
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    let mut app: App = match App::new(config) {
        Ok(app) => app,
        Err(error) => panic!("{}", error),
    };
    let _: NodeId = app.mount(move || {
        let list: EuvVirtualList =
            EuvVirtualList::new(100_000, 36.0, scroll_y, tokens).viewport_height(680.0);
        list.mount_with(move |_: usize| Context::current().view(Style::default()))
    });
    for warm in 1..=6usize {
        let _: bool = scroll_y.set_if_changed((warm as f32) * 144.0);
        let _: Result<FrameStats, PlatformError> = app.step_frame();
    }
    let _: bool = scroll_y.set_if_changed(0.0);
    let _: Result<FrameStats, PlatformError> = app.step_frame();
    (app, scroll_y)
}

#[test]
fn steady_state_plain_row_scroll_amortizes_recycle_allocations() {
    let (_app, scroll_y): (App, Signal<f32>) = mount_plain_virtual_list();
    let control_scroll: Signal<f32> = Signal::new(0.0);
    let control_for_effect: Signal<f32> = control_scroll;
    let _: Effect = Effect::new(move || {
        let _: f32 = control_for_effect.get();
    });
    let _: bool = scroll_y.set_if_changed(144.0);
    ReactiveRuntime::flush_effects();
    let shifts: usize = 64;
    super::virtual_list::begin_allocation_tracking();
    for step in 0..shifts {
        let _: bool = scroll_y.set_if_changed(((step + 2) as f32) * 144.0);
        ReactiveRuntime::flush_effects();
    }
    let list_allocations: usize = super::virtual_list::end_allocation_tracking();
    let sizes: [usize; 256] = super::virtual_list::tracked_allocation_sizes();
    let large_allocations: Vec<usize> = sizes
        .into_iter()
        .filter(|size: &usize| *size >= 1024)
        .collect();
    println!(
        "plain virtual-list steady-state allocations: total={list_allocations} shifts={shifts} large={large_allocations:?}"
    );
    assert!(
        list_allocations <= shifts,
        "steady-state recycling must amortize below one allocation per shifted row window"
    );
}

fn mount_label_virtual_list() -> (App, Signal<f32>) {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let scroll_y: Signal<f32> = Signal::new(0.0);
    let mut window: WindowConfig = WindowConfig::default();
    window
        .set_size(400, 720)
        .set_render(RenderConfig::software());
    let mut config: AppConfig = AppConfig::default();
    config.set_window(window);
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    let mut app: App = match App::new(config) {
        Ok(app) => app,
        Err(error) => panic!("{}", error),
    };
    let _: NodeId = app.mount(move || {
        let list: EuvVirtualList =
            EuvVirtualList::new(100_000, 36.0, scroll_y, tokens).viewport_height(680.0);
        let row_style: Style = style! {
            Height::Size(Length::Number(36.0))
        };
        let text_style: Style = style! {
            Text::Size(Length::Number(13.0))
        };
        list.mount_with(move |index: usize| {
            view! {
                row {
                    style: row_style
                    text {
                        style: text_style
                        { format!("Row {index}") }
                    }
                }
            }
        })
    });
    for warm in 1..=6usize {
        let _: bool = scroll_y.set_if_changed((warm as f32) * 144.0);
        let _: Result<FrameStats, PlatformError> = app.step_frame();
    }
    let _: bool = scroll_y.set_if_changed(0.0);
    let _: Result<FrameStats, PlatformError> = app.step_frame();
    (app, scroll_y)
}

#[test]
fn label_row_scroll_reduces_allocations_without_byte_growth() {
    let (_app, scroll_y): (App, Signal<f32>) = mount_label_virtual_list();
    let shifts: usize = 30;
    super::virtual_list::begin_allocation_tracking();
    for step in 0..shifts {
        let _: bool = scroll_y.set_if_changed(((step + 1) as f32) * 144.0);
        ReactiveRuntime::flush_effects();
    }
    let allocation_count: usize = super::virtual_list::end_allocation_tracking();
    let sizes: [usize; 256] = super::virtual_list::tracked_allocation_sizes();
    let allocated_bytes: usize = sizes.into_iter().sum();
    println!(
        "label virtual-list allocations: count={allocation_count} bytes={allocated_bytes} shifts={shifts} sizes={sizes:?}"
    );
    assert!(allocation_count <= shifts.saturating_mul(14));
    assert!(allocated_bytes <= shifts.saturating_mul(512));
}
