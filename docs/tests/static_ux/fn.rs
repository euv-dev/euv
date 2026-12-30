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

#[test]
fn static_xss_hardening_escapes_hmr_base_raw_html_links_and_fallback_images() {
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let src_dir: PathBuf = env::temp_dir().join(format!("euv_docs_xss_src_{stamp}"));
    let out_dir: PathBuf = env::temp_dir().join(format!("euv_docs_xss_out_{stamp}"));
    let _: io::Result<()> = fs::remove_dir_all(&src_dir);
    let _: io::Result<()> = fs::remove_dir_all(&out_dir);
    fs::create_dir_all(&src_dir).unwrap();
    fs::write(
        src_dir.join("README.md"),
        "---\ntitle: Security Check\n---\n\n<svg/onload=alert(1)>\n\n<style>body{display:none}</style>\n\n<base href=\"https://evil.invalid/\">\n\n<meta http-equiv=\"refresh\" content=\"0;url=https://evil.invalid/\">\n\n<math><mtext>x</mtext></math>\n\n<form action=\"https://evil.invalid\"><input></form>\n\n<img/onerror=alert(1)>\n\n<div\"onclick=alert(1)>q</div>\n\n<a href=\"&#x6a;avascript:alert(1)\">ent</a>\n\n<a href=\"java&#x09;script:alert(1)\">tab</a>\n\n<a href=\"data:text/html,<script>alert(1)</script>\">rawdata</a>\n\n[DataLink](data:text/html,<script>alert(1)</script>)\n\n[CtrlJs](&#x01;javascript:alert(1))\n",
    )
    .unwrap();
    let mut opts: DocsBuildOptions = DocsBuildOptions::default();
    opts.set_base_url("/docs/</script><img onerror=1>".to_string())
        .set_hmr_endpoint(Some(
            "/__euv_hmr?a=1&b=2&x=');</script><script>alert(1)//".to_string(),
        ));
    let _: GeneratedSiteReport = build_docs_bundle(&src_dir, &out_dir, &opts).unwrap();
    let html: String = fs::read_to_string(out_dir.join("index.html")).unwrap();
    let _: io::Result<()> = fs::remove_dir_all(&src_dir);
    let _: io::Result<()> = fs::remove_dir_all(&out_dir);
    assert!(
        html.contains("new EventSource(\"/__euv_hmr?a=1&b=2&x=');<\\/script><script>alert(1)//\")")
    );
    assert!(!html.contains("a=1&amp;b=2"));
    assert!(html.contains("window.__EUV_DOCS_BASE__=\"/docs/<\\/script><img onerror=1>\""));
    assert!(!html.contains("<svg/onload="));
    assert!(!html.contains("<style>body{display:none}</style>"));
    assert!(!html.contains("<base href="));
    assert!(!html.contains("<meta http-equiv=\"refresh\""));
    assert!(!html.contains("<math>"));
    assert!(!html.contains("<form action="));
    assert!(!html.contains("<img/onerror="));
    assert!(!html.contains("<div\"onclick="));
    assert!(!html.contains("href=\"&#x6a;avascript:"));
    assert!(!html.contains("href=\"java&#x09;script:"));
    assert!(!html.contains("href=\"data:text/html"));
    assert!(html.contains("<a href=\"#\">DataLink</a>"));
    assert!(html.contains("<a href=\"#\">CtrlJs</a>"));
    let fallback_page: DocPage = DocPage::new(
        "/guide/fb".to_string(),
        "Fallback".to_string(),
        1,
        "Guide".to_string(),
        String::new(),
        vec![
            DocBlock::Image {
                alt: "Bad".to_string(),
                src: "javascript:alert(1)".to_string(),
            },
            DocBlock::Image {
                alt: "Good".to_string(),
                src: "./pic.png".to_string(),
            },
        ],
        Vec::new(),
    );
    let fb_site: DocSite = DocSite::new(
        "FB".to_string(),
        "Desc".to_string(),
        vec![fallback_page.clone()],
    );
    let fb_html: String =
        DocsBuildOptions::render_page_html(&fb_site, &fallback_page, "2026-12-29T00:00:00Z");
    assert!(!fb_html.contains("javascript:alert(1)"));
    assert!(fb_html.contains("src=\"/guide/pic.png\""));
}

