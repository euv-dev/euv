use super::*;

/// Strips trailing Mermaid `%%` comments outside quoted strings from a single line.
///
/// # Arguments
///
/// - `&str` - Raw Mermaid line slice.
///
/// # Returns
///
/// - `&str` - Line slice with any unquoted `%%` comment removed.
fn strip_mermaid_comment(line: &str) -> &str {
    let bytes: &[u8] = line.as_bytes();
    let mut in_quotes: bool = false;
    let mut idx: usize = 0;
    while idx < bytes.len() {
        let blue_val: u8 = bytes[idx];
        if blue_val == MERMAID_BYTE_DQUOTE {
            in_quotes = !in_quotes;
        } else if !in_quotes
            && blue_val == MERMAID_BYTE_PERCENT
            && idx + 1 < bytes.len()
            && bytes[idx + 1] == MERMAID_BYTE_PERCENT
        {
            return &line[..idx];
        }
        idx += 1;
    }
    line
}

/// Parses raw Mermaid source text into a structured `MermaidDiagram` AST covering flowchart, sequence, state, class, ER, pie, Gantt, timeline, mindmap, XY chart, and gitGraph diagrams.
///
/// # Arguments
///
/// - `&str` - Raw Mermaid diagram definition.
///
/// # Returns
///
/// - `MermaidDiagram` - Parsed diagram ready for native vector or SVG rendering.
#[must_use]
pub(crate) fn parse_mermaid_diagram(source: &str) -> MermaidDiagram {
    let raw_lines: Vec<&str> = source
        .lines()
        .map(strip_mermaid_comment)
        .filter(|line_item: &&str| !line_item.trim().is_empty())
        .collect();
    let lines: Vec<&str> = raw_lines
        .iter()
        .map(|left_val: &&str| left_val.trim())
        .collect();
    let header_low: String = lines
        .first()
        .map(|length_val: &&str| length_val.to_ascii_lowercase())
        .unwrap_or_default();
    if header_low.starts_with(MERMAID_KW_SEQUENCE) {
        MermaidDiagram::Sequence(parse_mermaid_sequence(&lines))
    } else if header_low.starts_with(MERMAID_KW_STATE) {
        MermaidDiagram::State(parse_mermaid_state(&lines))
    } else if header_low.starts_with(MERMAID_KW_CLASS) {
        MermaidDiagram::Class(parse_mermaid_class(&lines))
    } else if header_low.starts_with(MERMAID_KW_ER) {
        MermaidDiagram::Er(parse_mermaid_er(&lines))
    } else if header_low.starts_with(MERMAID_KW_PIE) {
        MermaidDiagram::Pie(parse_mermaid_pie(&lines))
    } else if header_low.starts_with(MERMAID_KW_GANTT) {
        MermaidDiagram::Gantt(parse_mermaid_gantt(&lines))
    } else if header_low.starts_with(MERMAID_KW_TIMELINE) {
        MermaidDiagram::Timeline(parse_mermaid_timeline(&lines))
    } else if header_low.starts_with(MERMAID_KW_MINDMAP) {
        MermaidDiagram::Mindmap(parse_mermaid_mindmap(&raw_lines))
    } else if header_low.starts_with(MERMAID_KW_XYCHART) {
        MermaidDiagram::XyChart(parse_mermaid_xychart(&lines))
    } else if header_low.starts_with(MERMAID_KW_GITGRAPH) {
        MermaidDiagram::GitGraph(parse_mermaid_gitgraph(&lines))
    } else {
        MermaidDiagram::Flowchart(parse_mermaid_flowchart(&lines))
    }
}

/// Returns the uppercase header badge label identifying the parsed Mermaid diagram variant.
///
/// # Arguments
///
/// - `&MermaidDiagram` - Parsed Mermaid diagram AST.
///
/// # Returns
///
/// - `&'static str` - Header badge string.
#[must_use]
pub(crate) fn mermaid_badge_label(diagram: &MermaidDiagram) -> &'static str {
    match diagram {
        MermaidDiagram::Flowchart(_) => MERMAID_BADGE_FLOWCHART,
        MermaidDiagram::Sequence(_) => MERMAID_BADGE_SEQUENCE,
        MermaidDiagram::State(_) => MERMAID_BADGE_STATE,
        MermaidDiagram::Class(_) => MERMAID_BADGE_CLASS,
        MermaidDiagram::Er(_) => MERMAID_BADGE_ER,
        MermaidDiagram::Pie(_) => MERMAID_BADGE_PIE,
        MermaidDiagram::Gantt(_) => MERMAID_BADGE_GANTT,
        MermaidDiagram::Timeline(_) => MERMAID_BADGE_TIMELINE,
        MermaidDiagram::Mindmap(_) => MERMAID_BADGE_MINDMAP,
        MermaidDiagram::XyChart(_) => MERMAID_BADGE_XYCHART,
        MermaidDiagram::GitGraph(_) => MERMAID_BADGE_GITGRAPH,
    }
}

/// Extracts an optional diagram title from a parsed Mermaid diagram.
///
/// # Arguments
///
/// - `&MermaidDiagram` - Parsed Mermaid diagram AST.
///
/// # Returns
///
/// - `String` - Diagram title or empty string.
#[must_use]
pub(crate) fn mermaid_diagram_title(diagram: &MermaidDiagram) -> String {
    match diagram {
        MermaidDiagram::Pie(pie) => pie.get_title().clone(),
        MermaidDiagram::Gantt(gantt) => gantt.get_title().clone(),
        MermaidDiagram::Timeline(tl) => tl.get_title().clone(),
        MermaidDiagram::XyChart(xy) => xy.get_title().clone(),
        _ => String::new(),
    }
}

/// Parses a CSS hex (`#rgb` / `#rrggbb`) or named Mermaid color token into a `Color`.
///
/// # Arguments
///
/// - `&str` - Color specification string.
///
/// # Returns
///
/// - `Option<Color>` - Parsed RGBA color when valid.
pub(crate) fn parse_mermaid_color(spec: &str) -> Option<Color> {
    let trimmed: &str = spec.trim().trim_end_matches(';');
    if let Some(hex) = trimmed.strip_prefix('#') {
        if !hex.is_ascii() {
            return None;
        }
        if hex.len() == 3 {
            let red_val: u8 = u8::from_str_radix(&hex[0..1], 16).ok()?;
            let green_val: u8 = u8::from_str_radix(&hex[1..2], 16).ok()?;
            let blue_val: u8 = u8::from_str_radix(&hex[2..3], 16).ok()?;
            return Some(Color::rgba(
                red_val * 17,
                green_val * 17,
                blue_val * 17,
                255,
            ));
        }
        if hex.len() == 6 {
            let rgb: u32 = u32::from_str_radix(hex, 16).ok()?;
            return Some(Color::hex(rgb));
        }
        return None;
    }
    let low: String = trimmed.to_ascii_lowercase();
    MERMAID_NAMED_COLORS
        .binary_search_by_key(&low.as_str(), |&(entry_index, _): &(&str, u32)| entry_index)
        .ok()
        .map(|idx: usize| Color::hex(MERMAID_NAMED_COLORS[idx].1))
}

/// Parses a comma-separated Mermaid CSS style rule list (`fill:#f9f,stroke:#333,color:#fff`).
///
/// # Arguments
///
/// - `&str` - Raw style specification string.
///
/// # Returns
///
/// - `(Option<String>, Option<String>, Option<String>)` - `(fill, stroke, text_color)`.
fn parse_mermaid_style_props(raw: &str) -> (Option<String>, Option<String>, Option<String>) {
    let mut fill: Option<String> = None;
    let mut stroke: Option<String> = None;
    let mut text_color: Option<String> = None;
    for part in raw.split(',') {
        if let Some((entry_index, item_val)) = part.split_once(':') {
            let key: String = entry_index.trim().to_ascii_lowercase();
            let val: String = item_val.trim().trim_matches('"').to_string();
            if val.is_empty() {
                continue;
            }
            if key == MERMAID_CSS_FILL {
                fill = Some(val);
            } else if key == MERMAID_CSS_STROKE {
                stroke = Some(val);
            } else if key == MERMAID_CSS_COLOR {
                text_color = Some(val);
            }
        }
    }
    (fill, stroke, text_color)
}

/// Parses a Mermaid direction keyword (`TD`, `TB`, `BT`, `LR`, `RL`) into `MermaidFlowDirection`.
///
/// # Arguments
///
/// - `&str` - Direction token.
///
/// # Returns
///
/// - `MermaidFlowDirection` - Resolved layout axis.
fn parse_flow_direction(tok: &str) -> MermaidFlowDirection {
    match tok.trim().to_ascii_uppercase().as_str() {
        "LR" => MermaidFlowDirection::LeftRight,
        "RL" => MermaidFlowDirection::RightLeft,
        "BT" => MermaidFlowDirection::BottomTop,
        _ => MermaidFlowDirection::TopDown,
    }
}

