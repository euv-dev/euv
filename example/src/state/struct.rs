use super::*;

/// Decoded Media Studio sample assets assembled off the UI critical path and committed atomically.
#[derive(Clone, Getter)]
pub struct MediaSampleBundle {
    /// Decoded LZW GIF89a animation sample.
    pub(crate) gif: GifAnimation,
    /// Sample LIVE Photo motion asset.
    pub(crate) live: LivePhotoAsset,
    /// Decoded ISOBMFF MP4 HDR video track.
    pub(crate) video: VideoTrack,
    /// Synthesized WAV audio waveform track.
    pub(crate) audio: AudioTrack,
    /// Multi-page native PDF sample document.
    pub(crate) pdf: PdfDocument,
}

/// Pre-built `.wasm` OTA registry entry `(url, bytes, etag, fault)` generated off the UI critical path.
#[derive(Clone, Getter)]
pub struct WasmRegistryEntry {
    /// Target CDN bundle URL.
    pub(crate) url: String,
    /// Encoded WebAssembly module bytes.
    pub(crate) bytes: Vec<u8>,
    /// Cache ETag token for conditional fetches.
    pub(crate) etag: String,
    /// Fault injection mode exercised by the registry fetcher.
    #[get(type(copy))]
    pub(crate) fault: WasmFaultKind,
}

/// Collection of pre-built `.wasm` OTA registry payloads generated off the UI critical path.
#[derive(Clone, Getter)]
pub struct WasmSampleBundle {
    /// Ordered list of registry entries ready to register on the UI thread.
    pub(crate) entries: Vec<WasmRegistryEntry>,
}

/// Lazily initialized signals powering the `/reactive` showcase page.
#[derive(Clone, Copy, Getter)]
pub struct ReactiveSignals {
    /// Interactive counter signal for fine-grained reactivity demos.
    #[get(type(copy))]
    pub(crate) counter: Signal<i32>,
    /// Derived memo computing `counter * 2` without redundant notifications.
    #[get(type(copy))]
    pub(crate) doubled: Memo<i32>,
}

/// Lazily initialized signals powering the `/render` and `/window` showcase pages.
#[derive(Clone, Copy, Getter)]
pub struct RenderWindowSignals {
    /// Active component-scoped demo render pipeline preview index (`0 = Auto`, `1 = Software`, `2 = Hardware`, `3 = Hybrid`).
    #[get(type(copy))]
    pub(crate) render_mode_index: Signal<usize>,
    /// Active component-scoped demo FPS cap index on `/window` (`0 = Native Uncapped` .. `6 = 360`).
    #[get(type(copy))]
    pub(crate) demo_fps_cap_index: Signal<usize>,
    /// Controlled fullscreen window toggle state.
    #[get(type(copy))]
    pub(crate) fullscreen: Signal<bool>,
    /// Live Dynamic Island / Live Activity active state.
    #[get(type(copy))]
    pub(crate) island_active: Signal<bool>,
    /// Live Dynamic Island progress percentage (`0..=100`).
    #[get(type(copy))]
    pub(crate) island_progress: Signal<u8>,
    /// Live Camera system permission status text.
    #[get(type(copy))]
    pub(crate) camera_perm_status: Signal<String>,
    /// Live protocol registration and deep link telemetry text.
    #[get(type(copy))]
    pub(crate) protocol_status: Signal<String>,
    /// Total accessibility live announcements emitted interactively.
    #[get(type(copy))]
    pub(crate) a11y_announcements: Signal<u32>,
    /// Total haptic pulses emitted interactively.
    #[get(type(copy))]
    pub(crate) haptic_pulses: Signal<u32>,
    /// Simulated target platform index for cross-platform Dynamic Island & permissions matrix (`0..7`).
    #[get(type(copy))]
    pub(crate) os_target_platform_idx: Signal<usize>,
    /// Active Dynamic Island presentation mode index (`0..6`).
    #[get(type(copy))]
    pub(crate) island_mode_idx: Signal<usize>,
    /// Live notification delivery stack displayed via `EuvSonner`.
    #[get(type(copy))]
    pub(crate) system_notifications: Signal<Vec<(String, String)>>,
    /// Per-permission status map across all 14 `SystemPermission` categories.
    #[get(type(copy))]
    pub(crate) permission_statuses: Signal<Vec<PermissionStatus>>,
    /// Per-permission acquired capability telemetry snapshots across all 14 `SystemPermission` categories.
    #[get(type(copy))]
    pub(crate) permission_info_snapshots: Signal<Vec<String>>,
}

/// Lazily initialized signals powering the `/forms` showcase page.
#[derive(Clone, Copy, Getter)]
pub struct FormsSignals {
    /// Controlled form text input value.
    #[get(type(copy))]
    pub(crate) username: Signal<String>,
    /// Controlled multi-line textarea value.
    #[get(type(copy))]
    pub(crate) bio: Signal<String>,
    /// Controlled numeric stepper value.
    #[get(type(copy))]
    pub(crate) stepper_value: Signal<i64>,
    /// Controlled radio group selection index.
    #[get(type(copy))]
    pub(crate) radio_index: Signal<usize>,
    /// Controlled continuous slider value.
    #[get(type(copy))]
    pub(crate) slider_value: Signal<f32>,
    /// Controlled select dropdown index.
    #[get(type(copy))]
    pub(crate) select_index: Signal<usize>,
    /// Controlled select dropdown open state.
    #[get(type(copy))]
    pub(crate) select_open: Signal<bool>,
    /// Controlled star rating value.
    #[get(type(copy))]
    pub(crate) rating_value: Signal<usize>,
    /// Controlled toggle pill pressed state.
    #[get(type(copy))]
    pub(crate) pin_toggled: Signal<bool>,
    /// Controlled toggle switch for hardware acceleration preference.
    #[get(type(copy))]
    pub(crate) hardware_accel: Signal<bool>,
    /// Controlled checkbox for terms acknowledgment.
    #[get(type(copy))]
    pub(crate) agree_terms: Signal<bool>,
    /// Controlled tab bar index.
    #[get(type(copy))]
    pub(crate) active_tab: Signal<usize>,
    /// Controlled pagination page number.
    #[get(type(copy))]
    pub(crate) page_index: Signal<usize>,
    /// Controlled steps indicator active index.
    #[get(type(copy))]
    pub(crate) step_index: Signal<usize>,
    /// Controlled accordion expanded item index.
    #[get(type(copy))]
    pub(crate) accordion_open: Signal<Option<usize>>,
    /// Controlled accent color selection for `EuvColorPicker`.
    #[get(type(copy))]
    pub(crate) picker_color: Signal<Color>,
    /// Controlled 24-hour `(hour, minute)` selection for `EuvTimePicker`.
    #[get(type(copy))]
    pub(crate) picker_time: Signal<(u8, u8)>,
    /// Controlled dynamic tag list for `EuvTagInput`.
    #[get(type(copy))]
    pub(crate) tag_items: Signal<Vec<String>>,
    /// Controlled selected node label for interactive `EuvTree`.
    #[get(type(copy))]
    pub(crate) tree_selected: Signal<Option<String>>,
    /// Controlled active breadcrumb index for interactive `EuvBreadcrumb`.
    #[get(type(copy))]
    pub(crate) breadcrumb_active: Signal<usize>,
}

