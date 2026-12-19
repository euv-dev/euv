use super::*;

const SYNTAX_TOKENS: [&str; 29] = [
    "tok-kw",
    "tok-ctrl",
    "tok-self",
    "tok-op",
    "tok-assign",
    "tok-fn",
    "tok-ty",
    "tok-prim",
    "tok-param",
    "tok-str",
    "tok-esc",
    "tok-num",
    "tok-cmt",
    "tok-mac",
    "tok-prop",
    "tok-const",
    "tok-punc",
    "tok-col",
    "tok-semi",
    "tok-dot",
    "tok-b0",
    "tok-b1",
    "tok-b2",
    "tok-b3",
    "tok-b4",
    "tok-b5",
    "tok-add",
    "tok-del",
    "tok-dhdr",
];

fn braced_body<'a>(source: &'a str, marker: &str) -> Option<&'a str> {
    let marker_start: usize = source.find(marker)?;
    let body_start: usize = marker_start + marker.len();
    let mut depth: usize = 1;
    for (offset, character) in source[body_start..].char_indices() {
        if character == '{' {
            depth += 1;
        } else if character == '}' {
            depth -= 1;
            if depth == 0 {
                return Some(&source[body_start..body_start + offset]);
            }
        }
    }
    None
}

fn css_block<'a>(source: &'a str, selector: &str) -> Option<&'a str> {
    braced_body(source, &format!("{selector}{{"))
}

fn css_media_block<'a>(source: &'a str, query: &str) -> Option<&'a str> {
    braced_body(source, &format!("@media{query}{{"))
}

fn css_media_block_containing<'a>(source: &'a str, query: &str, selector: &str) -> Option<&'a str> {
    let marker: String = format!("@media{query}{{");
    let mut search_start: usize = 0;
    while let Some(relative_start) = source[search_start..].find(&marker) {
        let marker_start: usize = search_start + relative_start;
        let body: &str = braced_body(&source[marker_start..], &marker)?;
        if css_block(body, selector).is_some() {
            return Some(body);
        }
        search_start = marker_start + marker.len() + body.len() + 1;
    }
    None
}

fn css_property<'a>(block: &'a str, property: &str) -> Option<&'a str> {
    let prefix: String = format!("{property}:");
    block.split(';').find_map(|declaration: &str| {
        let (name, value): (&str, &str) = declaration.trim().split_once(':')?;
        name.eq_ignore_ascii_case(prefix.trim_end_matches(':'))
            .then_some(value.trim())
    })
}

fn css_variable(block: &str, name: &str) -> Option<String> {
    let prefix: String = format!("--{name}:");
    let start: usize = block.find(&prefix)? + prefix.len();
    let end: usize = start + block[start..].find(';')?;
    Some(block[start..end].trim().to_string())
}

fn parse_hex_rgba(value: &str) -> (u8, u8, u8, f64) {
    let digits: &str = value
        .strip_prefix('#')
        .expect("CSS colors must use hexadecimal notation");
    assert!(
        matches!(digits.len(), 6 | 8),
        "unsupported CSS color length: {value}"
    );
    let red: u8 = u8::from_str_radix(&digits[0..2], 16).expect("valid red channel");
    let green: u8 = u8::from_str_radix(&digits[2..4], 16).expect("valid green channel");
    let blue: u8 = u8::from_str_radix(&digits[4..6], 16).expect("valid blue channel");
    let alpha: f64 = if digits.len() == 8 {
        f64::from(u8::from_str_radix(&digits[6..8], 16).expect("valid alpha channel")) / 255.0
    } else {
        1.0
    };
    (red, green, blue, alpha)
}

fn linear_channel(channel: f64) -> f64 {
    let normalized: f64 = channel / 255.0;
    if normalized <= 0.04045 {
        normalized / 12.92
    } else {
        ((normalized + 0.055) / 1.055).powf(2.4)
    }
}

fn relative_luminance(channels: [f64; 3]) -> f64 {
    0.2126 * linear_channel(channels[0])
        + 0.7152 * linear_channel(channels[1])
        + 0.0722 * linear_channel(channels[2])
}

