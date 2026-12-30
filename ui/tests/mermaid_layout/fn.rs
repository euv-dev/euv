use super::*;

#[test]
fn mermaid_flow_edges_respect_unicode_boundaries_and_keep_labels() {
    for (source, from, to, label) in [
        ("graph TD\né-->A", "é", "A", ""),
        ("graph TD\n启动-->结束", "启动", "结束", ""),
        ("flowchart LR\n👩‍💻-.->|校验✓|结果", "👩‍💻", "结果", "校验✓"),
        (
            "graph TD\nAé[\"中-->文\"] == 收到 ==> B🚀",
            "Aé",
            "B🚀",
            "收到",
        ),
    ] {
        let MermaidDiagram::Flowchart(chart) = parse_mermaid_diagram(source) else {
            panic!("expected a flowchart: {source}");
        };
        assert_eq!(chart.get_edges().len(), 1);
        assert_eq!(chart.get_nodes().len(), 2);
        assert_eq!(chart.get_edges()[0].get_from(), from);
        assert_eq!(chart.get_edges()[0].get_to(), to);
        assert_eq!(chart.get_edges()[0].get_label(), label);
    }
    let source: &str = "graph TD\n起点-->|到达|🚀-->e\u{301}";
    for (end, _) in source.char_indices() {
        let _: MermaidDiagram = parse_mermaid_diagram(&source[..end]);
    }
    let MermaidDiagram::Flowchart(chart) = parse_mermaid_diagram(source) else {
        panic!("expected a chained flowchart");
    };
    assert_eq!(chart.get_edges().len(), 2);
    assert_eq!(chart.get_edges()[0].get_label(), "到达");
    assert_eq!(chart.get_edges()[1].get_from(), "🚀");
    assert_eq!(chart.get_edges()[1].get_to(), "e\u{301}");
}

fn rect_overlap_strict(first: Rect, second: Rect, eps: f32) -> bool {
    first.get_x() + eps < second.right()
        && first.right() - eps > second.get_x()
        && first.get_y() + eps < second.bottom()
        && first.bottom() - eps > second.get_y()
}

fn segment_hits_shrunk_rect(seg_a: Point, seg_b: Point, rect: Rect, shrink: f32) -> bool {
    let min_x: f32 = rect.get_x() + shrink;
    let max_x: f32 = rect.right() - shrink;
    let min_y: f32 = rect.get_y() + shrink;
    let max_y: f32 = rect.bottom() - shrink;
    if min_x >= max_x || min_y >= max_y {
        return false;
    }
    let dx: f32 = seg_b.get_x() - seg_a.get_x();
    let dy: f32 = seg_b.get_y() - seg_a.get_y();
    let mut t0: f32 = 0.0;
    let mut t1: f32 = 1.0;
    let clips: [(f32, f32); 4] = [
        (-dx, seg_a.get_x() - min_x),
        (dx, max_x - seg_a.get_x()),
        (-dy, seg_a.get_y() - min_y),
        (dy, max_y - seg_a.get_y()),
    ];
    for (p_val, q_val) in clips.into_iter() {
        if p_val.abs() < 1e-6 {
            if q_val < 0.0 {
                return false;
            }
        } else {
            let ratio: f32 = q_val / p_val;
            if p_val < 0.0 {
                if ratio > t1 {
                    return false;
                }
                if ratio > t0 {
                    t0 = ratio;
                }
            } else {
                if ratio < t0 {
                    return false;
                }
                if ratio < t1 {
                    t1 = ratio;
                }
            }
        }
    }
    t0 <= t1
}

fn point_inside_shrunk_rect(pt: Point, rect: Rect, shrink: f32) -> bool {
    pt.get_x() > rect.get_x() + shrink
        && pt.get_x() < rect.right() - shrink
        && pt.get_y() > rect.get_y() + shrink
        && pt.get_y() < rect.bottom() - shrink
}

fn point_on_rect_envelope(pt: Point, rect: Rect, tol: f32) -> bool {
    pt.get_x() >= rect.get_x() - tol
        && pt.get_x() <= rect.right() + tol
        && pt.get_y() >= rect.get_y() - tol
        && pt.get_y() <= rect.bottom() + tol
}

fn render_diagram_commands(source: &str, bounds: Rect, mode: ThemeMode) -> Vec<DrawCommand> {
    let diagram: MermaidDiagram = parse_mermaid_diagram(source);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, mode);
    let mut display_list: DisplayList = DisplayList::default();
    display_list.reset(Size::new(bounds.get_width(), bounds.get_height()), 2.0);
    EuvMermaid::draw(&diagram, bounds, &mut display_list, tokens);
    display_list.get_commands().to_vec()
}

fn assert_zero_out_of_bounds(commands: &[DrawCommand], bounds: Rect, ctx: &str) {
    assert!(
        commands.len() > 1,
        "{ctx}: expected non-empty diagram primitives"
    );
    let eps: f32 = 0.75;
    for (idx, cmd) in commands.iter().enumerate().skip(1) {
        match cmd {
            DrawCommand::FillRoundedRect { rect, .. } => {
                assert!(
                    rect.get_x() >= bounds.get_x() - eps
                        && rect.get_y() >= bounds.get_y() - eps
                        && rect.right() <= bounds.right() + eps
                        && rect.bottom() <= bounds.bottom() + eps,
                    "{ctx}: FillRoundedRect #{idx} {rect:?} clipped outside {bounds:?}"
                );
            }
            DrawCommand::TextRun { rect, text, .. } => {
                assert!(
                    rect.get_width() > 0.0 && rect.get_height() > 0.0,
                    "{ctx}: TextRun #{idx} '{text}' has degenerate bounds {rect:?}"
                );
                assert!(
                    rect.get_x() >= bounds.get_x() - eps
                        && rect.get_y() >= bounds.get_y() - eps
                        && rect.right() <= bounds.right() + eps
                        && rect.bottom() <= bounds.bottom() + eps,
                    "{ctx}: TextRun #{idx} '{text}' {rect:?} clipped outside {bounds:?}"
                );
            }
            DrawCommand::Line { from, to, .. } => {
                for pt in [*from, *to].into_iter() {
                    assert!(
                        pt.get_x() >= bounds.get_x() - eps
                            && pt.get_y() >= bounds.get_y() - eps
                            && pt.get_x() <= bounds.right() + eps
                            && pt.get_y() <= bounds.bottom() + eps,
                        "{ctx}: Line #{idx} endpoint {pt:?} clipped outside {bounds:?}"
                    );
                }
            }
            DrawCommand::Circle { center, radius, .. } => {
                assert!(
                    center.get_x() - *radius >= bounds.get_x() - eps
                        && center.get_y() - *radius >= bounds.get_y() - eps
                        && center.get_x() + *radius <= bounds.right() + eps
                        && center.get_y() + *radius <= bounds.bottom() + eps,
                    "{ctx}: Circle #{idx} center={center:?} r={radius} clipped outside {bounds:?}"
                );
            }
            DrawCommand::Triangle { p0, p1, p2, .. } => {
                for pt in [*p0, *p1, *p2].into_iter() {
                    assert!(
                        pt.get_x() >= bounds.get_x() - eps
                            && pt.get_y() >= bounds.get_y() - eps
                            && pt.get_x() <= bounds.right() + eps
                            && pt.get_y() <= bounds.bottom() + eps,
                        "{ctx}: Triangle #{idx} vertex {pt:?} clipped outside {bounds:?}"
                    );
                }
            }
            _ => {}
        }
    }
}

fn assert_zero_text_overlaps(commands: &[DrawCommand], ctx: &str) {
    let mut texts: Vec<(Rect, String)> = Vec::new();
    for cmd in commands.iter() {
        if let DrawCommand::TextRun { rect, text, .. } = cmd
            && !text.trim().is_empty()
        {
            texts.push((*rect, text.clone()));
        }
    }
    assert!(
        !texts.is_empty(),
        "{ctx}: expected emitted TextRun commands"
    );
    for i in 0..texts.len() {
        for j in (i + 1)..texts.len() {
            assert!(
                !rect_overlap_strict(texts[i].0, texts[j].0, 0.5),
                "{ctx}: Text overlap between '{}' ({:?}) and '{}' ({:?})",
                texts[i].1,
                texts[i].0,
                texts[j].1,
                texts[j].0
            );
        }
    }
}

fn collect_small_arrowhead_triangles(
    commands: &[DrawCommand],
    edge_color: Color,
) -> Vec<(Point, Point, Point, Rect)> {
    let mut arrows: Vec<(Point, Point, Point, Rect)> = Vec::new();
    for cmd in commands.iter() {
        if let DrawCommand::Triangle { p0, p1, p2, color } = *cmd
            && color == edge_color
        {
            let min_x: f32 = p0.get_x().min(p1.get_x()).min(p2.get_x());
            let max_x: f32 = p0.get_x().max(p1.get_x()).max(p2.get_x());
            let min_y: f32 = p0.get_y().min(p1.get_y()).min(p2.get_y());
            let max_y: f32 = p0.get_y().max(p1.get_y()).max(p2.get_y());
            let w: f32 = max_x - min_x;
            let h: f32 = max_y - min_y;
            if w > 0.5 && h > 0.5 && w <= 22.0 && h <= 22.0 {
                arrows.push((p0, p1, p2, Rect::new(min_x, min_y, w, h)));
            }
        }
    }
    arrows
}

fn collect_card_node_rects(commands: &[DrawCommand], card_color: Color) -> Vec<Rect> {
    let mut rects: Vec<Rect> = Vec::new();
    for cmd in commands.iter().skip(1) {
        if let DrawCommand::FillRoundedRect {
            rect,
            color,
            border,
            ..
        } = *cmd
            && color == card_color
            && border.get_width() > 0.5
        {
            rects.push(rect);
        }
    }
    rects
}

fn collect_edge_pill_rects(
    commands: &[DrawCommand],
    pill_color: Color,
    border_color: Color,
) -> Vec<Rect> {
    let mut pills: Vec<Rect> = Vec::new();
    for cmd in commands.iter().skip(1) {
        if let DrawCommand::FillRoundedRect {
            rect,
            color,
            border,
            ..
        } = *cmd
            && color == pill_color
            && border.get_color() == border_color
            && (border.get_width() - 1.0).abs() < 0.5
        {
            pills.push(rect);
        }
    }
    pills
}

fn assert_graph_geometric_invariants(
    commands: &[DrawCommand],
    mode: ThemeMode,
    ctx: &str,
    expect_arrows: bool,
) {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, mode);
    let palette: ThemePalette = tokens.get_palette();
    let eva: CodeThemePalette = CodeThemePalette::resolve(mode);
    let node_rects: Vec<Rect> = collect_card_node_rects(commands, palette.get_card());
    let edge_pills: Vec<Rect> =
        collect_edge_pill_rects(commands, eva.get_header_bg(), eva.get_border());
    for (p_idx, &pill) in edge_pills.iter().enumerate() {
        for (n_idx, &nr) in node_rects.iter().enumerate() {
            assert!(
                !rect_overlap_strict(pill, nr, 0.25),
                "{ctx}: edge label pill #{p_idx} ({pill:?}) overlaps node box #{n_idx} ({nr:?})"
            );
        }
        for (q_idx, &other_pill) in edge_pills.iter().enumerate().skip(p_idx + 1) {
            assert!(
                !rect_overlap_strict(pill, other_pill, 0.25),
                "{ctx}: edge label pill #{p_idx} ({pill:?}) overlaps pill #{q_idx} ({other_pill:?})"
            );
        }
    }
    let arrows: Vec<(Point, Point, Point, Rect)> =
        collect_small_arrowhead_triangles(commands, eva.get_function());
    if expect_arrows {
        assert!(!arrows.is_empty(), "{ctx}: expected directed arrowheads");
    }
    for i in 0..arrows.len() {
        for j in (i + 1)..arrows.len() {
            assert!(
                !rect_overlap_strict(arrows[i].3, arrows[j].3, 0.25),
                "{ctx}: arrowhead #{i} ({:?}) overlaps arrowhead #{j} ({:?})",
                arrows[i].3,
                arrows[j].3
            );
        }
        for (n_idx, &nr) in node_rects.iter().enumerate() {
            for pt in [arrows[i].0, arrows[i].1, arrows[i].2].into_iter() {
                assert!(
                    !point_inside_shrunk_rect(pt, nr, -0.25),
                    "{ctx}: arrowhead #{i} vertex {pt:?} intrudes into node box #{n_idx} ({nr:?})"
                );
            }
        }
    }
    for (cmd_idx, cmd) in commands.iter().enumerate().skip(1) {
        if let DrawCommand::Line {
            from, to, color, ..
        } = *cmd
            && color == eva.get_function()
        {
            for (n_idx, &nr) in node_rects.iter().enumerate() {
                if point_on_rect_envelope(from, nr, 1.5) && point_on_rect_envelope(to, nr, 1.5) {
                    continue;
                }
                assert!(
                    !segment_hits_shrunk_rect(from, to, nr, 2.0),
                    "{ctx}: edge line #{cmd_idx} ({from:?} -> {to:?}) cuts through node #{n_idx} ({nr:?})"
                );
            }
        }
    }
}

