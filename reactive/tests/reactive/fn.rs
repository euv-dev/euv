use super::*;

#[test]
fn signal_memo_effect_and_batch_are_glitch_free() {
    ReactiveRuntime::reset();
    let count: Signal<i32> = Signal::new(1);
    let doubled: Memo<i32> = Memo::new(move || count.get() * 2);
    let quadrupled: Memo<i32> = Memo::new(move || doubled.get() * 2);
    let runs: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let runs_c: Rc<Cell<usize>> = runs.clone();
    let last_sum: Rc<Cell<i32>> = Rc::new(Cell::new(0));
    let sum_c: Rc<Cell<i32>> = last_sum.clone();
    let _effect: Effect = Effect::new(move || {
        runs_c.set(runs_c.get() + 1);
        sum_c.set(doubled.get() + quadrupled.get());
    });
    assert_eq!(runs.get(), 1);
    assert_eq!(last_sum.get(), 6);
    ReactiveRuntime::batch(|| {
        let _: bool = count.set(2);
        let _: bool = count.set(5);
    });
    assert_eq!(runs.get(), 2);
    assert_eq!(last_sum.get(), 30);
    assert_eq!(doubled.get(), 10);
    assert_eq!(quadrupled.get(), 20);
}

#[test]
fn memo_equality_short_circuits_downstream_effects() {
    ReactiveRuntime::reset();
    let value: Signal<i32> = Signal::new(2);
    let is_even: Memo<bool> = Memo::new(move || value.get() % 2 == 0);
    let runs: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let runs_c: Rc<Cell<usize>> = runs.clone();
    let _effect: Effect = Effect::new(move || {
        let _: bool = is_even.get();
        runs_c.set(runs_c.get() + 1);
    });
    assert_eq!(runs.get(), 1);
    let _: bool = value.set(4);
    assert!(is_even.get());
    let _: bool = value.set(5);
    assert!(!is_even.get());
    assert!(runs.get() >= 2);
}

#[test]
fn selector_notifies_only_previous_and_next_keys() {
    ReactiveRuntime::reset();
    let selected: Signal<usize> = Signal::new(1);
    let selector: Rc<Selector<usize>> = Rc::new(Selector::new(move || selected.get()));
    let hits_one: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let hits_two: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let hits_three: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let s1: Rc<Selector<usize>> = selector.clone();
    let h1: Rc<Cell<usize>> = hits_one.clone();
    let _e1: Effect = Effect::new(move || {
        let _: bool = s1.is_selected(1);
        h1.set(h1.get() + 1);
    });
    let s2: Rc<Selector<usize>> = selector.clone();
    let h2: Rc<Cell<usize>> = hits_two.clone();
    let _e2: Effect = Effect::new(move || {
        let _: bool = s2.is_selected(2);
        h2.set(h2.get() + 1);
    });
    let s3: Rc<Selector<usize>> = selector.clone();
    let h3: Rc<Cell<usize>> = hits_three.clone();
    let _e3: Effect = Effect::new(move || {
        let _: bool = s3.is_selected(3);
        h3.set(h3.get() + 1);
    });
    let _: bool = selected.set(2);
    assert_eq!(hits_one.get(), 2);
    assert_eq!(hits_two.get(), 2);
    assert_eq!(hits_three.get(), 1);
    selector.dispose();
}

#[test]
fn scope_disposes_owned_resources_and_runs_cleanups() {
    ReactiveRuntime::reset();
    let cleaned: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let cleaned_c: Rc<Cell<bool>> = cleaned.clone();
    let (scope, sig): (Scope, Signal<i32>) = Scope::run(|_: Scope| {
        ReactiveRuntime::on_cleanup(move || {
            cleaned_c.set(true);
        });
        Signal::new(42)
    });
    assert_eq!(sig.try_get(), Some(42));
    scope.dispose();
    assert!(cleaned.get());
    assert_eq!(sig.try_get(), None);
}

#[test]
fn scope_freeze_and_resume_coalesce_cross_page_updates() {
    ReactiveRuntime::reset();
    let shared: Signal<i32> = Signal::new(0);
    let runs: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let runs_c: Rc<Cell<usize>> = runs.clone();
    let last: Rc<Cell<i32>> = Rc::new(Cell::new(-1));
    let last_c: Rc<Cell<i32>> = last.clone();
    let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            runs_c.set(runs_c.get() + 1);
            last_c.set(shared.get());
        })
    });
    assert_eq!(runs.get(), 1);
    assert_eq!(last.get(), 0);
    scope.freeze();
    assert!(scope.is_frozen());
    for item_val in 1..=50 {
        let _: bool = shared.set(item_val);
    }
    assert_eq!(runs.get(), 1);
    assert_eq!(last.get(), 0);
    scope.resume();
    assert!(!scope.is_frozen());
    assert_eq!(runs.get(), 2);
    assert_eq!(last.get(), 50);
    scope.dispose();
}

#[test]
fn local_state_global_state_and_event_bus_respect_scope_freeze_and_cleanup() {
    ReactiveRuntime::reset();
    #[derive(Clone, Debug, PartialEq)]
    struct TestGlobalMetric(i32);
    #[derive(Clone, Debug, PartialEq)]
    struct TestCustomPing(u32);
    impl CustomEvent for TestCustomPing {}
    let g_sig: Signal<TestGlobalMetric> = GlobalState::provide(TestGlobalMetric(10));
    assert_eq!(
        GlobalState::get::<TestGlobalMetric>(),
        Some(TestGlobalMetric(10))
    );
    let global_seen: Rc<Cell<i32>> = Rc::new(Cell::new(0));
    let global_seen_c: Rc<Cell<i32>> = global_seen.clone();
    let event_seen: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let event_seen_c: Rc<Cell<u32>> = event_seen.clone();
    let local_seen: Rc<Cell<i32>> = Rc::new(Cell::new(0));
    let local_seen_c: Rc<Cell<i32>> = local_seen.clone();
    let (scope, local): (Scope, LocalState<i32>) = Scope::run(|_: Scope| {
        let local: LocalState<i32> = LocalState::new(1);
        let _: Effect = local.watch(move |_prev: &i32, next: &i32| {
            local_seen_c.set(*next);
        });
        let _: Option<Effect> = GlobalState::watch::<TestGlobalMetric, _>(
            move |_prev: &TestGlobalMetric, next: &TestGlobalMetric| {
                global_seen_c.set(next.0);
            },
        );
        let _: Effect = EventBus::on::<TestCustomPing, _>(move |ui_event: &TestCustomPing| {
            event_seen_c.set(ui_event.0);
        });
        local
    });
    let _: bool = local.set(7);
    assert_eq!(local_seen.get(), 7);
    assert!(GlobalState::set(TestGlobalMetric(25)));
    assert_eq!(global_seen.get(), 25);
    assert_eq!(g_sig.try_get_untracked(), Some(TestGlobalMetric(25)));
    EventBus::emit(TestCustomPing(42));
    assert_eq!(event_seen.get(), 42);
    scope.freeze();
    assert!(GlobalState::set(TestGlobalMetric(99)));
    EventBus::emit(TestCustomPing(100));
    assert_eq!(global_seen.get(), 25);
    assert_eq!(event_seen.get(), 42);
    scope.resume();
    assert_eq!(global_seen.get(), 99);
    assert_eq!(event_seen.get(), 100);
    scope.dispose();
    assert!(GlobalState::set(TestGlobalMetric(123)));
    EventBus::emit(TestCustomPing(200));
    assert_eq!(global_seen.get(), 99);
    assert_eq!(event_seen.get(), 100);
}