fn contrast_ratio(foreground: &str, background: &str, opacity: f64) -> f64 {
    let (foreground_red, foreground_green, foreground_blue, foreground_alpha): (u8, u8, u8, f64) =
        parse_hex_rgba(foreground);
    let (background_red, background_green, background_blue, _): (u8, u8, u8, f64) =
        parse_hex_rgba(background);
    let alpha: f64 = opacity * foreground_alpha;
    let foreground_luminance: f64 = relative_luminance([
        f64::from(foreground_red) * alpha + f64::from(background_red) * (1.0 - alpha),
        f64::from(foreground_green) * alpha + f64::from(background_green) * (1.0 - alpha),
        f64::from(foreground_blue) * alpha + f64::from(background_blue) * (1.0 - alpha),
    ]);
    let background_luminance: f64 = relative_luminance([
        f64::from(background_red),
        f64::from(background_green),
        f64::from(background_blue),
    ]);
    let lighter: f64 = foreground_luminance.max(background_luminance);
    let darker: f64 = foreground_luminance.min(background_luminance);
    (lighter + 0.05) / (darker + 0.05)
}

fn css_pixels(value: &str) -> f64 {
    value
        .strip_suffix("px")
        .expect("pixel CSS length")
        .parse()
        .expect("valid pixel number")
}

fn css_padding_left(block: &str) -> Option<f64> {
    if let Some(value) = css_property(block, "padding-left") {
        return Some(css_pixels(value));
    }
    let values: Vec<&str> = css_property(block, "padding")?.split_whitespace().collect();
    match values.len() {
        1 => Some(css_pixels(values[0])),
        2 | 3 => Some(css_pixels(values[1])),
        4 => Some(css_pixels(values[3])),
        _ => None,
    }
}

fn theme_contrast_failures(css: &str, theme_selector: &str) -> Vec<String> {
    let theme: &str = css_block(css, theme_selector).expect("theme variables must exist");
    let code_bg: String = css_variable(theme, "code-bg").expect("code background variable");
    let code_hl: String = css_variable(theme, "code-hl").expect("code highlight variable");
    let inline_bg: String = css_variable(theme, "inline-code-bg").expect("inline code background");
    let link_bg: String = css_variable(theme, "bg").expect("page background variable");
    let line_number_rule: &str = css_block(css, ".code-ln").expect("line number rule");
    let line_number_opacity: f64 = css_property(line_number_rule, "opacity")
        .and_then(|value: &str| value.parse().ok())
        .expect("line number opacity");
    let mut failures: Vec<String> = Vec::new();
    for token in SYNTAX_TOKENS {
        let color: String =
            css_variable(theme, token).unwrap_or_else(|| panic!("missing --{token}"));
        for surface in [code_bg.as_str(), code_hl.as_str()] {
            let ratio: f64 = contrast_ratio(&color, surface, 1.0);
            if ratio < 4.5 {
                failures.push(format!(
                    "{theme_selector} --{token} on {surface}: {ratio:.3}:1"
                ));
            }
        }
    }
    for surface in [code_bg.as_str(), code_hl.as_str()] {
        let code_fg: String = css_variable(theme, "code-fg").expect("code foreground variable");
        let code_ratio: f64 = contrast_ratio(&code_fg, surface, 1.0);
        if code_ratio < 4.5 {
            failures.push(format!(
                "{theme_selector} --code-fg on {surface}: {code_ratio:.3}:1"
            ));
        }
        let line_number: String = css_variable(theme, "code-ln").expect("line number variable");
        let line_ratio: f64 = contrast_ratio(&line_number, surface, line_number_opacity);
        if line_ratio < 4.5 {
            failures.push(format!(
                "{theme_selector} --code-ln with opacity {line_number_opacity} on {surface}: {line_ratio:.3}:1"
            ));
        }
    }
    let inline_fg: String = css_variable(theme, "inline-code-fg").expect("inline code foreground");
    let inline_ratio: f64 = contrast_ratio(&inline_fg, &inline_bg, 1.0);
    if inline_ratio < 4.5 {
        failures.push(format!(
            "{theme_selector} --inline-code-fg on {inline_bg}: {inline_ratio:.3}:1"
        ));
    }
    let link: String = css_variable(theme, "link").expect("link variable");
    let link_ratio: f64 = contrast_ratio(&link, &link_bg, 1.0);
    if link_ratio < 4.5 {
        failures.push(format!(
            "{theme_selector} --link on {link_bg}: {link_ratio:.3}:1"
        ));
    }
    failures
}