#[test]
fn static_password_protected_pages_redact_content_and_exclude_sitemap() {
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let src_dir: PathBuf = env::temp_dir().join(format!("euv_docs_pw_static_src_{stamp}"));
    let out_dir: PathBuf = env::temp_dir().join(format!("euv_docs_pw_static_out_{stamp}"));
    let _: io::Result<()> = fs::remove_dir_all(&src_dir);
    let _: io::Result<()> = fs::remove_dir_all(&out_dir);
    fs::create_dir_all(src_dir.join("secret")).unwrap();
    fs::write(
        src_dir.join("README.md"),
        "---\nhome: true\ntitle: Public Site\n---\n# Public Site\n\nPublic intro.\n",
    )
    .unwrap();
    fs::write(
        src_dir.join("secret/vault.md"),
        "---\ntitle: Secret Vault\ndescription: SecretLeadLine\npassword: my-secret-pass\n---\n# Secret Vault\n\n## HiddenSectionHeading\n\nTopSecretPayloadValue.\n",
    )
    .unwrap();
    let _: GeneratedSiteReport =
        build_docs_bundle(&src_dir, &out_dir, &DocsBuildOptions::default()).unwrap();
    let vault_html: String = fs::read_to_string(out_dir.join("secret/vault/index.html")).unwrap();
    let sitemap: String = fs::read_to_string(out_dir.join("sitemap.xml")).unwrap();
    let dir_html: String = fs::read_to_string(out_dir.join("directory/index.html")).unwrap();
    let _: io::Result<()> = fs::remove_dir_all(&src_dir);
    let _: io::Result<()> = fs::remove_dir_all(&out_dir);
    assert!(!sitemap.contains("/secret/vault"));
    assert!(!vault_html.contains("TopSecretPayloadValue"));
    assert!(!vault_html.contains("SecretLeadLine"));
    assert!(!vault_html.contains("HiddenSectionHeading"));
    assert!(!vault_html.contains("my-secret-pass"));
    assert!(vault_html.contains("locked-notice"));
    assert!(!dir_html.contains("SecretLeadLine"));
    assert!(!dir_html.contains("TopSecretPayloadValue"));
}

#[test]
fn static_mixed_case_dirs_keep_sidebar_and_slugify_colocated_media() {
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let src_dir: PathBuf = env::temp_dir().join(format!("euv_docs_mixed_dir_src_{stamp}"));
    let out_dir: PathBuf = env::temp_dir().join(format!("euv_docs_mixed_dir_out_{stamp}"));
    let _: io::Result<()> = fs::remove_dir_all(&src_dir);
    let _: io::Result<()> = fs::remove_dir_all(&out_dir);
    fs::create_dir_all(src_dir.join("API_Guide")).unwrap();
    fs::create_dir_all(src_dir.join("Other_Proj")).unwrap();
    fs::write(
        src_dir.join("README.md"),
        "---\nhome: true\ntitle: Root\n---\n",
    )
    .unwrap();
    fs::write(
        src_dir.join("API_Guide/README.md"),
        "---\ntitle: API Overview\norder: 1\n---\n# API Overview\n\nIntro.\n",
    )
    .unwrap();
    fs::write(
        src_dir.join("API_Guide/Auth_Flow.md"),
        "---\ntitle: Auth Flow\norder: 2\n---\n# Auth Flow\n\n![Flow](./diagram.svg)\n",
    )
    .unwrap();
    fs::write(src_dir.join("API_Guide/diagram.svg"), "<svg></svg>").unwrap();
    fs::write(
        src_dir.join("Other_Proj/page.md"),
        "---\ntitle: Other Page\n---\n# Other Page\n",
    )
    .unwrap();
    let _: GeneratedSiteReport =
        build_docs_bundle(&src_dir, &out_dir, &DocsBuildOptions::default()).unwrap();
    let auth_html: String =
        fs::read_to_string(out_dir.join("api-guide/auth-flow/index.html")).unwrap();
    let slugged_media_exists: bool = out_dir.join("api-guide/diagram.svg").is_file();
    let _: io::Result<()> = fs::remove_dir_all(&src_dir);
    let _: io::Result<()> = fs::remove_dir_all(&out_dir);
    assert!(auth_html.contains("<aside id=\"euv-sidebar\""));
    assert!(auth_html.contains("API Overview"));
    assert!(auth_html.contains("Auth Flow"));
    assert!(!auth_html.contains(">Other Page</a>"));
    assert!(auth_html.contains("src=\"/api-guide/diagram.svg\""));
    assert!(slugged_media_exists);
}