#[test]
fn sbo_inline_copy_drop_zst_and_spilled_types_drop_cleanly_with_zero_leaks() {
    ReactiveRuntime::reset();
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct PairF32(f32, f32);
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct QuadF32(f32, f32, f32, f32);
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct RgbaU8(u8, u8, u8, u8);
    #[derive(Clone, Debug, PartialEq)]
    struct InlineDrop {
        tag: u8,
        value: u64,
        drops: Rc<Cell<usize>>,
    }
    impl Drop for InlineDrop {
        fn drop(&mut self) {
            self.drops.set(self.drops.get() + 1);
        }
    }
    #[derive(Clone, Debug, PartialEq)]
    struct InlineZstDrop {
        _marker: (),
    }
    #[derive(Clone, Debug, PartialEq)]
    struct SpilledDrop {
        payload: [u64; 4],
        drops: Rc<Cell<usize>>,
    }
    impl Drop for SpilledDrop {
        fn drop(&mut self) {
            self.drops.set(self.drops.get() + 1);
        }
    }
    #[repr(align(16))]
    #[derive(Clone, Debug, PartialEq)]
    struct OverAlignedDrop {
        value: u8,
        drops: Rc<Cell<usize>>,
    }
    impl Drop for OverAlignedDrop {
        fn drop(&mut self) {
            self.drops.set(self.drops.get() + 1);
        }
    }
    let b_sig: Signal<bool> = Signal::new(true);
    let i_sig: Signal<i64> = Signal::new(-42);
    let f_sig: Signal<f64> = Signal::new(3.25);
    let sz_sig: Signal<PairF32> = Signal::new(PairF32(120.0, 48.0));
    let pt_sig: Signal<PairF32> = Signal::new(PairF32(10.0, 20.0));
    let rect_sig: Signal<QuadF32> = Signal::new(QuadF32(1.0, 2.0, 3.0, 4.0));
    let edges_sig: Signal<QuadF32> = Signal::new(QuadF32(8.0, 8.0, 8.0, 8.0));
    let color_sig: Signal<RgbaU8> = Signal::new(RgbaU8(10, 20, 30, 255));
    let str_sig: Signal<String> = Signal::new(String::from("hello-sbo"));
    let vec_sig: Signal<Vec<i32>> = Signal::new(vec![1, 2, 3]);
    let opt_slot_sig: Signal<Option<SlotId>> = Signal::new(Some(SlotId::default()));
    let exact24_sig: Signal<[u8; 24]> = Signal::new([7u8; 24]);
    let zst_sig: Signal<InlineZstDrop> = Signal::new(InlineZstDrop { _marker: () });
    let spill25_sig: Signal<[u8; 25]> = Signal::new([9u8; 25]);
    assert!(b_sig.is_inline());
    assert!(i_sig.is_inline());
    assert!(f_sig.is_inline());
    assert!(sz_sig.is_inline());
    assert!(pt_sig.is_inline());
    assert!(rect_sig.is_inline());
    assert!(edges_sig.is_inline());
    assert!(color_sig.is_inline());
    assert!(str_sig.is_inline());
    assert!(vec_sig.is_inline());
    assert!(opt_slot_sig.is_inline());
    assert!(exact24_sig.is_inline());
    assert!(zst_sig.is_inline());
    assert!(!spill25_sig.is_inline());
    assert_eq!(str_sig.get(), "hello-sbo");
    assert_eq!(vec_sig.get(), vec![1, 2, 3]);
    assert_eq!(exact24_sig.try_get(), Some([7u8; 24]));
    assert_eq!(spill25_sig.try_get(), Some([9u8; 25]));
    let mut next_str: String = str_sig.get_untracked();
    next_str.push_str("-updated");
    let _: bool = str_sig.set(next_str);
    assert_eq!(str_sig.get(), "hello-sbo-updated");
    let inline_drops: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let inline_sig: Signal<InlineDrop> = Signal::new(InlineDrop {
        tag: 1,
        value: 100,
        drops: inline_drops.clone(),
    });
    assert!(inline_sig.is_inline());
    assert_eq!(inline_drops.get(), 0);
    let _: bool = inline_sig.set(InlineDrop {
        tag: 2,
        value: 200,
        drops: inline_drops.clone(),
    });
    assert_eq!(inline_drops.get(), 1);
    if let Some(mut next_inline) = inline_sig.try_get_untracked() {
        next_inline.value += 50;
        let _: bool = inline_sig.set(next_inline);
    }
    assert_eq!(inline_sig.with_ref(|tex_v: &InlineDrop| tex_v.value), 250);
    assert_eq!(inline_drops.get(), 2);
    inline_sig.dispose();
    assert_eq!(inline_drops.get(), 3);
    assert_eq!(inline_sig.try_get(), None);
    let spilled_drops: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let spilled_sig: Signal<SpilledDrop> = Signal::new(SpilledDrop {
        payload: [1, 2, 3, 4],
        drops: spilled_drops.clone(),
    });
    assert!(!spilled_sig.is_inline());
    assert_eq!(spilled_drops.get(), 0);
    let _: bool = spilled_sig.set(SpilledDrop {
        payload: [5, 6, 7, 8],
        drops: spilled_drops.clone(),
    });
    assert_eq!(spilled_drops.get(), 1);
    if let Some(mut next_spilled) = spilled_sig.try_get_untracked() {
        next_spilled.payload[0] = 99;
        let _: bool = spilled_sig.set(next_spilled);
    }
    assert_eq!(
        spilled_sig.with_ref(|bary_v: &SpilledDrop| bary_v.payload[0]),
        99
    );
    assert_eq!(spilled_drops.get(), 2);
    spilled_sig.dispose();
    assert_eq!(spilled_drops.get(), 3);
    assert_eq!(spilled_sig.try_get(), None);
    let aligned_drops: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let aligned_sig: Signal<OverAlignedDrop> = Signal::new(OverAlignedDrop {
        value: 77,
        drops: aligned_drops.clone(),
    });
    assert!(!aligned_sig.is_inline());
    let addr: usize = aligned_sig.with_ref(|item_val: &OverAlignedDrop| {
        assert_eq!(item_val.value, 77);
        item_val as *const OverAlignedDrop as usize
    });
    assert_eq!(addr % 16, 0);
    aligned_sig.dispose();
    assert_eq!(aligned_drops.get(), 1);
    let scope_drops: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let (scope, _): (Scope, (Signal<InlineDrop>, Signal<SpilledDrop>)) = Scope::run(|_: Scope| {
        (
            Signal::new(InlineDrop {
                tag: 9,
                value: 9,
                drops: scope_drops.clone(),
            }),
            Signal::new(SpilledDrop {
                payload: [9; 4],
                drops: scope_drops.clone(),
            }),
        )
    });
    assert_eq!(scope_drops.get(), 0);
    scope.dispose();
    assert_eq!(scope_drops.get(), 2);
}