/// Parses a `flowchart` / `graph` Mermaid block including nested subgraphs, all 14 shapes, chained and multi-node `&` edges, `classDef`/`class`/`:::`/`style`, and `click` directives.
///
/// # Arguments
///
/// - `&[&str]` - Trimmed non-empty Mermaid lines.
///
/// # Returns
///
/// - `MermaidFlowchart` - Parsed flowchart structure.
fn parse_mermaid_flowchart(lines: &[&str]) -> MermaidFlowchart {
    let mut chart: MermaidFlowchart = MermaidFlowchart::default();
    let mut start_idx: usize = 0;
    if let Some(first) = lines.first() {
        let low: String = first.to_ascii_lowercase();
        if low.starts_with(MERMAID_KW_FLOWCHART) || low.starts_with(MERMAID_KW_GRAPH) {
            let dir_tok: &str = first.split_whitespace().nth(1).unwrap_or("TD");
            chart.set_direction(parse_flow_direction(dir_tok));
            start_idx = 1;
        }
    }
    let mut sg_stack: Vec<usize> = Vec::new();
    for raw_line in lines.iter().skip(start_idx) {
        let line: &str = raw_line.trim().trim_end_matches(';');
        if line.is_empty() {
            continue;
        }
        let low: String = line.to_ascii_lowercase();
        if low.starts_with(MERMAID_KW_SUBGRAPH) {
            let rest: &str = line[MERMAID_KW_SUBGRAPH.len()..].trim();
            let (sg_id, title): (String, String) = if let Some(lb) = rest.find('[')
                && let Some(rb) = rest.rfind(']')
                && rb > lb
            {
                let id_part: String = rest[..lb].trim().to_string();
                let title_part: String = rest[lb + 1..rb].trim().trim_matches('"').to_string();
                let resolved_id: String = if id_part.is_empty() {
                    title_part.clone()
                } else {
                    id_part
                };
                (resolved_id, title_part)
            } else {
                let clean: String = rest.trim_matches('"').to_string();
                (clean.clone(), clean)
            };
            let parent: Option<usize> = sg_stack.last().copied();
            let idx: usize = chart.get_subgraphs().len();
            let mut sg: MermaidSubgraph = MermaidSubgraph::new(title);
            sg.set_id(sg_id).set_parent(parent);
            chart.get_mut_subgraphs().push(sg);
            sg_stack.push(idx);
            continue;
        }
        if low == MERMAID_KW_END {
            let _: Option<usize> = sg_stack.pop();
            continue;
        }
        if low.starts_with(MERMAID_KW_DIRECTION) {
            let dir_val: MermaidFlowDirection =
                parse_flow_direction(&line[MERMAID_KW_DIRECTION.len()..]);
            if let Some(&sg_idx) = sg_stack.last() {
                chart.get_mut_subgraphs()[sg_idx].set_direction(Some(dir_val));
            } else {
                chart.set_direction(dir_val);
            }
            continue;
        }
        if low.starts_with(MERMAID_KW_CLASSDEF) {
            let rest: &str = line[MERMAID_KW_CLASSDEF.len()..].trim();
            if let Some((cls_name, props)) = rest.split_once(char::is_whitespace) {
                let (fill, stroke, text_color): (Option<String>, Option<String>, Option<String>) =
                    parse_mermaid_style_props(props);
                chart.get_mut_class_defs().push(MermaidClassDef::new(
                    cls_name.trim().to_string(),
                    fill,
                    stroke,
                    text_color,
                ));
            }
            continue;
        }
        if low.starts_with(MERMAID_KW_CLASS_DECL) {
            let rest: &str = line[MERMAID_KW_CLASS_DECL.len()..].trim();
            let mut parts: Vec<&str> = rest.split_whitespace().collect();
            if parts.len() >= 2 {
                let cls_name: String = parts.pop().unwrap_or("").trim().to_string();
                let nodes_joined: String = parts.join(" ");
                for raw_id in nodes_joined.split(',') {
                    let nid: &str = raw_id.trim();
                    if !nid.is_empty() {
                        let resolved: String =
                            register_flow_node(&mut chart, nid, sg_stack.last().copied());
                        if let Some(node) = chart.get_mut_nodes().iter_mut().find(
                            |item_count: &&mut MermaidFlowNode| {
                                item_count.get_id().as_str() == resolved.as_str()
                            },
                        ) && !node.get_classes().contains(&cls_name)
                        {
                            node.get_mut_classes().push(cls_name.clone());
                        }
                    }
                }
            }
            continue;
        }
        if low.starts_with(MERMAID_KW_STYLE) {
            let rest: &str = line[MERMAID_KW_STYLE.len()..].trim();
            if let Some((nid, props)) = rest.split_once(char::is_whitespace) {
                let (fill, stroke, text_color): (Option<String>, Option<String>, Option<String>) =
                    parse_mermaid_style_props(props);
                let resolved: String =
                    register_flow_node(&mut chart, nid.trim(), sg_stack.last().copied());
                if let Some(node) =
                    chart
                        .get_mut_nodes()
                        .iter_mut()
                        .find(|node_entry: &&mut MermaidFlowNode| {
                            node_entry.get_id().as_str() == resolved.as_str()
                        })
                {
                    if fill.is_some() {
                        node.set_fill(fill);
                    }
                    if stroke.is_some() {
                        node.set_stroke(stroke);
                    }
                    if text_color.is_some() {
                        node.set_text_color(text_color);
                    }
                }
            }
            continue;
        }
        if low.starts_with(MERMAID_KW_CLICK) {
            let rest: &str = line[MERMAID_KW_CLICK.len()..].trim();
            let mut toks: Vec<&str> = rest.split_whitespace().collect();
            if toks.len() >= 2 {
                let nid: &str = toks.remove(0);
                let target: String = toks
                    .first()
                    .copied()
                    .unwrap_or("")
                    .trim_matches('"')
                    .to_string();
                let resolved: String =
                    register_flow_node(&mut chart, nid, sg_stack.last().copied());
                if let Some(node) =
                    chart
                        .get_mut_nodes()
                        .iter_mut()
                        .find(|normal_vec: &&mut MermaidFlowNode| {
                            normal_vec.get_id().as_str() == resolved.as_str()
                        })
                {
                    node.set_click_url(Some(target));
                }
            }
            continue;
        }
        if low.starts_with(MERMAID_KW_LINKSTYLE) {
            continue;
        }
        let active_sg: Option<usize> = sg_stack.last().copied();
        let chain: Vec<(String, Option<(MermaidEdgeStyle, String)>)> = parse_flow_edge_chain(line);
        if chain.len() >= 2 {
            for win_idx in 0..(chain.len() - 1) {
                let lhs_group: &str = chain[win_idx].0.as_str();
                let rhs_group: &str = chain[win_idx + 1].0.as_str();
                let (style, label): (MermaidEdgeStyle, String) = chain[win_idx]
                    .1
                    .clone()
                    .unwrap_or((MermaidEdgeStyle::Solid, String::new()));
                let lhs_nodes: Vec<String> = split_amp_nodes(lhs_group)
                    .into_iter()
                    .map(|tok: &str| register_flow_node(&mut chart, tok, active_sg))
                    .filter(|id: &String| !id.is_empty())
                    .collect();
                let rhs_nodes: Vec<String> = split_amp_nodes(rhs_group)
                    .into_iter()
                    .map(|tok: &str| register_flow_node(&mut chart, tok, active_sg))
                    .filter(|id: &String| !id.is_empty())
                    .collect();
                for from_id in lhs_nodes.iter() {
                    for to_id in rhs_nodes.iter() {
                        chart.get_mut_edges().push(MermaidFlowEdge::new(
                            from_id.clone(),
                            to_id.clone(),
                            label.clone(),
                            style,
                        ));
                    }
                }
            }
        } else {
            for tok in split_amp_nodes(line) {
                let _: String = register_flow_node(&mut chart, tok, active_sg);
            }
        }
    }
    apply_flowchart_class_defs(&mut chart);
    chart
}

/// Applies resolved `classDef` fill, stroke, and text color overrides onto nodes referencing those classes.
///
/// # Arguments
///
/// - `&mut MermaidFlowchart` - Flowchart whose nodes inherit declared `classDef` properties.
fn apply_flowchart_class_defs(chart: &mut MermaidFlowchart) {
    let defs: Vec<MermaidClassDef> = chart.get_class_defs().clone();
    if defs.is_empty() {
        return;
    }
    for node in chart.get_mut_nodes().iter_mut() {
        let cls_list: Vec<String> = node.get_classes().clone();
        for cls_name in cls_list.iter() {
            if let Some(def) = defs.iter().find(|delta_val: &&MermaidClassDef| {
                delta_val.get_name().as_str() == cls_name.as_str()
            }) {
                if node.try_get_fill().is_none() && def.try_get_fill().is_some() {
                    node.set_fill(def.try_get_fill().clone());
                }
                if node.try_get_stroke().is_none() && def.try_get_stroke().is_some() {
                    node.set_stroke(def.try_get_stroke().clone());
                }
                if node.try_get_text_color().is_none() && def.try_get_text_color().is_some() {
                    node.set_text_color(def.try_get_text_color().clone());
                }
            }
        }
    }
}

/// Splits a flowchart multi-node group on top-level `&` tokens outside quotes and shape delimiters.
///
/// # Arguments
///
/// - `&str` - Node group slice (for example `"A[One] & B[Two]"`).
///
/// # Returns
///
/// - `Vec<&str>` - Trimmed individual node declaration slices.
fn split_amp_nodes(group: &str) -> Vec<&str> {
    let bytes: &[u8] = group.as_bytes();
    let mut parts: Vec<&str> = Vec::new();
    let mut in_quotes: bool = false;
    let mut depth_sq: usize = 0;
    let mut depth_par: usize = 0;
    let mut depth_cur: usize = 0;
    let mut start: usize = 0;
    for (idx, &blue_val) in bytes.iter().enumerate() {
        if blue_val == MERMAID_BYTE_DQUOTE {
            in_quotes = !in_quotes;
        } else if !in_quotes {
            match blue_val {
                MERMAID_BYTE_LBRACKET => depth_sq += 1,
                MERMAID_BYTE_RBRACKET => depth_sq = depth_sq.saturating_sub(1),
                MERMAID_BYTE_LPAREN => depth_par += 1,
                MERMAID_BYTE_RPAREN => depth_par = depth_par.saturating_sub(1),
                MERMAID_BYTE_LBRACE => depth_cur += 1,
                MERMAID_BYTE_RBRACE => depth_cur = depth_cur.saturating_sub(1),
                MERMAID_BYTE_AMP if depth_sq == 0 && depth_par == 0 && depth_cur == 0 => {
                    let seg: &str = group[start..idx].trim();
                    if !seg.is_empty() {
                        parts.push(seg);
                    }
                    start = idx + 1;
                }
                _ => {}
            }
        }
    }
    let tail: &str = group[start..].trim();
    if !tail.is_empty() {
        parts.push(tail);
    }
    parts
}