#[test]
fn static_client_script_fixes_search_queue_retry_toc_scrollspy_slash_and_dir_badge() {
    let script: &str = HTML_SCRIPT_BODY;
    assert!(script.contains("idxCallbacks"));
    assert!(script.contains("idx=null;idxLoading=false"));
    assert!(!script.contains("idx=[];idxLoading=false"));
    assert!(script.contains("tocHeadings"));
    assert!(script.contains("activeId"));
    assert!(script.contains("isContentEditable"));
    assert!(script.contains("dir-badge"));
}

#[test]
fn static_markdown_options_headings_mark_and_custom_containers_work_accurately() {
    let md: &str = "---\ntitle: Overview\n---\n\n## Overview\n\nSmart check: -- and \"quotes\".\n\n## Rich [Link](/guide/next) ![Icon](./ic.png) $x^2$ H~2~O 2^10^ [^fn1] ==mark== :rocket:\n\nCode expr: if x == 1 and y == 2 then ==real mark== end.\n\n::: important Key Rule\nSee [RefLink][r1].\n:::\n\n::: caution Watch Out\nBe careful.\n:::\n\n::: details Outer Box\n::: tip Inner Tip\nNested content.\n:::\n:::\n\n````markdown\n```rust\n::: tip NotACallout\n```\n````\n\nInline ```code``` before callout:\n\n::: note After Inline\nVisible note.\n:::\n\n[r1]: https://example.com/ref\n[^fn1]: Footnote text.\n";
    let page: DocPage = DocPage::parse_markdown("/guide/overview", "Guide", md);
    let site: DocSite = DocSite::new("Docs".to_string(), "Desc".to_string(), vec![page.clone()]);
    let html: String = DocsBuildOptions::render_page_html(&site, &page, "2026-12-29T00:00:00Z");
    assert!(html.contains("<h2 id=\"overview\">Overview"));
    assert!(html.contains("-- and &quot;quotes&quot;."));
    assert!(!html.contains('\u{2013}'));
    assert!(!html.contains('\u{201c}'));
    assert!(html.contains("href=\"/guide/next/\">Link</a>"));
    assert!(html.contains("src=\"/guide/ic.png\""));
    assert!(html.contains("class=\"math-inline\""));
    assert!(html.contains("<sub>2</sub>"));
    assert!(html.contains("<sup>10</sup>"));
    assert!(html.contains("href=\"#fn-fn1\""));
    assert!(html.contains("<mark>mark</mark>"));
    assert!(html.contains("🚀"));
    assert!(!html.contains("<mark> 1 and y </mark>"));
    assert!(html.contains("<mark>real mark</mark>"));
    assert!(html.contains("callout-important"));
    assert!(html.contains("href=\"https://example.com/ref\""));
    assert!(html.contains("callout-caution"));
    assert!(html.contains("<details class=\"callout callout-details\"><summary>Outer Box</summary><div class=\"callout callout-tip\">"));
    assert!(!html.contains("callout-title\">NotACallout"));
    assert!(html.contains("callout-note"));
    assert!(html.contains("Visible note."));
}