#[test]
fn sbo_drop_panic_safety_prevents_double_drop_for_inline_and_spilled() {
    ReactiveRuntime::reset();
    struct PanicDropInline {
        drops: Rc<Cell<usize>>,
        armed: bool,
    }
    impl Drop for PanicDropInline {
        fn drop(&mut self) {
            self.drops.set(self.drops.get() + 1);
            if self.armed {
                panic!("intentional inline drop panic");
            }
        }
    }
    struct PanicDropSpilled {
        _pad: [u64; 4],
        drops: Rc<Cell<usize>>,
        armed: bool,
    }
    impl Drop for PanicDropSpilled {
        fn drop(&mut self) {
            self.drops.set(self.drops.get() + 1);
            if self.armed {
                panic!("intentional spilled drop panic");
            }
        }
    }
    let inline_drops: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let sig_in: Signal<PanicDropInline> = Signal::new(PanicDropInline {
        drops: inline_drops.clone(),
        armed: true,
    });
    assert!(sig_in.is_inline());
    let res_in: Result<(), Box<dyn Any + Send>> = catch_unwind(AssertUnwindSafe(move || {
        sig_in.dispose();
    }));
    assert!(res_in.is_err());
    assert_eq!(inline_drops.get(), 1);
    let spilled_drops: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let sig_sp: Signal<PanicDropSpilled> = Signal::new(PanicDropSpilled {
        _pad: [0; 4],
        drops: spilled_drops.clone(),
        armed: true,
    });
    assert!(!sig_sp.is_inline());
    let res_sp: Result<(), Box<dyn Any + Send>> = catch_unwind(AssertUnwindSafe(move || {
        sig_sp.dispose();
    }));
    assert!(res_sp.is_err());
    assert_eq!(spilled_drops.get(), 1);
    let healthy: Signal<i32> = Signal::new(123);
    assert_eq!(healthy.get(), 123);
}

#[test]
fn ten_thousand_subscribers_attach_notify_and_detach_in_linear_time() {
    ReactiveRuntime::reset();
    let shared: Signal<i32> = Signal::new(1);
    let total_runs: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let last_sum: Rc<Cell<i64>> = Rc::new(Cell::new(0));
    let count: usize = 10_000;
    #[cfg(not(target_arch = "wasm32"))]
    let attach_start: Instant = Instant::now();
    let (scope, _): (Scope, ()) = Scope::run(|_: Scope| {
        for _ in 0..count {
            let runs_c: Rc<Cell<usize>> = total_runs.clone();
            let sum_c: Rc<Cell<i64>> = last_sum.clone();
            let _: Effect = Effect::new(move || {
                let item_val: i32 = shared.get();
                runs_c.set(runs_c.get() + 1);
                sum_c.set(sum_c.get() + i64::from(item_val));
            });
        }
    });
    #[cfg(not(target_arch = "wasm32"))]
    let attach_elapsed: Duration = attach_start.elapsed();
    assert_eq!(shared.subscriber_count(), count);
    assert_eq!(
        ReactiveRuntime::global_graph_metrics().get_live_edges(),
        count
    );
    assert_eq!(total_runs.get(), count);
    assert_eq!(last_sum.get(), count as i64);
    let _: bool = shared.set(3);
    assert_eq!(total_runs.get(), count * 2);
    assert_eq!(last_sum.get(), (count * 4) as i64);
    #[cfg(not(target_arch = "wasm32"))]
    let detach_start: Instant = Instant::now();
    scope.dispose();
    #[cfg(not(target_arch = "wasm32"))]
    let detach_elapsed: Duration = detach_start.elapsed();
    assert_eq!(shared.subscriber_count(), 0);
    assert!(!shared.has_subscribers());
    assert_eq!(ReactiveRuntime::global_graph_metrics().get_live_edges(), 0);
    let _: bool = shared.set(99);
    assert_eq!(total_runs.get(), count * 2);
    #[cfg(not(target_arch = "wasm32"))]
    {
        let total_ms: f64 = (attach_elapsed + detach_elapsed).as_secs_f64() * 1000.0;
        assert!(
            total_ms < 200.0,
            "10,000-subscriber attach+detach took {total_ms:.2}ms (attach={attach_elapsed:?}, detach={detach_elapsed:?})"
        );
    }
}

#[test]
fn high_fan_in_effect_uses_edge_index_and_cleans_up_zero_leaks() {
    ReactiveRuntime::reset();
    let mut signals: Vec<Signal<i32>> = Vec::with_capacity(256);
    for idx in 0..256i32 {
        signals.push(Signal::new(idx));
    }
    let sigs_clone: Vec<Signal<i32>> = signals.clone();
    let flag: Signal<bool> = Signal::new(true);
    let sum_out: Rc<Cell<i32>> = Rc::new(Cell::new(0));
    let sum_c: Rc<Cell<i32>> = sum_out.clone();
    let (scope, eff): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let mut acc: i32 = 0;
            if flag.get() {
                for sig in sigs_clone.iter() {
                    acc += sig.get();
                }
            } else {
                for sig in sigs_clone.iter().take(32) {
                    acc += sig.get();
                }
            }
            sum_c.set(acc);
        })
    });
    assert_eq!(eff.dependency_count(), 257);
    assert_eq!(
        ReactiveRuntime::global_graph_metrics().get_live_edges(),
        257
    );
    let expected_all: i32 = (0..256i32).sum();
    assert_eq!(sum_out.get(), expected_all);
    let _: bool = signals[200].set(1_000);
    assert_eq!(sum_out.get(), expected_all - 200 + 1_000);
    let _: bool = flag.set(false);
    assert_eq!(eff.dependency_count(), 33);
    assert_eq!(ReactiveRuntime::global_graph_metrics().get_live_edges(), 33);
    let expected_32: i32 = (0..32i32).sum();
    assert_eq!(sum_out.get(), expected_32);
    let _: bool = signals[200].set(2_000);
    assert_eq!(sum_out.get(), expected_32);
    scope.dispose();
    assert_eq!(ReactiveRuntime::global_graph_metrics().get_live_edges(), 0);
}

