use super::*;

/// Dispatches any parsed `MermaidDiagram` variant to its zero-overlap local-space vector layout engine.
///
/// # Arguments
///
/// - `&MermaidDiagram` - Parsed Mermaid diagram AST.
/// - `ThemeTokens` - Active theme tokens.
/// - `CodeThemePalette` - Resolved Eva palette.
///
/// # Returns
///
/// - `Vec<DrawCommand>` - Local-space diagram draw commands before viewport normalization.
#[must_use]
fn build_mermaid_local_commands(
    diagram: &MermaidDiagram,
    tokens: ThemeTokens,
    eva: CodeThemePalette,
) -> Vec<DrawCommand> {
    match diagram {
        MermaidDiagram::Flowchart(fc) | MermaidDiagram::State(fc) => {
            build_flowchart_commands(fc, tokens, eva)
        }
        MermaidDiagram::Sequence(seq) => build_sequence_commands(seq, tokens, eva),
        MermaidDiagram::Class(cls) => build_class_commands(cls, tokens, eva),
        MermaidDiagram::Er(er) => build_er_commands(er, tokens, eva),
        MermaidDiagram::Pie(pie) => build_pie_commands(pie, tokens, eva),
        MermaidDiagram::Gantt(gantt) => build_gantt_commands(gantt, tokens, eva),
        MermaidDiagram::Timeline(tl) => build_timeline_commands(tl, tokens, eva),
        MermaidDiagram::Mindmap(mm) => build_mindmap_commands(mm, tokens, eva),
        MermaidDiagram::XyChart(xy) => build_xychart_commands(xy, tokens, eva),
        MermaidDiagram::GitGraph(git) => build_gitgraph_commands(git, tokens, eva),
    }
}

/// Computes the exact intrinsic logical canvas `(width, height)` enclosing all primitives of `diagram` plus safe outer viewport margins.
///
/// # Arguments
///
/// - `&MermaidDiagram` - Parsed Mermaid diagram AST.
///
/// # Returns
///
/// - `Size` - Intrinsic logical canvas dimensions in pixels guaranteed to prevent clipping.
#[must_use]
pub(crate) fn measure_mermaid_diagram(diagram: &MermaidDiagram) -> Size {
    let tokens: ThemeTokens = ThemeTokens::default();
    let eva: CodeThemePalette = CodeThemePalette::resolve(tokens.get_mode());
    let local_cmds: Vec<DrawCommand> = build_mermaid_local_commands(diagram, tokens, eva);
    match mermaid_commands_union_bounds(&local_cmds) {
        Some(union_box) => Size::new(
            (union_box.get_width() + MERMAID_VIEWPORT_MARGIN * 2.0)
                .max(320.0)
                .ceil(),
            (union_box.get_height() + MERMAID_VIEWPORT_MARGIN * 2.0)
                .max(150.0)
                .ceil(),
        ),
        None => Size::new(360.0, 160.0),
    }
}

/// Renders a parsed `MermaidDiagram` directly onto `display_list` strictly inside logical `bounds` with zero overlaps and zero clipped primitives.
///
/// # Arguments
///
/// - `&MermaidDiagram` - Parsed Mermaid diagram AST.
/// - `Rect` - Target logical canvas bounds.
/// - `&mut DisplayList` - Active draw command buffer.
/// - `ThemeTokens` - Active theme tokens.
pub(crate) fn draw_mermaid_diagram(
    diagram: &MermaidDiagram,
    bounds: Rect,
    display_list: &mut DisplayList,
    tokens: ThemeTokens,
) {
    let eva: CodeThemePalette = CodeThemePalette::resolve(tokens.get_mode());
    display_list.push(DrawCommand::FillRoundedRect {
        rect: bounds,
        color: eva.get_background(),
        radius: CornerRadius::all(0.0),
        border: Border::default(),
    });
    let local_cmds: Vec<DrawCommand> = build_mermaid_local_commands(diagram, tokens, eva);
    mermaid_finalize_canvas(local_cmds, bounds, display_list);
}

/// Uniformly scales emitted Mermaid `DrawCommand` primitives around `origin` for crisp fullscreen zoom.
///
/// # Arguments
///
/// - `&mut [DrawCommand]` - Mutable emitted draw command slice.
/// - `Point` - Logical origin of the diagram canvas.
/// - `f32` - Uniform zoom multiplier (`1.0` leaves commands untouched).
pub(crate) fn scale_mermaid_display_list(commands: &mut [DrawCommand], origin: Point, zoom: f32) {
    if (zoom - 1.0).abs() <= 0.001 {
        return;
    }
    mermaid_transform_commands(commands, origin, origin, zoom);
}