#[test]
fn static_routing_base_url_public_404_nojekyll_rebuild_and_directory_collision() {
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root: PathBuf = env::temp_dir().join(format!("euv_docs_routing_p17_{stamp}"));
    let src_dir: PathBuf = root.join("src");
    let out_dir: PathBuf = root.join("out");
    let _: io::Result<()> = fs::remove_dir_all(&root);
    fs::create_dir_all(src_dir.join("guide")).unwrap();
    fs::create_dir_all(src_dir.join("public/nested")).unwrap();
    fs::write(src_dir.join("public/robots.txt"), "User-agent: *\n").unwrap();
    fs::write(src_dir.join("public/nested/info.txt"), "ok").unwrap();
    fs::write(
        src_dir.join("guide/start.md"),
        "---\ntitle: Start\norder: 1\n---\n# Start\n\n[Diag](./pipeline-diagram.svg) [Spec](../spec.pdf) [Ver](./v1.0) [CN](./%E6%8C%87%E5%8D%97.Md)\n",
    )
    .unwrap();
    fs::write(
        src_dir.join("guide/指南.md"),
        "---\ntitle: 指南\norder: 2\n---\n# 指南\n\nBody.\n",
    )
    .unwrap();
    fs::write(
        src_dir.join("directory.md"),
        "---\ntitle: Custom Directory\n---\n# Custom Directory\n\nUserAuthoredDirectoryMarker.\n",
    )
    .unwrap();
    let mut opts_norm: DocsBuildOptions = DocsBuildOptions::default();
    opts_norm.set_base_url("docs".to_string());
    let _: GeneratedSiteReport = build_docs_bundle(&src_dir, &out_dir, &opts_norm).unwrap();
    assert!(out_dir.join("robots.txt").is_file());
    assert!(out_dir.join("nested/info.txt").is_file());
    assert!(!out_dir.join("public/robots.txt").exists());
    assert!(out_dir.join("404.html").is_file());
    assert!(out_dir.join(".nojekyll").is_file());
    let start_html: String = fs::read_to_string(out_dir.join("guide/start/index.html")).unwrap();
    assert!(start_html.contains("href=\"/docs/guide/pipeline-diagram.svg\""));
    assert!(start_html.contains("href=\"/docs/spec.pdf\""));
    assert!(start_html.contains("href=\"/docs/guide/v1.0\""));
    assert!(start_html.contains("href=\"/docs/guide/指南/\""));
    let custom_dir_html: String = fs::read_to_string(out_dir.join("directory/index.html")).unwrap();
    assert!(custom_dir_html.contains("UserAuthoredDirectoryMarker"));
    let first_index: String = fs::read_to_string(out_dir.join("index.html")).unwrap();
    assert!(first_index.contains("Start") || first_index.contains("Custom Directory"));
    fs::write(
        src_dir.join("guide/start.md"),
        "---\ntitle: Start\norder: 1\n---\n# Start\n\nRefreshedRebuildMarker.\n",
    )
    .unwrap();
    fs::remove_file(src_dir.join("directory.md")).unwrap();
    let mut opts_rel: DocsBuildOptions = DocsBuildOptions::default();
    opts_rel.set_base_url("./".to_string());
    let _: GeneratedSiteReport = build_docs_bundle(&src_dir, &out_dir, &opts_rel).unwrap();
    let refreshed_index: String = fs::read_to_string(out_dir.join("index.html")).unwrap();
    assert!(refreshed_index.contains("RefreshedRebuildMarker"));
    let nested_rel_html: String =
        fs::read_to_string(out_dir.join("guide/start/index.html")).unwrap();
    assert!(nested_rel_html.contains("href=\"../../\""));
    assert!(nested_rel_html.contains("href=\"../../guide/指南/\""));
    assert!(nested_rel_html.contains("window.__EUV_DOCS_BASE__=\"../..\""));
    let dir_rel_html: String = fs::read_to_string(out_dir.join("directory/index.html")).unwrap();
    assert!(dir_rel_html.contains("href=\"../\""));
    assert!(dir_rel_html.contains("window.__EUV_DOCS_BASE__=\"..\""));
    let _: io::Result<()> = fs::remove_dir_all(&root);
}