/// Attempts to match a Mermaid flowchart edge operator starting at `slice` and returns `(consumed_bytes, style, label)`.
///
/// # Arguments
///
/// - `&str` - Remaining flowchart line slice positioned at a top-level boundary.
///
/// # Returns
///
/// - `Option<(usize, MermaidEdgeStyle, String)>` - Matched operator byte length, resolved style, and optional label.
fn match_flow_edge_op(slice: &str) -> Option<(usize, MermaidEdgeStyle, String)> {
    let inline_patterns: [(&str, &str, MermaidEdgeStyle); 6] = [
        ("-. ", " .->", MermaidEdgeStyle::Dashed),
        ("-. ", " .-", MermaidEdgeStyle::DashedPlain),
        ("== ", " ==>", MermaidEdgeStyle::Thick),
        ("== ", " ===", MermaidEdgeStyle::ThickPlain),
        ("-- ", " -->", MermaidEdgeStyle::Solid),
        ("-- ", " ---", MermaidEdgeStyle::Plain),
    ];
    for (open, close, style) in inline_patterns.into_iter() {
        if let Some(after_open) = slice.strip_prefix(open)
            && let Some(close_pos) = after_open.find(close)
        {
            let text_value: String = after_open[..close_pos].trim().to_string();
            let consumed: usize = open.len() + close_pos + close.len();
            return Some((consumed, style, text_value));
        }
    }
    let direct_ops: [(&str, MermaidEdgeStyle); 14] = [
        ("<-.->", MermaidEdgeStyle::DashedBidir),
        ("<-->", MermaidEdgeStyle::Bidir),
        ("<==>", MermaidEdgeStyle::ThickBidir),
        ("o--o", MermaidEdgeStyle::CircleBoth),
        ("x--x", MermaidEdgeStyle::CrossBoth),
        ("-.->", MermaidEdgeStyle::Dashed),
        ("-.-", MermaidEdgeStyle::DashedPlain),
        ("==>", MermaidEdgeStyle::Thick),
        ("===", MermaidEdgeStyle::ThickPlain),
        ("-->", MermaidEdgeStyle::Solid),
        ("---", MermaidEdgeStyle::Plain),
        ("--o", MermaidEdgeStyle::CircleEnd),
        ("--x", MermaidEdgeStyle::CrossEnd),
        ("->", MermaidEdgeStyle::Solid),
    ];
    for (op, style) in direct_ops.into_iter() {
        if let Some(after) = slice.strip_prefix(op) {
            let trimmed_after: &str = after.trim_start();
            let ws_len: usize = after.len() - trimmed_after.len();
            if let Some(after_pipe) = trimmed_after.strip_prefix('|')
                && let Some(end_pipe) = after_pipe.find('|')
            {
                let label_str: String = after_pipe[..end_pipe].trim().to_string();
                let consumed: usize = op.len() + ws_len + 1 + end_pipe + 1;
                return Some((consumed, style, label_str));
            }
            return Some((op.len(), style, String::new()));
        }
    }
    None
}

/// Parses a chained flowchart statement (`A --> B -->|ok| C`) into an ordered sequence of node groups and edge operators.
///
/// # Arguments
///
/// - `&str` - Single flowchart statement line.
///
/// # Returns
///
/// - `Vec<(String, Option<(MermaidEdgeStyle, String)>)>` - Ordered `(node_group, outgoing_edge)` pairs.
fn parse_flow_edge_chain(line: &str) -> Vec<(String, Option<(MermaidEdgeStyle, String)>)> {
    let bytes: &[u8] = line.as_bytes();
    let mut out: Vec<(String, Option<(MermaidEdgeStyle, String)>)> = Vec::new();
    let mut in_quotes: bool = false;
    let mut depth_sq: usize = 0;
    let mut depth_par: usize = 0;
    let mut depth_cur: usize = 0;
    let mut seg_start: usize = 0;
    let mut idx: usize = 0;
    while idx < bytes.len() {
        let blue_val: u8 = bytes[idx];
        if blue_val == MERMAID_BYTE_DQUOTE {
            in_quotes = !in_quotes;
            idx += 1;
            continue;
        }
        if !in_quotes {
            if depth_sq == 0
                && depth_par == 0
                && depth_cur == 0
                && idx > seg_start
                && blue_val.is_ascii()
                && let Some((op_len, style, label_text)) = match_flow_edge_op(&line[idx..])
            {
                let lhs: String = line[seg_start..idx].trim().to_string();
                if !lhs.is_empty() {
                    out.push((lhs, Some((style, label_text))));
                    idx += op_len;
                    seg_start = idx;
                    continue;
                }
            }
            match blue_val {
                MERMAID_BYTE_LBRACKET => depth_sq += 1,
                MERMAID_BYTE_RBRACKET => depth_sq = depth_sq.saturating_sub(1),
                MERMAID_BYTE_LPAREN => depth_par += 1,
                MERMAID_BYTE_RPAREN => depth_par = depth_par.saturating_sub(1),
                MERMAID_BYTE_LBRACE => depth_cur += 1,
                MERMAID_BYTE_RBRACE => depth_cur = depth_cur.saturating_sub(1),
                _ => {}
            }
        }
        idx += 1;
    }
    let tail: String = line[seg_start..].trim().to_string();
    if !tail.is_empty() {
        out.push((tail, None));
    }
    out
}

/// Parses a node token (`A[Label]`, `B(Label)`, `C{Label}`, `D([Label])`, `E[(DB)]`, `F[[Sub]]`, `G(((DC)))`, `H{{Hex}}`, `I[/Para/]`, etc. plus `:::class`) and registers or updates it inside `chart`.
///
/// # Arguments
///
/// - `&mut MermaidFlowchart` - Mutable destination flowchart.
/// - `&str` - Raw node token string.
/// - `Option<usize>` - Active enclosing subgraph index.
///
/// # Returns
///
/// - `String` - Normalized node identifier.
fn register_flow_node(chart: &mut MermaidFlowchart, raw: &str, subgraph: Option<usize>) -> String {
    let trimmed: &str = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let (id, label, shape, explicit, classes): (
        String,
        String,
        MermaidNodeShape,
        bool,
        Vec<String>,
    ) = parse_flow_node_token(trimmed);
    if id.is_empty() {
        return String::new();
    }
    if let Some(existing) = chart
        .get_mut_nodes()
        .iter_mut()
        .find(|item_count: &&mut MermaidFlowNode| item_count.get_id().as_str() == id.as_str())
    {
        if explicit {
            existing.set_label(label);
            existing.set_shape(shape);
        }
        if existing.get_subgraph().is_none() && subgraph.is_some() {
            existing.set_subgraph(subgraph);
        }
        for cls in classes.into_iter() {
            if !existing.get_classes().contains(&cls) {
                existing.get_mut_classes().push(cls);
            }
        }
        return id;
    }
    let mut node: MermaidFlowNode = MermaidFlowNode::new(id.clone(), label, shape, subgraph);
    node.set_classes(classes);
    chart.get_mut_nodes().push(node);
    id
}

/// Parses a single flowchart node declaration into `(id, label, shape, has_explicit_label, inline_classes)`.
///
/// # Arguments
///
/// - `&str` - Trimmed node token.
///
/// # Returns
///
/// - `(String, String, MermaidNodeShape, bool, Vec<String>)` - Parsed node identifier, label, geometric shape, explicit-shape flag, and attached `:::` class names.
fn parse_flow_node_token(token: &str) -> (String, String, MermaidNodeShape, bool, Vec<String>) {
    let mut classes: Vec<String> = Vec::new();
    let base_tok: &str = if let Some(sep_idx) = token.rfind(MERMAID_CLASS_SEP) {
        let cls_part: &str = token[sep_idx + MERMAID_CLASS_SEP.len()..].trim();
        for cls in cls_part.split(',') {
            let text_value: &str = cls.trim();
            if !text_value.is_empty() {
                classes.push(text_value.to_string());
            }
        }
        token[..sep_idx].trim()
    } else {
        token
    };
    let shapes: [(&str, &str, MermaidNodeShape); 14] = [
        ("(((", ")))", MermaidNodeShape::DoubleCircle),
        ("((", "))", MermaidNodeShape::Circle),
        ("([", "])", MermaidNodeShape::Stadium),
        ("[[", "]]", MermaidNodeShape::Subroutine),
        ("[(", ")]", MermaidNodeShape::Cylinder),
        ("{{", "}}", MermaidNodeShape::Hexagon),
        ("[/", "/]", MermaidNodeShape::Parallelogram),
        ("[\\", "\\]", MermaidNodeShape::ParallelogramAlt),
        ("[/", "\\]", MermaidNodeShape::Trapezoid),
        ("[\\", "/]", MermaidNodeShape::TrapezoidAlt),
        (">", "]", MermaidNodeShape::Asymmetric),
        ("[", "]", MermaidNodeShape::Box),
        ("(", ")", MermaidNodeShape::Rounded),
        ("{", "}", MermaidNodeShape::Diamond),
    ];
    if let Some(open_idx) = base_tok.find(['[', '(', '{', '>']) {
        let (raw_id, body): (&str, &str) = base_tok.split_at(open_idx);
        for (open, close, shape) in shapes {
            if let Some(inner) = body.strip_prefix(open)
                && let Some(raw_label) = inner.strip_suffix(close)
            {
                let id: &str = raw_id.trim();
                let label: &str = raw_label.trim().trim_matches('"');
                let resolved_id: &str = if id.is_empty() { label } else { id };
                return (
                    resolved_id.to_string(),
                    label.to_string(),
                    shape,
                    true,
                    classes,
                );
            }
        }
    }
    let clean: String = base_tok.trim_matches('"').to_string();
    (clean.clone(), clean, MermaidNodeShape::Box, false, classes)
}