/// Lazily initialized signals powering the `/overlays` showcase page.
#[derive(Clone, Copy, Getter)]
pub struct OverlaysSignals {
    /// Controlled modal visibility flag.
    #[get(type(copy))]
    pub(crate) modal_open: Signal<bool>,
    /// Controlled drawer visibility flag.
    #[get(type(copy))]
    pub(crate) drawer_open: Signal<bool>,
    /// Controlled bottom sheet visibility flag.
    #[get(type(copy))]
    pub(crate) sheet_open: Signal<bool>,
    /// Controlled popover visibility flag.
    #[get(type(copy))]
    pub(crate) popover_open: Signal<bool>,
    /// Controlled dropdown menu open flag.
    #[get(type(copy))]
    pub(crate) dropdown_open: Signal<bool>,
    /// Controlled dropdown last selected index.
    #[get(type(copy))]
    pub(crate) dropdown_selected: Signal<Option<usize>>,
    /// Controlled toast banner visibility flag.
    #[get(type(copy))]
    pub(crate) toast_visible: Signal<bool>,
    /// Controlled corner notification visibility flag.
    #[get(type(copy))]
    pub(crate) notif_visible: Signal<bool>,
    /// Controlled loading overlay active flag.
    #[get(type(copy))]
    pub(crate) loading_active: Signal<bool>,
}

/// Lazily initialized signals powering the `/data` virtualized list page.
#[derive(Clone, Copy, Getter)]
pub struct DataSignals {
    /// Reactive vertical scroll offset driving the 10,000-row virtualized list.
    #[get(type(copy))]
    pub(crate) list_scroll_y: Signal<f32>,
}

/// Lazily initialized signals powering the `/game3d` PBR + BVH ray-tracing page.
#[derive(Clone, Copy, Debug, Getter)]
pub struct Engine3dSignals {
    /// Shared mutable runtime 3D graphics/ray-tracing configuration adjusted live from UI controls.
    #[get(type(copy))]
    pub(crate) engine3d_quality: Signal<RenderQualityConfig>,
    /// Reactive 3D quality preset index (`0=Low, 1=Medium, 2=High, 3=Ultra, 4=Cinematic`).
    #[get(type(copy))]
    pub(crate) engine3d_preset_idx: Signal<usize>,
    /// Reactive 3D ray-tracing mode index (`0=Off, 1=Shadows, 2=Shadows+Refl, 3=Full GI`).
    #[get(type(copy))]
    pub(crate) engine3d_rt_idx: Signal<usize>,
    /// Reactive 3D internal resolution scale percentage (`40.0..=125.0`).
    #[get(type(copy))]
    pub(crate) engine3d_res_scale: Signal<f32>,
    /// Reactive 3D open-world time of day (`6.0..=23.0` hours).
    #[get(type(copy))]
    pub(crate) engine3d_time_of_day: Signal<f32>,
    /// Pending live 3D model import request counter consumed on the next 3D tick.
    #[get(type(copy))]
    pub(crate) engine3d_import_queue: Signal<u64>,
    /// Human-readable status of the most recent 3D model import.
    #[get(type(copy))]
    pub(crate) engine3d_import_status: Signal<String>,
    /// Active 3D camera perspective mode (`0=Chase, 1=Hood, 2=Orbit, 3=Aerial`).
    #[get(type(copy))]
    pub(crate) engine3d_camera_mode: Signal<u8>,
    /// Active 3D temporal upscaling mode (`0=Native, 1=TSR 67%, 2=TSR 50%`).
    #[get(type(copy))]
    pub(crate) engine3d_tsr_idx: Signal<usize>,
    /// Active 3D atmosphere mood preset (`0=Sunset, 1=Rainy Night, 2=Noon, 3=Midnight`).
    #[get(type(copy))]
    pub(crate) engine3d_atmosphere_idx: Signal<usize>,
    /// Active 3D time-of-day preset index (`0=MorningSunrise, 1=BrightNoon, 2=GoldenSunset, 3=NeonMidnight`).
    #[get(type(copy))]
    pub(crate) engine3d_time_preset_idx: Signal<u8>,
    /// Active 3D weather preset index (`0=ClearSunny, 1=PartlyCloudy, 2=MistyFog, 3=Rainstorm`).
    #[get(type(copy))]
    pub(crate) engine3d_weather_idx: Signal<u8>,
    /// Fullscreen portal visibility flag for the 3D open-world viewport.
    #[get(type(copy))]
    pub(crate) engine3d_fullscreen_open: Signal<bool>,
    /// Active hero supercar selection index (`0=Aventador V12, 1=Shelby Cobra`).
    #[get(type(copy))]
    pub(crate) engine3d_vehicle_idx: Signal<usize>,
    /// Active touch/pointer nitro boost trigger state for `/game3d`.
    #[get(type(copy))]
    pub(crate) engine3d_touch_boost: Signal<bool>,
    /// Active touch/pointer handbrake drift trigger state for `/game3d`.
    #[get(type(copy))]
    pub(crate) engine3d_touch_drift: Signal<bool>,
    /// Quantized live player vehicle speed in kilometers per hour (`0..=999`).
    #[get(type(copy))]
    pub(crate) engine3d_speed_kmh: Signal<u16>,
    /// Quantized remaining nitro boost charge percentage (`0..=100`).
    #[get(type(copy))]
    pub(crate) engine3d_boost_pct: Signal<u8>,
    /// Active driving state bitmask (`0=Cruise, 1=Boost, 2=Drift, 3=Boost+Drift`).
    #[get(type(copy))]
    pub(crate) engine3d_drive_state: Signal<u8>,
}

/// Lazily initialized signals powering the `/dynamic` OTA & WASM showcase page.
#[derive(Clone, Copy, Getter)]
pub struct DynamicSignals {
    /// Sibling counter preserved untouched during surgical component-level dynamic updates.
    #[get(type(copy))]
    pub(crate) sibling_counter: Signal<i32>,
    /// Human-readable log of the most recent action dispatched from a dynamically updated control.
    #[get(type(copy))]
    pub(crate) dynamic_action_log: Signal<String>,
    /// Simulated offline network mode toggle for verifying verified offline WASM cache hits.
    #[get(type(copy))]
    pub(crate) wasm_offline: Signal<bool>,
    /// Live human-readable readout of the latest dynamic WASM download or fault verification case.
    #[get(type(copy))]
    pub(crate) wasm_fault_status: Signal<String>,
    /// Active background worker handle building `.wasm` OTA fixtures off the UI thread.
    #[get(type(copy))]
    pub(crate) wasm_bg_task: Signal<Option<BackgroundTask<WasmSampleBundle>>>,
}