#[test]
fn static_site_metadata_localization_hide_sidebar_general_nav_and_pager() {
    let mut root_page: DocPage = DocPage::parse_markdown(
        "/",
        "General",
        "---\nhome: true\ntitle: Portal\n---\n# Portal\n",
    );
    root_page.set_source_meta("README.md".to_string(), true);
    let mut appreciate: DocPage = DocPage::parse_markdown(
        "/appreciate",
        "General",
        "---\ntitle: Appreciate\norder: 2\n---\n# Appreciate\n\nThanks.\n",
    );
    appreciate.set_source_meta("appreciate.md".to_string(), false);
    let mut hidden_page: DocPage = DocPage::parse_markdown(
        "/guide/hidden",
        "Guide",
        "---\ntitle: Hidden Page\nsidebar: false\norder: 1\n---\n# Hidden Page\n\nHidden.\n",
    );
    hidden_page.set_source_meta("guide/hidden.md".to_string(), false);
    let mut page_a: DocPage = DocPage::parse_markdown(
        "/guide/a",
        "Guide",
        "---\ntitle: Page A\norder: 2\n---\n# Page A\n\n## Intro\n\nAlpha.\n",
    );
    page_a.set_source_meta("guide/a.md".to_string(), false);
    let mut page_b: DocPage = DocPage::parse_markdown(
        "/guide/b",
        "Guide",
        "---\ntitle: Page B\norder: 3\n---\n# Page B\n\nBeta.\n",
    );
    page_b.set_source_meta("guide/b.md".to_string(), false);
    let mut site: DocSite = DocSite::new(
        "Acme Docs".to_string(),
        "Tag".to_string(),
        vec![
            root_page.clone(),
            appreciate.clone(),
            hidden_page.clone(),
            page_a.clone(),
            page_b.clone(),
        ],
    );
    site.set_lang("zh-CN".to_string())
        .set_logo("/img/acme.svg".to_string())
        .set_toc_label("本页目录".to_string())
        .set_prev_label("上一篇".to_string())
        .set_next_label("下一篇".to_string())
        .set_footer("MIT © Acme".to_string())
        .set_footer_items(vec![DocFooterItem::new(
            "ICP-12345".to_string(),
            "https://beian.miit.gov.cn/".to_string(),
            String::new(),
            String::new(),
        )])
        .set_navbar(vec![DocNavbarItem::new(
            "Blog".to_string(),
            "https://example.com/blog".to_string(),
        )])
        .set_locales(vec![
            DocLocaleConfig {
                prefix: "/".to_string(),
                dir: "zh".to_string(),
                lang: "zh-CN".to_string(),
                label: "简体中文".to_string(),
                ..DocLocaleConfig::default()
            },
            DocLocaleConfig {
                prefix: "/en/".to_string(),
                dir: "en".to_string(),
                lang: "en-US".to_string(),
                label: "English".to_string(),
                ..DocLocaleConfig::default()
            },
        ]);
    let page_a_html: String =
        DocsBuildOptions::render_page_html(&site, &page_a, "2026-12-29T00:00:00Z");
    assert!(page_a_html.contains("<html lang=\"zh-CN\">"));
    assert!(page_a_html.contains("href=\"/img/acme.svg\""));
    assert!(page_a_html.contains("<img class=\"brand-logo\" src=\"/img/acme.svg\""));
    assert!(!page_a_html.contains("devhub.vip"));
    assert!(page_a_html.contains("<summary>本页目录</summary>"));
    assert!(page_a_html.contains("<div class=\"toc-title\">本页目录</div>"));
    assert!(page_a_html.contains("<div class=\"pager-label\">下一篇</div>"));
    assert!(page_a_html.contains("MIT © Acme"));
    assert!(page_a_html.contains("ICP-12345"));
    assert!(page_a_html.contains("https://example.com/blog"));
    assert!(page_a_html.contains("English"));
    assert!(!page_a_html.contains(">Hidden Page</a>"));
    let hidden_html: String =
        DocsBuildOptions::render_page_html(&site, &hidden_page, "2026-12-29T00:00:00Z");
    assert!(!hidden_html.contains("<aside id=\"euv-sidebar\""));
    let home_html: String =
        DocsBuildOptions::render_page_html(&site, &root_page, "2026-12-29T00:00:00Z");
    assert!(home_html.contains("href=\"/appreciate/\">Appreciate</a>"));
    let page_b_html: String =
        DocsBuildOptions::render_page_html(&site, &page_b, "2026-12-29T00:00:00Z");
    assert!(page_b_html.contains("<div class=\"pager-label\">上一篇</div>"));
    let mut count_home: DocPage = DocPage::parse_markdown(
        "/",
        "Home",
        "---\nhome: true\ntitle: Count Home\n---\n# Count Home\n",
    );
    count_home.set_source_meta("README.md".to_string(), true);
    let mut disabled_readme: DocPage = DocPage::parse_markdown(
        "/sec",
        "Sec",
        "---\ntitle: Sec\nindex: false\n---\n# Sec\n\nOverview.\n",
    );
    disabled_readme.set_source_meta("sec/README.md".to_string(), true);
    let mut child_page: DocPage = DocPage::parse_markdown(
        "/sec/item",
        "Sec",
        "---\ntitle: Item\n---\n# Item\n\nBody.\n",
    );
    child_page.set_source_meta("sec/item.md".to_string(), false);
    let count_site: DocSite = DocSite::new(
        "Count".to_string(),
        "Desc".to_string(),
        vec![count_home.clone(), disabled_readme, child_page],
    );
    let count_html: String =
        DocsBuildOptions::render_page_html(&count_site, &count_home, "2026-12-29T00:00:00Z");
    assert!(count_html.contains("<span class=\"dir-badge\">1</span>"));
}