/// Parses a Mermaid `sequenceDiagram` block including actors, aliases, autonumber, all arrow variants, activations, notes, and nested control blocks.
///
/// # Arguments
///
/// - `&[&str]` - Trimmed non-empty Mermaid lines.
///
/// # Returns
///
/// - `MermaidSequence` - Parsed participants, messages, activations, and nested blocks.
fn parse_mermaid_sequence(lines: &[&str]) -> MermaidSequence {
    let mut seq: MermaidSequence = MermaidSequence::default();
    let mut active_stacks: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut block_stack: Vec<MermaidSeqBlock> = Vec::new();
    for raw in lines.iter().skip(1) {
        let line: &str = raw.trim();
        let low: String = line.to_ascii_lowercase();
        if low == MERMAID_KW_AUTONUMBER {
            seq.set_autonumber(true);
            continue;
        }
        if low.starts_with(MERMAID_KW_PARTICIPANT) || low.starts_with(MERMAID_KW_ACTOR) {
            let is_actor: bool = low.starts_with(MERMAID_KW_ACTOR);
            let prefix_len: usize = if is_actor {
                MERMAID_KW_ACTOR.len()
            } else {
                MERMAID_KW_PARTICIPANT.len()
            };
            let rest: &str = line[prefix_len..].trim();
            let (id, label): (String, String) =
                if let Some((alpha_val, blue_val)) = rest.split_once(MERMAID_ALIAS_SEP) {
                    (alpha_val.trim().to_string(), blue_val.trim().to_string())
                } else {
                    (rest.to_string(), rest.to_string())
                };
            let _: usize = ensure_seq_participant(&mut seq, &id, Some(&label), is_actor);
            continue;
        }
        if low.starts_with(MERMAID_KW_ACTIVATE) {
            let pid: &str = line[MERMAID_KW_ACTIVATE.len()..].trim();
            let p_idx: usize = ensure_seq_participant(&mut seq, pid, None, false);
            let row: usize = seq.get_messages().len();
            active_stacks.entry(p_idx).or_default().push(row);
            continue;
        }
        if low.starts_with(MERMAID_KW_DEACTIVATE) {
            let pid: &str = line[MERMAID_KW_DEACTIVATE.len()..].trim();
            let p_idx: usize = ensure_seq_participant(&mut seq, pid, None, false);
            let end_row: usize = seq.get_messages().len().saturating_sub(1);
            if let Some(start_row) = active_stacks.get_mut(&p_idx).and_then(Vec::pop) {
                seq.get_mut_activations().push(MermaidSeqActivation::new(
                    p_idx,
                    start_row,
                    end_row.max(start_row),
                ));
            }
            continue;
        }
        if let Some((b_kind, b_lbl)) = parse_seq_block_open(line, &low) {
            let start_row: usize = seq.get_messages().len();
            let depth: usize = block_stack.len();
            block_stack.push(MermaidSeqBlock::new(
                b_kind,
                b_lbl,
                start_row,
                start_row,
                depth,
                Vec::new(),
            ));
            continue;
        }
        if low == MERMAID_KW_ELSE
            || low.starts_with("else ")
            || low == MERMAID_KW_AND
            || low.starts_with("and ")
            || low == MERMAID_KW_OPTION
            || low.starts_with("option ")
        {
            let div_lbl: String = line
                .split_once(char::is_whitespace)
                .map(|(_, text_value): (&str, &str)| text_value.trim().to_string())
                .unwrap_or_default();
            let row_idx: usize = seq.get_messages().len();
            if let Some(top) = block_stack.last_mut() {
                top.get_mut_dividers()
                    .push(MermaidSeqBlockDivider::new(row_idx, div_lbl));
            }
            continue;
        }
        if low == MERMAID_KW_END {
            if let Some(mut blk) = block_stack.pop() {
                let end_row: usize = seq
                    .get_messages()
                    .len()
                    .saturating_sub(1)
                    .max(blk.get_start_row());
                blk.set_end_row(end_row);
                seq.get_mut_blocks().push(blk);
            }
            continue;
        }
        if low.starts_with(MERMAID_KW_NOTE) {
            if let Some((hdr, text)) = line.split_once(':') {
                let hdr_after: &str = hdr[MERMAID_KW_NOTE.len()..].trim();
                let hdr_low: String = hdr_after.to_ascii_lowercase();
                let (placement, target_spec): (MermaidSeqNotePlacement, &str) =
                    if hdr_low.starts_with(MERMAID_NOTE_LEFT_OF) {
                        (
                            MermaidSeqNotePlacement::LeftOf,
                            hdr_after[MERMAID_NOTE_LEFT_OF.len()..].trim(),
                        )
                    } else if hdr_low.starts_with(MERMAID_NOTE_RIGHT_OF) {
                        (
                            MermaidSeqNotePlacement::RightOf,
                            hdr_after[MERMAID_NOTE_RIGHT_OF.len()..].trim(),
                        )
                    } else if hdr_low.starts_with(MERMAID_NOTE_OVER) {
                        (
                            MermaidSeqNotePlacement::Over,
                            hdr_after[MERMAID_NOTE_OVER.len()..].trim(),
                        )
                    } else {
                        (MermaidSeqNotePlacement::Over, hdr_after)
                    };
                let (from_i, to_i): (usize, usize) =
                    if let Some((first_val, byte_val)) = target_spec.split_once(',') {
                        (
                            ensure_seq_participant(&mut seq, first_val.trim(), None, false),
                            ensure_seq_participant(&mut seq, byte_val.trim(), None, false),
                        )
                    } else if !target_spec.is_empty() {
                        let idx: usize = ensure_seq_participant(&mut seq, target_spec, None, false);
                        (idx, idx)
                    } else {
                        (0, 0)
                    };
                let mut note_msg: MermaidSequenceMessage = MermaidSequenceMessage::new(
                    from_i,
                    to_i,
                    text.trim().to_string(),
                    MermaidEdgeStyle::Solid,
                    true,
                );
                note_msg.set_note_placement(placement);
                seq.get_mut_messages().push(note_msg);
            }
            continue;
        }
        let seq_ops: [(&str, MermaidEdgeStyle); 8] = [
            ("-->>", MermaidEdgeStyle::Dashed),
            ("->>", MermaidEdgeStyle::Solid),
            ("--x", MermaidEdgeStyle::DashedCrossArrow),
            ("-x", MermaidEdgeStyle::CrossArrow),
            ("--)", MermaidEdgeStyle::DashedAsyncArrow),
            ("-)", MermaidEdgeStyle::AsyncArrow),
            ("-->", MermaidEdgeStyle::DashedOpenArrow),
            ("->", MermaidEdgeStyle::OpenArrow),
        ];
        for (op, style) in seq_ops.into_iter() {
            if let Some(pos) = line.find(op) {
                let lhs: &str = line[..pos].trim();
                let rhs_all: &str = line[pos + op.len()..].trim();
                let (rhs_raw, msg): (&str, &str) = match rhs_all.split_once(':') {
                    Some((red_val, matrix_elems)) => (red_val.trim(), matrix_elems.trim()),
                    None => (rhs_all, ""),
                };
                let activate_target: bool = rhs_raw.starts_with('+');
                let deactivate_source: bool = rhs_raw.starts_with('-');
                let rhs: &str = rhs_raw.trim_start_matches(['+', '-']).trim();
                if !lhs.is_empty() && !rhs.is_empty() {
                    let from_idx: usize = ensure_seq_participant(&mut seq, lhs, None, false);
                    let to_idx: usize = ensure_seq_participant(&mut seq, rhs, None, false);
                    let row_idx: usize = seq.get_messages().len();
                    seq.get_mut_messages().push(MermaidSequenceMessage::new(
                        from_idx,
                        to_idx,
                        msg.to_string(),
                        style,
                        false,
                    ));
                    if activate_target {
                        active_stacks.entry(to_idx).or_default().push(row_idx);
                    }
                    if deactivate_source
                        && let Some(start_row) = active_stacks.get_mut(&from_idx).and_then(Vec::pop)
                    {
                        seq.get_mut_activations().push(MermaidSeqActivation::new(
                            from_idx,
                            start_row,
                            row_idx.max(start_row),
                        ));
                    }
                }
                break;
            }
        }
    }
    let last_row: usize = seq.get_messages().len().saturating_sub(1);
    for (p_idx, stack) in active_stacks.into_iter() {
        for start_row in stack.into_iter() {
            seq.get_mut_activations().push(MermaidSeqActivation::new(
                p_idx,
                start_row,
                last_row.max(start_row),
            ));
        }
    }
    while let Some(mut blk) = block_stack.pop() {
        blk.set_end_row(last_row.max(blk.get_start_row()));
        seq.get_mut_blocks().push(blk);
    }
    seq
}

/// Recognizes opening keywords for `sequenceDiagram` control-flow fragment blocks.
///
/// # Arguments
///
/// - `&str` - Original trimmed line.
/// - `&str` - Lowercased trimmed line.
///
/// # Returns
///
/// - `Option<(MermaidSeqBlockKind, String)>` - Block kind and header caption when matched.
fn parse_seq_block_open(line: &str, low: &str) -> Option<(MermaidSeqBlockKind, String)> {
    let table: [(&str, MermaidSeqBlockKind); 7] = [
        (MERMAID_KW_LOOP, MermaidSeqBlockKind::Loop),
        (MERMAID_KW_ALT, MermaidSeqBlockKind::Alt),
        (MERMAID_KW_OPT, MermaidSeqBlockKind::Opt),
        (MERMAID_KW_PAR, MermaidSeqBlockKind::Par),
        (MERMAID_KW_CRITICAL, MermaidSeqBlockKind::Critical),
        (MERMAID_KW_BREAK, MermaidSeqBlockKind::Break),
        (MERMAID_KW_RECT, MermaidSeqBlockKind::Rect),
    ];
    for (kw, kind) in table.into_iter() {
        if low.starts_with(kw) {
            return Some((kind, line[kw.len()..].trim().to_string()));
        }
    }
    None
}