#[test]
fn branch_flipping_effect_keeps_stable_tail_edges_with_zero_thrash() {
    ReactiveRuntime::reset();
    let flag: Signal<bool> = Signal::new(true);
    let branch_a: Signal<i32> = Signal::new(10);
    let branch_b: Signal<i32> = Signal::new(20);
    let tail_1: Signal<i32> = Signal::new(1);
    let tail_2: Signal<i32> = Signal::new(2);
    let tail_3: Signal<i32> = Signal::new(3);
    let tail_4: Signal<i32> = Signal::new(4);
    let runs: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let runs_c: Rc<Cell<usize>> = runs.clone();
    let total: Rc<Cell<i32>> = Rc::new(Cell::new(0));
    let total_c: Rc<Cell<i32>> = total.clone();
    let eff: Effect = Effect::new(move || {
        runs_c.set(runs_c.get() + 1);
        let picked: i32 = if flag.get() {
            branch_a.get()
        } else {
            branch_b.get()
        };
        let tail_sum: i32 = tail_1.get() + tail_2.get() + tail_3.get() + tail_4.get();
        total_c.set(picked + tail_sum);
    });
    assert_eq!(runs.get(), 1);
    assert_eq!(total.get(), 20);
    assert_eq!(eff.dependency_count(), 6);
    let initial_edges: Vec<(u32, u32)> = eff.dependency_edge_snapshot();
    assert_eq!(initial_edges.len(), 6);
    let stable_flag_edge: (u32, u32) = initial_edges[0];
    let stable_tail_edges: Vec<(u32, u32)> = initial_edges[2..6].to_vec();
    let allocs_before_flips: u64 = ReactiveRuntime::global_graph_metrics().get_edge_alloc_count();
    for step in 0..10usize {
        let next_flag: bool = step % 2 == 1;
        let _: bool = flag.set(next_flag);
        let current_edges: Vec<(u32, u32)> = eff.dependency_edge_snapshot();
        assert_eq!(current_edges.len(), 6);
        assert_eq!(current_edges[0], stable_flag_edge);
        assert_eq!(&current_edges[2..6], stable_tail_edges.as_slice());
        assert_eq!(ReactiveRuntime::global_graph_metrics().get_live_edges(), 6);
    }
    let allocs_after_flips: u64 = ReactiveRuntime::global_graph_metrics().get_edge_alloc_count();
    assert_eq!(allocs_after_flips - allocs_before_flips, 10);
    let runs_before_stale_write: usize = runs.get();
    let _: bool = branch_b.set(999);
    assert_eq!(runs.get(), runs_before_stale_write);
    let _: bool = branch_a.set(50);
    assert_eq!(runs.get(), runs_before_stale_write + 1);
    assert_eq!(total.get(), 60);
    eff.dispose();
    assert_eq!(ReactiveRuntime::global_graph_metrics().get_live_edges(), 0);
}

#[test]
fn mid_effect_signal_disposal_preserves_remaining_edges_and_cursor() {
    ReactiveRuntime::reset();
    let trigger: Signal<i32> = Signal::new(0);
    let victim: Signal<i32> = Signal::new(10);
    let survivor: Signal<i32> = Signal::new(100);
    let out: Rc<Cell<i32>> = Rc::new(Cell::new(0));
    let out_c: Rc<Cell<i32>> = out.clone();
    let eff: Effect = Effect::new(move || {
        let blend_factor: i32 = trigger.get();
        let item_val: i32 = if blend_factor == 1 {
            victim.dispose();
            0
        } else {
            victim.try_get().unwrap_or(0)
        };
        let source_val: i32 = survivor.get();
        out_c.set(blend_factor + item_val + source_val);
    });
    assert_eq!(eff.dependency_count(), 3);
    assert_eq!(out.get(), 110);
    let _: bool = trigger.set(1);
    assert_eq!(out.get(), 101);
    assert_eq!(eff.dependency_count(), 2);
    assert_eq!(ReactiveRuntime::global_graph_metrics().get_live_edges(), 2);
    let _: bool = survivor.set(200);
    assert_eq!(out.get(), 201);
    eff.dispose();
    assert_eq!(ReactiveRuntime::global_graph_metrics().get_live_edges(), 0);
}

#[test]
fn with_ref_supports_nested_zero_clone_reads_tracking_and_untracked() {
    ReactiveRuntime::reset();
    #[derive(Debug, PartialEq)]
    struct CloneTracker {
        text: String,
        clones: Rc<Cell<usize>>,
    }
    impl Clone for CloneTracker {
        fn clone(&self) -> Self {
            self.clones.set(self.clones.get() + 1);
            Self {
                text: self.text.clone(),
                clones: self.clones.clone(),
            }
        }
    }
    let clone_count: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let sig_a: Signal<CloneTracker> = Signal::new(CloneTracker {
        text: String::from("alpha"),
        clones: clone_count.clone(),
    });
    let sig_b: Signal<CloneTracker> = Signal::new(CloneTracker {
        text: String::from("beta-two"),
        clones: clone_count.clone(),
    });
    let sig_c: Signal<CloneTracker> = Signal::new(CloneTracker {
        text: String::from("gamma"),
        clones: clone_count.clone(),
    });
    let sig_untracked: Signal<CloneTracker> = Signal::new(CloneTracker {
        text: String::from("ignored"),
        clones: clone_count.clone(),
    });
    let direct_len: usize = sig_a.with_ref(|alpha_val: &CloneTracker| {
        sig_b.with_ref(|blue_val: &CloneTracker| {
            sig_c.with_ref(|char_item: &CloneTracker| {
                alpha_val.text.len() + blue_val.text.len() + char_item.text.len()
            })
        })
    });
    assert_eq!(direct_len, 18);
    assert_eq!(clone_count.get(), 0);
    let runs: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let runs_c: Rc<Cell<usize>> = runs.clone();
    let seen_len: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let seen_c: Rc<Cell<usize>> = seen_len.clone();
    let eff: Effect = Effect::new(move || {
        runs_c.set(runs_c.get() + 1);
        let combined: usize = sig_a.with_ref(|first_val: &CloneTracker| {
            let b_len: usize = sig_b.with_ref(|byte_val: &CloneTracker| {
                let c_len: usize =
                    sig_c.with_ref(|color_item: &CloneTracker| color_item.text.len());
                let u_len: usize = ReactiveRuntime::untracked(|| {
                    sig_untracked.with_ref(|tex_u: &CloneTracker| tex_u.text.len())
                });
                byte_val.text.len() + c_len + u_len
            });
            first_val.text.len() + b_len
        });
        seen_c.set(combined);
    });
    assert_eq!(clone_count.get(), 0);
    assert_eq!(runs.get(), 1);
    assert_eq!(seen_len.get(), 25);
    assert_eq!(eff.dependency_count(), 3);
    assert!(!sig_untracked.has_subscribers());
    let _: bool = sig_untracked.set(CloneTracker {
        text: String::from("changed-but-untracked"),
        clones: clone_count.clone(),
    });
    assert_eq!(runs.get(), 1);
    let _: bool = sig_b.set(CloneTracker {
        text: String::from("b"),
        clones: clone_count.clone(),
    });
    assert_eq!(runs.get(), 2);
    assert_eq!(clone_count.get(), 0);
    let _: bool = sig_c.set(CloneTracker {
        text: String::from("cc"),
        clones: clone_count.clone(),
    });
    assert_eq!(runs.get(), 3);
    assert_eq!(clone_count.get(), 0);
    sig_a.dispose();
    assert_eq!(
        sig_a.try_with_ref(|area_val: &CloneTracker| area_val.text.len()),
        None
    );
    eff.dispose();
}