#[test]
fn static_mermaid_echarts_svg_and_css_display_fixes() {
    let md: &str = "# Diagrams\n\n```mermaid\nflowchart LR\n  A[Start] --> A\n  A --> B[End]\n```\n\n```mermaid\nflowchart LR\n  X --> Y\n```\n\n```mermaid\npie title Many\n\"S1\" : 100\n\"S2\" : 0\n\"S3\" : -10\n```\n\n```mermaid\npie title Twelve\n\"A1\" : 10\n\"A2\" : 10\n\"A3\" : 10\n\"A4\" : 10\n\"A5\" : 10\n\"A6\" : 10\n\"A7\" : 10\n\"A8\" : 10\n\"A9\" : 10\n\"A10\" : 10\n\"A11\" : 10\n\"A12\" : 10\n```\n\n```echart\ntype: bar\ntitle: Multi Bar\nlabels: [Q1, Q2]\nseries: Alpha = [-20, 40]\nseries: Beta = [10, 30]\n```\n\n```mermaid\nxychart-beta\ntitle Fractional\nx-axis [A, B]\ny-axis \"score\" 0 --> 1\nbar [0.25, 0.75]\n```\n\n```mermaid\nsequenceDiagram\n  participant A\n  participant B\n  B->>B: VeryLongRightmostSelfCallLabel\n```\n\n```mermaid\ngitGraph\n  commit id: \"c1\" tag: \"v2026.12-release-candidate\"\n```\n";
    let page: DocPage = DocPage::parse_markdown("/diag", "Guide", md);
    let site: DocSite = DocSite::new("Docs".to_string(), "Desc".to_string(), vec![page.clone()]);
    let html: String = DocsBuildOptions::render_page_html(&site, &page, "2026-12-29T00:00:00Z");
    assert!(html.contains("id=\"euv-m-arrow-1\""));
    assert!(html.contains("id=\"euv-m-arrow-2\""));
    assert!(html.contains("url(#euv-m-arrow-1)"));
    assert!(html.contains("url(#euv-m-arrow-2)"));
    assert!(html.contains("<path d=\"M "));
    assert!(html.contains("<circle cx=\"112.0\" cy=\""));
    assert!(!html.contains("y=\"-"));
    assert!(html.contains("-20"));
    assert!(html.contains("Alpha"));
    assert!(html.contains("Beta"));
    assert!(html.contains("0.25"));
    assert!(html.contains("0.75"));
    assert!(!html.contains("width=\"46\" height=\"15\""));
    let css: &str = HTML_STYLES_AND_HEAD_END;
    let code_rule: &str = css_block(css, ".content code").expect("inline code rule");
    assert_eq!(css_property(code_rule, "display"), Some("inline"));
    assert_eq!(css_property(code_rule, "text-align"), Some("left"));
    let dir_sub_rule: &str = css_block(css, ".dir-sub").expect("dir-sub rule");
    assert_eq!(css_property(dir_sub_rule, "grid-column"), Some("1 / -1"));
    let mobile_topbar: &str = css_media_block_containing(css, "(max-width:767px)", ".brand-name")
        .expect("mobile topbar media");
    let brand_name: &str = css_block(mobile_topbar, ".brand-name").expect("mobile brand-name");
    assert_eq!(
        css_property(brand_name, "max-width"),
        Some("min(46vw,180px)")
    );
}