/// Ensures participant `id` exists inside `seq`, returning its column index.
///
/// # Arguments
///
/// - `&mut MermaidSequence` - Sequence diagram builder.
/// - `&str` - Participant identifier.
/// - `Option<&str>` - Optional explicit display alias.
/// - `bool` - Whether declared via `actor`.
///
/// # Returns
///
/// - `usize` - Zero-based participant index.
fn ensure_seq_participant(
    seq: &mut MermaidSequence,
    id: &str,
    label: Option<&str>,
    is_actor: bool,
) -> usize {
    if let Some(pos) = seq
        .get_participants()
        .iter()
        .position(|(pid, _): &(String, String)| pid.as_str() == id)
    {
        if let Some(label_text) = label {
            seq.get_mut_participants()[pos].1 = label_text.to_string();
        }
        if is_actor && pos < seq.get_actor_flags().len() {
            seq.get_mut_actor_flags()[pos] = true;
        }
        return pos;
    }
    let idx: usize = seq.get_participants().len();
    let display: String = label.unwrap_or(id).to_string();
    seq.get_mut_participants().push((id.to_string(), display));
    seq.get_mut_actor_flags().push(is_actor);
    idx
}

/// Parses a Mermaid `stateDiagram` / `stateDiagram-v2` block including composite nested states, `<<fork>>`/`<<join>>`/`<<choice>>`, and state notes.
///
/// # Arguments
///
/// - `&[&str]` - Trimmed non-empty Mermaid lines.
///
/// # Returns
///
/// - `MermaidFlowchart` - Parsed state transition graph.
fn parse_mermaid_state(lines: &[&str]) -> MermaidFlowchart {
    let mut chart: MermaidFlowchart = MermaidFlowchart::default();
    let mut terminal_counter: usize = 0;
    let mut note_counter: usize = 0;
    let mut sg_stack: Vec<usize> = Vec::new();
    let mut pending_note: Option<(String, Vec<String>)> = None;
    for raw in lines.iter().skip(1) {
        let line: &str = raw.trim();
        let low: String = line.to_ascii_lowercase();
        if let Some((ref target, ref mut body)) = pending_note {
            if low == MERMAID_END_NOTE {
                let target_id: String = target.clone();
                let note_txt: String = body.join(" ");
                pending_note = None;
                attach_state_note(
                    &mut chart,
                    &target_id,
                    note_txt,
                    sg_stack.last().copied(),
                    &mut note_counter,
                );
            } else {
                body.push(line.to_string());
            }
            continue;
        }
        if line == "}" {
            let _: Option<usize> = sg_stack.pop();
            continue;
        }
        if low.starts_with(MERMAID_KW_DIRECTION) {
            let dir_val: MermaidFlowDirection =
                parse_flow_direction(&line[MERMAID_KW_DIRECTION.len()..]);
            if let Some(&sg_idx) = sg_stack.last() {
                chart.get_mut_subgraphs()[sg_idx].set_direction(Some(dir_val));
            } else {
                chart.set_direction(dir_val);
            }
            continue;
        }
        if low.starts_with(MERMAID_KW_NOTE) {
            let after: &str = line[MERMAID_KW_NOTE.len()..].trim();
            let after_low: String = after.to_ascii_lowercase();
            let target_raw: &str = if after_low.starts_with(MERMAID_NOTE_LEFT_OF) {
                after[MERMAID_NOTE_LEFT_OF.len()..].trim()
            } else if after_low.starts_with(MERMAID_NOTE_RIGHT_OF) {
                after[MERMAID_NOTE_RIGHT_OF.len()..].trim()
            } else {
                after
            };
            if let Some((target_id, note_text)) = target_raw.split_once(':') {
                attach_state_note(
                    &mut chart,
                    target_id.trim(),
                    note_text.trim().to_string(),
                    sg_stack.last().copied(),
                    &mut note_counter,
                );
            } else {
                pending_note = Some((target_raw.trim().to_string(), Vec::new()));
            }
            continue;
        }
        if low.starts_with(MERMAID_KW_STATE_DECL) {
            let rest: &str = line[MERMAID_KW_STATE_DECL.len()..].trim();
            let rest_low: String = rest.to_ascii_lowercase();
            if rest.ends_with('{') {
                let header_part: &str = rest.trim_end_matches('{').trim();
                let (sg_id, title): (String, String) =
                    if let Some((lhs, rhs)) = header_part.split_once(MERMAID_ALIAS_SEP) {
                        (
                            rhs.trim().to_string(),
                            lhs.trim().trim_matches('"').to_string(),
                        )
                    } else {
                        let clean: String = header_part.trim_matches('"').to_string();
                        (clean.clone(), clean)
                    };
                let parent: Option<usize> = sg_stack.last().copied();
                let idx: usize = chart.get_subgraphs().len();
                let mut sg: MermaidSubgraph = MermaidSubgraph::new(title);
                sg.set_id(sg_id).set_parent(parent);
                chart.get_mut_subgraphs().push(sg);
                sg_stack.push(idx);
                continue;
            }
            if rest_low.contains(MERMAID_STATE_FORK)
                || rest_low.contains(MERMAID_STATE_JOIN)
                || rest_low.contains(MERMAID_STATE_FORK_ALT)
                || rest_low.contains(MERMAID_STATE_JOIN_ALT)
            {
                let id: String = rest
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_string();
                if !id.is_empty() {
                    upsert_state_node(
                        &mut chart,
                        id,
                        String::new(),
                        MermaidNodeShape::ForkJoin,
                        sg_stack.last().copied(),
                    );
                }
                continue;
            }
            if rest_low.contains(MERMAID_STATE_CHOICE)
                || rest_low.contains(MERMAID_STATE_CHOICE_ALT)
            {
                let id: String = rest
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_string();
                if !id.is_empty() {
                    upsert_state_node(
                        &mut chart,
                        id.clone(),
                        id,
                        MermaidNodeShape::Diamond,
                        sg_stack.last().copied(),
                    );
                }
                continue;
            }
            if let Some((lhs, rhs)) = rest.split_once(MERMAID_ALIAS_SEP) {
                let text_value: String = lhs.trim().trim_matches('"').to_string();
                let id: String = rhs.trim().to_string();
                upsert_state_node(
                    &mut chart,
                    id,
                    text_value,
                    MermaidNodeShape::Rounded,
                    sg_stack.last().copied(),
                );
                continue;
            }
        }
        let active_sg: Option<usize> = sg_stack.last().copied();
        if let Some((edge_part, lbl_part)) = line.split_once(':')
            && edge_part.contains("-->")
        {
            let (from_raw, to_raw): (&str, &str) = edge_part.split_once("-->").unwrap_or(("", ""));
            let from_id: String = register_state_node(
                &mut chart,
                from_raw.trim(),
                true,
                active_sg,
                &mut terminal_counter,
            );
            let to_id: String = register_state_node(
                &mut chart,
                to_raw.trim(),
                false,
                active_sg,
                &mut terminal_counter,
            );
            chart.get_mut_edges().push(MermaidFlowEdge::new(
                from_id,
                to_id,
                lbl_part.trim().to_string(),
                MermaidEdgeStyle::Solid,
            ));
        } else if let Some((from_raw, to_raw)) = line.split_once("-->") {
            let from_id: String = register_state_node(
                &mut chart,
                from_raw.trim(),
                true,
                active_sg,
                &mut terminal_counter,
            );
            let to_id: String = register_state_node(
                &mut chart,
                to_raw.trim(),
                false,
                active_sg,
                &mut terminal_counter,
            );
            chart.get_mut_edges().push(MermaidFlowEdge::new(
                from_id,
                to_id,
                String::new(),
                MermaidEdgeStyle::Solid,
            ));
        }
    }
    chart
}

/// Inserts or updates a state diagram node with explicit shape and label.
///
/// # Arguments
///
/// - `&mut MermaidFlowchart` - Destination state graph.
/// - `String` - State identifier.
/// - `String` - Display label.
/// - `MermaidNodeShape` - Geometric node shape.
/// - `Option<usize>` - Active composite state subgraph index.
fn upsert_state_node(
    chart: &mut MermaidFlowchart,
    id: String,
    label: String,
    shape: MermaidNodeShape,
    subgraph: Option<usize>,
) {
    if let Some(existing) = chart
        .get_mut_nodes()
        .iter_mut()
        .find(|item_count: &&mut MermaidFlowNode| item_count.get_id().as_str() == id.as_str())
    {
        existing.set_label(label);
        existing.set_shape(shape);
        if existing.get_subgraph().is_none() && subgraph.is_some() {
            existing.set_subgraph(subgraph);
        }
        return;
    }
    chart
        .get_mut_nodes()
        .push(MermaidFlowNode::new(id, label, shape, subgraph));
}

/// Attaches a state diagram annotation note linked to `target_id`.
///
/// # Arguments
///
/// - `&mut MermaidFlowchart` - Destination state graph.
/// - `&str` - Referenced state identifier.
/// - `String` - Note copy text.
/// - `Option<usize>` - Active composite state subgraph index.
/// - `&mut usize` - Monotonic note counter.
fn attach_state_note(
    chart: &mut MermaidFlowchart,
    target_id: &str,
    text: String,
    subgraph: Option<usize>,
    note_counter: &mut usize,
) {
    if target_id.is_empty() || text.is_empty() {
        return;
    }
    *note_counter += 1;
    let nid: String = format!("__note_{}", *note_counter);
    chart.get_mut_nodes().push(MermaidFlowNode::new(
        nid.clone(),
        text,
        MermaidNodeShape::Note,
        subgraph,
    ));
    chart.get_mut_edges().push(MermaidFlowEdge::new(
        target_id.to_string(),
        nid,
        String::new(),
        MermaidEdgeStyle::DashedPlain,
    ));
}