#[test]
fn with_ref_panic_unwind_and_reentrant_with_update_remain_safe() {
    ReactiveRuntime::reset();
    let sig: Signal<String> = Signal::new(String::from("ok"));
    let other: Signal<i32> = Signal::new(1);
    let unwind_res: Result<(), Box<dyn Any + Send>> = catch_unwind(AssertUnwindSafe(move || {
        let _: usize = sig.with_ref(|_: &String| -> usize {
            panic!("boom inside with_ref");
        });
    }));
    assert!(unwind_res.is_err());
    assert_eq!(sig.with_ref(|label_str: &String| label_str.len()), 2);
    let _: bool = sig.set(String::from("recovered"));
    assert!(sig.with_ref(|content_text: &String| content_text.as_str() == "recovered"));
    let cascaded: Rc<Cell<i32>> = Rc::new(Cell::new(0));
    let cascaded_c: Rc<Cell<i32>> = cascaded.clone();
    let _eff: Effect = Effect::new(move || {
        cascaded_c.set(other.get());
    });
    let _: Option<()> = sig.with(|text_value: &String| {
        let _: bool = other.set(text_value.len() as i32);
    });
    assert_eq!(cascaded.get(), 9);
    let mut next_sig_text: String = sig.get_untracked();
    next_sig_text.push('!');
    let _: bool = other.set(next_sig_text.len() as i32);
    let _: bool = sig.set(next_sig_text);
    assert_eq!(cascaded.get(), 10);
    assert_eq!(sig.get(), "recovered!");
}

#[test]
fn lazy_memo_evaluates_on_first_read_and_supports_zero_clone_with_ref() {
    ReactiveRuntime::reset();
    let source: Signal<i32> = Signal::new(10);
    let evals_a: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let evals_a_c: Rc<Cell<usize>> = evals_a.clone();
    let memo_a: Memo<i32> = Memo::new(move || {
        evals_a_c.set(evals_a_c.get() + 1);
        source.get() * 3
    });
    let evals_b: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let evals_b_c: Rc<Cell<usize>> = evals_b.clone();
    let memo_b: Memo<String> = Memo::new(move || {
        evals_b_c.set(evals_b_c.get() + 1);
        format!("val={}", memo_a.get())
    });
    assert_eq!(evals_a.get(), 0);
    assert_eq!(evals_b.get(), 0);
    let _: bool = source.set(20);
    assert_eq!(evals_a.get(), 0);
    assert_eq!(evals_b.get(), 0);
    assert_eq!(memo_b.with_ref(|label_str: &String| label_str.len()), 6);
    assert_eq!(evals_a.get(), 1);
    assert_eq!(evals_b.get(), 1);
    assert_eq!(memo_b.get(), "val=60");
    assert_eq!(evals_a.get(), 1);
    assert_eq!(evals_b.get(), 1);
    let _: bool = source.set(25);
    assert_eq!(evals_a.get(), 1);
    assert_eq!(evals_b.get(), 1);
    assert!(memo_b.with_ref(|content_text: &String| content_text.as_str() == "val=75"));
    assert_eq!(evals_a.get(), 2);
    assert_eq!(evals_b.get(), 2);
    memo_b.dispose();
    memo_a.dispose();
    assert_eq!(ReactiveRuntime::global_graph_metrics().get_live_edges(), 0);
}

#[test]
fn cold_start_arena_preallocates_slim_32_slots() {
    ReactiveRuntime::reset();
    let metrics: ReactiveGraphMetrics = ReactiveRuntime::global_graph_metrics();
    assert_eq!(metrics.get_signals_capacity(), 32);
    assert_eq!(metrics.get_memos_capacity(), 32);
    assert_eq!(metrics.get_effects_capacity(), 32);
    assert_eq!(metrics.get_scopes_capacity(), 32);
    assert_eq!(metrics.get_live_edges(), 0);
}

#[test]
fn batched_writes_and_lazy_memo_fanout_stay_coherent_across_epoch_skip() {
    ReactiveRuntime::reset();
    let sig: Signal<u64> = Signal::new(0);
    let m1: Memo<u64> = Memo::new(move || sig.get() + 10);
    let m2: Memo<u64> = Memo::new(move || sig.get() * 2);
    let runs: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let runs_c: Rc<Cell<usize>> = runs.clone();
    let observed: Rc<Cell<u64>> = Rc::new(Cell::new(0));
    let observed_c: Rc<Cell<u64>> = observed.clone();
    let _eff: Effect = Effect::new(move || {
        runs_c.set(runs_c.get() + 1);
        observed_c.set(m1.get() + m2.get());
    });
    assert_eq!(runs.get(), 1);
    assert_eq!(observed.get(), 10);
    ReactiveRuntime::batch(|| {
        for val in 1..=32u64 {
            let _: bool = sig.set(val);
        }
    });
    assert_eq!(runs.get(), 2);
    assert_eq!(observed.get(), 106);
    assert_eq!(sig.try_get(), Some(32));
    assert_eq!(sig.get_untracked(), 32);
    let late_runs: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let late_runs_c: Rc<Cell<usize>> = late_runs.clone();
    let late_val: Rc<Cell<u64>> = Rc::new(Cell::new(0));
    let late_val_c: Rc<Cell<u64>> = late_val.clone();
    let _late_eff: Effect = Effect::new(move || {
        late_runs_c.set(late_runs_c.get() + 1);
        late_val_c.set(sig.get());
    });
    assert_eq!(late_runs.get(), 1);
    assert_eq!(late_val.get(), 32);
    let _: bool = sig.set(40);
    assert_eq!(late_runs.get(), 2);
    assert_eq!(late_val.get(), 40);
    assert_eq!(runs.get(), 3);
    assert_eq!(observed.get(), 130);
}

#[test]
fn reactive_batch_and_flush_guards_recover_cleanly_after_caught_panic() {
    ReactiveRuntime::reset();
    let sig: Signal<u32> = Signal::new(1);
    let observed: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let observed_eff: Rc<Cell<u32>> = Rc::clone(&observed);
    let should_panic: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let should_panic_eff: Rc<Cell<bool>> = Rc::clone(&should_panic);
    let _eff: Effect = Effect::new(move || {
        let current_val: u32 = sig.get();
        if should_panic_eff.get() {
            panic!("intentional effect panic for flush guard recovery");
        }
        observed_eff.set(current_val);
    });
    assert_eq!(observed.get(), 1);
    let batch_panic: Result<(), _> = catch_unwind(AssertUnwindSafe(|| {
        ReactiveRuntime::batch(|| {
            let _: bool = sig.set(2);
            panic!("intentional batch panic for batch guard recovery");
        });
    }));
    assert!(batch_panic.is_err());
    let _: bool = sig.set(3);
    assert_eq!(observed.get(), 3);
    should_panic.set(true);
    let flush_panic: Result<(), _> = catch_unwind(AssertUnwindSafe(|| {
        let _: bool = sig.set(4);
    }));
    assert!(flush_panic.is_err());
    should_panic.set(false);
    let _: bool = sig.set(5);
    assert_eq!(observed.get(), 5);
}