/// Lazily initialized signals powering the `/lab` UI & Edge Lab page.
#[derive(Clone, Copy, Getter)]
pub struct LabSignals {
    /// Controlled shadcn `EuvAlertDialog` open state.
    #[get(type(copy))]
    pub(crate) alert_dialog_open: Signal<bool>,
    /// Controlled shadcn `EuvAlertDialog` confirmed status.
    #[get(type(copy))]
    pub(crate) alert_dialog_confirmed: Signal<bool>,
    /// Controlled shadcn `EuvCollapsible` expanded state.
    #[get(type(copy))]
    pub(crate) collapsible_open: Signal<bool>,
    /// Controlled shadcn `EuvToggleGroup` active option index.
    #[get(type(copy))]
    pub(crate) toggle_group_index: Signal<usize>,
    /// Controlled shadcn `EuvInputOtp` passcode string.
    #[get(type(copy))]
    pub(crate) otp_code: Signal<String>,
    /// Controlled shadcn `EuvCommand` search filter text.
    #[get(type(copy))]
    pub(crate) command_query: Signal<String>,
    /// Controlled shadcn `EuvCommand` selected action index.
    #[get(type(copy))]
    pub(crate) command_selected: Signal<Option<usize>>,
    /// Controlled shadcn `EuvHoverCard` open flag.
    #[get(type(copy))]
    pub(crate) hover_card_open: Signal<bool>,
    /// Controlled shadcn `EuvCalendar` selected day of month.
    #[get(type(copy))]
    pub(crate) calendar_day: Signal<u32>,
    /// Controlled shadcn `EuvMenubar` active menu index.
    #[get(type(copy))]
    pub(crate) menubar_active: Signal<Option<usize>>,
    /// Controlled shadcn `EuvCarousel` active slide index.
    #[get(type(copy))]
    pub(crate) carousel_index: Signal<usize>,
    /// Controlled search query for `EuvCombobox` in the UI & Edge Lab.
    #[get(type(copy))]
    pub(crate) lab_combobox_query: Signal<String>,
    /// Controlled selected index for `EuvCombobox`.
    #[get(type(copy))]
    pub(crate) lab_combobox_selected: Signal<usize>,
    /// Controlled open flag for `EuvCombobox`.
    #[get(type(copy))]
    pub(crate) lab_combobox_open: Signal<bool>,
    /// Controlled filter string for `EuvDataTable`.
    #[get(type(copy))]
    pub(crate) lab_table_filter: Signal<String>,
    /// Controlled sort order for `EuvDataTable`.
    #[get(type(copy))]
    pub(crate) lab_table_sort_asc: Signal<bool>,
    /// Controlled selected row index for `EuvDataTable`.
    #[get(type(copy))]
    pub(crate) lab_table_selected: Signal<Option<usize>>,
    /// Controlled selected day for `EuvDatePicker`.
    #[get(type(copy))]
    pub(crate) lab_date_day: Signal<u32>,
    /// Controlled open flag for `EuvDatePicker`.
    #[get(type(copy))]
    pub(crate) lab_date_open: Signal<bool>,
    /// Controlled domain input value for `EuvInputGroup`.
    #[get(type(copy))]
    pub(crate) lab_input_group_val: Signal<String>,
    /// Controlled selected index for `EuvNativeSelect`.
    #[get(type(copy))]
    pub(crate) lab_native_select_idx: Signal<usize>,
    /// Controlled active dropdown index for `EuvNavigationMenu`.
    #[get(type(copy))]
    pub(crate) lab_nav_menu_active: Signal<Option<usize>>,
    /// Controlled split ratio for `EuvResizable`.
    #[get(type(copy))]
    pub(crate) lab_split_ratio: Signal<f32>,
    /// Toggle controlling whether the nested edge-case box blocks scroll penetration (`true`) or allows chaining (`false`).
    #[get(type(copy))]
    pub(crate) lab_block_scroll_chain: Signal<bool>,
    /// Toggle controlling whether the nested edge-case box stops click event bubbling (`true`) or allows bubbling (`false`).
    #[get(type(copy))]
    pub(crate) lab_stop_click_bubble: Signal<bool>,
    /// Counter tracking clicks received by the outer parent card in the event bubbling test.
    #[get(type(copy))]
    pub(crate) lab_parent_clicks: Signal<u32>,
    /// Counter tracking clicks received by the inner button in the event bubbling test.
    #[get(type(copy))]
    pub(crate) lab_child_clicks: Signal<u32>,
    /// Persistent counter proving live resize never destroys or resets page state.
    #[get(type(copy))]
    pub(crate) lab_resize_preserve_count: Signal<u32>,
    /// Controlled direction mode toggle (`false=LTR, true=RTL`).
    #[get(type(copy))]
    pub(crate) lab_rtl_mode: Signal<bool>,
}

/// Lazily initialized signals powering the `/media` Media Studio page.
#[derive(Clone, Copy, Getter)]
pub struct MediaSignals {
    /// Reactive animated GIF playback state for the Media Studio showcase.
    #[get(type(copy))]
    pub(crate) media_gif: Signal<GifAnimation>,
    /// Reactive LIVE Photo motion state for the Media Studio showcase.
    #[get(type(copy))]
    pub(crate) media_live: Signal<LivePhotoAsset>,
    /// Reactive cross-platform video track state for the Media Studio showcase.
    #[get(type(copy))]
    pub(crate) media_video: Signal<VideoTrack>,
    /// Reactive WAV audio track and waveform state for the Media Studio showcase.
    #[get(type(copy))]
    pub(crate) media_audio: Signal<AudioTrack>,
    /// Reactive multi-page PDF document state for the Media Studio showcase.
    #[get(type(copy))]
    pub(crate) media_pdf: Signal<PdfDocument>,
    /// Most recently clicked native HTML hyperlink URI in the Media Studio showcase.
    #[get(type(copy))]
    pub(crate) media_html_link_log: Signal<String>,
    /// Reactive indicator set while Media Studio codecs decode on a background worker thread.
    #[get(type(copy))]
    pub(crate) media_loading: Signal<bool>,
    /// Active background worker handle decoding Media Studio sample codecs off the UI thread.
    #[get(type(copy))]
    pub(crate) media_bg_task: Signal<Option<BackgroundTask<MediaSampleBundle>>>,
}

/// Lazily initialized signals powering the `/markdown` Markdown & Code Studio page.
#[derive(Clone, Copy, Getter)]
pub struct MarkdownSignals {
    /// Latest copied code block telemetry readout on `/markdown`.
    #[get(type(copy))]
    pub(crate) markdown_copy_log: Signal<String>,
    /// Latest clicked Markdown hyperlink URL readout on `/markdown`.
    #[get(type(copy))]
    pub(crate) markdown_link_log: Signal<String>,
    /// Total GFM checklist tasks toggled interactively on `/markdown`.
    #[get(type(copy))]
    pub(crate) markdown_tasks_toggled: Signal<u32>,
    /// Selected code example language tab index on `/markdown` (`0=Rust, 1=TS, 2=JSON, 3=Diff`).
    #[get(type(copy))]
    pub(crate) markdown_lang_tab: Signal<usize>,
    /// Toggle controlling whether text inside the Markdown & Code Studio is selectable.
    #[get(type(copy))]
    pub(crate) markdown_selectable: Signal<bool>,
}

/// Lazily initialized signals powering the `/stress` Stress Lab page.
#[derive(Clone, Copy, Getter)]
pub struct StressSignals {
    /// Live interactive UI stress benchmark results for `/stress`.
    #[get(type(copy))]
    pub(crate) stress_results: Signal<Vec<StressCaseResult>>,
    /// Latest interactive UI stress benchmark status readout for `/stress`.
    #[get(type(copy))]
    pub(crate) stress_summary: Signal<String>,
}

/// Lazily initialized signals powering the `/charts` ECharts Studio page.
#[derive(Clone, Copy, Getter)]
pub struct ChartsSignals {
    /// Active category filter index on `/charts` (`0=All`, `1=Cartesian`, `2=Financial`, `3=Radial`, `4=Hierarchy`, `5=Geo & Flow`).
    #[get(type(copy))]
    pub(crate) charts_category_idx: Signal<usize>,
    /// Live interaction readout updated when hovering, clicking, toggling legends, or dragging DataZoom on `/charts`.
    #[get(type(copy))]
    pub(crate) charts_event_log: Signal<String>,
}