#[test]
fn static_generator_covers_nav_footer_locked_locales_entities_headings_and_assets() {
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d: Duration| d.as_nanos())
        .unwrap_or(0);
    let src_dir: PathBuf = env::temp_dir().join(format!("euv_docs_static_cov_src_{stamp}"));
    let out_dir: PathBuf = env::temp_dir().join(format!("euv_docs_static_cov_out_{stamp}"));
    let _: io::Result<()> = fs::remove_dir_all(&src_dir);
    let _: io::Result<()> = fs::remove_dir_all(&out_dir);
    fs::create_dir_all(src_dir.join("public/nested")).unwrap();
    fs::create_dir_all(src_dir.join("assets")).unwrap();
    fs::create_dir_all(src_dir.join("GuideDir")).unwrap();
    fs::write(src_dir.join("public/nested/hello.txt"), "public-file").unwrap();
    fs::write(src_dir.join("assets/banner.png"), b"png-bytes").unwrap();
    fs::write(src_dir.join("GuideDir/pic.png"), b"colocated-png").unwrap();
    fs::write(src_dir.join("GuideDir/spec.pdf"), b"pdf-bytes").unwrap();
    fs::write(
        src_dir.join("README.md"),
        "---\nhome: true\ntitle: Cov Home\nsite:\n  title: CovDocs\n  logo: ./assets/banner.png\n---\n# Cov Home\n",
    )
    .unwrap();
    fs::write(
        src_dir.join("GuideDir/rich.md"),
        "---\ntitle: Rich Headings\n---\n# Rich Headings\n\n## ![alt text](pic.png \"pic title\") [Ext](https://example.com \"ext title\") x^2^ y~i~ ==mark== [^fn1]\n\n![soft\nbreak](pic.png \"setext title\")\n---\n\n[Spec](spec.pdf) and [Bad](&#X6A;&#97;vascript&colon;&tab;&newline;alert(1)) and [Ent](https://example.com/?a=1&amp;b=&lt;&gt;&quot;&apos;&nbsp;&unknown;&&#99999999;)\n\n~~~rust\nlet x: usize = 1;\n~~~\n\n[^fn1]: Footnote body.\n",
    )
    .unwrap();
    let mut build_opts: DocsBuildOptions = DocsBuildOptions::default();
    let _: &mut DocsBuildOptions = build_opts.set_base_url("docs/".to_string());
    let _: GeneratedSiteReport = build_docs_bundle(&src_dir, &out_dir, &build_opts).unwrap();
    assert!(out_dir.join("nested/hello.txt").is_file());
    assert!(out_dir.join("assets/banner.png").is_file());
    let rich_html: String = fs::read_to_string(out_dir.join("guidedir/rich.html")).unwrap();
    assert!(rich_html.contains("title=\"pic title\""));
    assert!(rich_html.contains("title=\"ext title\""));
    assert!(rich_html.contains("<sup>2</sup>"));
    assert!(rich_html.contains("<sub>i</sub>"));
    assert!(rich_html.contains("<mark>mark</mark>"));
    assert!(rich_html.contains("href=\"#\""));
    let _: io::Result<()> = fs::remove_dir_all(&src_dir);
    let _: io::Result<()> = fs::remove_dir_all(&out_dir);
    let mut locked_page: DocPage = DocPage::parse_markdown(
        "/secret",
        "Secret",
        "---\ntitle: Secret\npassword: topsecret\n---\n# Secret\n\nHidden body.\n",
    );
    locked_page.set_source_meta("secret.md".to_string(), false);
    for (lang, expected_lock, logo_val, footer_link) in [
        (
            "zh-CN",
            STATIC_LOCK_TITLE_ZH,
            "javascript:alert(1)",
            "https://example.com/legal",
        ),
        ("ja-JP", STATIC_LOCK_TITLE_JA, "vbscript:run", "/guide"),
        ("ko-KR", STATIC_LOCK_TITLE_KO, "data:text/html,<svg/>", ""),
        (
            "en-US",
            STATIC_LOCK_TITLE_EN,
            "https://cdn.example.com/logo.png",
            "/about",
        ),
    ] {
        let mut site: DocSite = DocSite::new(
            "Acme".to_string(),
            "Desc".to_string(),
            vec![locked_page.clone()],
        );
        site.set_lang(lang.to_string());
        site.set_logo(logo_val.to_string());
        site.set_footer("Copyright Acme".to_string());
        site.set_footer_link(footer_link.to_string());
        site.set_navbar(vec![
            DocNavbarItem::new(" ".to_string(), "/ignored".to_string()),
            DocNavbarItem::new("BadJs".to_string(), "javascript:alert(1)".to_string()),
            DocNavbarItem::new("BadVb".to_string(), "vbscript:x".to_string()),
            DocNavbarItem::new("BadData".to_string(), "data:text/html,x".to_string()),
            DocNavbarItem::new("Anchor".to_string(), "#top".to_string()),
            DocNavbarItem::new("Mail".to_string(), "mailto:hi@example.com".to_string()),
            DocNavbarItem::new("Guide".to_string(), "/guide".to_string()),
            DocNavbarItem::new("Manual".to_string(), "/assets/manual.pdf".to_string()),
            DocNavbarItem::new("Rel".to_string(), "rel.html".to_string()),
        ]);
        site.set_footer_items(vec![
            DocFooterItem::new(" ".to_string(), String::new(), String::new(), String::new()),
            DocFooterItem::new(
                "ExtItem".to_string(),
                "https://example.com/ext".to_string(),
                "/img/badge.png".to_string(),
                "Badge".to_string(),
            ),
            DocFooterItem::new(
                "IntItem".to_string(),
                "/privacy".to_string(),
                "javascript:alert(1)".to_string(),
                "Bad".to_string(),
            ),
            DocFooterItem::new(
                "PlainItem".to_string(),
                String::new(),
                "/img/plain.png".to_string(),
                "Plain".to_string(),
            ),
        ]);
        site.set_locales(vec![
            DocLocaleConfig {
                prefix: String::new(),
                dir: "en".to_string(),
                lang: "en-US".to_string(),
                label: String::new(),
                ..DocLocaleConfig::default()
            },
            DocLocaleConfig {
                prefix: "/ja/".to_string(),
                dir: "ja".to_string(),
                lang: "ja-JP".to_string(),
                label: "日本語".to_string(),
                ..DocLocaleConfig::default()
            },
        ]);
        site.set_locale_prefix("/sub/".to_string());
        let html: String =
            DocsBuildOptions::render_page_html(&site, &locked_page, "2026-12-30T00:00:00Z");
        assert!(html.contains(expected_lock));
        assert!(!html.contains("Hidden body."));
        assert!(html.contains("ExtItem"));
        assert!(html.contains("IntItem"));
        assert!(html.contains("PlainItem"));
    }
}