#[test]
fn signal_update_and_try_update_mutate_in_place_without_clone_and_respect_changed_flag() {
    struct NonCloneList {
        items: Vec<u32>,
    }
    ReactiveRuntime::reset();
    let sig: Signal<NonCloneList> = Signal::new(NonCloneList { items: vec![1, 2] });
    let effect_runs: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let effect_runs_c: Rc<Cell<usize>> = Rc::clone(&effect_runs);
    let observed_len: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let observed_len_c: Rc<Cell<usize>> = Rc::clone(&observed_len);
    let _eff: Effect = Effect::new(move || {
        effect_runs_c.set(effect_runs_c.get() + 1);
        let len: usize = sig.with_ref(|list: &NonCloneList| list.items.len());
        observed_len_c.set(len);
    });
    assert_eq!(effect_runs.get(), 1);
    assert_eq!(observed_len.get(), 2);
    let unchanged: bool = sig.update(|list: &mut NonCloneList| {
        let _: usize = list.items.len();
        false
    });
    assert!(!unchanged);
    assert_eq!(effect_runs.get(), 1);
    let changed: bool = sig.update(|list: &mut NonCloneList| {
        list.items.push(3);
        true
    });
    assert!(changed);
    assert_eq!(effect_runs.get(), 2);
    assert_eq!(observed_len.get(), 3);
    let try_unchanged: Option<bool> = sig.try_update(|_: &mut NonCloneList| false);
    assert_eq!(try_unchanged, Some(false));
    assert_eq!(effect_runs.get(), 2);
    let try_changed: Option<bool> = sig.try_update(|list: &mut NonCloneList| {
        list.items.push(4);
        true
    });
    assert_eq!(try_changed, Some(true));
    assert_eq!(effect_runs.get(), 3);
    assert_eq!(observed_len.get(), 4);
    let nested_try: Option<bool> =
        sig.with_ref(|_: &NonCloneList| sig.try_update(|_: &mut NonCloneList| true));
    assert_eq!(nested_try, None);
    sig.dispose();
    assert_eq!(sig.try_update(|_: &mut NonCloneList| true), None);
    assert!(!sig.update(|_: &mut NonCloneList| true));
}

#[test]
fn global_state_use_state_and_use_named_succeed_inside_signal_with_ref() {
    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    struct TestGlobalMarker(u32);
    ReactiveRuntime::reset();
    let _: Signal<TestGlobalMarker> = GlobalState::provide(TestGlobalMarker(42));
    let _: Signal<u32> = GlobalState::provide_named("named_with_ref_channel", 99);
    let outer: Signal<String> = Signal::new("outer".to_string());
    let (typed_val, named_val): (Option<TestGlobalMarker>, Option<u32>) =
        outer.with_ref(|_: &String| {
            let typed_sig: Option<Signal<TestGlobalMarker>> =
                GlobalState::use_state::<TestGlobalMarker>();
            let named_sig: Option<Signal<u32>> =
                GlobalState::use_named::<u32>("named_with_ref_channel");
            (
                typed_sig.and_then(|sig: Signal<TestGlobalMarker>| sig.try_get()),
                named_sig.and_then(|sig: Signal<u32>| sig.try_get()),
            )
        });
    assert_eq!(typed_val, Some(TestGlobalMarker(42)));
    assert_eq!(named_val, Some(99));
}

#[test]
fn signal_set_and_global_provide_drop_displaced_values_after_releasing_runtime_borrow() {
    #[derive(Clone, Debug, PartialEq)]
    struct DropTouchesSignal {
        tag: u32,
        drop_count: Signal<u32>,
    }
    impl Drop for DropTouchesSignal {
        fn drop(&mut self) {
            let next: u32 = self.drop_count.get_untracked().saturating_add(1);
            let _: bool = self.drop_count.set(next);
        }
    }
    ReactiveRuntime::reset();
    let drop_count: Signal<u32> = Signal::new(0);
    let sig: Signal<DropTouchesSignal> = Signal::new(DropTouchesSignal { tag: 1, drop_count });
    assert!(sig.set(DropTouchesSignal { tag: 2, drop_count }));
    assert_eq!(drop_count.get_untracked(), 1);
    assert!(sig.set_if_changed(DropTouchesSignal { tag: 3, drop_count }));
    assert_eq!(drop_count.get_untracked(), 2);
    assert!(!sig.set_if_changed(DropTouchesSignal { tag: 3, drop_count }));
    assert_eq!(drop_count.get_untracked(), 3);
    let _: Signal<DropTouchesSignal> = GlobalState::provide(DropTouchesSignal {
        tag: 10,
        drop_count,
    });
    let _: Signal<DropTouchesSignal> = GlobalState::provide(DropTouchesSignal {
        tag: 11,
        drop_count,
    });
    assert_eq!(drop_count.get_untracked(), 4);
    let _: Signal<DropTouchesSignal> = GlobalState::provide_named(
        "drop_after_borrow_channel",
        DropTouchesSignal {
            tag: 20,
            drop_count,
        },
    );
    let _: Signal<DropTouchesSignal> = GlobalState::provide_named(
        "drop_after_borrow_channel",
        DropTouchesSignal {
            tag: 21,
            drop_count,
        },
    );
    assert_eq!(drop_count.get_untracked(), 5);
}

#[test]
fn round6_async_resource_cancellation_swr_and_suspense_boundary_pure() {
    ReactiveRuntime::reset();
    let tok: ResourceCancelToken = ResourceCancelToken::fresh();
    assert!(!tok.is_cancelled());
    tok.cancel();
    assert!(tok.is_cancelled());
    let res: Resource<String> = Resource::default();
    let res_copy: Resource<String> = res;
    assert_eq!(res, res_copy);
    assert!(res.is_swr_enabled());
    assert_eq!(res.state(), ResourceState::Idle);
    assert_eq!(res.latest(), None);
    assert_eq!(res.error(), None);
    assert!(!res.is_loading());
    assert!(!res.is_revalidating());
    let boundary: SuspenseBoundary = SuspenseBoundary::default();
    boundary.track_resource(&res);
    boundary.track_resource(&res);
    let extra_pending: Signal<bool> = Signal::new(false);
    boundary.track_pending(extra_pending);
    boundary.track_pending(extra_pending);
    assert_eq!(boundary.view_state(), SuspenseViewState::Ready);
    assert!(!boundary.is_pending());
    assert!(!boundary.is_revalidating());
    let (gen1, tok1): (u64, ResourceCancelToken) = res.begin_load();
    assert_eq!(gen1, 1);
    assert_eq!(res.generation(), 1);
    assert!(!tok1.is_cancelled());
    assert!(res.is_loading());
    assert!(boundary.is_pending());
    assert_eq!(boundary.view_state(), SuspenseViewState::Pending);
    let (gen2, tok2): (u64, ResourceCancelToken) = res.begin_load();
    assert_eq!(gen2, 2);
    assert!(tok1.is_cancelled());
    assert!(!tok2.is_cancelled());
    assert!(!res.resolve(gen1, "stale-v1".to_string()));
    assert!(!res.reject(gen1, "stale-err".to_string()));
    assert!(res.resolve(gen2, "fresh-v2".to_string()));
    assert_eq!(res.state(), ResourceState::Ready("fresh-v2".to_string()));
    assert_eq!(res.latest(), Some("fresh-v2".to_string()));
    assert!(!res.is_loading());
    assert_eq!(boundary.view_state(), SuspenseViewState::Ready);
    let (gen3, _tok3): (u64, ResourceCancelToken) = res.begin_load();
    assert_eq!(
        res.state(),
        ResourceState::Revalidating("fresh-v2".to_string())
    );
    assert_eq!(res.latest(), Some("fresh-v2".to_string()));
    assert!(!res.is_loading());
    assert!(res.is_revalidating());
    assert!(boundary.is_revalidating());
    assert_eq!(boundary.view_state(), SuspenseViewState::Revalidating);
    res.cancel();
    assert!(!res.resolve(gen3, "cancelled-v3".to_string()));
    assert_eq!(res.state(), ResourceState::Ready("fresh-v2".to_string()));
    assert_eq!(boundary.view_state(), SuspenseViewState::Ready);
    res.set_swr(false);
    assert!(!res.is_swr_enabled());
    let (gen4, _): (u64, ResourceCancelToken) = res.begin_load();
    assert_eq!(res.state(), ResourceState::Loading);
    assert!(res.reject(gen4, "network timeout".to_string()));
    assert_eq!(res.error(), Some("network timeout".to_string()));
    assert_eq!(res.latest(), None);
    assert!(res.load_with(|t: &ResourceCancelToken| {
        assert!(!t.is_cancelled());
        Ok("sync-ok".to_string())
    }));
    assert_eq!(res.latest(), Some("sync-ok".to_string()));
    assert!(res.load_with(|_: &ResourceCancelToken| Err("sync-err".to_string())));
    assert_eq!(res.error(), Some("sync-err".to_string()));
    res.invalidate();
    assert_eq!(res.state(), ResourceState::Idle);
    let seeded: Resource<i32> = Resource::with_initial(7);
    assert_eq!(seeded.latest(), Some(7));
    let _: bool = extra_pending.set(true);
    assert!(boundary.is_pending());
}