/// Lazily initialized signals powering the `/blender` Blender 3D Studio & Massive-Asset Streaming Stress Lab page.
#[derive(Clone, Copy, Debug, Getter)]
pub struct BlenderStudioSignals {
    /// Active top-level tab index (`0 = Blender 3D Studio`, `1 = Streaming Stress Lab`).
    #[get(type(copy))]
    pub(crate) active_tab: Signal<usize>,
    /// Active Tab 1 scene preset index (`0 = Rigged Mech`, `1 = PBR Materials`, `2 = Arch Multi-Cam`).
    #[get(type(copy))]
    pub(crate) preset_idx: Signal<usize>,
    /// Segmented control index for hardware PBR debug shading (`0..=3`).
    #[get(type(copy))]
    pub(crate) debug_view_idx: Signal<usize>,
    /// Active hardware PBR debug shading view passed directly to `EuvViewport3D`.
    #[get(type(copy))]
    pub(crate) debug_view: Signal<EuvViewport3DDebugView>,
    /// Interactive Tab 1 studio orbit/pan/zoom camera state.
    #[get(type(copy))]
    pub(crate) camera: Signal<EuvViewport3DCameraState>,
    /// Interactive Tab 2 stress lab orbit/fly-through camera state.
    #[get(type(copy))]
    pub(crate) stress_camera: Signal<EuvViewport3DCameraState>,
    /// Active imported scene camera selector (`None` = free Studio Orbit).
    #[get(type(copy))]
    pub(crate) active_camera: Signal<Option<usize>>,
    /// Controlled fullscreen portal toggle for Tab 1 `EuvViewport3D`.
    #[get(type(copy))]
    pub(crate) fullscreen_open: Signal<bool>,
    /// Controlled fullscreen portal toggle for Tab 2 `EuvViewport3D`.
    #[get(type(copy))]
    pub(crate) stress_fullscreen_open: Signal<bool>,
    /// Latest raycast picking hit returned by `World3D::pick_object_ray`.
    #[get(type(copy))]
    pub(crate) picked_hit: Signal<Option<ScenePickHit3D>>,
    /// Selected scene object/node index highlighted in `EuvViewport3D`.
    #[get(type(copy))]
    pub(crate) selected_node: Signal<Option<u32>>,
    /// Lightweight scene inventory synchronized with the loaded Studio preset.
    #[get(type(copy))]
    pub(crate) scene_summary: Signal<EuvViewport3DSceneSummary>,
    /// NLA playback, clip selector, timeline, skinning, and morph state.
    #[get(type(copy))]
    pub(crate) anim_state: Signal<EuvViewport3DAnimState>,
    /// Primary Shape Key weight slider signal (`0.0..=1.0`).
    #[get(type(copy))]
    pub(crate) morph_weight: Signal<f32>,
    /// Dual Quaternion Skinning (`true`) vs Linear Blend Skinning (`false`) toggle.
    #[get(type(copy))]
    pub(crate) skinning_dqs: Signal<bool>,
    /// Live Principled BSDF Metallic slider (`0.0..=1.0`).
    #[get(type(copy))]
    pub(crate) mat_metallic: Signal<f32>,
    /// Live Principled BSDF Roughness slider (`0.04..=1.0`).
    #[get(type(copy))]
    pub(crate) mat_roughness: Signal<f32>,
    /// Live Principled BSDF Clearcoat slider (`0.0..=1.0`).
    #[get(type(copy))]
    pub(crate) mat_clearcoat: Signal<f32>,
    /// Live Principled BSDF Emissive strength slider (`0.0..=3.0`).
    #[get(type(copy))]
    pub(crate) mat_emissive: Signal<f32>,
    /// Active Base Color tint swatch index (`0..5`).
    #[get(type(copy))]
    pub(crate) mat_tint_idx: Signal<usize>,
    /// Visibility switch for Blender Collection `HeroRig`.
    #[get(type(copy))]
    pub(crate) col_hero_visible: Signal<bool>,
    /// Visibility switch for Blender Collection `StudioProps`.
    #[get(type(copy))]
    pub(crate) col_props_visible: Signal<bool>,
    /// Camera fly-through toggle driving velocity-predicted spatial prefetch in Tab 2.
    #[get(type(copy))]
    pub(crate) fly_through: Signal<bool>,
    /// VRAM budget ceiling mode index (`0 = 64 MB`, `1 = 256 MB`, `2 = 512 MB`).
    #[get(type(copy))]
    pub(crate) vram_budget_idx: Signal<usize>,
    /// Live streaming, upload belt, mip residency, and meshlet/LOD telemetry HUD snapshot.
    #[get(type(copy))]
    pub(crate) telemetry: Signal<BlenderStudioTelemetry>,
    /// Human-readable asset import and format provenance status line.
    #[get(type(copy))]
    pub(crate) status_line: Signal<String>,
}

/// Lazily initialized signals powering the `/water` gyroscope liquid physics studio page.
#[derive(Clone, Copy, Debug, Getter)]
pub struct WaterSignals {
    /// Liquid tank fill ratio percentage (`25.0..=80.0`).
    #[get(type(copy))]
    pub(crate) fill_pct: Signal<f32>,
    /// Active viscosity preset index (`0 = Water 1.0 mPa·s`, `1 = Light Oil`, `2 = Honey`).
    #[get(type(copy))]
    pub(crate) viscosity_idx: Signal<usize>,
    /// Toggle controlling whether Archimedes buoyant bodies (orb and ice cube) are active.
    #[get(type(copy))]
    pub(crate) buoyant_enabled: Signal<bool>,
    /// Fullscreen portal visibility flag for the liquid tank.
    #[get(type(copy))]
    pub(crate) fullscreen_open: Signal<bool>,
    /// Status message displayed for browser/OS motion sensor permission requests.
    #[get(type(copy))]
    pub(crate) sensor_perm_status: Signal<String>,
    /// Reactive live physics, gravity, and frame-timing telemetry mirrored from `GyroLiquidGameScene`.
    #[get(type(copy))]
    pub(crate) stats: Signal<GyroLiquidStats>,
}

/// Zero-boot-cost lazy `GameScene` wrapper deferring `GyroLiquidGameScene` allocation until `/water` is visited.
#[derive(Clone, Data, Debug)]
pub struct LazyWaterScene {
    /// Shared lazily allocated liquid scene handle (`None` at boot until `/water` is visited).
    pub(crate) scene_cell: Rc<RefCell<Option<GyroLiquidGameScene>>>,
    /// Shared lazy cell holding `/water` control and telemetry signals.
    pub(crate) signals_cell: Rc<Cell<Option<WaterSignals>>>,
    /// Frame counter throttling steady-state timing-only telemetry signal notifications to eliminate redundant per-frame UI text re-layout.
    pub(crate) stats_throttle_tick: Rc<Cell<u8>>,
    /// Shared cross-platform procedural audio session outputting coastal wave, splash, droplet, and slosh SFX.
    pub(crate) game_audio: GameAudioSession,
    /// Per-frame one-shot liquid audio cue queue drained into `game_audio`.
    pub(crate) audio_bus: Rc<RefCell<AudioBus>>,
    /// Previous liquid vessel tilt angle in degrees for angular slosh velocity detection.
    pub(crate) prev_tilt_deg: Rc<Cell<f32>>,
    /// Previous pointer-down state for splash trigger on initial vessel press.
    pub(crate) prev_pointer_down: Rc<Cell<bool>>,
    /// Previous pointer position for drag stir speed and droplet triggering.
    pub(crate) prev_pointer_pos: Rc<Cell<Point>>,
    /// Remaining cooldown seconds between procedural water droplet plinks.
    pub(crate) droplet_cooldown: Rc<Cell<f32>>,
    /// Remaining cooldown seconds between heavy liquid slosh swish cues.
    pub(crate) slosh_cooldown: Rc<Cell<f32>>,
    /// Optional viewport-local pointer interaction state confining water splash SFX strictly to the `/water` canvas.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) water_pointer_state: Option<Rc<Cell<Game2dPointerState>>>,
}

