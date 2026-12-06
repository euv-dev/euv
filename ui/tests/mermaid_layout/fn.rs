use super::*;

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
    draw_mermaid_diagram(&diagram, bounds, &mut display_list, tokens);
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
    let nat: Size = measure_mermaid_diagram(diagram);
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
    let nat: Size = measure_mermaid_diagram(&diag);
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
    reset_reactive_runtime();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let src: &str = "flowchart LR\n    A[Client Request] --> B{Verify Signature}\n    B -->|Pass| C[(Ledger DB)]\n    B -->|Fail| D((Audit Sink))\n    C --> E([Done])\n    D --> E\n";
    let parsed: MermaidDiagram = parse_mermaid_diagram(src);
    let intrinsic: Size = measure_mermaid_diagram(&parsed);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(340, 560).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let mut app: App = App::headless(cfg).unwrap();
    let _: NodeId = app.mount(move || {
        let root_style: Style = style! {
            Width(Length::Percent(100.0))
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
    let nat: Size = measure_mermaid_diagram(&diag);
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