#[test]
fn reactive_edge_index_high_fanout_rehash_tombstones_and_flush_sorting() {
    ReactiveRuntime::reset();
    let mut edge_map: ReactiveEdgeIndex = ReactiveEdgeIndex::default();
    assert_eq!(edge_map.get(&42), None);
    assert_eq!(edge_map.remove(&42), None);
    for idx in 0..80u64 {
        let key: u64 = (idx << 32) | (idx + 1);
        let _: Option<u32> = edge_map.insert(key, idx as u32);
    }
    for idx in 0..80u64 {
        let key: u64 = (idx << 32) | (idx + 1);
        assert_eq!(edge_map.get(&key).copied(), Some(idx as u32));
    }
    for idx in 0..60u64 {
        let key: u64 = (idx << 32) | (idx + 1);
        assert_eq!(edge_map.remove(&key), Some(idx as u32));
        assert_eq!(edge_map.get(&key), None);
    }
    for idx in 0..60u64 {
        let key: u64 = (idx << 32) | (idx + 1);
        let _: Option<u32> = edge_map.insert(key, (idx + 100) as u32);
        assert_eq!(edge_map.get(&key).copied(), Some((idx + 100) as u32));
    }
    let toggle: Signal<bool> = Signal::new(true);
    let mut signals: Vec<Signal<u32>> = Vec::with_capacity(80);
    for idx in 0..80u32 {
        signals.push(Signal::new(idx));
    }
    let observed_sum: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let observed_sum_cb: Rc<Cell<u32>> = Rc::clone(&observed_sum);
    let signals_clone: Vec<Signal<u32>> = signals.clone();
    let _fanout_effect: Effect = Effect::new(move || {
        let limit: usize = if toggle.get() { 80 } else { 4 };
        let mut total: u32 = 0;
        for sig in signals_clone[..limit].iter() {
            total = total.wrapping_add(sig.get());
        }
        observed_sum_cb.set(total);
    });
    assert_eq!(observed_sum.get(), 3160);
    let _: bool = signals[75].set(175);
    assert_eq!(observed_sum.get(), 3260);
    let _: bool = toggle.set(false);
    assert_eq!(observed_sum.get(), 6);
    let _: bool = signals[75].set(275);
    assert_eq!(observed_sum.get(), 6);
    let _: bool = toggle.set(true);
    assert_eq!(observed_sum.get(), 3360);
    assert!(!has_pending_effects_fast());
    ReactiveRuntime::flush_effects();
    let root_sig: Signal<u32> = Signal::new(1);
    let mid_memo: Memo<u32> = Memo::new(move || root_sig.get() * 2);
    let deep_memo: Memo<u32> = Memo::new(move || mid_memo.get() + 1);
    let small_order: Rc<RefCell<Vec<u32>>> = Rc::new(RefCell::new(Vec::new()));
    let mut small_effects: Vec<Effect> = Vec::new();
    for depth_tag in 0..12u32 {
        let log: Rc<RefCell<Vec<u32>>> = Rc::clone(&small_order);
        let eff: Effect = Effect::new(move || {
            let val: u32 = if depth_tag.is_multiple_of(3) {
                deep_memo.get()
            } else if depth_tag % 3 == 1 {
                mid_memo.get()
            } else {
                root_sig.get()
            };
            if val > 2 {
                log.borrow_mut().push(depth_tag % 3);
            }
        });
        small_effects.push(eff);
    }
    small_order.borrow_mut().clear();
    ReactiveRuntime::batch(|| {
        let _: bool = root_sig.set(5);
        assert!(has_pending_effects_fast());
    });
    assert!(!has_pending_effects_fast());
    assert_eq!(small_order.borrow().len(), 12);
    drop(small_effects);
    let large_sig: Signal<u32> = Signal::new(0);
    let large_memo: Memo<u32> = Memo::new(move || large_sig.get() + 10);
    let large_hits: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let mut large_effects: Vec<Effect> = Vec::with_capacity(32);
    for idx in 0..32usize {
        let hits: Rc<Cell<usize>> = Rc::clone(&large_hits);
        let eff: Effect = Effect::new(move || {
            let value: u32 = if idx.is_multiple_of(2) {
                large_memo.get()
            } else {
                large_sig.get()
            };
            if value > 0 {
                hits.set(hits.get() + 1);
            }
        });
        large_effects.push(eff);
    }
    large_hits.set(0);
    ReactiveRuntime::batch(|| {
        let _: bool = large_sig.set(7);
        assert!(has_pending_effects_fast());
    });
    assert!(!has_pending_effects_fast());
    assert_eq!(large_hits.get(), 32);
    drop(large_effects);
    ReactiveRuntime::reset();
}