fn standard_viewports(diagram: &MermaidDiagram) -> [(Rect, &'static str); 4] {
    let nat: Size = EuvMermaid::measure(diagram);
    [
        (
            Rect::new(0.0, 0.0, nat.get_width(), nat.get_height()),
            "Intrinsic",
        ),
        (Rect::new(0.0, 0.0, 960.0, 620.0), "Desktop-960"),
        (Rect::new(0.0, 0.0, 600.0, 480.0), "Tablet-600"),
        (Rect::new(0.0, 0.0, 340.0, 360.0), "Mobile-340"),
    ]
}

#[test]
fn flowchart_td_dense_subgraphs_bidir_skip_back_self_loop_all_shapes_zero_overlap() {
    let source: &str = "flowchart TD\n    subgraph Ingress Layer\n        A[API Gateway Cluster] --> B{Validate Auth Token}\n        B -->|Valid| C[(Primary User DB)]\n        B -->|Retry| A\n    end\n    subgraph Compute Pipeline\n        C --> D[[Transform Service]]\n        D --> D\n        D -->|Async| E{{Event Fanout Hub}}\n        D -->|Reject| F((Dead Letter Queue))\n        E --> G([Notify Client])\n        E --> H[/Export Parquet/]\n        E --> I[\\Audit Archive\\]\n        H --> J(((Final Sink)))\n        I --> J\n        F --> J\n        G --> J\n    end\n    A -->|Fast Bypass| G\n    J -->|Feedback Loop| B\n";
    let diag: MermaidDiagram = parse_mermaid_diagram(source);
    let viewports: [(Rect, &str); 4] = standard_viewports(&diag);
    for (bounds, vp_name) in viewports.into_iter() {
        for mode in [ThemeMode::Light, ThemeMode::Dark].into_iter() {
            let ctx: String = format!("flowchart_td/{vp_name}/{mode:?}");
            let cmds: Vec<DrawCommand> = render_diagram_commands(source, bounds, mode);
            assert_zero_out_of_bounds(&cmds, bounds, &ctx);
            assert_zero_text_overlaps(&cmds, &ctx);
            assert_graph_geometric_invariants(&cmds, mode, &ctx, true);
        }
    }
}

#[test]
fn flowchart_shape_inscribed_geometry_never_slices_diamond_circle_cylinder_or_subroutine_text() {
    let source: &str = "flowchart LR\n    D{Long Decision Condition Label} --> C((Circular Metric Node))\n    C --> DC(((Double Ring Target)))\n    DC --> DB[(Persistent Sharded Storage)]\n    DB --> SUB[[Subroutine Worker Pool]]\n";
    let diag: MermaidDiagram = parse_mermaid_diagram(source);
    let nat: Size = EuvMermaid::measure(&diag);
    let bounds: Rect = Rect::new(0.0, 0.0, nat.get_width(), nat.get_height());
    let mode: ThemeMode = ThemeMode::Light;
    let cmds: Vec<DrawCommand> = render_diagram_commands(source, bounds, mode);
    assert_zero_out_of_bounds(&cmds, bounds, "shape_inscribed");
    assert_zero_text_overlaps(&cmds, "shape_inscribed");
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, mode);
    let eva: CodeThemePalette = CodeThemePalette::resolve(mode);
    let mut diamond_pts: Vec<Point> = Vec::new();
    for cmd in cmds.iter() {
        if let DrawCommand::Line {
            from, to, color, ..
        } = *cmd
            && color == eva.get_control()
        {
            diamond_pts.push(from);
            diamond_pts.push(to);
        }
    }
    assert!(!diamond_pts.is_empty());
    let d_min_x: f32 = diamond_pts
        .iter()
        .map(|p: &Point| p.get_x())
        .fold(f32::INFINITY, f32::min);
    let d_max_x: f32 = diamond_pts
        .iter()
        .map(|p: &Point| p.get_x())
        .fold(f32::NEG_INFINITY, f32::max);
    let d_min_y: f32 = diamond_pts
        .iter()
        .map(|p: &Point| p.get_y())
        .fold(f32::INFINITY, f32::min);
    let d_max_y: f32 = diamond_pts
        .iter()
        .map(|p: &Point| p.get_y())
        .fold(f32::NEG_INFINITY, f32::max);
    let d_cx: f32 = (d_min_x + d_max_x) * 0.5;
    let d_cy: f32 = (d_min_y + d_max_y) * 0.5;
    let d_hw: f32 = (d_max_x - d_min_x) * 0.5;
    let d_hh: f32 = (d_max_y - d_min_y) * 0.5;
    let mut checked_diamond_text: bool = false;
    for cmd in cmds.iter() {
        if let DrawCommand::TextRun { rect, text, .. } = cmd
            && (text.contains("Decision") || text.contains("Condition") || text.contains("Label"))
        {
            checked_diamond_text = true;
            for corner in [
                Point::new(rect.get_x(), rect.get_y()),
                Point::new(rect.right(), rect.get_y()),
                Point::new(rect.get_x(), rect.bottom()),
                Point::new(rect.right(), rect.bottom()),
            ]
            .into_iter()
            {
                let norm: f32 =
                    (corner.get_x() - d_cx).abs() / d_hw + (corner.get_y() - d_cy).abs() / d_hh;
                assert!(
                    norm < 0.96,
                    "Diamond corner {corner:?} for '{text}' approaches/slices diagonal edge: norm={norm}"
                );
            }
        }
    }
    assert!(checked_diamond_text);
    let mut circle_bounds: Vec<(Point, f32)> = Vec::new();
    for cmd in cmds.iter() {
        if let DrawCommand::Circle {
            center,
            radius,
            color,
        } = *cmd
            && color == eva.get_operator()
            && radius > 20.0
        {
            circle_bounds.push((center, radius));
        }
    }
    assert!(!circle_bounds.is_empty());
    for cmd in cmds.iter() {
        if let DrawCommand::TextRun { rect, text, .. } = cmd
            && (text.contains("Circular") || text.contains("Metric"))
        {
            let enclosing: Option<(Point, f32)> =
                circle_bounds
                    .iter()
                    .copied()
                    .min_by(|lhs: &(Point, f32), rhs: &(Point, f32)| {
                        let da: f32 =
                            (rect.get_x() - lhs.0.get_x()).hypot(rect.get_y() - lhs.0.get_y());
                        let db: f32 =
                            (rect.get_x() - rhs.0.get_x()).hypot(rect.get_y() - rhs.0.get_y());
                        da.partial_cmp(&db).unwrap_or(Ordering::Equal)
                    });
            let (cc, cr): (Point, f32) = enclosing.expect("circle shape");
            for corner in [
                Point::new(rect.get_x(), rect.get_y()),
                Point::new(rect.right(), rect.get_y()),
                Point::new(rect.get_x(), rect.bottom()),
                Point::new(rect.right(), rect.bottom()),
            ]
            .into_iter()
            {
                let dist: f32 = (corner.get_x() - cc.get_x()).hypot(corner.get_y() - cc.get_y());
                assert!(
                    dist < cr - 1.5,
                    "Circle text corner {corner:?} overflows circle r={cr} (dist={dist})"
                );
            }
        }
    }
    let mut sub_stripes_x: Vec<f32> = Vec::new();
    for cmd in cmds.iter() {
        if let DrawCommand::Line {
            from, to, color, ..
        } = *cmd
            && color == eva.get_link()
            && (from.get_x() - to.get_x()).abs() < 0.5
            && (to.get_y() - from.get_y()).abs() > 25.0
        {
            sub_stripes_x.push(from.get_x());
        }
    }
    assert_eq!(sub_stripes_x.len(), 2);
    let left_stripe: f32 = sub_stripes_x[0].min(sub_stripes_x[1]);
    let right_stripe: f32 = sub_stripes_x[0].max(sub_stripes_x[1]);
    for cmd in cmds.iter() {
        if let DrawCommand::TextRun { rect, text, .. } = cmd
            && (text.contains("Subroutine") || text.contains("Worker"))
        {
            assert!(
                rect.get_x() >= left_stripe + 1.0 && rect.right() <= right_stripe - 1.0,
                "Subroutine text '{text}' ({rect:?}) overlaps stripes [{left_stripe}, {right_stripe}]"
            );
        }
    }
    let _: ThemeTokens = tokens;
}

#[test]
fn flowchart_lr_cjk_and_hub_multi_ports_zero_overlap() {
    let source: &str = "flowchart LR\n    A[用户输入网关] --> H[核心调度中枢]\n    B[移动端接入层] --> H\n    C[桌面端控制面] --> H\n    D[边缘计算节点] --> H\n    H -->|路由分发一| E[图形渲染管线]\n    H -->|路由分发二| F[状态同步引擎]\n    E <--> F\n";
    let diag: MermaidDiagram = parse_mermaid_diagram(source);
    let viewports: [(Rect, &str); 4] = standard_viewports(&diag);
    for (bounds, vp_name) in viewports.into_iter() {
        let ctx: String = format!("flowchart_lr_cjk/{vp_name}");
        let cmds: Vec<DrawCommand> = render_diagram_commands(source, bounds, ThemeMode::Dark);
        assert_zero_out_of_bounds(&cmds, bounds, &ctx);
        assert_zero_text_overlaps(&cmds, &ctx);
        assert_graph_geometric_invariants(&cmds, ThemeMode::Dark, &ctx, true);
    }
}

#[test]
fn state_diagram_bidir_cycles_self_loop_and_terminals_zero_overlap() {
    let source: &str = "stateDiagram-v2\n    [*] --> Idle\n    Idle --> Connecting: Start Handshake\n    Connecting --> Active: Auth Succeeded\n    Connecting --> Idle: Timeout Retry\n    Active --> Active: Heartbeat Tick\n    Active --> Frozen: Route Background\n    Frozen --> Active: Resume State\n    Active --> [*]: Graceful Shutdown\n";
    let diag: MermaidDiagram = parse_mermaid_diagram(source);
    let viewports: [(Rect, &str); 4] = standard_viewports(&diag);
    for (bounds, vp_name) in viewports.into_iter() {
        let ctx: String = format!("state/{vp_name}");
        let cmds: Vec<DrawCommand> = render_diagram_commands(source, bounds, ThemeMode::Light);
        assert_zero_out_of_bounds(&cmds, bounds, &ctx);
        assert_zero_text_overlaps(&cmds, &ctx);
        assert_graph_geometric_invariants(&cmds, ThemeMode::Light, &ctx, true);
    }
}

#[test]
fn sequence_diagram_nested_blocks_notes_self_calls_activations_zero_overlap() {
    let source: &str = "sequenceDiagram\n    autonumber\n    actor ClientUser as End User Device\n    participant Gateway as Edge API Gateway\n    participant AuthSvc as Identity Service\n    participant Ledger as Transaction DB\n    Note left of ClientUser: Signed TLS 1.3 session\n    ClientUser->>+Gateway: Submit Authenticated Checkout Request\n    Gateway->>Gateway: Validate Rate Limit & Signature\n    Note right of Ledger: Serializable isolation\n    loop Retry Backoff Policy\n        Gateway->>+AuthSvc: Verify OAuth2 Bearer Token\n        alt Token Active\n            AuthSvc-->>-Gateway: Claims Approved\n            Gateway->>+Ledger: Commit Atomic Ledger Write\n            Ledger-->>-Gateway: Receipt Committed\n        else Token Expired\n            AuthSvc-->>Gateway: Refresh Challenge Required\n        end\n    end\n    Note over Gateway,AuthSvc: Zero-overlap audit trace\n    Gateway-->>-ClientUser: Return Confirmation Payload\n";
    let diag: MermaidDiagram = parse_mermaid_diagram(source);
    let viewports: [(Rect, &str); 4] = standard_viewports(&diag);
    for (bounds, vp_name) in viewports.into_iter() {
        for mode in [ThemeMode::Light, ThemeMode::Dark].into_iter() {
            let ctx: String = format!("sequence/{vp_name}/{mode:?}");
            let cmds: Vec<DrawCommand> = render_diagram_commands(source, bounds, mode);
            assert_zero_out_of_bounds(&cmds, bounds, &ctx);
            assert_zero_text_overlaps(&cmds, &ctx);
        }
    }
}