#[test]
fn static_search_results_keep_at_least_eight_pixel_viewport_margins() {
    let css: &str = HTML_STYLES_AND_HEAD_END;
    let popup: &str = css_block(css, ".search-results").expect("search results rule");
    assert_eq!(css_property(popup, "position"), Some("fixed"));
    let left: f64 = css_pixels(css_property(popup, "left").expect("popup left inset"));
    let right: f64 = css_pixels(css_property(popup, "right").expect("popup right inset"));
    let max_width: f64 = css_pixels(css_property(popup, "max-width").expect("popup max width"));
    assert_eq!(css_property(popup, "width"), Some("auto"));
    assert_eq!(css_property(popup, "margin-left"), Some("auto"));
    for viewport in [320.0_f64, 390.0_f64] {
        let available: f64 = viewport - left - right;
        let width: f64 = available.min(max_width);
        let auto_margin: f64 = available - width;
        let rendered_left: f64 = left + auto_margin;
        let rendered_right: f64 = viewport - rendered_left - width;
        assert!(
            rendered_left >= 8.0,
            "popup left margin at {viewport}px: {rendered_left}"
        );
        assert!(
            rendered_right >= 8.0,
            "popup right margin at {viewport}px: {rendered_right}"
        );
    }
}

#[test]
fn static_search_input_keeps_icon_clearance_at_every_breakpoint() {
    let css: &str = HTML_STYLES_AND_HEAD_END;
    let base_input: &str = css_block(css, ".search-input").expect("base search input rule");
    let base_icon: &str = css_block(css, ".search-icon").expect("base search icon rule");
    let mobile: &str = css_media_block_containing(css, "(max-width:767px)", ".search-input")
        .expect("mobile topbar rules");
    let mobile_input: &str = css_block(mobile, ".search-input").expect("mobile search input rule");
    let narrow: &str = css_media_block(css, "(max-width:239px)").expect("narrow search rules");
    let narrow_input: &str = css_block(narrow, ".search-input").expect("narrow search input rule");
    let narrow_icon: &str = css_block(narrow, ".search-icon").expect("narrow search icon rule");
    let narrow_wrap: &str = css_block(narrow, ".search-wrap").expect("narrow search wrap rule");
    let cases: [(&str, &str); 3] = [
        (base_input, base_icon),
        (mobile_input, base_icon),
        (narrow_input, base_icon),
    ];
    assert_eq!(css_property(narrow_icon, "left"), Some("11px"));
    for (input, icon) in cases {
        let padding_left: f64 = css_padding_left(input).expect("input left padding");
        let icon_left: f64 = css_pixels(css_property(icon, "left").expect("icon left inset"));
        let icon_width: f64 = css_pixels(css_property(icon, "width").expect("icon width"));
        assert!(
            padding_left >= 34.0,
            "search input padding-left must be at least 34px"
        );
        assert!(
            padding_left - icon_left - icon_width >= 4.0,
            "search icon/text clearance must be at least 4px"
        );
    }
    let narrow_width: f64 =
        css_pixels(css_property(narrow_wrap, "width").expect("narrow search width"));
    assert!(
        narrow_width >= 42.0,
        "icon-only search must retain padded content space"
    );
}

#[test]
fn static_mobile_navigation_contract_has_drawer_and_visible_directory_access() {
    let css: &str = HTML_STYLES_AND_HEAD_END;
    let topbar: &str = HTML_TOPBAR_DIR_CLOSE;
    let script: &str = HTML_SCRIPT_BODY;
    assert!(topbar.contains("aria-controls=\"euv-mobile-nav\""));
    assert!(topbar.contains(">Directory</span>"));
    assert!(script.contains("document.getElementById('euv-mobile-nav')"));
    assert!(script.contains("sb.classList.toggle('open')"));
    assert!(!css.contains(".dir-btn{display:none}"));
    let drawer: &str = css_block(css, ".mobile-nav").expect("universal mobile drawer rule");
    assert_eq!(css_property(drawer, "display"), Some("none"));
    let mobile: &str = css_media_block_containing(css, "(max-width:959px)", ".mobile-nav")
        .expect("mobile navigation rules");
    let mobile_drawer: &str = css_block(mobile, ".mobile-nav").expect("visible mobile drawer rule");
    assert_eq!(css_property(mobile_drawer, "display"), Some("block"));
    assert_eq!(css_property(mobile_drawer, "position"), Some("fixed"));
    assert!(css_block(mobile, ".mobile-nav.open").is_some());
}