#[test]
fn reactive_large_effect_batch_sort_and_edge_index_tombstone_rehash_paths() {
    let ok: bool = thread::spawn(|| {
        ReactiveRuntime::reset();
        let mut edge_map: ReactiveEdgeIndex = ReactiveEdgeIndex::default();
        assert_eq!(edge_map.insert(7, 10), None);
        assert_eq!(edge_map.insert(7, 20), Some(10));
        assert_eq!(edge_map.remove(&999), None);
        for round in 0..12_u64 {
            let k: u64 = 100 + round;
            assert_eq!(edge_map.insert(k, round as u32), None);
            assert_eq!(edge_map.remove(&k), Some(round as u32));
        }
        assert_eq!(edge_map.get(&7).copied(), Some(20));
        let sig_a: Signal<u32> = Signal::new(0);
        let sig_b: Signal<u32> = Signal::new(0);
        let memo_b: Memo<u32> = Memo::new(move || sig_b.get() + 1);
        let hits: Rc<Cell<usize>> = Rc::new(Cell::new(0));
        let mut effects: Vec<Effect> = Vec::with_capacity(30);
        for idx in 0..30_usize {
            let hits_cb: Rc<Cell<usize>> = Rc::clone(&hits);
            let eff: Effect = Effect::new(move || {
                let val: u32 = if idx.is_multiple_of(5) {
                    memo_b.get() + sig_a.get()
                } else {
                    sig_a.get()
                };
                if val > 0 {
                    hits_cb.set(hits_cb.get() + 1);
                }
            });
            effects.push(eff);
        }
        hits.set(0);
        ReactiveRuntime::batch(|| {
            let _: bool = sig_a.set(5);
            let _: bool = sig_b.set(3);
        });
        let count: usize = hits.get();
        drop(effects);
        ReactiveRuntime::reset();
        count == 30
    })
    .join()
    .expect("reactive thread join");
    assert!(ok);
}

#[test]
fn reactive_memo_effect_chain_fires_in_monotonic_topological_tier_order() {
    ReactiveRuntime::reset();
    let root_sig: Signal<i32> = Signal::new(1);
    let m1: Memo<i32> = Memo::new(move || root_sig.get() + 1);
    let m2: Memo<i32> = Memo::new(move || m1.get() + 1);
    let m3: Memo<i32> = Memo::new(move || m2.get() + 1);
    let depths_fired: Rc<RefCell<Vec<u32>>> = Rc::new(RefCell::new(Vec::new()));
    let mut effects_keep: Vec<Effect> = Vec::new();
    for idx in 0..32_u32 {
        let log_ref: Rc<RefCell<Vec<u32>>> = Rc::clone(&depths_fired);
        let tier: u32 = 3 - (idx % 4);
        let eff: Effect = Effect::new(move || {
            let _: i32 = match tier {
                0 => root_sig.get(),
                1 => m1.get(),
                2 => m2.get(),
                _ => m3.get(),
            };
            log_ref.borrow_mut().push(tier);
        });
        effects_keep.push(eff);
    }
    depths_fired.borrow_mut().clear();
    root_sig.set(2);
    let fired_tiers: Vec<u32> = depths_fired.borrow().clone();
    assert_eq!(fired_tiers.len(), 32);
    for w in fired_tiers.windows(2) {
        assert!(w[0] <= w[1]);
    }
    drop(effects_keep);
}

#[test]
fn stale_handles_never_alias_new_slots_across_runtime_reset() {
    ReactiveRuntime::reset();
    let old_sig: Signal<bool> = Signal::new(false);
    let old_memo: Memo<bool> = Memo::new(move || old_sig.get());
    let (old_scope, _): (Scope, ()) = Scope::run(|_: Scope| {
        let _: Signal<bool> = Signal::new(true);
    });
    old_scope.dispose();
    let (recycled_scope, recycled_sig): (Scope, Signal<bool>) =
        Scope::run(|_: Scope| Signal::new(false));
    let _: bool = old_memo.get();
    ReactiveRuntime::reset();
    let fresh_sig: Signal<bool> = Signal::new(true);
    let fresh_memo: Memo<bool> = Memo::new(move || fresh_sig.get());
    let (fresh_scope, _): (Scope, ()) = Scope::run(|_: Scope| {});
    assert_ne!(old_sig, fresh_sig);
    assert_ne!(recycled_sig, fresh_sig);
    assert_eq!(old_sig.try_get(), None);
    assert_eq!(recycled_sig.try_get(), None);
    assert!(!old_sig.set(false));
    assert!(!recycled_sig.set(false));
    assert!(fresh_sig.get_untracked());
    assert_ne!(old_memo, fresh_memo);
    assert!(fresh_memo.get());
    assert_ne!(old_scope.id(), fresh_scope.id());
    assert_ne!(recycled_scope.id(), fresh_scope.id());
}

#[test]
fn scope_intrusive_unlink_handles_individual_signal_memo_effect_and_child_disposal() {
    struct ScopeItems {
        signals: [Signal<u32>; 3],
        memos: [Memo<u32>; 3],
        effects: [Effect; 3],
        children: [Scope; 3],
    }
    ReactiveRuntime::reset();
    let hits: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let hits_a: Rc<Cell<u32>> = Rc::clone(&hits);
    let hits_b: Rc<Cell<u32>> = Rc::clone(&hits);
    let hits_c: Rc<Cell<u32>> = Rc::clone(&hits);
    let (parent_scope, items): (Scope, ScopeItems) = Scope::run(|_: Scope| {
        let s0: Signal<u32> = Signal::new(1);
        let s1: Signal<u32> = Signal::new(2);
        let s2: Signal<u32> = Signal::new(3);
        let m0: Memo<u32> = Memo::new(move || s0.get() * 10);
        let m1: Memo<u32> = Memo::new(move || s1.get() * 10);
        let m2: Memo<u32> = Memo::new(move || s2.get() * 10);
        let e0: Effect = Effect::new(move || {
            let _: u32 = m0.get();
            hits_a.set(hits_a.get() + 1);
        });
        let e1: Effect = Effect::new(move || {
            let _: u32 = m1.get();
            hits_b.set(hits_b.get() + 1);
        });
        let e2: Effect = Effect::new(move || {
            let _: u32 = m2.get();
            hits_c.set(hits_c.get() + 1);
        });
        let (c0, _): (Scope, ()) = Scope::run(|_: Scope| {
            let _: Signal<u32> = Signal::new(10);
        });
        let (c1, _): (Scope, ()) = Scope::run(|_: Scope| {
            let _: Signal<u32> = Signal::new(20);
        });
        let (c2, _): (Scope, ()) = Scope::run(|_: Scope| {
            let _: Signal<u32> = Signal::new(30);
        });
        ScopeItems {
            signals: [s0, s1, s2],
            memos: [m0, m1, m2],
            effects: [e0, e1, e2],
            children: [c0, c1, c2],
        }
    });
    let ScopeItems {
        signals: [s0, s1, s2],
        memos: [m0, m1, m2],
        effects: [e0, e1, e2],
        children: [c0, c1, c2],
    } = items;
    assert_eq!(hits.get(), 3);
    s1.dispose();
    s2.dispose();
    m1.dispose();
    m2.dispose();
    e1.dispose();
    e2.dispose();
    c1.dispose();
    c2.dispose();
    assert_eq!(s1.try_get(), None);
    assert_eq!(s2.try_get(), None);
    assert_eq!(s0.try_get(), Some(1));
    assert_eq!(m0.get(), 10);
    let _: bool = s0.set(5);
    assert_eq!(m0.get(), 50);
    assert_eq!(hits.get(), 4);
    e0.dispose();
    m0.dispose();
    s0.dispose();
    c0.dispose();
    parent_scope.dispose();
    assert_eq!(s0.try_get(), None);
    ReactiveRuntime::reset();
}