#[test]
fn class_diagram_compartments_uml_markers_and_multi_relations_zero_overlap() {
    let source: &str = "classDiagram\n    class RenderBackend {\n        <<interface>>\n        +device_name: String\n        +present_frame(frame_id)\n        +resize_surface(width, height)\n    }\n    class MetalBackend {\n        -command_queue: Queue\n        -pipeline_archive: Archive\n        +submit_uber_pass()\n    }\n    class WebGpuBackend {\n        -adapter_limits: Limits\n        +upload_glyph_strip()\n    }\n    class GlyphAtlas {\n        -pages: Vec\n        +rasterize_sdf(codepoint)\n    }\n    class DisplayList {\n        -commands: Vec\n        +push_command(cmd)\n    }\n    RenderBackend <|.. MetalBackend : implements\n    RenderBackend <|.. WebGpuBackend : implements\n    MetalBackend *-- GlyphAtlas : owns\n    WebGpuBackend o-- GlyphAtlas : shares\n    MetalBackend --> DisplayList : consumes\n    WebGpuBackend ..> DisplayList : reads\n";
    let diag: MermaidDiagram = parse_mermaid_diagram(source);
    let viewports: [(Rect, &str); 4] = standard_viewports(&diag);
    for (bounds, vp_name) in viewports.into_iter() {
        let ctx: String = format!("class/{vp_name}");
        let cmds: Vec<DrawCommand> = render_diagram_commands(source, bounds, ThemeMode::Light);
        assert_zero_out_of_bounds(&cmds, bounds, &ctx);
        assert_zero_text_overlaps(&cmds, &ctx);
        assert_graph_geometric_invariants(&cmds, ThemeMode::Light, &ctx, true);
    }
}

#[test]
fn er_diagram_attributes_crows_foot_and_non_identifying_relations_zero_overlap() {
    let source: &str = "erDiagram\n    ORGANIZATION ||--o{ WORKSPACE : owns\n    WORKSPACE ||--o{ PROJECT : contains\n    PROJECT ||--o{ DEPLOYMENT : schedules\n    ORGANIZATION }|..|{ AUDIT_LOG : records\n    DEPLOYMENT }|..|{ AUDIT_LOG : emits\n    ORGANIZATION {\n        uuid org_id PK\n        string legal_name\n    }\n    WORKSPACE {\n        uuid workspace_id PK\n        uuid org_id FK\n        string region_code\n    }\n    PROJECT {\n        uuid project_id PK\n        uuid workspace_id FK\n        string repository_url\n    }\n    DEPLOYMENT {\n        uuid deploy_id PK\n        uuid project_id FK\n        string release_tag\n    }\n    AUDIT_LOG {\n        bigint event_id PK\n        string actor_email\n    }\n";
    let diag: MermaidDiagram = parse_mermaid_diagram(source);
    let viewports: [(Rect, &str); 4] = standard_viewports(&diag);
    for (bounds, vp_name) in viewports.into_iter() {
        let ctx: String = format!("er/{vp_name}");
        let cmds: Vec<DrawCommand> = render_diagram_commands(source, bounds, ThemeMode::Dark);
        assert_zero_out_of_bounds(&cmds, bounds, &ctx);
        assert_zero_text_overlaps(&cmds, &ctx);
        assert_graph_geometric_invariants(&cmds, ThemeMode::Dark, &ctx, false);
    }
}

#[test]
fn pie_chart_eight_dense_slices_relaxed_callouts_and_cjk_zero_overlap() {
    let source: &str = "pie title 240Hz Native Rendering Budget Breakdown\n    \"GPU Uber Shader Rasterization\" : 36\n    \"Layout Cache Traversal\" : 14\n    \"Text Shaping & Atlas\" : 12\n    \"DisplayList Build\" : 9\n    \"中文渲染指标\" : 8\n    \"Input Dispatch\" : 6\n    \"Audio Mixer\" : 5\n    \"Idle Headroom\" : 10\n";
    let diag: MermaidDiagram = parse_mermaid_diagram(source);
    let viewports: [(Rect, &str); 4] = standard_viewports(&diag);
    for (bounds, vp_name) in viewports.into_iter() {
        for mode in [ThemeMode::Light, ThemeMode::Dark].into_iter() {
            let ctx: String = format!("pie/{vp_name}/{mode:?}");
            let cmds: Vec<DrawCommand> = render_diagram_commands(source, bounds, mode);
            assert_zero_out_of_bounds(&cmds, bounds, &ctx);
            assert_zero_text_overlaps(&cmds, &ctx);
        }
    }
}

#[test]
fn gantt_chart_long_labels_decimated_ticks_bars_and_milestone_zero_overlap() {
    let source: &str = "gantt\n    title Cross-Platform Release Engineering Schedule\n    section Core Architecture\n    Retained Scene Graph Zero-Alloc Pass :done, 2026-01-01, 20d\n    Parallel Layout Solver SIMD Tuning :active, 2026-01-21, 14d\n    section Rich Visual Components\n    Zero-Overlap Mermaid Layout Engine :crit, 2026-02-04, 10d\n    Short Smoke Task :2026-02-14, 2d\n    section Release\n    Production GA Verification Signoff :milestone, 2026-02-17, 1d\n";
    let diag: MermaidDiagram = parse_mermaid_diagram(source);
    let viewports: [(Rect, &str); 4] = standard_viewports(&diag);
    for (bounds, vp_name) in viewports.into_iter() {
        let ctx: String = format!("gantt/{vp_name}");
        let cmds: Vec<DrawCommand> = render_diagram_commands(source, bounds, ThemeMode::Light);
        assert_zero_out_of_bounds(&cmds, bounds, &ctx);
        assert_zero_text_overlaps(&cmds, &ctx);
    }
}

#[test]
fn timeline_sections_wrapped_cards_and_clear_spine_zero_overlap() {
    let source: &str = "timeline\n    title Euv Engine Milestone Roadmap\n    section Core Runtime\n    2026 Q1 Foundation : 24B SBO Reactive Arena : SplitLayoutCache Engine\n    2026 Q2 Graphics : 64B GPU Uber-Shader : Dual-Kawase Backdrop Blur\n    section Developer Studio\n    2026 Q3 Rich UI : Eva Bold Syntax CodeBlock : 11 Zero-Overlap Mermaid Families\n    2026 Q4 Ecosystem : Blender Live-Link PBR : Pure-Rust Cross-Platform CLI\n";
    let diag: MermaidDiagram = parse_mermaid_diagram(source);
    let viewports: [(Rect, &str); 4] = standard_viewports(&diag);
    for (bounds, vp_name) in viewports.into_iter() {
        let ctx: String = format!("timeline/{vp_name}");
        let cmds: Vec<DrawCommand> = render_diagram_commands(source, bounds, ThemeMode::Dark);
        assert_zero_out_of_bounds(&cmds, bounds, &ctx);
        assert_zero_text_overlaps(&cmds, &ctx);
    }
}

#[test]
fn mindmap_four_levels_varied_shapes_and_long_captions_zero_overlap() {
    let source: &str = "mindmap\n  root((Euv Native Platform))\n    Core Engine\n      Reactive Signals Arena\n      Split Layout Cache\n        SIMD Micro-Kernels\n        Dirty Span Coalescer\n    UI Components\n      {{Zero-Overlap Mermaid}}\n      Adaptive ECharts Suite\n      GFM Markdown Renderer\n    Platforms\n      Apple Metal & iOS\n      Android Vulkan NDK\n      WebGPU WASM Runtime\n";
    let diag: MermaidDiagram = parse_mermaid_diagram(source);
    let viewports: [(Rect, &str); 4] = standard_viewports(&diag);
    for (bounds, vp_name) in viewports.into_iter() {
        let ctx: String = format!("mindmap/{vp_name}");
        let cmds: Vec<DrawCommand> = render_diagram_commands(source, bounds, ThemeMode::Light);
        assert_zero_out_of_bounds(&cmds, bounds, &ctx);
        assert_zero_text_overlaps(&cmds, &ctx);
    }
}

#[test]
fn xychart_crowded_ticks_grouped_bars_line_and_y_label_zero_overlap() {
    let source: &str = "xychart-beta\n    title Frame P99 Latency Across All Interaction Workloads\n    x-axis [ScrollHeavy, IdleSleep, PointerDrag, VirtualList, PartialDamage, ThemeSwitch, RouteSlide, ResizeLive]\n    y-axis \"Latency (microseconds)\" 0 --> 180\n    bar [127, 18, 65, 74, 42, 58, 91, 112]\n    bar [98, 12, 51, 60, 31, 44, 72, 88]\n    line [84, 9, 44, 52, 24, 36, 61, 76]\n";
    let diag: MermaidDiagram = parse_mermaid_diagram(source);
    let viewports: [(Rect, &str); 4] = standard_viewports(&diag);
    for (bounds, vp_name) in viewports.into_iter() {
        let ctx: String = format!("xychart/{vp_name}");
        let cmds: Vec<DrawCommand> = render_diagram_commands(source, bounds, ThemeMode::Dark);
        assert_zero_out_of_bounds(&cmds, bounds, &ctx);
        assert_zero_text_overlaps(&cmds, &ctx);
    }
}

#[test]
fn gitgraph_long_branches_adjacent_tags_merges_and_highlights_zero_overlap() {
    let source: &str = "gitGraph\n    commit id: \"initial-scaffold\" tag: \"v0.54.0\"\n    branch feat/mermaid-zero-overlap\n    checkout feat/mermaid-zero-overlap\n    commit id: \"geometry-engine\" tag: \"rc-1\"\n    commit id: \"routing-ports\" tag: \"rc-2\" type: HIGHLIGHT\n    branch hotfix/mobile-scroll\n    checkout hotfix/mobile-scroll\n    commit id: \"fix-touch\" tag: \"hf-1\" type: REVERSE\n    checkout feat/mermaid-zero-overlap\n    merge hotfix/mobile-scroll\n    checkout main\n    merge feat/mermaid-zero-overlap\n    commit id: \"release-v0.55.0\" tag: \"v0.55.0\"\n";
    let diag: MermaidDiagram = parse_mermaid_diagram(source);
    let viewports: [(Rect, &str); 4] = standard_viewports(&diag);
    for (bounds, vp_name) in viewports.into_iter() {
        let ctx: String = format!("gitgraph/{vp_name}");
        let cmds: Vec<DrawCommand> = render_diagram_commands(source, bounds, ThemeMode::Light);
        assert_zero_out_of_bounds(&cmds, bounds, &ctx);
        assert_zero_text_overlaps(&cmds, &ctx);
    }
}