#[test]
fn static_mobile_drawer_constants_define_home_directory_and_section_slots() {
    assert!(HTML_MOBILE_NAV_OPEN.contains("id=\"euv-mobile-nav\""));
    assert!(HTML_MOBILE_NAV_OPEN.contains("class=\"mobile-nav\""));
    assert_eq!(
        HTML_MOBILE_NAV_HOME_LINK_OPEN,
        "<a class=\"nav-link\" href=\""
    );
    assert_eq!(HTML_MOBILE_NAV_HOME_LINK_CLOSE, "\">Home</a>");
    assert_eq!(
        HTML_MOBILE_NAV_DIRECTORY_LINK_OPEN,
        "<a class=\"nav-link\" href=\""
    );
    assert_eq!(HTML_MOBILE_NAV_DIRECTORY_LINK_CLOSE, "\">Directory</a>");
    assert_eq!(
        HTML_MOBILE_NAV_SECTIONS_OPEN,
        "</nav><div class=\"mobile-nav-sections\">"
    );
    assert_eq!(HTML_MOBILE_NAV_CLOSE, "</div></aside>");
}

#[test]
fn static_light_surfaces_meet_wcag_aa_for_every_emitted_token() {
    let failures: Vec<String> = theme_contrast_failures(HTML_STYLES_AND_HEAD_END, ":root");
    assert!(
        failures.is_empty(),
        "light theme contrast failures:\n{}",
        failures.join("\n")
    );
}

#[test]
fn static_dark_surfaces_meet_wcag_aa_for_every_emitted_token() {
    let failures: Vec<String> =
        theme_contrast_failures(HTML_STYLES_AND_HEAD_END, "[data-theme=\"dark\"]");
    assert!(
        failures.is_empty(),
        "dark theme contrast failures:\n{}",
        failures.join("\n")
    );
}

#[test]
fn static_wcag_math_matches_independent_reference_ratios() {
    assert!((contrast_ratio("#000000", "#FFFFFF", 1.0) - 21.0).abs() < 1e-12);
    assert!((contrast_ratio("#777777", "#FFFFFF", 1.0) - 4.478_089_453_577_215).abs() < 1e-12);
    assert!((contrast_ratio("#767676", "#FFFFFF", 1.0) - 4.542_224_959_605_253).abs() < 1e-12);
    assert!(
        (contrast_ratio("#FFFFFF80", "#000000", 1.0) - contrast_ratio("#808080", "#000000", 1.0))
            .abs()
            < 1e-12
    );
}

fn round2_static_site() -> (DocSite, DocPage) {
    let page: DocPage = DocPage::parse_markdown(
        "/guide/round2",
        "Guide",
        "---\ntitle: Round Two UX\norder: 1\n---\n## Overview\n\nBody.\n\n### Details\n\n```rust\nlet wide_code_value = 1;\n```\n\n| Name | Value |\n| --- | --- |\n| Wide | ABCDEFGHIJKLMNOPQRSTUVWXYZ |\n",
    );
    let site: DocSite = DocSite::new(
        "Round Two Docs".to_string(),
        "Docs".to_string(),
        vec![page.clone()],
    );
    (site, page)
}

