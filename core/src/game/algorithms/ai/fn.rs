use super::*;

/// Clamps a 3D vector's Euclidean length to `max_len` while sanitizing non-finite inputs.
///
/// # Arguments
///
/// - `Vec3` - Input 3D vector.
/// - `f32` - Maximum allowed magnitude.
///
/// # Returns
///
/// - `Vec3` - Magnitude-clamped 3D vector.
pub(crate) fn ai_vec3_clamp_len(vec: Vec3, max_len: f32) -> Vec3 {
    if !vec.get_x().is_finite()
        || !vec.get_y().is_finite()
        || !vec.get_z().is_finite()
        || !max_len.is_finite()
        || max_len <= 0.0
    {
        return Vec3::zero();
    }
    let len_sq: f32 = vec.length_sq();
    let max_sq: f32 = max_len * max_len;
    if len_sq > max_sq && len_sq > 1e-12 {
        vec.scale(max_len / len_sq.sqrt())
    } else {
        vec
    }
}

/// Evaluates a `UtilityCurveKind` response function at normalized input `x` in `[0.0, 1.0]`.
///
/// # Arguments
///
/// - `UtilityCurveKind` - Response curve specification.
/// - `f32` - Normalized input scalar (clamped to `[0.0, 1.0]`).
///
/// # Returns
///
/// - `f32` - Evaluated utility response clamped to `[0.0, 1.0]`.
pub(crate) fn eval_utility_curve(curve: UtilityCurveKind, raw_x: f32) -> f32 {
    let x: f32 = if raw_x.is_finite() {
        raw_x.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let result: f32 = match curve {
        UtilityCurveKind::Linear { slope, intercept } => slope * x + intercept,
        UtilityCurveKind::Quadratic { exponent, invert } => {
            let safe_exp: f32 = if exponent.is_finite() && exponent > 0.0 {
                exponent
            } else {
                1.0
            };
            let curved: f32 = x.powf(safe_exp);
            if invert { 1.0 - curved } else { curved }
        }
        UtilityCurveKind::Logistic {
            steepness,
            midpoint,
        } => {
            let k: f32 = if steepness.is_finite() {
                steepness
            } else {
                1.0
            };
            let m: f32 = if midpoint.is_finite() { midpoint } else { 0.5 };
            1.0 / (1.0 + (-k * (x - m)).exp())
        }
        UtilityCurveKind::Exponential { base_power } => {
            if !base_power.is_finite() || base_power.abs() < 1e-4 {
                x
            } else {
                let denom: f32 = base_power.exp() - 1.0;
                if denom.abs() <= 1e-6 {
                    x
                } else {
                    ((base_power * x).exp() - 1.0) / denom
                }
            }
        }
    };
    if result.is_finite() {
        result.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Evaluates a behavior tree node recursively without allocating heap memory.
///
/// # Arguments
///
/// - `&[BtNodeKind]` - Immutable node arena slice.
/// - `&mut [BtNodeState]` - Mutable per-node runtime state slice.
/// - `usize` - Active node index to evaluate.
/// - `f32` - Frame delta time in seconds.
/// - `&mut Blackboard` - Shared typed blackboard.
/// - `&mut C` - Condition evaluator callback.
/// - `&mut A` - Action executor callback.
///
/// # Returns
///
/// - `BtStatus` - Resulting node status.
pub(crate) fn bt_tick_node<C, A>(
    nodes: &[BtNodeKind],
    states: &mut [BtNodeState],
    node_idx: usize,
    dt: f32,
    blackboard: &mut Blackboard,
    eval_condition: &mut C,
    run_action: &mut A,
) -> BtStatus
where
    C: FnMut(u32, &mut Blackboard) -> bool,
    A: FnMut(u32, f32, &mut Blackboard) -> BtStatus,
{
    let Some(node) = nodes.get(node_idx) else {
        return BtStatus::Failure;
    };
    match node {
        BtNodeKind::Condition(cond_id) => {
            if eval_condition(*cond_id, blackboard) {
                BtStatus::Success
            } else {
                BtStatus::Failure
            }
        }
        BtNodeKind::Action(action_id) => run_action(*action_id, dt, blackboard),
        BtNodeKind::Sequence(children) => {
            let start_slot: usize = states[node_idx].running_child;
            for (offset, &child_idx) in children.iter().enumerate().skip(start_slot) {
                let status: BtStatus = bt_tick_node(
                    nodes,
                    states,
                    child_idx,
                    dt,
                    blackboard,
                    eval_condition,
                    run_action,
                );
                match status {
                    BtStatus::Running => {
                        states[node_idx].running_child = offset;
                        return BtStatus::Running;
                    }
                    BtStatus::Failure => {
                        states[node_idx].running_child = 0;
                        return BtStatus::Failure;
                    }
                    BtStatus::Success => {}
                }
            }
            states[node_idx].running_child = 0;
            BtStatus::Success
        }
        BtNodeKind::Selector(children) => {
            let start_slot: usize = states[node_idx].running_child;
            for (offset, &child_idx) in children.iter().enumerate().skip(start_slot) {
                let status: BtStatus = bt_tick_node(
                    nodes,
                    states,
                    child_idx,
                    dt,
                    blackboard,
                    eval_condition,
                    run_action,
                );
                match status {
                    BtStatus::Running => {
                        states[node_idx].running_child = offset;
                        return BtStatus::Running;
                    }
                    BtStatus::Success => {
                        states[node_idx].running_child = 0;
                        return BtStatus::Success;
                    }
                    BtStatus::Failure => {}
                }
            }
            states[node_idx].running_child = 0;
            BtStatus::Failure
        }
        BtNodeKind::Parallel { children, policy } => {
            let total: usize = children.len();
            if total == 0 {
                return BtStatus::Success;
            }
            let mut successes: usize = 0;
            let mut failures: usize = 0;
            for &child_idx in children {
                let status: BtStatus = bt_tick_node(
                    nodes,
                    states,
                    child_idx,
                    dt,
                    blackboard,
                    eval_condition,
                    run_action,
                );
                match status {
                    BtStatus::Success => successes += 1,
                    BtStatus::Failure => failures += 1,
                    BtStatus::Running => {}
                }
            }
            match *policy {
                BtParallelPolicy::RequireAll => {
                    if failures > 0 {
                        BtStatus::Failure
                    } else if successes == total {
                        BtStatus::Success
                    } else {
                        BtStatus::Running
                    }
                }
                BtParallelPolicy::RequireOne => {
                    if successes > 0 {
                        BtStatus::Success
                    } else if failures == total {
                        BtStatus::Failure
                    } else {
                        BtStatus::Running
                    }
                }
                BtParallelPolicy::Threshold(needed) => {
                    let req: usize = needed.clamp(1, total);
                    if successes >= req {
                        BtStatus::Success
                    } else if total.saturating_sub(failures) < req {
                        BtStatus::Failure
                    } else {
                        BtStatus::Running
                    }
                }
            }
        }
        BtNodeKind::Decorator { kind, child } => match kind {
            BtDecoratorKind::Inverter => {
                match bt_tick_node(
                    nodes,
                    states,
                    *child,
                    dt,
                    blackboard,
                    eval_condition,
                    run_action,
                ) {
                    BtStatus::Success => BtStatus::Failure,
                    BtStatus::Failure => BtStatus::Success,
                    BtStatus::Running => BtStatus::Running,
                }
            }
            BtDecoratorKind::Repeater(max_repeats) => {
                let status: BtStatus = bt_tick_node(
                    nodes,
                    states,
                    *child,
                    dt,
                    blackboard,
                    eval_condition,
                    run_action,
                );
                match status {
                    BtStatus::Running => BtStatus::Running,
                    BtStatus::Failure => {
                        states[node_idx].repeat_count = 0;
                        BtStatus::Failure
                    }
                    BtStatus::Success => {
                        if *max_repeats == 0 {
                            BtStatus::Running
                        } else {
                            states[node_idx].repeat_count += 1;
                            if states[node_idx].repeat_count >= *max_repeats {
                                states[node_idx].repeat_count = 0;
                                BtStatus::Success
                            } else {
                                BtStatus::Running
                            }
                        }
                    }
                }
            }
            BtDecoratorKind::Cooldown(duration) => {
                if states[node_idx].cooldown_remaining > 0.0 {
                    return BtStatus::Failure;
                }
                let status: BtStatus = bt_tick_node(
                    nodes,
                    states,
                    *child,
                    dt,
                    blackboard,
                    eval_condition,
                    run_action,
                );
                if status != BtStatus::Running {
                    states[node_idx].cooldown_remaining = duration.max(0.0);
                }
                status
            }
            BtDecoratorKind::Guard { key, expected } => {
                if blackboard.get_bool(key) != Some(*expected) {
                    return BtStatus::Failure;
                }
                bt_tick_node(
                    nodes,
                    states,
                    *child,
                    dt,
                    blackboard,
                    eval_condition,
                    run_action,
                )
            }
        },
    }
}