#[test]
fn euv_mermaid_mounted_canvas_dimensions_match_intrinsic_bounds_with_zero_clipping() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let src: &str = "flowchart LR\n    A[Client Request] --> B{Verify Signature}\n    B -->|Pass| C[(Ledger DB)]\n    B -->|Fail| D((Audit Sink))\n    C --> E([Done])\n    D --> E\n";
    let parsed: MermaidDiagram = parse_mermaid_diagram(src);
    let intrinsic: Size = EuvMermaid::measure(&parsed);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(340, 560).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(move || {
        let root_style: Style = style! {
            Width::Size(Length::Percent(100.0))
        };
        view! {
            column {
                style: root_style
                EuvMermaid {
                    source: src.to_string()
                    tokens: tokens
                }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let (cb_opt, canvas_rect): (Option<CanvasDrawCallback>, Rect) = app.get_scene().with_read(
        |tree: &SceneTree| {
            for node in tree.get_nodes().iter() {
                if !node.get_alive() {
                    continue;
                }
                if matches!(node.get_kind(), NodeKind::Canvas(_))
                    && node.get_layout_box().get_bounds().get_width() >= 100.0
                {
                    return (node.canvas_callback(), node.get_layout_box().get_bounds());
                }
            }
            (None, Rect::default())
        },
        (None, Rect::default()),
    );
    assert!((canvas_rect.get_width() - intrinsic.get_width()).abs() < 1.0);
    assert!((canvas_rect.get_height() - intrinsic.get_height()).abs() < 1.0);
    let cb: CanvasDrawCallback = cb_opt.expect("mounted mermaid canvas callback");
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(
        Size::new(canvas_rect.get_width(), canvas_rect.get_height()),
        2.0,
    );
    (cb.borrow_mut())(canvas_rect, &mut dl);
    assert_zero_out_of_bounds(dl.get_commands(), canvas_rect, "mounted_mobile");
    assert_zero_text_overlaps(dl.get_commands(), "mounted_mobile");
    assert_graph_geometric_invariants(dl.get_commands(), ThemeMode::Dark, "mounted_mobile", true);
}

fn tri_orient(first: Point, second: Point, third: Point) -> f32 {
    (second.get_x() - first.get_x()) * (third.get_y() - first.get_y())
        - (second.get_y() - first.get_y()) * (third.get_x() - first.get_x())
}

fn segments_strictly_cross(a0: Point, a1: Point, b0: Point, b1: Point) -> bool {
    let o1: f32 = tri_orient(a0, a1, b0);
    let o2: f32 = tri_orient(a0, a1, b1);
    let o3: f32 = tri_orient(b0, b1, a0);
    let o4: f32 = tri_orient(b0, b1, a1);
    let eps: f32 = 1.0;
    ((o1 > eps && o2 < -eps) || (o1 < -eps && o2 > eps))
        && ((o3 > eps && o4 < -eps) || (o3 < -eps && o4 > eps))
}

#[test]
fn flowchart_parallel_multi_edges_and_nested_subgraphs_zero_overlap() {
    let source: &str = "flowchart TD\n    subgraph Outer Runtime Cluster\n        subgraph Inner Reactive Arena\n            A[Signal Hub] -->|Dispatch One| B[Scheduler Core]\n            A -->|Dispatch Two| B\n            A -->|Dispatch Three| B\n            B -->|Ack Reply| A\n        end\n        C[Worker Pool] --> A\n    end\n    D[External Trigger] --> C\n    B --> E[Frame Present]\n";
    let diag: MermaidDiagram = parse_mermaid_diagram(source);
    let viewports: [(Rect, &str); 4] = standard_viewports(&diag);
    for (bounds, vp_name) in viewports.into_iter() {
        let ctx: String = format!("nested_parallel/{vp_name}");
        let cmds: Vec<DrawCommand> = render_diagram_commands(source, bounds, ThemeMode::Light);
        assert_zero_out_of_bounds(&cmds, bounds, &ctx);
        assert_zero_text_overlaps(&cmds, &ctx);
        assert_graph_geometric_invariants(&cmds, ThemeMode::Light, &ctx, true);
    }
}

#[test]
fn pie_chart_leader_lines_never_cross_and_callouts_clear_pie_circle() {
    let source: &str = "pie title Dense Twelve-Slice Distribution\n    \"Alpha\" : 22\n    \"Beta\" : 18\n    \"Gamma\" : 12\n    \"Delta\" : 10\n    \"Epsilon\" : 8\n    \"Zeta\" : 7\n    \"Eta\" : 6\n    \"Theta\" : 5\n    \"Iota\" : 4\n    \"Kappa\" : 3\n    \"Lambda\" : 3\n    \"Mu\" : 2\n";
    let diag: MermaidDiagram = parse_mermaid_diagram(source);
    let nat: Size = EuvMermaid::measure(&diag);
    let bounds: Rect = Rect::new(0.0, 0.0, nat.get_width(), nat.get_height());
    let cmds: Vec<DrawCommand> = render_diagram_commands(source, bounds, ThemeMode::Light);
    assert_zero_out_of_bounds(&cmds, bounds, "pie_twelve");
    assert_zero_text_overlaps(&cmds, "pie_twelve");
    let mut leaders: Vec<(Point, Point, Color)> = Vec::new();
    let mut pie_center: Point = Point::default();
    let mut pie_radius: f32 = 0.0;
    for cmd in cmds.iter() {
        match *cmd {
            DrawCommand::Triangle { p0, p1, .. } => {
                pie_center = p0;
                pie_radius =
                    pie_radius.max((p1.get_x() - p0.get_x()).hypot(p1.get_y() - p0.get_y()));
            }
            DrawCommand::Line {
                from, to, color, ..
            } => {
                leaders.push((from, to, color));
            }
            _ => {}
        }
    }
    assert!(pie_radius > 40.0);
    assert!(!leaders.is_empty());
    for i in 0..leaders.len() {
        for j in (i + 1)..leaders.len() {
            if leaders[i].2 == leaders[j].2 {
                continue;
            }
            assert!(
                !segments_strictly_cross(leaders[i].0, leaders[i].1, leaders[j].0, leaders[j].1),
                "Pie leader line #{i} crosses leader line #{j}: {:?}->{:?} vs {:?}->{:?}",
                leaders[i].0,
                leaders[i].1,
                leaders[j].0,
                leaders[j].1
            );
        }
    }
    for cmd in cmds.iter() {
        if let DrawCommand::TextRun { rect, text, .. } = cmd
            && text.contains('%')
        {
            for corner in [
                Point::new(rect.get_x(), rect.get_y()),
                Point::new(rect.right(), rect.get_y()),
                Point::new(rect.get_x(), rect.bottom()),
                Point::new(rect.right(), rect.bottom()),
            ]
            .into_iter()
            {
                let dist: f32 = (corner.get_x() - pie_center.get_x())
                    .hypot(corner.get_y() - pie_center.get_y());
                assert!(
                    dist > pie_radius + 4.0,
                    "Pie callout '{text}' corner {corner:?} intrudes into pie r={pie_radius} (dist={dist})"
                );
            }
        }
    }
}

#[test]
fn sequence_arrowheads_never_overlap_text_or_each_other() {
    let source: &str = "sequenceDiagram\n    participant A as Client\n    participant B as Server\n    participant C as Database\n    A->>+B: Request Payload\n    B->>+C: Query Rows\n    C-->>-B: Row Cursor\n    B->>B: Format JSON\n    B-->>-A: HTTP 200 Response\n";
    let diag: MermaidDiagram = parse_mermaid_diagram(source);
    let viewports: [(Rect, &str); 4] = standard_viewports(&diag);
    let eva: CodeThemePalette = CodeThemePalette::resolve(ThemeMode::Light);
    for (bounds, vp_name) in viewports.into_iter() {
        let ctx: String = format!("seq_arrows/{vp_name}");
        let cmds: Vec<DrawCommand> = render_diagram_commands(source, bounds, ThemeMode::Light);
        assert_zero_out_of_bounds(&cmds, bounds, &ctx);
        assert_zero_text_overlaps(&cmds, &ctx);
        let mut arrows: Vec<Rect> = Vec::new();
        for (_, _, _, ar) in collect_small_arrowhead_triangles(&cmds, eva.get_function())
            .into_iter()
            .chain(collect_small_arrowhead_triangles(&cmds, eva.get_operator()))
        {
            arrows.push(ar);
        }
        assert!(!arrows.is_empty());
        for i in 0..arrows.len() {
            for j in (i + 1)..arrows.len() {
                assert!(
                    !rect_overlap_strict(arrows[i], arrows[j], 0.25),
                    "{ctx}: sequence arrowheads #{i} and #{j} overlap"
                );
            }
            for cmd in cmds.iter() {
                if let DrawCommand::TextRun { rect, text, .. } = cmd {
                    assert!(
                        !rect_overlap_strict(arrows[i], *rect, 0.25),
                        "{ctx}: sequence arrowhead #{i} ({:?}) overlaps text '{text}' ({rect:?})",
                        arrows[i]
                    );
                }
            }
        }
    }
}

#[test]
fn mermaid_internal_dividers_and_headers_never_overlap_outer_borders() {
    let class_source: &str = "classDiagram\n    class Renderer {\n        <<interface>>\n        +device: String\n        +present()\n    }\n";
    let class_bounds: Rect = Rect::new(0.0, 0.0, 560.0, 360.0);
    let class_cmds: Vec<DrawCommand> =
        render_diagram_commands(class_source, class_bounds, ThemeMode::Dark);
    let mut class_outer_boxes: Vec<(Rect, f32)> = Vec::new();
    for command in class_cmds.iter() {
        if let DrawCommand::FillRoundedRect { rect, border, .. } = command
            && border.get_width() >= 1.4
            && rect.get_width() > 80.0
        {
            class_outer_boxes.push((*rect, border.get_width()));
        }
    }
    assert!(!class_outer_boxes.is_empty());
    for &(outer_rect, border_width) in class_outer_boxes.iter() {
        let mut checked_divider: bool = false;
        for command in class_cmds.iter() {
            if let DrawCommand::Line { from, to, .. } = command
                && (from.get_y() - to.get_y()).abs() < 0.5
                && from.get_y() > outer_rect.get_y() + 4.0
                && from.get_y() < outer_rect.bottom() - 4.0
                && from.get_x() >= outer_rect.get_x() - 0.5
                && to.get_x() <= outer_rect.right() + 0.5
            {
                assert!(from.get_x() >= outer_rect.get_x() + border_width - 0.05);
                assert!(to.get_x() <= outer_rect.right() - border_width + 0.05);
                checked_divider = true;
            }
            if let DrawCommand::FillRoundedRect { rect, border, .. } = command
                && border.get_width() == 0.0
                && rect.get_y() >= outer_rect.get_y() - 0.5
                && rect.get_y() < outer_rect.get_y() + 12.0
                && rect.get_width() > outer_rect.get_width() * 0.7
            {
                assert!(rect.get_x() >= outer_rect.get_x() + border_width - 0.05);
                assert!(rect.get_y() >= outer_rect.get_y() + border_width - 0.05);
                assert!(rect.right() <= outer_rect.right() - border_width + 0.05);
            }
        }
        assert!(checked_divider);
    }
    let er_source: &str =
        "erDiagram\n    USER {\n        uuid user_id PK\n        string email\n    }\n";
    let er_bounds: Rect = Rect::new(0.0, 0.0, 560.0, 360.0);
    let er_cmds: Vec<DrawCommand> = render_diagram_commands(er_source, er_bounds, ThemeMode::Light);
    let mut er_outer_boxes: Vec<(Rect, f32)> = Vec::new();
    for command in er_cmds.iter() {
        if let DrawCommand::FillRoundedRect { rect, border, .. } = command
            && border.get_width() >= 1.4
            && rect.get_width() > 80.0
        {
            er_outer_boxes.push((*rect, border.get_width()));
        }
    }
    assert!(!er_outer_boxes.is_empty());
    for &(outer_rect, border_width) in er_outer_boxes.iter() {
        let mut checked_divider: bool = false;
        for command in er_cmds.iter() {
            if let DrawCommand::Line { from, to, .. } = command
                && (from.get_y() - to.get_y()).abs() < 0.5
                && from.get_y() > outer_rect.get_y() + 4.0
                && from.get_y() < outer_rect.bottom() - 4.0
                && from.get_x() >= outer_rect.get_x() - 0.5
                && to.get_x() <= outer_rect.right() + 0.5
            {
                assert!(from.get_x() >= outer_rect.get_x() + border_width - 0.05);
                assert!(to.get_x() <= outer_rect.right() - border_width + 0.05);
                checked_divider = true;
            }
        }
        assert!(checked_divider);
    }
    let seq_source: &str = "sequenceDiagram\n    participant Client\n    participant Server\n    alt Ok\n        Client->>Server: Ping\n    else Retry\n        Server-->>Client: Backoff\n    end\n";
    let seq_bounds: Rect = Rect::new(0.0, 0.0, 640.0, 420.0);
    let seq_cmds: Vec<DrawCommand> =
        render_diagram_commands(seq_source, seq_bounds, ThemeMode::Dark);
    let block_outer: Option<(Rect, f32)> = seq_cmds.iter().find_map(|command: &DrawCommand| {
        if let DrawCommand::FillRoundedRect { rect, border, .. } = command
            && (border.get_width() - 1.2).abs() < 0.1
            && rect.get_width() > 140.0
        {
            Some((*rect, border.get_width()))
        } else {
            None
        }
    });
    let (block_rect, block_border): (Rect, f32) = block_outer.expect("alt block outer rect");
    let mut seq_dash_checked: bool = false;
    for command in seq_cmds.iter() {
        if let DrawCommand::Line {
            from, to, width, ..
        } = command
            && (*width - 1.1).abs() < 0.1
            && (from.get_y() - to.get_y()).abs() < 0.5
            && from.get_y() > block_rect.get_y() + 10.0
            && from.get_y() < block_rect.bottom() - 10.0
        {
            assert!(from.get_x() >= block_rect.get_x() + block_border - 0.05);
            assert!(to.get_x() <= block_rect.right() - block_border + 0.05);
            seq_dash_checked = true;
        }
    }
    assert!(seq_dash_checked);
    let flow_source: &str = "flowchart LR\n    Worker[[Background Job]]\n";
    let flow_bounds: Rect = Rect::new(0.0, 0.0, 480.0, 260.0);
    let flow_cmds: Vec<DrawCommand> =
        render_diagram_commands(flow_source, flow_bounds, ThemeMode::Light);
    let sub_outer: Option<(Rect, f32)> = flow_cmds.iter().find_map(|command: &DrawCommand| {
        if let DrawCommand::FillRoundedRect { rect, border, .. } = command
            && (border.get_width() - 1.6).abs() < 0.1
            && rect.get_width() > 60.0
        {
            Some((*rect, border.get_width()))
        } else {
            None
        }
    });
    let (sub_rect, sub_border): (Rect, f32) = sub_outer.expect("subroutine outer rect");
    let mut sub_stripes_checked: usize = 0;
    for command in flow_cmds.iter() {
        if let DrawCommand::Line { from, to, .. } = command
            && (from.get_x() - to.get_x()).abs() < 0.5
            && from.get_x() > sub_rect.get_x() + 1.0
            && from.get_x() < sub_rect.right() - 1.0
        {
            assert!(from.get_y() >= sub_rect.get_y() + sub_border - 0.05);
            assert!(to.get_y() <= sub_rect.bottom() - sub_border + 0.05);
            sub_stripes_checked += 1;
        }
    }
    assert_eq!(sub_stripes_checked, 2);
}

fn srgb_relative_luminance(col: Color) -> f32 {
    fn to_lin(c: u8) -> f32 {
        let s: f32 = (c as f32) / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * to_lin(col.get_red())
        + 0.7152 * to_lin(col.get_green())
        + 0.0722 * to_lin(col.get_blue())
}

fn wcag_contrast_ratio(a: Color, b: Color) -> f32 {
    let la: f32 = srgb_relative_luminance(a);
    let lb: f32 = srgb_relative_luminance(b);
    let hi: f32 = la.max(lb);
    let lo: f32 = la.min(lb);
    (hi + 0.05) / (lo + 0.05)
}

fn point_to_segment_dist(pt: Point, a: Point, b: Point) -> f32 {
    let dx: f32 = b.get_x() - a.get_x();
    let dy: f32 = b.get_y() - a.get_y();
    let len2: f32 = dx * dx + dy * dy;
    if len2 < 1e-6 {
        return (pt.get_x() - a.get_x()).hypot(pt.get_y() - a.get_y());
    }
    let t: f32 =
        (((pt.get_x() - a.get_x()) * dx + (pt.get_y() - a.get_y()) * dy) / len2).clamp(0.0, 1.0);
    let proj_x: f32 = a.get_x() + dx * t;
    let proj_y: f32 = a.get_y() + dy * t;
    (pt.get_x() - proj_x).hypot(pt.get_y() - proj_y)
}

#[test]
fn flowchart_aligned_branch_and_same_layer_siblings_use_straight_zero_bend_edges() {
    let source: &str = "flowchart TD\n    A[Root Hub] --> B[Left Worker]\n    A --> C[Right Worker]\n    B <--> C\n    B --> D[Left Leaf]\n";
    let diag: MermaidDiagram = parse_mermaid_diagram(source);
    let nat: Size = EuvMermaid::measure(&diag);
    let bounds: Rect = Rect::new(0.0, 0.0, nat.get_width(), nat.get_height());
    let mode: ThemeMode = ThemeMode::Light;
    let cmds: Vec<DrawCommand> = render_diagram_commands(source, bounds, mode);
    assert_zero_out_of_bounds(&cmds, bounds, "aligned_branch");
    assert_zero_text_overlaps(&cmds, "aligned_branch");
    assert_graph_geometric_invariants(&cmds, mode, "aligned_branch", true);
    let mut left_worker_cx: Option<f32> = None;
    let mut left_leaf_cx: Option<f32> = None;
    let mut right_worker_cx: Option<f32> = None;
    let mut left_worker_cy: Option<f32> = None;
    for cmd in cmds.iter() {
        if let DrawCommand::TextRun { rect, text, .. } = cmd {
            let cx: f32 = rect.get_x() + rect.get_width() * 0.5;
            let cy: f32 = rect.get_y() + rect.get_height() * 0.5;
            if text.contains("Left Worker") {
                left_worker_cx = Some(cx);
                left_worker_cy = Some(cy);
            } else if text.contains("Left Leaf") {
                left_leaf_cx = Some(cx);
            } else if text.contains("Right Worker") {
                right_worker_cx = Some(cx);
            }
        }
    }
    let lw_x: f32 = left_worker_cx.expect("Left Worker text");
    let ll_x: f32 = left_leaf_cx.expect("Left Leaf text");
    let rw_x: f32 = right_worker_cx.expect("Right Worker text");
    let lw_y: f32 = left_worker_cy.expect("Left Worker cy");
    assert!(
        (lw_x - ll_x).abs() <= 2.5,
        "1-to-1 child 'Left Leaf' (cx={ll_x}) must align directly beneath 'Left Worker' (cx={lw_x}) for a straight 0-bend edge"
    );
    let eva: CodeThemePalette = CodeThemePalette::resolve(mode);
    let has_direct_sibling_line: bool = cmds.iter().any(|cmd: &DrawCommand| {
        if let DrawCommand::Line {
            from, to, color, ..
        } = *cmd
            && color == eva.get_function()
        {
            let same_row: bool = (from.get_y() - lw_y).abs() < 12.0
                && (to.get_y() - lw_y).abs() < 12.0
                && (from.get_y() - to.get_y()).abs() < 1.0;
            let spans_between: bool =
                from.get_x().min(to.get_x()) > lw_x && from.get_x().max(to.get_x()) < rw_x;
            same_row && spans_between
        } else {
            false
        }
    });
    assert!(
        has_direct_sibling_line,
        "same-layer adjacent siblings 'Left Worker' -> 'Right Worker' must connect directly horizontally instead of U-turning through bottom gutter"
    );
}

#[test]
fn flowchart_edge_labels_stay_anchored_on_own_edge_and_arrows_stay_attached_to_shafts() {
    let source: &str = "flowchart TD\n    A[Submit Request] -->|Validate| B{Check Policy}\n    B -->|Approved| C[Deploy Service]\n    B -->|Rejected| D[Notify Author]\n";
    let diag: MermaidDiagram = parse_mermaid_diagram(source);
    let nat: Size = EuvMermaid::measure(&diag);
    let bounds: Rect = Rect::new(0.0, 0.0, nat.get_width(), nat.get_height());
    for mode in [ThemeMode::Light, ThemeMode::Dark].into_iter() {
        let ctx: String = format!("anchored_labels/{mode:?}");
        let cmds: Vec<DrawCommand> = render_diagram_commands(source, bounds, mode);
        assert_zero_out_of_bounds(&cmds, bounds, &ctx);
        assert_zero_text_overlaps(&cmds, &ctx);
        assert_graph_geometric_invariants(&cmds, mode, &ctx, true);
        let eva: CodeThemePalette = CodeThemePalette::resolve(mode);
        let edge_segs: Vec<(Point, Point)> = cmds
            .iter()
            .filter_map(|cmd: &DrawCommand| match *cmd {
                DrawCommand::Line {
                    from, to, color, ..
                } if color == eva.get_function() => Some((from, to)),
                _ => None,
            })
            .collect();
        let pills: Vec<Rect> =
            collect_edge_pill_rects(&cmds, eva.get_header_bg(), eva.get_border());
        assert_eq!(pills.len(), 3, "{ctx}: expected 3 edge label pills");
        for (idx, &pill) in pills.iter().enumerate() {
            let center: Point = Point::new(
                pill.get_x() + pill.get_width() * 0.5,
                pill.get_y() + pill.get_height() * 0.5,
            );
            let min_d: f32 = edge_segs
                .iter()
                .map(|&(a, b): &(Point, Point)| point_to_segment_dist(center, a, b))
                .fold(f32::INFINITY, f32::min);
            assert!(
                min_d <= 22.0,
                "{ctx}: edge label pill #{idx} ({pill:?}) drifted {min_d:.1}px away from its own edge"
            );
        }
        let arrows: Vec<(Point, Point, Point, Rect)> =
            collect_small_arrowhead_triangles(&cmds, eva.get_function());
        for (a_idx, &(p0, p1, p2, _)) in arrows.iter().enumerate() {
            let base_mid: Point = Point::new(
                (p1.get_x() + p2.get_x()) * 0.5,
                (p1.get_y() + p2.get_y()) * 0.5,
            );
            let min_attach: f32 = edge_segs
                .iter()
                .flat_map(|&(a, b): &(Point, Point)| [a, b].into_iter())
                .map(|ep: Point| {
                    (ep.get_x() - base_mid.get_x()).hypot(ep.get_y() - base_mid.get_y())
                })
                .fold(f32::INFINITY, f32::min);
            let _: Point = p0;
            assert!(
                min_attach <= 2.5,
                "{ctx}: arrowhead #{a_idx} base {base_mid:?} is detached from shaft by {min_attach:.2}px"
            );
        }
    }
}

#[test]
fn class_diagram_minimizes_crossings_and_aligns_single_child_columns() {
    let source: &str = "classDiagram\n    class Alpha {\n        +id: u32\n    }\n    class Beta {\n        +id: u32\n    }\n    class Gamma {\n        +tag: String\n    }\n    class Delta {\n        +tag: String\n    }\n    Alpha --> Delta\n    Beta --> Gamma\n";
    let diag: MermaidDiagram = parse_mermaid_diagram(source);
    let nat: Size = EuvMermaid::measure(&diag);
    let bounds: Rect = Rect::new(0.0, 0.0, nat.get_width(), nat.get_height());
    let mode: ThemeMode = ThemeMode::Light;
    let cmds: Vec<DrawCommand> = render_diagram_commands(source, bounds, mode);
    assert_zero_out_of_bounds(&cmds, bounds, "class_crossing");
    assert_zero_text_overlaps(&cmds, "class_crossing");
    assert_graph_geometric_invariants(&cmds, mode, "class_crossing", true);
    let eva: CodeThemePalette = CodeThemePalette::resolve(mode);
    let segs: Vec<(Point, Point)> = cmds
        .iter()
        .filter_map(|cmd: &DrawCommand| match *cmd {
            DrawCommand::Line {
                from, to, color, ..
            } if color == eva.get_function() => Some((from, to)),
            _ => None,
        })
        .collect();
    for i in 0..segs.len() {
        for j in (i + 1)..segs.len() {
            assert!(
                !segments_strictly_cross(segs[i].0, segs[i].1, segs[j].0, segs[j].1),
                "class diagram edges must be crossing-free after barycenter ordering: {:?} vs {:?}",
                segs[i],
                segs[j]
            );
        }
    }
    let mut alpha_cx: Option<f32> = None;
    let mut beta_cx: Option<f32> = None;
    let mut gamma_cx: Option<f32> = None;
    let mut delta_cx: Option<f32> = None;
    for cmd in cmds.iter() {
        if let DrawCommand::TextRun { rect, text, .. } = cmd {
            let cx: f32 = rect.get_x() + rect.get_width() * 0.5;
            if text == "Alpha" {
                alpha_cx = Some(cx);
            } else if text == "Beta" {
                beta_cx = Some(cx);
            } else if text == "Gamma" {
                gamma_cx = Some(cx);
            } else if text == "Delta" {
                delta_cx = Some(cx);
            }
        }
    }
    let a_x: f32 = alpha_cx.expect("Alpha");
    let b_x: f32 = beta_cx.expect("Beta");
    let g_x: f32 = gamma_cx.expect("Gamma");
    let d_x: f32 = delta_cx.expect("Delta");
    assert!(
        (a_x - d_x).abs() <= 2.5 && (b_x - g_x).abs() <= 2.5,
        "paired class columns must align vertically without bends (Alpha={a_x}, Delta={d_x}, Beta={b_x}, Gamma={g_x})"
    );
}

#[test]
fn gantt_dark_contrast_timeline_section_wrap_gitgraph_elbows_and_sequence_notes() {
    let gantt_src: &str = "gantt\n    title Release Plan\n    section Core\n    Build Pipeline :done, t1, 2025-01-01, 6d\n    Live Resize :active, t2, after t1, 5d\n    Ship v1 :milestone, m1, after t2, 0d\n";
    let gantt_diag: MermaidDiagram = parse_mermaid_diagram(gantt_src);
    let gantt_nat: Size = EuvMermaid::measure(&gantt_diag);
    let gantt_bounds: Rect = Rect::new(0.0, 0.0, gantt_nat.get_width(), gantt_nat.get_height());
    let gantt_cmds: Vec<DrawCommand> =
        render_diagram_commands(gantt_src, gantt_bounds, ThemeMode::Dark);
    assert_zero_out_of_bounds(&gantt_cmds, gantt_bounds, "gantt_dark");
    assert_zero_text_overlaps(&gantt_cmds, "gantt_dark");
    let mut bar_rects: Vec<(Rect, Color)> = Vec::new();
    for cmd in gantt_cmds.iter().skip(1) {
        if let DrawCommand::FillRoundedRect {
            rect,
            color,
            border,
            ..
        } = *cmd
            && border.get_width() == 0.0
            && rect.get_height() >= 18.0
            && rect.get_height() <= 28.0
            && rect.get_width() >= 20.0
        {
            bar_rects.push((rect, color));
        }
    }
    let mut checked_gantt_contrast: usize = 0;
    for cmd in gantt_cmds.iter() {
        if let DrawCommand::TextRun {
            rect, text, style, ..
        } = cmd
            && text.ends_with('d')
        {
            for &(bar_r, bar_col) in bar_rects.iter() {
                if rect_overlap_strict(*rect, bar_r, 0.25) {
                    let ratio: f32 = wcag_contrast_ratio(bar_col, style.get_color());
                    assert!(
                        ratio >= 4.0,
                        "Dark-mode Gantt bar label '{text}' contrast ratio {ratio:.2} < 4.0 (bg={bar_col:?}, fg={:?})",
                        style.get_color()
                    );
                    checked_gantt_contrast += 1;
                }
            }
        }
    }
    assert!(checked_gantt_contrast >= 2);
    let tl_src: &str = "timeline\n    title Roadmap\n    section Very Long Multi-Line Infrastructure Phase Header Name\n        Q1 : Design\n";
    let tl_diag: MermaidDiagram = parse_mermaid_diagram(tl_src);
    let tl_nat: Size = EuvMermaid::measure(&tl_diag);
    let tl_bounds: Rect = Rect::new(0.0, 0.0, tl_nat.get_width(), tl_nat.get_height());
    let tl_cmds: Vec<DrawCommand> = render_diagram_commands(tl_src, tl_bounds, ThemeMode::Light);
    assert_zero_out_of_bounds(&tl_cmds, tl_bounds, "timeline_wrap");
    assert_zero_text_overlaps(&tl_cmds, "timeline_wrap");
    let mut sec_text_min_y: f32 = f32::INFINITY;
    let mut sec_text_max_y: f32 = f32::NEG_INFINITY;
    for cmd in tl_cmds.iter() {
        if let DrawCommand::TextRun { rect, text, .. } = cmd
            && (text.contains("Infrastructure")
                || text.contains("Phase")
                || text.contains("Header"))
        {
            sec_text_min_y = sec_text_min_y.min(rect.get_y());
            sec_text_max_y = sec_text_max_y.max(rect.bottom());
        }
    }
    assert!(sec_text_min_y.is_finite());
    let enclosing_pill: bool = tl_cmds.iter().skip(1).any(|cmd: &DrawCommand| {
        if let DrawCommand::FillRoundedRect { rect, border, .. } = *cmd
            && (border.get_width() - 1.1).abs() < 0.15
        {
            rect.get_y() <= sec_text_min_y + 1.0 && rect.bottom() >= sec_text_max_y - 1.0
        } else {
            false
        }
    });
    assert!(
        enclosing_pill,
        "Wrapped timeline section header text ({sec_text_min_y}..{sec_text_max_y}) overflowed its pill"
    );
    let git_src: &str = "gitGraph\n    commit id: \"init-core\" tag: \"v0.1.0\"\n    branch feat-live-resize\n    checkout feat-live-resize\n    commit id: \"delegate-sync\"\n    checkout main\n    merge feat-live-resize tag: \"v0.2.0\"\n";
    let git_diag: MermaidDiagram = parse_mermaid_diagram(git_src);
    let git_nat: Size = EuvMermaid::measure(&git_diag);
    let git_bounds: Rect = Rect::new(0.0, 0.0, git_nat.get_width(), git_nat.get_height());
    let git_cmds: Vec<DrawCommand> = render_diagram_commands(git_src, git_bounds, ThemeMode::Dark);
    assert_zero_out_of_bounds(&git_cmds, git_bounds, "gitgraph_elbows");
    assert_zero_text_overlaps(&git_cmds, "gitgraph_elbows");
    let git_texts: Vec<(Rect, String)> = git_cmds
        .iter()
        .filter_map(|cmd: &DrawCommand| match cmd {
            DrawCommand::TextRun { rect, text, .. }
                if text.contains("init-core")
                    || text.contains("delegate-sync")
                    || text.contains("v0.") =>
            {
                Some((*rect, text.clone()))
            }
            _ => None,
        })
        .collect();
    for cmd in git_cmds.iter() {
        if let DrawCommand::Line { from, to, .. } = *cmd
            && (from.get_x() - to.get_x()).abs() < 0.5
            && (from.get_y() - to.get_y()).abs() > 8.0
        {
            for (tr, txt) in git_texts.iter() {
                assert!(
                    !segment_hits_shrunk_rect(from, to, *tr, 0.5),
                    "GitGraph vertical branch elbow ({from:?} -> {to:?}) cuts through commit/tag text '{txt}' ({tr:?})"
                );
            }
        }
    }
}

#[test]
fn mermaid_extended_layout_branches_cover_lr_subgraphs_short_gantt_mindmap_and_seq_note_over() {
    let lr_src: &str = "flowchart LR\n    subgraph Ing[Ingestion Tier]\n        A[Edge Gate] --> B[Parser One]\n        A --> C[Parser Two]\n        C <--> B\n    end\n    subgraph Store[Storage Tier]\n        D[Write Ahead Log]\n    end\n    B --> D\n    A --> D\n";
    let lr_diag: MermaidDiagram = parse_mermaid_diagram(lr_src);
    let lr_nat: Size = EuvMermaid::measure(&lr_diag);
    let lr_bounds: Rect = Rect::new(0.0, 0.0, lr_nat.get_width(), lr_nat.get_height());
    let lr_cmds: Vec<DrawCommand> = render_diagram_commands(lr_src, lr_bounds, ThemeMode::Light);
    assert_zero_out_of_bounds(&lr_cmds, lr_bounds, "lr_subgraphs");
    assert_zero_text_overlaps(&lr_cmds, "lr_subgraphs");
    assert_graph_geometric_invariants(&lr_cmds, ThemeMode::Light, "lr_subgraphs", true);

    let gantt_short_src: &str = "gantt\n    title Short Bar Sprint\n    section Ops\n    Long Horizon :done, t1, 2025-01-01, 45d\n    Hotfix :crit, t2, after t1, 1d\n";
    let gs_diag: MermaidDiagram = parse_mermaid_diagram(gantt_short_src);
    let gs_nat: Size = EuvMermaid::measure(&gs_diag);
    let gs_bounds: Rect = Rect::new(0.0, 0.0, gs_nat.get_width(), gs_nat.get_height());
    let gs_cmds: Vec<DrawCommand> =
        render_diagram_commands(gantt_short_src, gs_bounds, ThemeMode::Dark);
    assert_zero_out_of_bounds(&gs_cmds, gs_bounds, "gantt_short");
    assert_zero_text_overlaps(&gs_cmds, "gantt_short");

    let mm_src: &str = "mindmap\n  root(((Core Architecture Engine)))\n    Rendering\n      Metal\n      Vulkan\n    Layout\n      Flexbox\n";
    let mm_diag: MermaidDiagram = parse_mermaid_diagram(mm_src);
    let mm_nat: Size = EuvMermaid::measure(&mm_diag);
    let mm_bounds: Rect = Rect::new(0.0, 0.0, mm_nat.get_width(), mm_nat.get_height());
    let mm_cmds: Vec<DrawCommand> = render_diagram_commands(mm_src, mm_bounds, ThemeMode::Light);
    assert_zero_out_of_bounds(&mm_cmds, mm_bounds, "mindmap_double_circle");
    assert_zero_text_overlaps(&mm_cmds, "mindmap_double_circle");

    let seq_src: &str = "sequenceDiagram\n    participant Left as Left Node\n    participant Mid as Middle Service\n    participant Right as Right Store\n    Left->>+Mid: Dispatch\n    Note over Mid: Wide Single Participant Annotation Box\n    alt Fast Path\n        Mid->>Right: Write\n    else Fallback Recovery Replicated Consensus Path Label\n        Mid-->>Left: Retry\n    end\n    Mid-->>-Left: Done\n";
    let sq_diag: MermaidDiagram = parse_mermaid_diagram(seq_src);
    let sq_nat: Size = EuvMermaid::measure(&sq_diag);
    let sq_bounds: Rect = Rect::new(0.0, 0.0, sq_nat.get_width(), sq_nat.get_height());
    let sq_cmds: Vec<DrawCommand> = render_diagram_commands(seq_src, sq_bounds, ThemeMode::Dark);
    assert_zero_out_of_bounds(&sq_cmds, sq_bounds, "seq_note_over_single");
    assert_zero_text_overlaps(&sq_cmds, "seq_note_over_single");

    let er_src: &str = "erDiagram\n    ROOT ||--o{ LEFT_NODE : owns\n    ROOT ||--o{ RIGHT_NODE : owns\n    LEFT_NODE }o--o{ RIGHT_NODE : links\n";
    let er_diag: MermaidDiagram = parse_mermaid_diagram(er_src);
    let er_nat: Size = EuvMermaid::measure(&er_diag);
    let er_bounds: Rect = Rect::new(0.0, 0.0, er_nat.get_width(), er_nat.get_height());
    let er_cmds: Vec<DrawCommand> = render_diagram_commands(er_src, er_bounds, ThemeMode::Light);
    assert_zero_out_of_bounds(&er_cmds, er_bounds, "er_siblings");
    assert_zero_text_overlaps(&er_cmds, "er_siblings");

    let xy_src: &str = "xychart-beta\n    title Throughput\n    x-axis [Q1, Q2, Q3, Q4]\n    y-axis \"Very Long Wrapped Frames Per Second Telemetry Axis Description Label\" 0 --> 300\n    bar [120, 180, 240, 290]\n";
    let xy_diag: MermaidDiagram = parse_mermaid_diagram(xy_src);
    let xy_nat: Size = EuvMermaid::measure(&xy_diag);
    let xy_bounds: Rect = Rect::new(0.0, 0.0, xy_nat.get_width(), xy_nat.get_height());
    let xy_cmds: Vec<DrawCommand> = render_diagram_commands(xy_src, xy_bounds, ThemeMode::Light);
    assert_zero_out_of_bounds(&xy_cmds, xy_bounds, "xy_wrapped_y");
    assert_zero_text_overlaps(&xy_cmds, "xy_wrapped_y");

    let cls_peer_src: &str = "classDiagram\n    class Root\n    class PeerA\n    class PeerB\n    class PeerC\n    Root --> PeerA\n    Root --> PeerB\n    Root --> PeerC\n    PeerA -- PeerB : sync\n    PeerC -- PeerB\n    PeerA -- PeerC : jump\n";
    let cp_diag: MermaidDiagram = parse_mermaid_diagram(cls_peer_src);
    let cp_nat: Size = EuvMermaid::measure(&cp_diag);
    let cp_bounds: Rect = Rect::new(0.0, 0.0, cp_nat.get_width(), cp_nat.get_height());
    let cp_cmds: Vec<DrawCommand> =
        render_diagram_commands(cls_peer_src, cp_bounds, ThemeMode::Light);
    assert_zero_out_of_bounds(&cp_cmds, cp_bounds, "class_peer_links");
    assert_zero_text_overlaps(&cp_cmds, "class_peer_links");
    assert_graph_geometric_invariants(&cp_cmds, ThemeMode::Light, "class_peer_links", true);

    let git_multi_src: &str = "gitGraph\n    commit id: \"c0\"\n    branch b1\n    checkout b1\n    commit id: \"b1c1\"\n    checkout main\n    branch b2\n    checkout b2\n    commit id: \"b2c1\"\n    checkout main\n    merge b1\n    merge b2\n";
    let gm_diag: MermaidDiagram = parse_mermaid_diagram(git_multi_src);
    let gm_nat: Size = EuvMermaid::measure(&gm_diag);
    let gm_bounds: Rect = Rect::new(0.0, 0.0, gm_nat.get_width(), gm_nat.get_height());
    let gm_cmds: Vec<DrawCommand> =
        render_diagram_commands(git_multi_src, gm_bounds, ThemeMode::Dark);
    assert_zero_out_of_bounds(&gm_cmds, gm_bounds, "git_multi_fork");
    assert_zero_text_overlaps(&gm_cmds, "git_multi_fork");

    let rects: Vec<Rect> = vec![
        Rect::new(0.0, 0.0, 100.0, 40.0),
        Rect::new(0.0, 200.0, 100.0, 40.0),
        Rect::new(-20.0, 90.0, 140.0, 40.0),
    ];
    let mut blocked_req: MermaidRouteRequest = MermaidRouteRequest::default();
    blocked_req
        .set_src_idx(0)
        .set_dst_idx(1)
        .set_src_shape(MermaidNodeShape::Box)
        .set_dst_shape(MermaidNodeShape::Box)
        .set_src_face(MermaidNodeFace::Bottom)
        .set_dst_face(MermaidNodeFace::Top)
        .set_src_frac(0.5)
        .set_dst_frac(0.5)
        .set_channel_coord(110.0)
        .set_exit_channel(60.0)
        .set_entry_channel(170.0)
        .set_bypass_coord(140.0)
        .set_horiz(false)
        .set_use_bypass(false);
    let (routed, used_fb): (MermaidRoutedEdge, bool) =
        mermaid_route_orthogonal_edge(blocked_req, &rects, 110.0);
    assert!(!used_fb);
    assert!(routed.get_points().len() >= 4);
    assert!(!mermaid_polyline_hits_any_rect(
        routed.get_points(),
        &rects,
        0,
        1,
        3.5
    ));

    let stub_blocked_rects: Vec<Rect> = vec![
        Rect::new(0.0, 0.0, 100.0, 40.0),
        Rect::new(0.0, 200.0, 100.0, 40.0),
        Rect::new(-20.0, 44.0, 140.0, 40.0),
    ];
    let (fb_routed, used_outer_fb): (MermaidRoutedEdge, bool) =
        mermaid_route_orthogonal_edge(blocked_req, &stub_blocked_rects, 110.0);
    assert!(used_outer_fb);
    assert!(fb_routed.get_points().len() >= 4);

    let td_rev_src: &str = "flowchart TD\n    subgraph EmptyBox[Empty Cluster]\n    end\n    A[Root] --> B[Left]\n    A --> C[Right]\n    C <-->|reverse peer| B\n";
    let tdr_diag: MermaidDiagram = parse_mermaid_diagram(td_rev_src);
    let tdr_nat: Size = EuvMermaid::measure(&tdr_diag);
    let tdr_bounds: Rect = Rect::new(0.0, 0.0, tdr_nat.get_width(), tdr_nat.get_height());
    let tdr_cmds: Vec<DrawCommand> =
        render_diagram_commands(td_rev_src, tdr_bounds, ThemeMode::Light);
    assert_zero_out_of_bounds(&tdr_cmds, tdr_bounds, "td_reverse_peer");
    assert_zero_text_overlaps(&tdr_cmds, "td_reverse_peer");

    let cls_cycle_src: &str = "classDiagram\n    class Parent\n    class Child\n    class Peer\n    Parent --> Child : owns\n    Child --> Parent : back\n    Child --> Child : self_ref\n    Parent -- Peer : plain\n";
    let cc_diag: MermaidDiagram = parse_mermaid_diagram(cls_cycle_src);
    let cc_nat: Size = EuvMermaid::measure(&cc_diag);
    let cc_bounds: Rect = Rect::new(0.0, 0.0, cc_nat.get_width(), cc_nat.get_height());
    let cc_cmds: Vec<DrawCommand> =
        render_diagram_commands(cls_cycle_src, cc_bounds, ThemeMode::Dark);
    assert_zero_out_of_bounds(&cc_cmds, cc_bounds, "class_cycle_self");
    assert_zero_text_overlaps(&cc_cmds, "class_cycle_self");

    let mm_rect_src: &str = "mindmap\n  root[Rectangular Root]\n    BranchOne\n    BranchTwo\n";
    let mmr_diag: MermaidDiagram = parse_mermaid_diagram(mm_rect_src);
    let mmr_nat: Size = EuvMermaid::measure(&mmr_diag);
    let mmr_bounds: Rect = Rect::new(0.0, 0.0, mmr_nat.get_width(), mmr_nat.get_height());
    let mmr_cmds: Vec<DrawCommand> =
        render_diagram_commands(mm_rect_src, mmr_bounds, ThemeMode::Light);
    assert_zero_out_of_bounds(&mmr_cmds, mmr_bounds, "mindmap_rect_root");
    assert_zero_text_overlaps(&mmr_cmds, "mindmap_rect_root");

    let git_late_src: &str = "gitGraph\n    commit id: \"m0\"\n    commit id: \"m1\"\n    commit id: \"m2\"\n    branch late\n    checkout late\n    commit id: \"l1\"\n    checkout main\n    merge late\n";
    let gl_diag: MermaidDiagram = parse_mermaid_diagram(git_late_src);
    let gl_nat: Size = EuvMermaid::measure(&gl_diag);
    let gl_bounds: Rect = Rect::new(0.0, 0.0, gl_nat.get_width(), gl_nat.get_height());
    let gl_cmds: Vec<DrawCommand> =
        render_diagram_commands(git_late_src, gl_bounds, ThemeMode::Light);
    assert_zero_out_of_bounds(&gl_cmds, gl_bounds, "git_late_branch");
    assert_zero_text_overlaps(&gl_cmds, "git_late_branch");
}

#[test]
fn acm_ui_algorithms_mermaid_diff_fenwick_streaming_json_and_charts() {
    assert!(mermaid_break_cycles_fas(0, &[]).is_empty());
    let cyclic_edges: Vec<(usize, usize)> = vec![
        (0, 1),
        (1, 2),
        (2, 0),
        (1, 3),
        (3, 1),
        (3, 4),
        (5, 0),
        (2, 2),
        (9, 1),
    ];
    let dag: Vec<(usize, usize)> = mermaid_break_cycles_fas(6, &cyclic_edges);
    assert!(dag.len() >= 5);
    assert!(dag.contains(&(5, 0)));
    assert!(dag.contains(&(3, 4)));
    let layers_no_pin: Vec<usize> =
        mermaid_assign_tight_layers(5, &[(0, 1), (1, 2), (2, 3), (4, 3)], None);
    assert_eq!(layers_no_pin[3], 3);
    assert_eq!(layers_no_pin[4], 2);
    let pin_mask: Vec<bool> = vec![false, false, false, false, true];
    let layers_pinned: Vec<usize> =
        mermaid_assign_tight_layers(5, &[(0, 1), (1, 2), (2, 3), (4, 3)], Some(&pin_mask));
    assert_eq!(layers_pinned[4], 0);
    assert!(mermaid_assign_tight_layers(0, &[], None).is_empty());

    let mut pos_scratch: Vec<usize> = vec![0; 6];
    let mut bit_scratch: Vec<usize> = Vec::new();
    let mut neigh_scratch: Vec<usize> = Vec::new();
    let next_nb: Vec<Vec<usize>> = vec![
        vec![5],
        vec![4],
        vec![3],
        Vec::new(),
        Vec::new(),
        Vec::new(),
    ];
    let init_cross: usize = mermaid_count_bilayer_crossings(
        &[0, 1, 2],
        &[3, 4, 5],
        &next_nb,
        &mut pos_scratch,
        &mut bit_scratch,
        &mut neigh_scratch,
    );
    assert_eq!(init_cross, 3);
    let mut buckets: Vec<Vec<usize>> = vec![vec![0, 1, 2], vec![3, 4, 5]];
    let vis_layer: Vec<usize> = vec![0, 0, 0, 1, 1, 1];
    mermaid_order_layer_buckets_bit(6, &[(0, 5), (1, 4), (2, 3)], &vis_layer, None, &mut buckets);
    let after_cross: usize = mermaid_count_bilayer_crossings(
        &buckets[0],
        &buckets[1],
        &next_nb,
        &mut pos_scratch,
        &mut bit_scratch,
        &mut neigh_scratch,
    );
    assert_eq!(after_cross, 0);
    let mut grp_buckets: Vec<Vec<usize>> = vec![vec![0, 1, 2], vec![3, 4, 5]];
    let grp_ids: Vec<Option<usize>> = vec![Some(0), Some(0), None, Some(1), Some(1), None];
    mermaid_order_layer_buckets_bit(
        6,
        &[(0, 4), (1, 3), (2, 5)],
        &vis_layer,
        Some(&grp_ids),
        &mut grp_buckets,
    );
    assert_eq!(grp_buckets[0].len(), 3);
    assert!(mermaid_solve_isotonic_centers(&[], &[], &[], &[]).is_empty());

    let h_rects: Vec<Rect> = vec![
        Rect::new(0.0, 0.0, 60.0, 40.0),
        Rect::new(220.0, 0.0, 60.0, 40.0),
        Rect::new(110.0, -10.0, 60.0, 60.0),
    ];
    let mut h_req: MermaidRouteRequest = MermaidRouteRequest::default();
    h_req
        .set_src_idx(0)
        .set_dst_idx(1)
        .set_src_shape(MermaidNodeShape::Box)
        .set_dst_shape(MermaidNodeShape::Box)
        .set_src_face(MermaidNodeFace::Right)
        .set_dst_face(MermaidNodeFace::Left)
        .set_src_frac(0.5)
        .set_dst_frac(0.5)
        .set_channel_coord(140.0)
        .set_exit_channel(90.0)
        .set_entry_channel(190.0)
        .set_bypass_coord(120.0)
        .set_horiz(true)
        .set_use_bypass(false);
    let (h_routed, h_used_fb): (MermaidRoutedEdge, bool) =
        mermaid_route_orthogonal_edge(h_req, &h_rects, 140.0);
    assert!(!h_used_fb);
    assert!(!mermaid_polyline_hits_any_rect(
        h_routed.get_points(),
        &h_rects,
        0,
        1,
        3.5
    ));

    let mut old_big: Vec<String> = Vec::with_capacity(650);
    let mut new_big: Vec<String> = Vec::with_capacity(650);
    for idx in 0..650_usize {
        old_big.push(format!("fn handler_{idx}() -> usize {{ {idx} }}"));
        if idx == 120 {
            new_big.push("fn handler_120() -> usize { 9999 }".to_string());
        } else if idx == 410 {
            new_big.push("fn handler_410() -> usize { 410 }".to_string());
            new_big.push("fn inserted_extra() -> usize { 777 }".to_string());
        } else if idx == 590 {
            continue;
        } else {
            new_big.push(format!("fn handler_{idx}() -> usize {{ {idx} }}"));
        }
    }
    let old_doc: String = old_big.join("\n");
    let new_doc: String = new_big.join("\n");
    let diff_lines: Vec<DiffLine> = EuvDiffViewer::compute_line_diff(&old_doc, &new_doc);
    let summary: DiffSummary = EuvDiffViewer::summarize_diff(&diff_lines);
    assert_eq!(summary.get_added(), 2);
    assert_eq!(summary.get_removed(), 2);
    assert_eq!(summary.get_unchanged(), 648);
    let hunks: Vec<DiffHunk> = EuvDiffViewer::group_diff_hunks(&diff_lines, 2);
    assert!(hunks.len() >= 5);
    let rep_old: &str = "dup\ndup\nalpha\ndup\nbeta\ndup\n";
    let rep_new: &str = "dup\ngamma\ndup\nbeta\ndup\ndelta\n";
    let rep_diff: Vec<DiffLine> = EuvDiffViewer::compute_line_diff(rep_old, rep_new);
    let rep_sum: DiffSummary = EuvDiffViewer::summarize_diff(&rep_diff);
    assert!(rep_sum.get_unchanged() >= 4);
    let (w_old, w_new): (Vec<DiffWordSpan>, Vec<DiffWordSpan>) =
        EuvDiffViewer::compute_word_diff("let alpha: usize = 10;", "let alpha: usize = 42;");
    assert!(
        w_old
            .iter()
            .any(|s: &DiffWordSpan| s.get_changed() && s.get_text() == "10")
    );
    assert!(
        w_new
            .iter()
            .any(|s: &DiffWordSpan| s.get_changed() && s.get_text() == "42")
    );

    let empty_bit: FenwickHeightTree = FenwickHeightTree::from_heights(Vec::new());
    assert!(empty_bit.is_empty());
    assert_eq!(empty_bit.lower_bound(50.0), 0);
    assert_eq!(empty_bit.visible_range(0.0, 200.0, 2), (0, 0));
    let mut bit: FenwickHeightTree = FenwickHeightTree::uniform(4, 30.0);
    assert_eq!(bit.len(), 4);
    assert!((bit.total_height() - 120.0).abs() < 1e-3);
    bit.set_height(1, 80.0);
    bit.set_height(1, 80.0);
    bit.set_height(2, f32::NAN);
    bit.set_height(99, 50.0);
    assert!((bit.height_of(1) - 80.0).abs() < 1e-3);
    assert_eq!(bit.height_of(99), 0.0);
    assert!((bit.offset_of(2) - 110.0).abs() < 1e-3);
    assert_eq!(bit.lower_bound(0.0), 0);
    assert_eq!(bit.lower_bound(35.0), 1);
    assert_eq!(bit.lower_bound(115.0), 3);
    let mut app: App = App::new({
        let mut headless_cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = headless_cfg.set_mode(AppMode::Headless);
        headless_cfg
    })
    .expect("headless app");
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let scroll_sig: Signal<f32> = Signal::new(40.0);
    let heights: Vec<f32> = vec![24.0, 60.0, 32.0, 90.0, 40.0, 50.0, 70.0, 36.0];
    let vlist: EuvVirtualList = EuvVirtualList::new(0, 32.0, scroll_sig, tokens)
        .viewport_height(120.0)
        .overscan(1)
        .with_item_heights(heights);
    assert!(vlist.max_scroll_y() > 250.0);
    let (vs, ve): (usize, usize) = vlist.visible_range();
    assert!(vs <= 1 && ve >= 4);
    app.mount(move || {
        vlist.mount_with(move |idx: usize| {
            let txt: String = format!("Row {idx}");
            view! { text { { txt } } }
        })
    });
    let _: bool = scroll_sig.set_if_changed(180.0);
    assert!(app.run_frames(Some(2)).is_ok());

    let mut md_src: String = String::new();
    for idx in 0..140_usize {
        md_src.push_str(&format!(
            "## Section {idx}\n\nParagraph {idx} with streaming markdown payload text repeated to exceed compaction threshold.\n\n"
        ));
    }
    let full_md: StreamingMarkdownParser = StreamingMarkdownParser::parse_full(&md_src);
    let mut streamed_md: StreamingMarkdownParser = StreamingMarkdownParser::new();
    for chunk in md_src.as_bytes().chunks(512) {
        let s: &str = str::from_utf8(chunk).unwrap_or("");
        let _: StreamingParseDelta = streamed_md.push_chunk(s);
    }
    let _: StreamingParseDelta = streamed_md.finish();
    assert_eq!(
        full_md.get_committed_blocks().len(),
        streamed_md.get_committed_blocks().len()
    );
    assert!(streamed_md.get_committed_blocks().len() >= 200);

    let json_raw: &str =
        r#"{"alpha":{"nested":[1,2,{"target":"needle_hit"}]},"beta":{"dead":[false,null,"miss"]}}"#;
    let parsed_json: JsonNodeValue = EuvJsonTree::parse_json_value(json_raw).expect("valid json");
    let collapsed: HashMap<String, bool> = HashMap::new();
    let filtered_rows: Vec<JsonFlatRow> =
        EuvJsonTree::flatten_json_tree(&parsed_json, &collapsed, "needle", 2);
    assert!(
        filtered_rows
            .iter()
            .any(|r: &JsonFlatRow| r.get_key_label() == "target")
    );
    assert!(
        !filtered_rows
            .iter()
            .any(|r: &JsonFlatRow| r.get_key_label() == "beta")
    );
    let all_rows: Vec<JsonFlatRow> =
        EuvJsonTree::flatten_json_tree(&parsed_json, &collapsed, "", 4);
    assert!(
        all_rows
            .iter()
            .any(|r: &JsonFlatRow| r.get_key_label() == "beta")
    );

    let tm_nodes: Vec<EuvChartHierarchyNode> = (0..12_usize)
        .map(|i: usize| EuvChartHierarchyNode::leaf(format!("T{i}"), (12 - i) as f32 * 5.0))
        .collect();
    let sankey_nodes: Vec<EuvChartSankeyNode> = vec![
        EuvChartSankeyNode::new("A"),
        EuvChartSankeyNode::new("B"),
        EuvChartSankeyNode::new("C"),
        EuvChartSankeyNode::new("D"),
    ];
    let sankey_links: Vec<EuvChartSankeyLink> = vec![
        EuvChartSankeyLink::new("A".to_string(), "D".to_string(), 10.0),
        EuvChartSankeyLink::new("B".to_string(), "C".to_string(), 12.0),
        EuvChartSankeyLink::new("C".to_string(), "A".to_string(), 2.0),
    ];
    let tm_opt: EuvChartOption = EuvChartOption::default().add_series(EuvChartSeries::new(
        "Tree",
        EuvChartSeriesData::Treemap(EuvChartTreemapSeries::new(tm_nodes)),
    ));
    let sk_opt: EuvChartOption = EuvChartOption::default().add_series(EuvChartSeries::new(
        "Flow",
        EuvChartSeriesData::Sankey(EuvChartSankeySeries::new(sankey_nodes, sankey_links)),
    ));
    let tm_state: EuvChartState = EuvChartState::from_option(&tm_opt);
    let sk_state: EuvChartState = EuvChartState::from_option(&sk_opt);
    let chart_bounds: Rect = Rect::new(0.0, 0.0, 400.0, 260.0);
    let mut dl_tm: DisplayList = DisplayList::default();
    let _: EuvChartRenderResult =
        EuvChartState::render_to_display_list(&tm_opt, &tm_state, chart_bounds, tokens, &mut dl_tm);
    assert!(!dl_tm.get_commands().is_empty());
    let mut dl_sk: DisplayList = DisplayList::default();
    let _: EuvChartRenderResult =
        EuvChartState::render_to_display_list(&sk_opt, &sk_state, chart_bounds, tokens, &mut dl_sk);
    assert!(!dl_sk.get_commands().is_empty());

    let dt_rows: Vec<Vec<String>> = vec![
        vec!["$200.00".to_string(), "éclair".to_string()],
        vec!["$45.50".to_string(), "Alpha".to_string()],
        vec!["$1,200.00".to_string(), "beta".to_string()],
    ];
    let (asc0, desc0): (Vec<usize>, Vec<usize>) = compute_data_table_col_orders(&dt_rows, 0);
    assert_eq!(asc0, vec![1, 0, 2]);
    assert_eq!(desc0, vec![2, 0, 1]);
    let (asc1, _): (Vec<usize>, Vec<usize>) = compute_data_table_col_orders(&dt_rows, 1);
    assert_eq!(asc1, vec![1, 2, 0]);
    let cols: Vec<EuvDataGridColumn> = vec![
        EuvDataGridColumn::new("price".to_string(), "Price".to_string()).numeric(true),
        EuvDataGridColumn::new("name".to_string(), "Name".to_string()),
    ];
    let sorts: Vec<EuvDataGridSort> = vec![EuvDataGridSort::new(
        "price".to_string(),
        EuvDataGridSortDir::Descending,
    )];
    let grid_idx: Vec<usize> =
        EuvDataGrid::filter_and_sort_indices(&cols, &dt_rows, "", &sorts, &[]);
    assert_eq!(grid_idx, vec![2, 0, 1]);
}

#[test]
fn mermaid_non_fullscreen_2d_scroll_no_header_clip_and_inline_zoom() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let mut big_flow: String = String::from("flowchart TD\n");
    for row in 0..10_usize {
        big_flow.push_str(&format!(
            "    L{row}[LeftStage_{row}_LongLabel] --> M{row}[MidStage_{row}_LongLabel] --> R{row}[RightStage_{row}_LongLabel]\n"
        ));
        if row > 0 {
            big_flow.push_str(&format!("    M{} --> M{row}\n", row - 1));
        }
    }
    let small_flow: String =
        "flowchart LR\n    A[Start Node] --> B[Middle Node] --> C[End Node]\n".to_string();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(400, 960).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let def_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let capped_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let zoom_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let def_c: Rc<Cell<NodeId>> = Rc::clone(&def_slot);
    let capped_c: Rc<Cell<NodeId>> = Rc::clone(&capped_slot);
    let zoom_c: Rc<Cell<NodeId>> = Rc::clone(&zoom_slot);
    let big_clone: String = big_flow.clone();
    let _: NodeId = app.mount(move || {
        let def_m: NodeId = EuvMermaid::new(big_flow, tokens).mount();
        let capped_m: NodeId = EuvMermaid::new(big_clone, tokens)
            .style(style! {
                Height::Max(Length::Number(200.0))
            })
            .mount();
        let zoom_m: NodeId = EuvMermaid::new(small_flow, tokens)
            .style(style! {
                Height::Max(Length::Number(180.0))
            })
            .mount();
        def_c.set(def_m);
        capped_c.set(capped_m);
        zoom_c.set(zoom_m);
        let root_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(380.0))
            Height::Size(Length::Number(940.0))
            Space::Gap(Length::Number(12.0))
            Space::Padding(Edges::all(8.0))
        };
        view! {
            scroll {
                style: root_st
                { def_m }
                { capped_m }
                { zoom_m }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("frame");
    fn inspect_mermaid(host: &App, root_id: NodeId) -> (NodeId, Rect, Rect, Point) {
        host.get_scene().with_read(
            |tree: &SceneTree| {
                let root_b: Rect = tree.node_screen_bounds(root_id).unwrap_or_default();
                let mut stack: Vec<NodeId> = vec![root_id];
                while let Some(nid) = stack.pop() {
                    if let Some(node) = tree.get_node(nid) {
                        if !node.get_alive() || matches!(node.get_kind(), NodeKind::Portal) {
                            continue;
                        }
                        if matches!(node.get_kind(), NodeKind::ScrollView) {
                            let lb: LayoutBox = node.get_layout_box();
                            let mx: f32 = (lb.get_content_size().get_width()
                                - lb.get_content_bounds().get_width())
                            .max(0.0);
                            let my: f32 = (lb.get_content_size().get_height()
                                - lb.get_content_bounds().get_height())
                            .max(0.0);
                            let sb: Rect = tree.node_screen_bounds(nid).unwrap_or_default();
                            return (nid, root_b, sb, Point::new(mx, my));
                        }
                        for ch in tree.children_iter(nid).rev() {
                            stack.push(ch);
                        }
                    }
                }
                (NodeId::default(), root_b, Rect::default(), Point::default())
            },
            (
                NodeId::default(),
                Rect::default(),
                Rect::default(),
                Point::default(),
            ),
        )
    }
    let (def_sv, def_rb, def_sb, def_max): (NodeId, Rect, Rect, Point) =
        inspect_mermaid(&app, def_slot.get());
    let (def_mx, def_my): (f32, f32) = (def_max.get_x(), def_max.get_y());
    assert!(
        def_mx > 40.0 && def_my > 40.0,
        "default EuvMermaid without Height::Max must bound height and support 2D scroll: mx={def_mx}, my={def_my}"
    );
    assert!(
        def_sb.bottom() <= def_rb.bottom() + 0.5,
        "default EuvMermaid scroll viewport must not be clipped below root: scroll_bottom={}, root_bottom={}",
        def_sb.bottom(),
        def_rb.bottom()
    );
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(
            def_sb.get_x() + def_sb.get_width() * 0.5,
            def_sb.get_y() + def_sb.get_height() * 0.5,
        ),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(60.0, 60.0)));
    let _: FrameStats = app.step_frame().expect("scroll default mermaid");
    let def_off: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(def_sv)
                .expect("sv")
                .get_layout_box()
                .get_scroll_offset()
        },
        Point::default(),
    );
    assert!(
        def_off.get_x() > 20.0 && def_off.get_y() > 20.0,
        "default EuvMermaid wheel scroll must move both X and Y: {def_off:?}"
    );
    let (cap_sv, cap_rb, cap_sb, cap_max): (NodeId, Rect, Rect, Point) =
        inspect_mermaid(&app, capped_slot.get());
    let (cap_mx, cap_my): (f32, f32) = (cap_max.get_x(), cap_max.get_y());
    assert!(
        cap_rb.get_height() <= 201.0,
        "capped EuvMermaid root must respect Height::Max(200.0), got {}",
        cap_rb.get_height()
    );
    assert!(
        cap_sb.bottom() <= cap_rb.bottom() + 0.5,
        "capped EuvMermaid header must NOT push scroll viewport bottom below root: scroll_bottom={}, root_bottom={}",
        cap_sb.bottom(),
        cap_rb.bottom()
    );
    assert!(
        cap_mx > 40.0 && cap_my > 40.0,
        "capped EuvMermaid must support 2D scroll: mx={cap_mx}, my={cap_my}"
    );
    let _: NodeId = cap_sv;
    let zoom_in_pt: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                let mut stack: Vec<NodeId> = vec![zoom_slot.get()];
                while let Some(nid) = stack.pop() {
                    if let Some(node) = tree.get_node(nid) {
                        if !node.get_alive() || matches!(node.get_kind(), NodeKind::Portal) {
                            continue;
                        }
                        if node
                            .a11y_props_ref()
                            .is_some_and(|p: &A11yProps| p.get_label() == "Zoom In")
                            && let Some(b) = tree.node_screen_bounds(nid)
                        {
                            return Some(Point::new(
                                b.get_x() + b.get_width() * 0.5,
                                b.get_y() + b.get_height() * 0.5,
                            ));
                        }
                        for ch in tree.children_iter(nid) {
                            stack.push(ch);
                        }
                    }
                }
                None
            },
            None,
        )
        .expect("inline EuvMermaid must expose Zoom In button");
    for _ in 0..3_usize {
        let pe: PointerEvent = PointerEvent::mouse(zoom_in_pt.get_x(), zoom_in_pt.get_y());
        app.dispatch_window_event(WindowEvent::PointerMove(wid, pe));
        app.dispatch_window_event(WindowEvent::PointerDown(wid, pe));
        app.dispatch_window_event(WindowEvent::PointerUp(wid, pe));
        let _: FrameStats = app.step_frame().expect("zoom click");
    }
    let (z_sv, _, z_sb, z_max): (NodeId, Rect, Rect, Point) =
        inspect_mermaid(&app, zoom_slot.get());
    let (z_mx, z_my): (f32, f32) = (z_max.get_x(), z_max.get_y());
    assert!(
        z_mx > 40.0 && z_my > 20.0,
        "inline zoomed EuvMermaid must scroll in 2D: mx={z_mx}, my={z_my}"
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(
            z_sb.get_x() + z_sb.get_width() * 0.5,
            z_sb.get_y() + z_sb.get_height() * 0.5,
        ),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(40.0, 40.0)));
    let _: FrameStats = app.step_frame().expect("scroll zoomed mermaid");
    let z_off: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(z_sv)
                .expect("sv")
                .get_layout_box()
                .get_scroll_offset()
        },
        Point::default(),
    );
    assert!(
        z_off.get_x() > 15.0 && z_off.get_y() > 10.0,
        "inline zoomed EuvMermaid wheel scroll must move both X and Y: {z_off:?}"
    );
    ReactiveRuntime::reset();
}