/// Registers a state node (or unique `[*]` start/end terminal) in a state flowchart.
///
/// # Arguments
///
/// - `&mut MermaidFlowchart` - Destination state graph.
/// - `&str` - Raw state token.
/// - `bool` - `true` when used as source (`Start`), `false` when used as destination (`End`).
/// - `Option<usize>` - Enclosing composite state subgraph index.
/// - `&mut usize` - Monotonic terminal counter for distinct `[*]` markers.
///
/// # Returns
///
/// - `String` - Normalized state node id.
fn register_state_node(
    chart: &mut MermaidFlowchart,
    raw: &str,
    is_start: bool,
    subgraph: Option<usize>,
    terminal_counter: &mut usize,
) -> String {
    if raw == MERMAID_STATE_TERMINAL {
        *terminal_counter += 1;
        let id: String = if is_start {
            format!("__start_{}", *terminal_counter)
        } else {
            format!("__end_{}", *terminal_counter)
        };
        let shape: MermaidNodeShape = if is_start {
            MermaidNodeShape::StateStart
        } else {
            MermaidNodeShape::StateEnd
        };
        chart.get_mut_nodes().push(MermaidFlowNode::new(
            id.clone(),
            String::new(),
            shape,
            subgraph,
        ));
        return id;
    }
    if let Some(existing) = chart
        .get_mut_nodes()
        .iter_mut()
        .find(|item_count: &&mut MermaidFlowNode| item_count.get_id().as_str() == raw)
    {
        if existing.get_subgraph().is_none() && subgraph.is_some() {
            existing.set_subgraph(subgraph);
        }
        return raw.to_string();
    }
    chart.get_mut_nodes().push(MermaidFlowNode::new(
        raw.to_string(),
        raw.to_string(),
        MermaidNodeShape::Rounded,
        subgraph,
    ));
    raw.to_string()
}

/// Parses a Mermaid `classDiagram` block including visibility members, stereotypes (`<<interface>>`, `<<abstract>>`, `<<service>>`), and UML relationship kinds.
///
/// # Arguments
///
/// - `&[&str]` - Trimmed non-empty Mermaid lines.
///
/// # Returns
///
/// - `MermaidClassDiagram` - Parsed UML classes and relationships.
fn parse_mermaid_class(lines: &[&str]) -> MermaidClassDiagram {
    let mut diag: MermaidClassDiagram = MermaidClassDiagram::default();
    let mut active_class: Option<usize> = None;
    for raw in lines.iter().skip(1) {
        let line: &str = raw.trim();
        if line == "}" {
            active_class = None;
            continue;
        }
        if let Some(cls_idx) = active_class {
            if line.starts_with("<<") && line.ends_with(">>") {
                diag.get_mut_classes()[cls_idx].set_stereotype(line.to_string());
            } else {
                diag.get_mut_classes()[cls_idx]
                    .get_mut_members()
                    .push(line.to_string());
            }
            continue;
        }
        if line.starts_with("<<")
            && let Some(end_st) = line.find(">>")
        {
            let stereo: &str = &line[..end_st + 2];
            let cls_name: &str = line[end_st + 2..].trim();
            if !cls_name.is_empty() {
                let idx: usize = ensure_class_box(&mut diag, cls_name);
                diag.get_mut_classes()[idx].set_stereotype(stereo.to_string());
                continue;
            }
        }
        let low: String = line.to_ascii_lowercase();
        if low.starts_with(MERMAID_KW_CLASS_DECL) {
            let rest: &str = line[MERMAID_KW_CLASS_DECL.len()..].trim();
            let opens_block: bool = rest.ends_with('{');
            let body_hdr: &str = rest.trim_end_matches('{').trim();
            let (name, inline_stereo): (&str, Option<&str>) = if let Some(st_pos) =
                body_hdr.find("<<")
                && let Some(end_pos) = body_hdr[st_pos..].find(">>")
            {
                (
                    body_hdr[..st_pos].trim(),
                    Some(&body_hdr[st_pos..st_pos + end_pos + 2]),
                )
            } else {
                (body_hdr, None)
            };
            let idx: usize = ensure_class_box(&mut diag, name);
            if let Some(stereo) = inline_stereo {
                diag.get_mut_classes()[idx].set_stereotype(stereo.to_string());
            }
            if opens_block {
                active_class = Some(idx);
            }
            continue;
        }
        let rel_ops: [(&str, MermaidEdgeStyle, MermaidClassRelKind, bool); 14] = [
            (
                "<|--",
                MermaidEdgeStyle::Solid,
                MermaidClassRelKind::Inheritance,
                false,
            ),
            (
                "--|>",
                MermaidEdgeStyle::Solid,
                MermaidClassRelKind::Inheritance,
                true,
            ),
            (
                "<|..",
                MermaidEdgeStyle::Dashed,
                MermaidClassRelKind::Realization,
                false,
            ),
            (
                "..|>",
                MermaidEdgeStyle::Dashed,
                MermaidClassRelKind::Realization,
                true,
            ),
            (
                "*--",
                MermaidEdgeStyle::Solid,
                MermaidClassRelKind::Composition,
                false,
            ),
            (
                "--*",
                MermaidEdgeStyle::Solid,
                MermaidClassRelKind::Composition,
                true,
            ),
            (
                "o--",
                MermaidEdgeStyle::Solid,
                MermaidClassRelKind::Aggregation,
                false,
            ),
            (
                "--o",
                MermaidEdgeStyle::Solid,
                MermaidClassRelKind::Aggregation,
                true,
            ),
            (
                "-->",
                MermaidEdgeStyle::Solid,
                MermaidClassRelKind::Association,
                false,
            ),
            (
                "<--",
                MermaidEdgeStyle::Solid,
                MermaidClassRelKind::Association,
                true,
            ),
            (
                "..>",
                MermaidEdgeStyle::Dashed,
                MermaidClassRelKind::Dependency,
                false,
            ),
            (
                "<..",
                MermaidEdgeStyle::Dashed,
                MermaidClassRelKind::Dependency,
                true,
            ),
            (
                "--",
                MermaidEdgeStyle::Plain,
                MermaidClassRelKind::Link,
                false,
            ),
            (
                "..",
                MermaidEdgeStyle::DashedPlain,
                MermaidClassRelKind::Link,
                false,
            ),
        ];
        let mut matched_rel: bool = false;
        for (op, style, kind, swap_dir) in rel_ops.into_iter() {
            if let Some(pos) = line.find(op) {
                let lhs_raw: &str = line[..pos].trim();
                let rhs_all: &str = line[pos + op.len()..].trim();
                let (rhs_raw, text_value): (&str, &str) = match rhs_all.split_once(':') {
                    Some((red_val, line_item)) => (red_val.trim(), line_item.trim()),
                    None => (rhs_all, ""),
                };
                let lhs: &str = lhs_raw.split_whitespace().next().unwrap_or("");
                let rhs: &str = rhs_raw.split_whitespace().last().unwrap_or("");
                if !lhs.is_empty() && !rhs.is_empty() {
                    let _: usize = ensure_class_box(&mut diag, lhs);
                    let _: usize = ensure_class_box(&mut diag, rhs);
                    let (from, to): (&str, &str) = if swap_dir { (rhs, lhs) } else { (lhs, rhs) };
                    let mut rel: MermaidClassRelation = MermaidClassRelation::new(
                        from.to_string(),
                        to.to_string(),
                        text_value.to_string(),
                        style,
                    );
                    rel.set_rel_kind(kind);
                    diag.get_mut_relations().push(rel);
                    matched_rel = true;
                }
                break;
            }
        }
        if !matched_rel && let Some((cls_name, member)) = line.split_once(':') {
            let idx: usize = ensure_class_box(&mut diag, cls_name.trim());
            diag.get_mut_classes()[idx]
                .get_mut_members()
                .push(member.trim().to_string());
        }
    }
    diag
}

/// Ensures class `name` exists inside `diag`, returning its index.
///
/// # Arguments
///
/// - `&mut MermaidClassDiagram` - Class diagram builder.
/// - `&str` - Class name.
///
/// # Returns
///
/// - `usize` - Class box index.
fn ensure_class_box(diag: &mut MermaidClassDiagram, name: &str) -> usize {
    if let Some(pos) = diag
        .get_classes()
        .iter()
        .position(|char_item: &MermaidClassBox| char_item.get_name().as_str() == name)
    {
        return pos;
    }
    let idx: usize = diag.get_classes().len();
    diag.get_mut_classes()
        .push(MermaidClassBox::new(name.to_string(), Vec::new()));
    idx
}

/// Parses a Mermaid `erDiagram` block including typed `PK`/`FK`/`UK` fields and solid/dashed crow's-foot cardinality connectors.
///
/// # Arguments
///
/// - `&[&str]` - Trimmed non-empty Mermaid lines.
///
/// # Returns
///
/// - `MermaidErDiagram` - Parsed ER entities and cardinality relationships.
fn parse_mermaid_er(lines: &[&str]) -> MermaidErDiagram {
    let mut diag: MermaidErDiagram = MermaidErDiagram::default();
    let mut active_ent: Option<usize> = None;
    for raw in lines.iter().skip(1) {
        let line: &str = raw.trim();
        if line == "}" {
            active_ent = None;
            continue;
        }
        if let Some(ent_idx) = active_ent {
            diag.get_mut_entities()[ent_idx]
                .get_mut_attributes()
                .push(line.to_string());
            continue;
        }
        if line.ends_with('{') && !line.contains("--") && !line.contains("..") {
            let name: &str = line.trim_end_matches('{').trim();
            if !name.is_empty() {
                active_ent = Some(ensure_er_entity(&mut diag, name));
            }
            continue;
        }
        let (sep_pos_opt, dashed): (Option<usize>, bool) = if let Some(point_val) = line.find("--")
        {
            (Some(point_val), false)
        } else if let Some(palette_val) = line.find("..") {
            (Some(palette_val), true)
        } else {
            (None, false)
        };
        if let Some(dash_pos) = sep_pos_opt {
            let left_side: &str = line[..dash_pos].trim();
            let right_side: &str = line[dash_pos + 2..].trim();
            let (left_ent, left_card): (&str, &str) = match left_side.rsplit_once(' ') {
                Some((event_ref, char_item)) => (event_ref.trim(), char_item.trim()),
                None => (left_side, "||"),
            };
            let (right_part, text_value): (&str, &str) = match right_side.split_once(':') {
                Some((red_val, line_item)) => (red_val.trim(), line_item.trim().trim_matches('"')),
                None => (right_side, ""),
            };
            let (right_card, right_ent): (&str, &str) = match right_part.split_once(' ') {
                Some((color_item, error_val)) => (color_item.trim(), error_val.trim()),
                None => ("o{", right_part),
            };
            if !left_ent.is_empty() && !right_ent.is_empty() {
                let _: usize = ensure_er_entity(&mut diag, left_ent);
                let _: usize = ensure_er_entity(&mut diag, right_ent);
                let mut rel: MermaidErRelation = MermaidErRelation::new(
                    left_ent.to_string(),
                    right_ent.to_string(),
                    left_card.to_string(),
                    right_card.to_string(),
                    text_value.to_string(),
                );
                rel.set_dashed(dashed);
                diag.get_mut_relations().push(rel);
            }
        }
    }
    diag
}