#[test]
fn round2_static_inline_toc_disclosure_tracks_heading_breakpoints() {
    let (site, page): (DocSite, DocPage) = round2_static_site();
    let html: String = DocsBuildOptions::render_page_html(&site, &page, "2026-12-11T00:00:00Z");
    assert!(html.contains("<details class=\"toc-disclosure\"><summary>On this page</summary>"));
    assert!(html.contains("href=\"#overview\""));
    assert!(html.contains("href=\"#details\""));
    assert!(html.contains("<aside class=\"toc\" aria-label=\"Table of contents\">"));
    let css: &str = HTML_STYLES_AND_HEAD_END;
    let base: &str = css_block(css, ".toc-disclosure").expect("inline TOC base rule");
    assert_eq!(css_property(base, "display"), Some("none"));
    let compact: &str = css_media_block(css, "(max-width:1179px)").expect("compact TOC media rule");
    let compact_rule: &str =
        css_block(compact, ".toc-disclosure").expect("compact inline TOC rule");
    assert_eq!(css_property(compact_rule, "display"), Some("block"));
    let wide: &str = css_media_block_containing(css, "(min-width:1180px)", ".toc-disclosure")
        .expect("wide TOC media rule");
    let wide_rule: &str = css_block(wide, ".toc-disclosure").expect("wide inline TOC rule");
    assert_eq!(css_property(wide_rule, "display"), Some("none"));
    let plain: DocPage = DocPage::parse_markdown(
        "/guide/plain",
        "Guide",
        "---\ntitle: Plain\n---\nBody without headings.\n",
    );
    let plain_site: DocSite = DocSite::new(
        "Round Two Docs".to_string(),
        "Docs".to_string(),
        vec![plain.clone()],
    );
    let plain_html: String =
        DocsBuildOptions::render_page_html(&plain_site, &plain, "2026-12-11T00:00:00Z");
    assert!(!plain_html.contains("class=\"toc-disclosure\""));
}

#[test]
fn round2_static_copy_fallback_checks_result_and_restores_focus() {
    let script: &str = HTML_SCRIPT_BODY;
    assert!(script.contains("var copied=document.execCommand('copy');"));
    assert!(script.contains("document.body.removeChild(ta);b.focus();return copied===true;"));
    assert!(script.contains("done(fallbackCopy(txt,b));"));
    assert!(script.contains("b.textContent=ok?'Copied':'Copy failed';"));
    assert!(script.contains(
        "if(ta&&ta.parentNode)ta.parentNode.removeChild(ta);if(b)b.focus();return false;"
    ));
}

#[test]
fn round2_static_search_options_expose_selected_and_active_descendant() {
    let topbar: &str = HTML_TOPBAR_DIR_CLOSE;
    let script: &str = HTML_SCRIPT_BODY;
    assert!(topbar.contains("role=\"combobox\""));
    assert!(topbar.contains("aria-controls=\"euv-search-res\""));
    assert!(topbar.contains("aria-expanded=\"false\""));
    assert!(topbar.contains("aria-activedescendant=\"\""));
    assert!(script.contains("a.id='euv-search-option-'+i;"));
    assert!(script.contains("a.setAttribute('role','option');"));
    assert!(script.contains("a.setAttribute('aria-selected','false');"));
    assert!(script.contains("el.setAttribute('aria-selected',selected?'true':'false');"));
    assert!(script.contains("inp.setAttribute('aria-activedescendant',items[sel].id);"));
    assert!(script.contains("inp.removeAttribute('aria-activedescendant');"));
    assert!(script.contains("inp.setAttribute('aria-expanded','true');"));
}

#[test]
fn round2_static_overflow_regions_are_keyboard_focusable() {
    let (site, page): (DocSite, DocPage) = round2_static_site();
    let html: String = DocsBuildOptions::render_page_html(&site, &page, "2026-12-11T00:00:00Z");
    assert!(html.contains("<pre tabindex=\"0\" role=\"region\" aria-label=\"Code block\">"));
    assert!(html.contains(
        "<div class=\"table-wrap\" tabindex=\"0\" role=\"region\" aria-label=\"Table\">"
    ));
    let css: &str = HTML_STYLES_AND_HEAD_END;
    let focus: &str = css_block(
        css,
        ".code-wrap pre:focus-visible,.table-wrap:focus-visible",
    )
    .expect("keyboard overflow focus rule");
    assert!(css_property(focus, "outline").is_some_and(|value: &str| value.contains("2px")));
    assert!(css_property(focus, "outline-offset").is_some());
}