/// Serializable snapshot of user-configurable showcase shell and runtime preferences persisted via `Context` storage.
#[derive(Clone, Copy, Data, Debug, Eq, PartialEq)]
pub struct ShowcasePersistedSettings {
    /// Whether shell chrome auto-hides while scrolling.
    #[get(type(copy))]
    pub(crate) auto_hide_chrome: bool,
    /// Whether the live FPS HUD pill is shown in the topbar.
    #[get(type(copy))]
    pub(crate) show_fps_hud: bool,
    /// Whether horizontal swipe routing is enabled.
    #[get(type(copy))]
    pub(crate) swipe_routing: bool,
    /// Whether reduced-motion accessibility mode is enabled.
    #[get(type(copy))]
    pub(crate) reduced_motion: bool,
    /// Whether the adaptive render router auto-switches backends.
    #[get(type(copy))]
    pub(crate) adaptive_auto_switch: bool,
    /// Whether game procedural audio output is muted across `/game`, `/game3d`, and `/water`.
    #[get(type(copy))]
    pub(crate) game_audio_muted: bool,
    /// Persisted `/game3d` graphics quality preset index (`0..=4`).
    #[get(type(copy))]
    pub(crate) engine3d_preset_idx: usize,
    /// Persisted `/game3d` ray-tracing mode index (`0..=3`).
    #[get(type(copy))]
    pub(crate) engine3d_rt_idx: usize,
    /// Persisted `/game3d` TSR temporal upscaler index (`0..=2`).
    #[get(type(copy))]
    pub(crate) engine3d_tsr_idx: usize,
    /// Persisted `/game3d` internal resolution scale percentage (`40..=125`).
    #[get(type(copy))]
    pub(crate) engine3d_res_scale_pct: u16,
    /// Persisted `/game3d` active hero supercar index (`0..=1`).
    #[get(type(copy))]
    pub(crate) engine3d_vehicle_idx: usize,
    /// Persisted `/game3d` time-of-day preset enum code.
    #[get(type(copy))]
    pub(crate) engine3d_time_preset_idx: u8,
    /// Persisted `/game3d` weather preset enum code.
    #[get(type(copy))]
    pub(crate) engine3d_weather_idx: u8,
    /// Persisted `/game3d` camera mode enum code.
    #[get(type(copy))]
    pub(crate) engine3d_camera_mode: u8,
    /// Persisted `/water` vessel liquid fill percentage (`15..=90`).
    #[get(type(copy))]
    pub(crate) water_fill_pct: u8,
    /// Persisted `/water` liquid viscosity preset index (`0..=2`).
    #[get(type(copy))]
    pub(crate) water_viscosity_idx: usize,
    /// Persisted `/water` buoyant floating bodies toggle.
    #[get(type(copy))]
    pub(crate) water_buoyant_enabled: bool,
}