#[test]
fn static_mermaid_covers_all_flow_sequence_and_class_relationship_markers() {
    let md: &str = "# Mermaid Coverage\n\n```mermaid\nflowchart LR\n  A <--> B\n  B o--o C\n  C x--x D\n  D --- E\n  E --o F\n  F --x G\n  G -.-> H\n  H ==> I\n```\n\n```mermaid\nsequenceDiagram\n  autonumber\n  participant A\n  participant B\n  A-xB: cross\n  A--xB: dashcross\n  A->B: open\n  A-->B: dashopen\n```\n\n```mermaid\nclassDiagram\n  class Service {\n    <<interface>>\n    +run()\n  }\n  A *-- B : comp\n  B o-- C : aggr\n  C -- D : link\n  D --> E : assoc\n  E ..> F : dep\n  F <|-- G : inh\n  G <|.. H : real\n```\n";
    let page: DocPage = DocPage::parse_markdown("/mermaid-all", "Guide", md);
    let site: DocSite = DocSite::new("Docs".to_string(), "Desc".to_string(), vec![page.clone()]);
    let html: String = DocsBuildOptions::render_page_html(&site, &page, "2026-12-30T00:00:00Z");
    assert!(html.contains("euv-m-circle-"));
    assert!(html.contains("euv-m-cross-"));
    assert!(html.contains("euv-m-comp-"));
    assert!(html.contains("euv-m-aggr-"));
    assert!(html.contains("euv-m-inherit-"));
    assert!(html.contains("1. cross"));
    assert!(html.contains("interface"));
}