#[test]
fn static_home_uses_collapsible_directory_tree_and_balanced_card_rows() {
    let css: &str = HTML_STYLES_AND_HEAD_END;
    let stat_rule: &str = css_block(css, ".home-stat").expect("home-stat rule");
    assert_eq!(css_property(stat_rule, "flex"), Some("1 1 0"));
    assert_eq!(css_property(stat_rule, "min-width"), Some("0"));
    let feat_rule: &str = css_block(css, ".home-feature").expect("home-feature rule");
    assert_eq!(css_property(feat_rule, "flex"), Some("1 1 0"));
    assert_eq!(css_property(feat_rule, "min-width"), Some("0"));
    let row_rule: &str = css_block(css, ".home-card-row").expect("home-card-row rule");
    assert_eq!(css_property(row_rule, "display"), Some("flex"));
    assert_eq!(css_property(row_rule, "align-items"), Some("stretch"));
    assert!(css_block(css, ".dir-tree").is_some());
    assert!(css_block(css, ".dir-tree-branch").is_some());
    let mobile: &str = css_media_block_containing(css, "(max-width:599px)", ".home-card-row")
        .expect("mobile card row stack rule");
    let mobile_row: &str = css_block(mobile, ".home-card-row").expect("mobile row rule");
    assert_eq!(css_property(mobile_row, "flex-direction"), Some("column"));
    for (feat_count, expected_row_counts) in [
        (4_usize, vec![4_usize]),
        (5_usize, vec![3_usize, 2]),
        (6_usize, vec![3_usize, 3]),
    ] {
        let mut home_md: String = String::from(
            "---\nhome: true\ntitle: Static Home\nstats:\n  - value: 4\n    label: Targets\n  - value: 100%\n    label: Rust\n  - value: Zero\n    label: JS\n  - value: Fast\n    label: Build\nfeatures:\n",
        );
        for idx in 0..feat_count {
            let link_line: &str = if idx == 0 {
                ""
            } else if idx == 1 {
                "    link: https://example.invalid/ext\n"
            } else {
                "    link: /alpha/guide\n"
            };
            home_md.push_str(&format!(
                "  - title: Feature {idx}\n    details: Detail {idx}\n{link_line}"
            ));
        }
        home_md.push_str("---\nHome prose.\n");
        let mut home_page: DocPage = DocPage::parse_markdown("/", "home", &home_md);
        home_page.set_source_meta("README.md".to_string(), true);
        let mut alpha_idx: DocPage =
            DocPage::parse_markdown("/alpha", "alpha", "---\ntitle: Alpha\n---\n# Alpha\n");
        alpha_idx.set_source_meta("alpha/README.md".to_string(), true);
        let mut alpha_guide: DocPage = DocPage::parse_markdown(
            "/alpha/guide",
            "alpha",
            "---\ntitle: Alpha Guide\n---\n# Guide\n",
        );
        alpha_guide.set_source_meta("alpha/guide.md".to_string(), false);
        let mut solo_page: DocPage =
            DocPage::parse_markdown("/solo", "solo", "---\ntitle: Solo Page\n---\n# Solo\n");
        solo_page.set_source_meta("solo.md".to_string(), false);
        let site: DocSite = DocSite::new(
            "Static Docs".to_string(),
            "Docs".to_string(),
            vec![home_page.clone(), alpha_idx, alpha_guide, solo_page],
        );
        let html: String =
            DocsBuildOptions::render_page_html(&site, &home_page, "2026-12-19T00:00:00Z");
        assert!(html.contains("<nav class=\"dir-tree\" aria-label=\"Documentation directory\">"));
        assert!(html.contains("<details class=\"dir-tree-branch\">"));
        assert!(!html.contains("<details class=\"dir-tree-branch\" open>"));
        assert!(!html.contains("<div class=\"dir-grid\">"));
        assert!(!html.contains("<details class=\"dir-card\""));
        assert!(html.contains("class=\"dir-tree-leaf\""));
        let stats_start: usize = html
            .find("<div class=\"home-card-rows home-stats\">")
            .expect("balanced stats block");
        let feats_start: usize = html
            .find("<div class=\"home-card-rows home-features\">")
            .expect("balanced features block");
        let tree_start: usize = html.find("<nav class=\"dir-tree\"").expect("home dir tree");
        let stats_slice: &str = &html[stats_start..feats_start];
        assert_eq!(
            stats_slice.matches("<div class=\"home-card-row\">").count(),
            1
        );
        assert_eq!(stats_slice.matches("class=\"home-stat\"").count(), 4);
        let feats_slice: &str = &html[feats_start..tree_start];
        let row_chunks: Vec<&str> = feats_slice
            .split("<div class=\"home-card-row\">")
            .skip(1)
            .collect();
        let actual_row_counts: Vec<usize> = row_chunks
            .iter()
            .map(|chunk: &&str| chunk.matches("class=\"home-feature\"").count())
            .collect();
        assert_eq!(actual_row_counts, expected_row_counts);
    }
}