/// Reactive application state powering the cross-platform showcase with minimal boot signals and lazy route-scoped signal groups.
#[derive(Clone, Getter)]
pub struct ShowcaseState {
    /// Active route path signal.
    #[get(type(copy))]
    pub(crate) route: Signal<String>,
    /// Active BCP-47 locale tag signal preserved across full-app hot-swaps.
    #[get(type(copy))]
    pub(crate) locale: Signal<String>,
    /// Root ownership scope retaining lazily materialized showcase signals across route evictions and global WASM slot swaps.
    #[get(type(copy))]
    pub(crate) state_scope: Scope,
    /// Active reactive theme state across all 17 design schemes and light/dark modes.
    pub(crate) theme: UiThemeState,
    /// Embedded deterministic 2D physics game host rendered directly inside `euv`.
    pub(crate) game_host: GameEngineHost,
    /// Embedded AAA 3D open-world PBR + BVH ray-tracing game host.
    pub(crate) game3d_host: GameEngineHost,
    /// Embedded real-time SI PBF gyroscope liquid water host (zero allocation at boot until `/water` is visited).
    pub(crate) water_host: GameEngineHost,
    /// Embedded Blender 3D Studio & Massive-Asset Streaming Stress Lab host (zero allocation at boot until `/blender` is visited).
    pub(crate) blender_host: GameEngineHost,
    /// Records whether the latest pointer gesture explicitly targeted an Input control.
    #[get(pub(crate))]
    pub(crate) input_focus_opt_out: Rc<Cell<bool>>,
    /// Nodes already bound to Input-focus opt-in or opt-out pointer handlers.
    #[get(pub(crate))]
    pub(crate) input_focus_handler_nodes: Rc<RefCell<Vec<NodeId>>>,
    /// Primary interactive viewport node for each game-like showcase route.
    #[get(pub(crate))]
    pub(crate) primary_game_viewports: Rc<RefCell<Vec<(&'static str, NodeId)>>>,
    /// Zero-allocation `/game` gameplay telemetry shared with the arena scene.
    #[get(pub(crate))]
    pub(crate) game_playability_stats: Rc<Cell<Game2dPlayabilityStats>>,
    /// Viewport-local `/game` pointer aim and press state.
    #[get(pub(crate))]
    pub(crate) game_pointer_state: Rc<Cell<Game2dPointerState>>,
    /// Viewport-local `/water` pointer press and stir state confining splash SFX to the liquid canvas.
    #[get(pub(crate))]
    pub(crate) water_pointer_state: Rc<Cell<Game2dPointerState>>,
    /// Active persistence context stored by `bind_persistence` so lazily initialized 3D/water signal groups save changes immediately.
    #[get(pub(crate))]
    pub(crate) persisted_ctx: Rc<RefCell<Option<Context>>>,
    /// Last loaded or saved `ShowcasePersistedSettings` snapshot retained for lazy signal-group restoration.
    #[get(pub(crate))]
    pub(crate) saved_settings_cache: Rc<Cell<ShowcasePersistedSettings>>,
    /// Guard preventing duplicate reactive persistence effects on lazily materialized `/game3d` signals.
    #[get(pub(crate))]
    pub(crate) engine3d_persist_bound: Rc<Cell<bool>>,
    /// Guard preventing duplicate reactive persistence effects on lazily materialized `/water` signals.
    #[get(pub(crate))]
    pub(crate) water_persist_bound: Rc<Cell<bool>>,
    /// Shared cross-platform procedural game audio session powering `/game`, `/game3d`, and `/water`.
    pub(crate) game_audio: GameAudioSession,
    /// Global game audio mute toggle synchronized across `/game`, `/game3d`, and `/water`.
    #[get(type(copy))]
    pub(crate) game_audio_muted: Signal<bool>,
    /// Lazily materialized `BlenderStudioRuntime` handle shared between `blender_host` and `/blender` UI controls.
    pub(crate) blender_runtime_cell: Rc<RefCell<Option<BlenderStudioRuntime>>>,
    /// Lightweight pre-wired `/blender` viewport handles populated off Frame 0 by `DeferredGameScene`.
    pub(crate) blender_handles: BlenderViewportHandles,
    /// Lazily mounted `/blender` single-object geometry metrics signal attached upon deferred hydration.
    pub(crate) blender_obj_metrics_sig: Rc<Cell<Option<Signal<BlenderObjectMetrics>>>>,
    /// Lazily materialized `GyroLiquidGameScene` handle shared between `water_host` and `/water` UI controls.
    pub(crate) water_scene_cell: Rc<RefCell<Option<GyroLiquidGameScene>>>,
    /// Latest `/water` hardware motion signal registered by `mount_water_page` for deferred scene binding.
    pub(crate) water_motion_sig: Rc<Cell<Option<Signal<DeviceMotionSample>>>>,
    /// Shared hub managing live component-level and page-level dynamic OTA updates.
    pub(crate) dynamic_hub: DynamicUpdateHub,
    /// Cross-platform in-memory WASM CDN registry serving real `.wasm` binaries and fault scenarios.
    pub(crate) wasm_registry: RegistryWasmFetcher,
    /// Dynamic WASM download, verification, sandbox execution, cache, and rollback manager.
    pub(crate) wasm_manager: WasmDynamicManager,
    /// Non-blocking GitHub Release updater checking, downloading, verifying, and applying updates.
    pub(crate) release_updater: Rc<RefCell<ReleaseUpdateController>>,
    /// Shared Full-App Dynamic WASM ABI v2 hot-swap manager bound to both `App` and `ReleaseUpdateController`.
    pub(crate) guest_hot_swap: Rc<RefCell<GuestHotSwapManager>>,
    /// Latest immutable UI-facing snapshot of `release_updater`.
    #[get(type(copy))]
    pub(crate) release_update_snapshot: Signal<ReleaseUpdateSnapshot>,
    /// Controlled global Command Palette modal visibility flag.
    #[get(type(copy))]
    pub(crate) cmd_palette_open: Signal<bool>,
    /// Controlled global Command Palette filter query.
    #[get(type(copy))]
    pub(crate) cmd_palette_query: Signal<String>,
    /// Reactive preference controlling whether shell chrome auto-hides on content scroll.
    #[get(type(copy))]
    pub(crate) auto_hide_chrome: Signal<bool>,
    /// Reactive preference controlling live FPS counter pill visibility in the topbar.
    #[get(type(copy))]
    pub(crate) show_fps_hud: Signal<bool>,
    /// Reactive preference controlling horizontal swipe navigation across registered routes.
    #[get(type(copy))]
    pub(crate) swipe_routing: Signal<bool>,
    /// Reactive accessibility preference minimizing non-essential animations.
    #[get(type(copy))]
    pub(crate) reduced_motion: Signal<bool>,
    /// Adaptive render router switch mode (`false` = Recommend Only, `true` = Auto Switch).
    #[get(type(copy))]
    pub(crate) adaptive_auto_switch: Signal<bool>,
    /// Active render backend reported honestly for the current host session.
    #[get(type(copy))]
    pub(crate) adaptive_active_backend: Signal<String>,
    /// Recommended render backend selected by the adaptive router.
    #[get(type(copy))]
    pub(crate) adaptive_recommended_backend: Signal<String>,
    /// Whether a CPU software mirror is currently active in the presentation path.
    #[get(type(copy))]
    pub(crate) adaptive_cpu_mirror_active: Signal<bool>,
    /// Honest present timing source (`Compositor Measured`, `Submission Proxy`, or `Unobservable`).
    #[get(type(copy))]
    pub(crate) adaptive_present_timing_source: Signal<String>,
    /// Active dirty-region upload strategy (`Direct GPU`, `Multi-Rect Dirty`, `Merged BBox`, `Full Frame`).
    #[get(type(copy))]
    pub(crate) adaptive_upload_strategy: Signal<String>,
    /// Cumulative seamless backend handoff attempts.
    #[get(type(copy))]
    pub(crate) adaptive_handoff_attempts: Signal<u64>,
    /// Cumulative seamless backend handoff successes.
    #[get(type(copy))]
    pub(crate) adaptive_handoff_successes: Signal<u64>,
    /// Cumulative seamless backend handoff aborts.
    #[get(type(copy))]
    pub(crate) adaptive_handoff_aborts: Signal<u64>,
    /// Persistent lazy-loading page-lifecycle router shared across the showcase shell.
    pub(crate) router: EuvRouter,
    /// Guard flag ensuring routes are registered on `router` once.
    pub(crate) router_ready: Rc<Cell<bool>>,
    /// Total lazy page `on_mount` lifecycle hooks executed.
    #[get(type(copy))]
    pub(crate) lifecycle_mounts: Signal<u32>,
    /// Total `PageRetention::Freeze` `on_freeze` hooks executed on route leave.
    #[get(type(copy))]
    pub(crate) lifecycle_freezes: Signal<u32>,
    /// Total `on_resume` hooks executed when returning to a frozen page.
    #[get(type(copy))]
    pub(crate) lifecycle_resumes: Signal<u32>,
    /// Total `on_destroy` hooks executed on page disposal.
    #[get(type(copy))]
    pub(crate) lifecycle_destroys: Signal<u32>,
    /// Latest human-readable page lifecycle transition log line.
    #[get(type(copy))]
    pub(crate) lifecycle_last_event: Signal<String>,
    /// Rolling log of recent normalized cross-platform `SystemEvent` entries.
    #[get(type(copy))]
    pub(crate) system_event_log: Signal<Vec<String>>,
    /// Total count of normalized `SystemEvent` notifications observed in this session.
    #[get(type(copy))]
    pub(crate) system_event_count: Signal<u32>,
    /// Reactive flag indicating whether showcase pages are currently frozen in background.
    #[get(type(copy))]
    pub(crate) bg_frozen: Signal<bool>,
    /// Total count of background freeze transitions executed across showcase pages.
    #[get(type(copy))]
    pub(crate) bg_freeze_count: Signal<u32>,
    /// Total count of lossless foreground restore transitions executed across showcase pages.
    #[get(type(copy))]
    pub(crate) bg_restore_count: Signal<u32>,
    /// Snapshot of whether the 2D physics game host was running immediately before entering background.
    pub(crate) bg_snap_game2d_running: Rc<Cell<bool>>,
    /// Snapshot of whether the 3D ray-tracing host was running immediately before entering background.
    pub(crate) bg_snap_game3d_running: Rc<Cell<bool>>,
    /// Snapshot of whether the gyroscope liquid water host was running immediately before entering background.
    pub(crate) bg_snap_water_running: Rc<Cell<bool>>,
    /// Snapshot of whether the Blender 3D Studio host was running immediately before entering background.
    pub(crate) bg_snap_blender_running: Rc<Cell<bool>>,
    /// Snapshot of whether Media Studio animated GIF playback was playing before background.
    pub(crate) bg_snap_gif_playing: Rc<Cell<bool>>,
    /// Snapshot of whether Media Studio LIVE Photo motion burst was playing before background.
    pub(crate) bg_snap_live_playing: Rc<Cell<bool>>,
    /// Snapshot of whether Media Studio video playback was playing before background.
    pub(crate) bg_snap_video_playing: Rc<Cell<bool>>,
    /// Snapshot of whether Media Studio audio playback was playing before background.
    pub(crate) bg_snap_audio_playing: Rc<Cell<bool>>,
    /// Guard flag ensuring Media Studio sample codecs/frames hydrate lazily on first `/media` visit.
    pub(crate) media_loaded: Rc<Cell<bool>>,
    /// Guard flag ensuring `.wasm` OTA binaries populate lazily on first `/dynamic` visit.
    pub(crate) wasm_registry_loaded: Rc<Cell<bool>>,
    /// Guard flag ensuring Stress Lab workload catalog hydrates lazily on first `/stress` visit.
    pub(crate) stress_loaded: Rc<Cell<bool>>,
    /// Guard flag ensuring ECharts Studio 20-series catalog hydrates lazily on first `/charts` visit.
    pub(crate) charts_loaded: Rc<Cell<bool>>,
    /// Enables off-main-thread background workers for heavy `/media`, `/dynamic`, and `/game3d` route payloads on interactive native targets.
    pub(crate) bg_workers_enabled: Rc<Cell<bool>>,
    /// Default host platform index applied lazily when `/window` signals initialize.
    pub(crate) default_host_plat_idx: Rc<Cell<usize>>,
    /// Cached latest host OS dark-mode flag synchronized from `Context::get_system_prefers_dark`.
    pub(crate) system_prefers_dark_cached: Rc<Cell<bool>>,
    /// Lazily materialized `/reactive` signals (`None` at boot).
    pub(crate) reactive_signals: Rc<Cell<Option<ReactiveSignals>>>,
    /// Lazily materialized `/render` and `/window` signals (`None` at boot).
    pub(crate) render_window_signals: Rc<Cell<Option<RenderWindowSignals>>>,
    /// Lazily materialized `/forms` signals (`None` at boot).
    pub(crate) forms_signals: Rc<Cell<Option<FormsSignals>>>,
    /// Lazily materialized `/overlays` signals (`None` at boot).
    pub(crate) overlays_signals: Rc<Cell<Option<OverlaysSignals>>>,
    /// Lazily materialized `/data` signals (`None` at boot).
    pub(crate) data_signals: Rc<Cell<Option<DataSignals>>>,
    /// Lazily materialized `/game3d` signals (`None` at boot).
    pub(crate) engine3d_signals: Rc<Cell<Option<Engine3dSignals>>>,
    /// Lazily materialized `/dynamic` signals (`None` at boot).
    pub(crate) dynamic_signals: Rc<Cell<Option<DynamicSignals>>>,
    /// Lazily materialized `/lab` signals (`None` at boot).
    pub(crate) lab_signals: Rc<Cell<Option<LabSignals>>>,
    /// Lazily materialized `/media` signals (`None` at boot).
    pub(crate) media_signals: Rc<Cell<Option<MediaSignals>>>,
    /// Lazily materialized `/markdown` signals (`None` at boot).
    pub(crate) markdown_signals: Rc<Cell<Option<MarkdownSignals>>>,
    /// Lazily materialized `/stress` signals (`None` at boot).
    pub(crate) stress_signals: Rc<Cell<Option<StressSignals>>>,
    /// FIFO serial execution queue ensuring `/stress` benchmarks never run concurrently.
    #[get(pub(crate))]
    pub(crate) stress_queue: Rc<RefCell<StressSerialQueueState>>,
    /// Lazily materialized `/charts` signals (`None` at boot).
    pub(crate) charts_signals: Rc<Cell<Option<ChartsSignals>>>,
    /// Lazily materialized `/water` signals (`None` at boot).
    pub(crate) water_signals: Rc<Cell<Option<WaterSignals>>>,
    /// Lazily materialized `/blender` Studio & Streaming Stress Lab signals (`None` at boot).
    pub(crate) blender_signals: Rc<Cell<Option<BlenderStudioSignals>>>,
    /// Lazily materialized `/game` 2D fullscreen portal visibility signal shared with `DemoPhysicsScene`.
    pub(crate) game_fullscreen_open_cell: Rc<Cell<Option<Signal<bool>>>>,
}

/// Pointer aim state local to the `/game` arena viewport.
#[derive(Clone, Copy, Data, Debug, Default, PartialEq)]
pub(crate) struct Game2dPointerState {
    /// Last pointer position relative to the arena viewport.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) position: Point,
    /// Whether the pointer is currently pressed inside the arena.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) active: bool,
    /// Whether a valid in-arena pointer position has been recorded.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) valid: bool,
    /// Latched single-frame click trigger set only on in-viewport `PointerDown` and consumed on the next fixed tick.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) pending_click: bool,
}

/// Zero-allocation gameplay telemetry used by inline playability controls and tests.
#[derive(Clone, Copy, Data, Debug, Default, PartialEq)]
pub(crate) struct Game2dPlayabilityStats {
    /// Total fixed simulation ticks completed by the current arena.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) ticks: u64,
    /// Cumulative projectile launches since the arena scene was created.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) fire_count: u64,
    /// Cumulative dash impulse launches since the arena scene was created.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) dash_count: u64,
    /// Cumulative explicit arena resets since the arena scene was created.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) reset_count: u64,
    /// Cumulative pause and resume transitions.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) pause_transitions: u64,
    /// Whether arena gameplay is currently paused.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) paused: bool,
    /// Current player world-space X coordinate.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) player_x: f32,
    /// Current player world-space Y coordinate.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) player_y: f32,
    /// Current player aim angle in radians.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) aim_rad: f32,
}

/// Full-featured 2D arcade arena scene powered by `GameWorld`, `PhysicsWorld2D`, `Camera2D`, `ParticleSystem`, `TileMap`, `ActionMap`, and `AudioBus`.
#[derive(Clone, Data, Debug)]
pub struct DemoPhysicsScene {
    /// Generational ECS entity arena holding player, drones, projectiles, and obstacles.
    pub(crate) world: GameWorld,
    /// Spatial-hash 2D rigid-body physics and raycast solver.
    pub(crate) physics: PhysicsWorld2D,
    /// 2D follow camera with trauma-based screen shake and frustum culling.
    #[get(type(copy))]
    pub(crate) camera: Camera2D,
    /// Zero-allocation pooled neon particle engine.
    pub(crate) particles: ParticleSystem,
    /// Frustum-culled tiled arena map with solid corner pillars.
    pub(crate) tilemap: TileMap,
    /// Declarative arcade input bindings (WASD, Arrows, Space/Click fire, E dash, R wave).
    pub(crate) actions: ActionMap,
    /// Deterministic cross-platform sound cue bus.
    pub(crate) audio: AudioBus,
    /// Shared cross-platform procedural audio session receiving drained 2D SFX commands.
    pub(crate) game_audio: GameAudioSession,
    /// Consecutive enemy destruction streak scaling `ComboChime` pitch.
    #[get(type(copy))]
    pub(crate) combo_streak: u32,
    /// Player ship entity handle.
    #[get(type(copy))]
    pub(crate) player_id: EntityId,
    /// Remaining weapon cooldown in seconds.
    #[get(type(copy))]
    pub(crate) fire_cooldown: f32,
    /// Remaining dash cooldown in seconds.
    #[get(type(copy))]
    pub(crate) dash_cooldown: f32,
    /// Current player arcade score.
    #[get(type(copy))]
    pub(crate) score: u32,
    /// Current wave counter.
    #[get(type(copy))]
    pub(crate) wave: u32,
    /// Toggle for wireframe collider debug visualization.
    #[get(type(copy))]
    pub(crate) show_colliders: bool,
    /// Whether the 2D arena gameplay simulation is temporarily paused via the `P` shortcut.
    #[get(type(copy))]
    pub(crate) paused: bool,
    /// Smoothed real-time frames-per-second telemetry.
    #[get(type(copy))]
    pub(crate) smoothed_fps: f32,
    /// Accumulated wall seconds in the active HUD FPS sampling window.
    #[get(type(copy))]
    pub(crate) fps_window_secs: f32,
    /// Accumulated rendered frames in the active HUD FPS sampling window.
    #[get(type(copy))]
    pub(crate) fps_window_frames: u32,
    /// Whether the initial wake-from-idle tick has been discarded before opening the HUD FPS window.
    #[get(type(copy))]
    pub(crate) fps_wake_discarded: bool,
    /// Total fixed physics ticks simulated.
    #[get(type(copy))]
    pub(crate) ticks: u64,
    /// Last rendered viewport size in logical pixels for responsive camera framing in inline and fullscreen modes.
    #[get(type(copy))]
    pub(crate) viewport_size: Size,
    /// Whether the full arena tilemap, entities, and particle pool have been lazily initialized.
    #[get(type(copy))]
    pub(crate) initialized: bool,
    /// Double-buffered immutable 2D world snapshots enabling discontinuity-safe alpha interpolation.
    pub(crate) snapshots: DoubleBufferedSnapshot<World2DSnapshot>,
    /// Reusable per-tick despawn buffer preventing fresh `Vec` allocation during collision resolution.
    pub(crate) to_despawn_scratch: Vec<(EntityId, Point, bool)>,
    /// Fixed tick counter corresponding to `cached_interp`.
    #[get(type(copy))]
    pub(crate) last_sampled_tick: u64,
    /// Quantized alpha (`(alpha * 1000.0).round() as i32`) corresponding to `cached_interp`.
    #[get(type(copy))]
    pub(crate) last_sampled_alpha_milli: i32,
    /// Cached interpolated snapshot preventing duplicate interpolation on HUD-only repaints.
    pub(crate) cached_interp: Option<World2DSnapshot>,
    /// Fixed-capacity inline explosion and dash shockwave rings `(world_x, world_y, radius, life_frac)` with zero heap allocations.
    pub(crate) shockwaves: [(f32, f32, f32, f32); 16],
    /// Shared lazy fullscreen toggle signal allowing the `F` keyboard shortcut to toggle `/game` fullscreen.
    pub(crate) fullscreen_open_cell: Rc<Cell<Option<Signal<bool>>>>,
    /// Zero-allocation gameplay telemetry cell shared with showcase state.
    #[get(pub(crate))]
    #[set(pub(crate))]
    pub(crate) playability_stats: Rc<Cell<Game2dPlayabilityStats>>,
    /// Viewport-local pointer aim state shared with the `/game` page.
    #[get(pub(crate))]
    #[set(pub(crate))]
    pub(crate) pointer_state: Rc<Cell<Game2dPointerState>>,
}

/// Pre-built Vice Boulevard 3D city bundle assembled off-thread or from the cached world template so `/game3d` entry installs in O(1) without main-thread mesh or GPU buffer packing stutters.
#[derive(Clone, Debug)]
pub(crate) struct OpenWorldCityBundle3D {
    /// Fully initialized open-world 3D city with static and dynamic BVHs built.
    pub(crate) world: World3D,
    /// Shared static GPU vertex buffer ready for immediate direct-GPU submission.
    pub(crate) gpu_mesh_buffer: Arc<GpuWorld3dMeshBuffer>,
    /// Per-mesh `(vertex_start, vertex_count)` table paired with `gpu_mesh_buffer`.
    pub(crate) gpu_mesh_ranges: Vec<(u32, u32)>,
    /// Pre-captured initial discontinuous world snapshot avoiding UI-thread capture latency.
    pub(crate) initial_snapshot: World3DSnapshot,
}

/// Interactive AAA 3D open-world city scene with PBR shading, BVH ray tracing, model importing, and runtime settings.
#[derive(Clone, Data, Debug)]
pub struct DemoOpenWorld3DScene {
    /// Open-world 3D city scene graph with instanced towers, reflective wet boulevard, and drivable GT car.
    pub(crate) world: World3D,
    /// Zero-allocation PBR + BVH ray-tracing renderer.
    pub(crate) renderer: Renderer3D,
    /// Shared arcade action bindings for driving/flying the 3D scene.
    pub(crate) actions: ActionMap,
    /// Shared lazy cell holding `/game3d` control signals (`None` at boot until `/game3d` is entered).
    pub(crate) signals_cell: Rc<Cell<Option<Engine3dSignals>>>,
    /// Root ownership scope retaining lazily materialized `/game3d` signals across route evictions.
    #[get(type(copy))]
    pub(crate) state_scope: Scope,
    /// Last processed import counter.
    #[get(type(copy))]
    pub(crate) last_import_seq: u64,
    /// Smoothed real-time FPS telemetry.
    #[get(type(copy))]
    pub(crate) smoothed_fps: f32,
    /// Accumulated wall seconds in the active 3D HUD FPS sampling window.
    #[get(type(copy))]
    pub(crate) fps_window_secs: f32,
    /// Accumulated rendered frames in the active 3D HUD FPS sampling window.
    #[get(type(copy))]
    pub(crate) fps_window_frames: u32,
    /// Whether the initial wake-from-idle tick has been discarded before opening the 3D HUD FPS window.
    #[get(type(copy))]
    pub(crate) fps_wake_discarded: bool,
    /// Double-buffered immutable 3D world snapshots for high-refresh alpha interpolation and camera-cut snapping.
    pub(crate) snapshots: DoubleBufferedSnapshot<World3DSnapshot>,
    /// Bounded reusable RGBA8 frame pool avoiding steady-state per-frame heap allocations on CPU fallback.
    pub(crate) frame_pool: RenderBufferPool,
    /// Same-device GPU composite target tracking independent world and HUD dirty revisions.
    pub(crate) gpu_target: GpuCompositeTarget,
    /// Monotonic frame submission fence value guarding pooled 3D frame leases.
    #[get(type(copy))]
    pub(crate) frame_fence: u64,
    /// Last applied 3D camera mode for instant discontinuity-safe camera-cut detection.
    #[get(type(copy))]
    pub(crate) last_camera_mode: u8,
    /// Last applied 3D atmosphere preset index so manual time-of-day slider drags are preserved.
    #[get(type(copy))]
    pub(crate) last_atmosphere_idx: usize,
    /// Last applied 3D time-of-day preset index cycled via the `T` shortcut.
    #[get(type(copy))]
    pub(crate) last_time_preset_idx: u8,
    /// Last applied 3D weather preset index cycled via the `Y` shortcut.
    #[get(type(copy))]
    pub(crate) last_weather_idx: u8,
    /// Whether the 3D driving simulation is currently paused via the `P` shortcut.
    #[get(type(copy))]
    pub(crate) paused: bool,
    /// Last applied hero supercar selection index (`0=Aventador V12, 1=Shelby Cobra`).
    #[get(type(copy))]
    pub(crate) last_vehicle_idx: usize,
    /// Monotonic fixed simulation tick counter for 3D snapshot commits.
    #[get(type(copy))]
    pub(crate) ticks: u64,
    /// Zero-copy cached rendered 3D world frame handle reused across HUD-only overlay updates without memcpy or re-ray-tracing.
    #[get(skip)]
    pub(crate) cached_world_frame: Option<PooledFrameRef>,
    /// World revision matching `cached_world_frame`.
    #[get(type(copy))]
    pub(crate) cached_world_rev: u64,
    /// Quantized interpolation alpha matching `cached_world_frame`.
    #[get(type(copy))]
    pub(crate) cached_alpha_milli: i32,
    /// Internal render dimensions `(width, height)` matching `cached_world_frame`.
    #[get(type(copy))]
    pub(crate) cached_dims: (u32, u32),
    /// Active quality configuration matching `cached_world_frame`.
    #[get(type(copy))]
    pub(crate) cached_quality: RenderQualityConfig,
    /// Measured render duration of the most recent active 3D world frame in milliseconds for closed-loop frame pacing.
    #[get(type(copy))]
    pub(crate) last_render_ms: f32,
    /// Cached immutable static GPU vertex buffer built once per mesh-library change for zero-CPU-rasterization 3D rendering.
    #[get(skip)]
    pub(crate) gpu_mesh_buffer: Option<Arc<GpuWorld3dMeshBuffer>>,
    /// Per-mesh `(vertex_start, vertex_count)` table paired with `gpu_mesh_buffer`.
    pub(crate) gpu_mesh_ranges: Vec<(u32, u32)>,
    /// Monotonic revision counter for `gpu_mesh_buffer` VRAM upload deduplication.
    #[get(type(copy))]
    pub(crate) gpu_mesh_rev: u64,
    /// Mesh library length cached in `gpu_mesh_buffer` so imported models trigger an immediate refresh.
    #[get(type(copy))]
    pub(crate) gpu_mesh_lib_len: usize,
    /// Last quantized speed in km/h drawn to the in-canvas 3D HUD overlay.
    #[get(type(copy))]
    pub(crate) last_hud_speed_kmh: u16,
    /// Last driving mode bitmask drawn to the in-canvas 3D HUD overlay.
    #[get(type(copy))]
    pub(crate) last_hud_drive_state: u8,
    /// Shared cross-platform procedural audio session outputting engine, drift, wind, and racing SFX.
    pub(crate) game_audio: GameAudioSession,
    /// One-shot 3D racing SFX cue bus drained every tick into `game_audio`.
    pub(crate) audio_bus: AudioBus,
    /// Previous active gear index for sequential `GearShift` SFX edge detection.
    #[get(type(copy))]
    pub(crate) prev_gear: u8,
    /// Previous boost active state for `TurboBoost` rising-edge ignition cue.
    #[get(type(copy))]
    pub(crate) prev_boost_active: bool,
    /// Previous exhaust backfire state for `ExhaustBackfire` rising-edge crackle cue.
    #[get(type(copy))]
    pub(crate) prev_backfire_active: bool,
    /// Previous forward speed in meters per second for hard-braking `BrakeScreech` detection.
    #[get(type(copy))]
    pub(crate) prev_speed_mps: f32,
    /// Previous camera shake magnitude for barrier/curb `CarCollision` spike detection.
    #[get(type(copy))]
    pub(crate) prev_camera_shake: f32,
    /// Cumulative traveled distance since the previous coastal sector `Checkpoint` chime in meters.
    #[get(type(copy))]
    pub(crate) checkpoint_dist_m: f32,
    /// Remaining cooldown seconds between `BrakeScreech` cues.
    #[get(type(copy))]
    pub(crate) brake_sfx_cooldown: f32,
    /// Remaining cooldown seconds between `CarCollision` impact cues.
    #[get(type(copy))]
    pub(crate) collision_sfx_cooldown: f32,
}