/// Ensures ER entity `name` exists inside `diag`, returning its index.
///
/// # Arguments
///
/// - `&mut MermaidErDiagram` - ER diagram builder.
/// - `&str` - Entity name.
///
/// # Returns
///
/// - `usize` - Entity index.
fn ensure_er_entity(diag: &mut MermaidErDiagram, name: &str) -> usize {
    if let Some(pos) = diag
        .get_entities()
        .iter()
        .position(|event_ref: &MermaidErEntity| event_ref.get_name().as_str() == name)
    {
        return pos;
    }
    let idx: usize = diag.get_entities().len();
    diag.get_mut_entities()
        .push(MermaidErEntity::new(name.to_string(), Vec::new()));
    idx
}

/// Parses a Mermaid `pie` chart block.
///
/// # Arguments
///
/// - `&[&str]` - Trimmed non-empty Mermaid lines.
///
/// # Returns
///
/// - `MermaidPieChart` - Parsed pie chart title and proportional slices.
fn parse_mermaid_pie(lines: &[&str]) -> MermaidPieChart {
    let mut chart: MermaidPieChart = MermaidPieChart::default();
    if let Some(first) = lines.first() {
        let low: String = first.to_ascii_lowercase();
        if let Some(t_pos) = low.find(MERMAID_KW_TITLE) {
            chart.set_title(first[t_pos + MERMAID_KW_TITLE.len()..].trim().to_string());
        }
    }
    for raw in lines.iter().skip(1) {
        let line: &str = raw.trim();
        let low: String = line.to_ascii_lowercase();
        if low.starts_with(MERMAID_KW_TITLE) {
            chart.set_title(line[MERMAID_KW_TITLE.len()..].trim().to_string());
            continue;
        }
        if let Some((lbl_raw, val_raw)) = line.split_once(':') {
            let text_value: String = lbl_raw.trim().trim_matches('"').to_string();
            if let Ok(val) = val_raw.trim().parse::<f32>()
                && val > 0.0
            {
                chart
                    .get_mut_slices()
                    .push(MermaidPieSlice::new(text_value, val));
            }
        }
    }
    chart
}

/// Parses a Mermaid `gantt` timeline chart block including `done`, `active`, `crit`, `milestone`, and `after <id>` dependencies.
///
/// # Arguments
///
/// - `&[&str]` - Trimmed non-empty Mermaid lines.
///
/// # Returns
///
/// - `MermaidGanttChart` - Parsed title and scheduled timeline tasks.
fn parse_mermaid_gantt(lines: &[&str]) -> MermaidGanttChart {
    let mut chart: MermaidGanttChart = MermaidGanttChart::default();
    let mut current_section: String = MERMAID_DEFAULT_SECTION.to_string();
    let mut cursor_unit: f32 = 0.0;
    let mut task_ends: HashMap<String, f32> = HashMap::new();
    for raw in lines.iter().skip(1) {
        let line: &str = raw.trim();
        let low: String = line.to_ascii_lowercase();
        if low.starts_with(MERMAID_KW_TITLE) {
            chart.set_title(line[MERMAID_KW_TITLE.len()..].trim().to_string());
            continue;
        }
        if low.starts_with(MERMAID_KW_SECTION) {
            current_section = line[MERMAID_KW_SECTION.len()..].trim().to_string();
            continue;
        }
        if low.starts_with(MERMAID_KW_DATE_FORMAT) || low.starts_with(MERMAID_KW_AXIS_FORMAT) {
            continue;
        }
        if let Some((label_raw, meta_raw)) = line.split_once(':') {
            let label: String = label_raw.trim().to_string();
            let mut status: MermaidGanttStatus = MermaidGanttStatus::Normal;
            let mut dur: f32 = 3.0;
            let mut start_u: f32 = cursor_unit;
            let mut task_id: Option<String> = None;
            for part in meta_raw.split(',') {
                let text_value: &str = part.trim();
                let p_low: String = text_value.to_ascii_lowercase();
                if p_low == MERMAID_GANTT_DONE {
                    status = MermaidGanttStatus::Done;
                } else if p_low == MERMAID_GANTT_ACTIVE {
                    status = MermaidGanttStatus::Active;
                } else if p_low == MERMAID_GANTT_CRIT {
                    status = MermaidGanttStatus::Critical;
                } else if p_low == MERMAID_GANTT_MILESTONE {
                    status = MermaidGanttStatus::Milestone;
                    dur = 1.0;
                } else if let Some(after_id) = p_low.strip_prefix("after ") {
                    if let Some(&dep_end) = task_ends.get(after_id.trim()) {
                        start_u = dep_end;
                    }
                } else if let Some(d_str) = p_low.strip_suffix('d')
                    && let Ok(days) = d_str.parse::<f32>()
                {
                    dur = days.clamp(0.5, 30.0);
                } else if let Some(w_str) = p_low.strip_suffix('w')
                    && let Ok(weeks) = w_str.parse::<f32>()
                {
                    dur = (weeks * 7.0).clamp(1.0, 35.0);
                } else if let Some(h_str) = p_low.strip_suffix('h')
                    && let Ok(hours) = h_str.parse::<f32>()
                {
                    dur = (hours / 24.0).clamp(0.5, 30.0);
                } else if task_id.is_none()
                    && !text_value.is_empty()
                    && !text_value.contains('-')
                    && text_value.bytes().all(|blue_val: u8| {
                        blue_val.is_ascii_alphanumeric() || blue_val == MERMAID_BYTE_UNDERSCORE
                    })
                {
                    task_id = Some(p_low);
                }
            }
            if let Some(tid) = task_id {
                let _: Option<f32> = task_ends.insert(tid, start_u + dur);
            }
            chart.get_mut_tasks().push(MermaidGanttTask::new(
                current_section.clone(),
                label,
                status,
                start_u,
                dur,
            ));
            cursor_unit = (start_u + (dur * 0.72).max(1.5)).max(cursor_unit);
        }
    }
    chart
}

/// Parses a Mermaid `timeline` diagram block with title, sections, and colon-separated period milestones.
///
/// # Arguments
///
/// - `&[&str]` - Trimmed non-empty Mermaid lines.
///
/// # Returns
///
/// - `MermaidTimeline` - Parsed timeline milestones.
fn parse_mermaid_timeline(lines: &[&str]) -> MermaidTimeline {
    let mut tl: MermaidTimeline = MermaidTimeline::default();
    let mut current_section: String = String::new();
    for raw in lines.iter().skip(1) {
        let line: &str = raw.trim();
        let low: String = line.to_ascii_lowercase();
        if low.starts_with(MERMAID_KW_TITLE) {
            tl.set_title(line[MERMAID_KW_TITLE.len()..].trim().to_string());
            continue;
        }
        if low.starts_with(MERMAID_KW_SECTION) {
            current_section = line[MERMAID_KW_SECTION.len()..].trim().to_string();
            continue;
        }
        if let Some(rest) = line.strip_prefix(':') {
            let item: String = rest.trim().to_string();
            if !item.is_empty()
                && let Some(last) = tl.get_mut_events().last_mut()
            {
                last.get_mut_items().push(item);
            }
            continue;
        }
        if let Some((period, events_part)) = line.split_once(':') {
            let items: Vec<String> = events_part
                .split(':')
                .map(|text_value: &str| text_value.trim().to_string())
                .filter(|label_str: &String| !label_str.is_empty())
                .collect();
            tl.get_mut_events().push(MermaidTimelineEvent::new(
                current_section.clone(),
                period.trim().to_string(),
                items,
            ));
        } else if !line.is_empty() {
            tl.get_mut_events().push(MermaidTimelineEvent::new(
                current_section.clone(),
                line.to_string(),
                Vec::new(),
            ));
        }
    }
    tl
}

/// Parses an indentation-structured Mermaid `mindmap` hierarchy preserving node shapes.
///
/// # Arguments
///
/// - `&[&str]` - Comment-stripped raw Mermaid lines retaining leading indentation.
///
/// # Returns
///
/// - `MermaidMindmap` - Parsed mindmap tree nodes.
fn parse_mermaid_mindmap(raw_lines: &[&str]) -> MermaidMindmap {
    let mut mm: MermaidMindmap = MermaidMindmap::default();
    let mut indent_stack: Vec<usize> = Vec::new();
    for raw in raw_lines.iter().skip(1) {
        let trimmed: &str = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with("::icon(") || trimmed.starts_with(":::") {
            continue;
        }
        let indent: usize = raw
            .bytes()
            .take_while(|blue_val: &u8| *blue_val == b' ' || *blue_val == b'\t')
            .map(|byte_val: u8| if byte_val == b'\t' { 2 } else { 1 })
            .sum();
        while let Some(&top) = indent_stack.last() {
            if indent <= top {
                let _: Option<usize> = indent_stack.pop();
            } else {
                break;
            }
        }
        let depth: usize = indent_stack.len();
        indent_stack.push(indent);
        let (_, label, shape, _, _): (String, String, MermaidNodeShape, bool, Vec<String>) =
            parse_flow_node_token(trimmed);
        let clean_lbl: String = label.trim().to_string();
        if !clean_lbl.is_empty() {
            mm.get_mut_nodes()
                .push(MermaidMindmapNode::new(clean_lbl, depth, shape));
        }
    }
    mm
}

/// Extracts comma-separated items inside `[ ... ]` brackets from an XYChart directive line.
///
/// # Arguments
///
/// - `&str` - Directive line containing bracketed array values.
///
/// # Returns
///
/// - `Vec<String>` - Trimmed unquoted array elements.
fn parse_bracket_list(line: &str) -> Vec<String> {
    let Some(lb) = line.find('[') else {
        return Vec::new();
    };
    let Some(rb) = line.rfind(']') else {
        return Vec::new();
    };
    if rb <= lb {
        return Vec::new();
    }
    line[lb + 1..rb]
        .split(',')
        .map(|text_value: &str| {
            text_value
                .trim()
                .trim_matches('"')
                .trim_matches('\'')
                .to_string()
        })
        .filter(|label_str: &String| !label_str.is_empty())
        .collect()
}

/// Parses a Mermaid `xychart-beta` / `xychart` diagram block.
///
/// # Arguments
///
/// - `&[&str]` - Trimmed non-empty Mermaid lines.
///
/// # Returns
///
/// - `MermaidXyChart` - Parsed axes, scale bounds, and bar/line series.
fn parse_mermaid_xychart(lines: &[&str]) -> MermaidXyChart {
    let mut xy: MermaidXyChart = MermaidXyChart::default();
    let mut has_y_bounds: bool = false;
    for raw in lines.iter().skip(1) {
        let line: &str = raw.trim();
        let low: String = line.to_ascii_lowercase();
        if low.starts_with(MERMAID_KW_TITLE) {
            xy.set_title(
                line[MERMAID_KW_TITLE.len()..]
                    .trim()
                    .trim_matches('"')
                    .to_string(),
            );
            continue;
        }
        if low.starts_with(MERMAID_KW_X_AXIS) {
            let labels: Vec<String> = parse_bracket_list(line);
            if !labels.is_empty() {
                xy.set_x_labels(labels);
            }
            continue;
        }
        if low.starts_with(MERMAID_KW_Y_AXIS) {
            let rest: &str = line[MERMAID_KW_Y_AXIS.len()..].trim();
            if let Some(q1) = rest.find('"')
                && let Some(q2) = rest[q1 + 1..].find('"')
            {
                xy.set_y_label(rest[q1 + 1..q1 + 1 + q2].to_string());
                let after_q: &str = rest[q1 + 1 + q2 + 1..].trim();
                if let Some((min_s, max_s)) = after_q.split_once("-->")
                    && let (Ok(lo), Ok(hi)) =
                        (min_s.trim().parse::<f32>(), max_s.trim().parse::<f32>())
                {
                    xy.set_y_min(lo).set_y_max(hi);
                    has_y_bounds = true;
                }
            } else if let Some((min_s, max_s)) = rest.split_once("-->")
                && let (Ok(lo), Ok(hi)) = (min_s.trim().parse::<f32>(), max_s.trim().parse::<f32>())
            {
                xy.set_y_min(lo).set_y_max(hi);
                has_y_bounds = true;
            }
            continue;
        }
        if low.starts_with(MERMAID_KW_BAR) || low.starts_with(MERMAID_KW_LINE) {
            let is_bar: bool = low.starts_with(MERMAID_KW_BAR);
            let values: Vec<f32> = parse_bracket_list(line)
                .into_iter()
                .filter_map(|text_value: String| text_value.parse::<f32>().ok())
                .collect();
            if !values.is_empty() {
                xy.get_mut_series()
                    .push(MermaidXySeries::new(is_bar, values));
            }
        }
    }
    if !has_y_bounds {
        let mut lo: f32 = 0.0;
        let mut hi: f32 = 10.0;
        for ser in xy.get_series().iter() {
            for &item_val in ser.get_values().iter() {
                lo = lo.min(item_val);
                hi = hi.max(item_val);
            }
        }
        if (hi - lo).abs() < 0.001 {
            hi = lo + 10.0;
        }
        xy.set_y_min(lo).set_y_max(hi);
    }
    if xy.get_x_labels().is_empty() {
        let max_len: usize = xy
            .get_series()
            .iter()
            .map(|source_val: &MermaidXySeries| source_val.get_values().len())
            .max()
            .unwrap_or(0);
        let fallback: Vec<String> = (1..=max_len)
            .map(|item_index: usize| item_index.to_string())
            .collect();
        xy.set_x_labels(fallback);
    }
    xy
}

/// Extracts a quoted or single-token value following a key prefix (e.g. `id:`, `tag:`, `type:`) inside a `gitGraph` statement.
///
/// # Arguments
///
/// - `&str` - Statement line.
/// - `&str` - Key prefix such as `"id:"`.
///
/// # Returns
///
/// - `Option<String>` - Extracted attribute value when present.
fn extract_git_attr(line: &str, key: &str) -> Option<String> {
    let low: String = line.to_ascii_lowercase();
    let pos: usize = low.find(key)?;
    let rest: &str = line[pos + key.len()..].trim_start();
    if let Some(after_q) = rest.strip_prefix('"') {
        let end_q: usize = after_q.find('"').unwrap_or(after_q.len());
        return Some(after_q[..end_q].to_string());
    }
    rest.split_whitespace().next().map(str::to_string)
}

/// Parses a Mermaid `gitGraph` block tracking branches, checkouts, commits, tags, merges, and cherry-picks.
///
/// # Arguments
///
/// - `&[&str]` - Trimmed non-empty Mermaid lines.
///
/// # Returns
///
/// - `MermaidGitGraph` - Parsed branch lanes and commit history.
fn parse_mermaid_gitgraph(lines: &[&str]) -> MermaidGitGraph {
    let mut git: MermaidGitGraph = MermaidGitGraph::default();
    git.get_mut_branches().push(MERMAID_GIT_MAIN.to_string());
    let mut active_branch: usize = 0;
    let mut branch_heads: HashMap<usize, usize> = HashMap::new();
    let mut commit_seq: usize = 0;
    for raw in lines.iter().skip(1) {
        let line: &str = raw.trim();
        let low: String = line.to_ascii_lowercase();
        if low.starts_with(MERMAID_KW_BRANCH) {
            let name: String = line[MERMAID_KW_BRANCH.len()..]
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_matches('"')
                .to_string();
            if !name.is_empty() {
                let parent_head: Option<usize> = branch_heads.get(&active_branch).copied();
                let lane: usize = ensure_git_branch(&mut git, &name);
                if let Some(ph) = parent_head {
                    let _: &mut usize = branch_heads.entry(lane).or_insert(ph);
                }
                active_branch = lane;
            }
            continue;
        }
        if low.starts_with(MERMAID_KW_CHECKOUT) || low.starts_with(MERMAID_KW_SWITCH) {
            let prefix_len: usize = if low.starts_with(MERMAID_KW_CHECKOUT) {
                MERMAID_KW_CHECKOUT.len()
            } else {
                MERMAID_KW_SWITCH.len()
            };
            let name: &str = line[prefix_len..]
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_matches('"');
            if !name.is_empty() {
                active_branch = ensure_git_branch(&mut git, name);
            }
            continue;
        }
        if low.starts_with(MERMAID_KW_MERGE) {
            let src_name: &str = line[MERMAID_KW_MERGE.len()..]
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_matches('"');
            let src_lane: usize = ensure_git_branch(&mut git, src_name);
            commit_seq += 1;
            let id: String = extract_git_attr(line, MERMAID_GIT_KEY_ID)
                .unwrap_or_else(|| format!("M{commit_seq}"));
            let tag: String = extract_git_attr(line, MERMAID_GIT_KEY_TAG).unwrap_or_default();
            let ctype: String = extract_git_attr(line, MERMAID_GIT_KEY_TYPE).unwrap_or_default();
            let parent_idx: Option<usize> = branch_heads.get(&active_branch).copied();
            let idx: usize = git.get_commits().len();
            let b_name: String = git.get_branches()[active_branch].clone();
            git.get_mut_commits().push(MermaidGitCommit::new(
                id,
                b_name,
                active_branch,
                tag,
                ctype,
                Some(src_lane),
                parent_idx,
            ));
            let _: Option<usize> = branch_heads.insert(active_branch, idx);
            continue;
        }
        if low.starts_with(MERMAID_KW_COMMIT) || low.starts_with(MERMAID_KW_CHERRY_PICK) {
            commit_seq += 1;
            let id: String = extract_git_attr(line, MERMAID_GIT_KEY_ID)
                .unwrap_or_else(|| format!("C{commit_seq}"));
            let tag: String = extract_git_attr(line, MERMAID_GIT_KEY_TAG).unwrap_or_default();
            let ctype: String = extract_git_attr(line, MERMAID_GIT_KEY_TYPE).unwrap_or_default();
            let parent_idx: Option<usize> = branch_heads.get(&active_branch).copied();
            let idx: usize = git.get_commits().len();
            let b_name: String = git.get_branches()[active_branch].clone();
            git.get_mut_commits().push(MermaidGitCommit::new(
                id,
                b_name,
                active_branch,
                tag,
                ctype,
                None,
                parent_idx,
            ));
            let _: Option<usize> = branch_heads.insert(active_branch, idx);
        }
    }
    git
}

/// Ensures branch `name` exists in `git`, returning its lane index.
///
/// # Arguments
///
/// - `&mut MermaidGitGraph` - Target git graph.
/// - `&str` - Branch name.
///
/// # Returns
///
/// - `usize` - Zero-based lane index.
fn ensure_git_branch(git: &mut MermaidGitGraph, name: &str) -> usize {
    if let Some(pos) = git
        .get_branches()
        .iter()
        .position(|text_value: &String| text_value.as_str() == name)
    {
        return pos;
    }
    let idx: usize = git.get_branches().len();
    git.get_mut_branches().push(name.to_string());
    idx
}
