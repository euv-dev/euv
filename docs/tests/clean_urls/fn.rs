use super::*;

fn write_clean_url_fixture(src_dir: &Path) {
    let _: io::Result<()> = fs::create_dir_all(src_dir.join("guide"));
    let _: io::Result<()> = fs::create_dir_all(src_dir.join("api"));
    let _: io::Result<()> = fs::write(
        src_dir.join("README.md"),
        "---\nhome: true\ntitle: Clean Home\nactions:\n  - text: Start\n    link: /guide/start\n    primary: true\n---\n# Clean Home\n\n[Start markdown](./guide/start.md)\n\n[Directory](/directory)\n",
    );
    let _: io::Result<()> = fs::write(
        src_dir.join("guide/start.md"),
        "---\ntitle: Start\norder: 1\n---\n# Start\n\n## Overview\n\n[Next markdown](./next.md)\n\n[Next extensionless](./next)\n\n[API](../api/signals.md)\n\n[Root](/README.md)\n",
    );
    let _: io::Result<()> = fs::write(
        src_dir.join("guide/next.md"),
        "---\ntitle: Next\norder: 2\n---\n# Next\n\n## Overview\n\nNext body.\n",
    );
    let _: io::Result<()> = fs::write(
        src_dir.join("api/signals.md"),
        "---\ntitle: Signals\norder: 1\n---\n# Signals\n\n## Overview\n\nAPI body.\n",
    );
    let _: io::Result<()> = fs::write(
        src_dir.join("standalone.md"),
        "---\ntitle: Standalone\norder: 1\n---\n# Standalone\n\nStandalone body.\n",
    );
}

fn build_clean_url_fixture(tag: &str) -> (PathBuf, PathBuf) {
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed: Duration| elapsed.as_nanos())
        .unwrap_or(0);
    let src_dir: PathBuf = env::temp_dir().join(format!("euv_docs_html_urls_src_{tag}_{stamp}"));
    let out_dir: PathBuf = env::temp_dir().join(format!("euv_docs_html_urls_out_{tag}_{stamp}"));
    let _: io::Result<()> = fs::remove_dir_all(&src_dir);
    let _: io::Result<()> = fs::remove_dir_all(&out_dir);
    write_clean_url_fixture(&src_dir);
    let mut options: DocsBuildOptions = DocsBuildOptions::default();
    let _: &mut DocsBuildOptions = options
        .set_base_url("/docs".to_string())
        .set_clean_urls(false);
    let report: GeneratedSiteReport =
        build_docs_bundle(&src_dir, &out_dir, &options).expect("build html URL fixture");
    assert_eq!(report.get_page_count(), 5);
    (src_dir, out_dir)
}

fn collect_html_files(dir: &Path, current: &Path, files: &mut Vec<PathBuf>) {
    let entries: Vec<DirEntry> = fs::read_dir(current)
        .expect("read generated directory")
        .map(|entry: io::Result<DirEntry>| entry.expect("generated directory entry"))
        .collect();
    for entry in entries {
        let path: PathBuf = entry.path();
        if path.is_dir() {
            collect_html_files(dir, &path, files);
        } else if path.extension().and_then(|value: &OsStr| value.to_str()) == Some("html") {
            let relative: PathBuf = path
                .strip_prefix(dir)
                .expect("strip output root")
                .to_path_buf();
            files.push(relative);
        }
    }
}

fn extract_attribute_values(source: &str, attribute: &str) -> Vec<String> {
    let marker: String = format!("{attribute}=\"");
    source
        .split(&marker)
        .skip(1)
        .filter_map(|tail: &str| {
            let end: usize = tail.find('"')?;
            Some(tail[..end].replace("&amp;", "&"))
        })
        .collect()
}

fn extract_json_string_field(source: &str, field: &str) -> Vec<String> {
    let marker: String = format!("\"{field}\":");
    source
        .split(&marker)
        .skip(1)
        .filter_map(|tail: &str| {
            let value: &str = tail.trim_start().strip_prefix('"')?;
            let end: usize = value.find('"')?;
            Some(value[..end].to_string())
        })
        .collect()
}

fn extract_xml_elements(source: &str, element: &str) -> Vec<String> {
    let open: String = format!("<{element}>");
    let close: String = format!("</{element}>");
    source
        .split(&open)
        .skip(1)
        .filter_map(|tail: &str| {
            let end: usize = tail.find(&close)?;
            Some(tail[..end].replace("&amp;", "&"))
        })
        .collect()
}

fn starts_with_ignore_case(value: &str, prefix: &str) -> bool {
    value
        .get(..prefix.len())
        .is_some_and(|candidate: &str| candidate.eq_ignore_ascii_case(prefix))
}

fn resolve_internal_href(current_file: &Path, base: &str, href: &str) -> Option<PathBuf> {
    let value: &str = href.trim();
    if value.is_empty()
        || value.starts_with('#')
        || starts_with_ignore_case(value, SCHEME_HTTP)
        || starts_with_ignore_case(value, SCHEME_HTTPS)
        || starts_with_ignore_case(value, SCHEME_MAILTO)
        || starts_with_ignore_case(value, SCHEME_DATA)
        || starts_with_ignore_case(value, SCHEME_JAVASCRIPT)
    {
        return None;
    }
    let path_and_query: &str = value.split('#').next().unwrap_or_default();
    let raw_path: &str = path_and_query.split('?').next().unwrap_or_default();
    let without_base: &str = if base.is_empty() {
        raw_path
    } else if raw_path == base {
        ""
    } else if let Some(rest) = raw_path.strip_prefix(base)
        && rest.starts_with('/')
    {
        rest
    } else {
        raw_path
    };
    let mut parts: Vec<String> = if without_base.starts_with('/') {
        Vec::new()
    } else {
        let parent: &Path = current_file.parent().unwrap_or_else(|| Path::new(""));
        parent
            .components()
            .filter_map(|component: path::Component<'_>| match component {
                path::Component::Normal(value) => Some(value.to_string_lossy().into_owned()),
                _ => None,
            })
            .collect()
    };
    for component in Path::new(without_base).components() {
        match component {
            path::Component::Normal(value) => parts.push(value.to_string_lossy().into_owned()),
            path::Component::ParentDir => {
                parts.pop();
            }
            path::Component::CurDir => {}
            _ => {}
        }
    }
    if parts.is_empty() || without_base.ends_with('/') {
        parts.push(INDEX_HTML_NAME.to_string());
    }
    Some(PathBuf::from(parts.join("/")))
}

fn emitted_file_exists(out_dir: &Path, relative: &Path) -> bool {
    relative
        .extension()
        .and_then(|value: &OsStr| value.to_str())
        == Some("html")
        && out_dir.join(relative).is_file()
}

#[test]
fn directory_readmes_and_index_pages_resolve_sibling_links_and_images() {
    let nested_icon: &[u8] = &[
        0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f,
        0x15, 0xc4, 0x89, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xf8,
        0xcf, 0xc0, 0xf0, 0x1f, 0x00, 0x05, 0x00, 0x01, 0xff, 0x89, 0x99, 0x3d, 0x1d, 0x00, 0x00,
        0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
    ];
    for (index, clean) in [
        ("README.md", true),
        ("README.md", false),
        ("index.md", true),
        ("index.md", false),
    ] {
        let stamp: u128 = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root: PathBuf = env::temp_dir().join(format!("euv_docs_nested_index_{stamp}"));
        let src: PathBuf = root.join("src");
        let out: PathBuf = root.join("out");
        fs::create_dir_all(src.join("guide/nested")).unwrap();
        fs::write(src.join("README.md"), "# Home").unwrap();
        fs::write(src.join("guide/parent.md"), "# Parent").unwrap();
        fs::write(
            src.join("guide/nested/topic.md"),
            "# Topic\n\n[Sibling](./peer.md#part)",
        )
        .unwrap();
        fs::write(src.join("guide/nested/peer.md"), "# Peer").unwrap();
        fs::create_dir_all(src.join("guide/nested/icons")).unwrap();
        fs::write(src.join("guide/nested/icons/logo.png"), nested_icon).unwrap();
        fs::write(src.join("guide/nested").join(index),
            "# Pages\n\n[Child](./topic.md?lang=en#part)\n\n[Peer](peer)\n\n[Parent](../parent.md)\n\n![Icon](icons/logo.png)").unwrap();
        let mut options: DocsBuildOptions = DocsBuildOptions::default();
        options
            .set_base_url("/docs".to_string())
            .set_clean_urls(clean);
        let _: GeneratedSiteReport = build_docs_bundle(&src, &out, &options).unwrap();
        let html: String = fs::read_to_string(out.join("guide/nested.html")).unwrap();
        let article: String = fs::read_to_string(out.join("guide/nested/topic.html")).unwrap();
        let suffix: &str = if clean { "/" } else { ".html" };
        assert!(html.contains(&format!(
            "href=\"/docs/guide/nested/topic{suffix}?lang=en#part\""
        )));
        assert!(html.contains(&format!(
            "href=\"/docs/guide/nested/peer{suffix}\">Peer</a>"
        )));
        assert!(html.contains(&format!("href=\"/docs/guide/parent{suffix}\">Parent</a>")));
        assert!(html.contains("src=\"/docs/guide/nested/icons/logo.png\""));
        assert!(article.contains(&format!("href=\"/docs/guide/nested/peer{suffix}#part\"")));
        let mut found_icon: bool = false;
        for (relative, source) in [
            (Path::new("guide/nested.html"), &html),
            (Path::new("guide/nested/topic.html"), &article),
        ] {
            for href in extract_attribute_values(source, "href") {
                let Some(target) = resolve_internal_href(relative, "/docs", &href) else {
                    continue;
                };
                assert!(
                    emitted_file_exists(&out, &target),
                    "broken internal href {href:?} in {relative:?} resolves to {target:?}"
                );
            }
            for image_src in extract_attribute_values(source, "src") {
                let Some(target) = resolve_internal_href(relative, "/docs", &image_src) else {
                    continue;
                };
                let emitted: PathBuf = out.join(&target);
                assert!(
                    emitted.is_file(),
                    "missing emitted image {image_src:?} in {relative:?} resolves to {target:?}"
                );
                if target == Path::new("guide/nested/icons/logo.png") {
                    assert_eq!(
                        fs::read(&emitted).expect("read emitted image").as_slice(),
                        nested_icon,
                        "emitted image bytes differ for {image_src:?} in {relative:?}"
                    );
                    found_icon = true;
                }
            }
        }
        assert!(
            found_icon,
            "missing fixture image for {index} with clean URLs {clean}"
        );
        fs::remove_dir_all(root).unwrap();
    }
}

#[test]
fn clean_urls_false_emits_resolvable_html_paths_for_every_internal_link() {
    let (src_dir, out_dir): (PathBuf, PathBuf) = build_clean_url_fixture("links");
    let mut html_files: Vec<PathBuf> = Vec::new();
    collect_html_files(&out_dir, &out_dir, &mut html_files);
    html_files.sort();
    assert_eq!(html_files.len(), 7);
    for required in [
        "index.html",
        "404.html",
        "directory.html",
        "guide/start.html",
        "guide/next.html",
        "api/signals.html",
        "standalone.html",
    ] {
        assert!(
            out_dir.join(required).is_file(),
            "missing emitted file {required}"
        );
    }
    assert!(!out_dir.join("guide/start/index.html").exists());
    let mut internal_links: usize = 0;
    for relative in html_files {
        let html: String =
            fs::read_to_string(out_dir.join(&relative)).expect("read generated HTML");
        for href in extract_attribute_values(&html, "href") {
            let Some(target) = resolve_internal_href(&relative, "/docs", &href) else {
                continue;
            };
            assert!(
                emitted_file_exists(&out_dir, &target),
                "broken internal href {href:?} in {relative:?} resolves to {target:?}"
            );
            internal_links += 1;
        }
    }
    assert!(internal_links >= 30);
    let home_html: String = fs::read_to_string(out_dir.join("index.html")).expect("read home HTML");
    assert!(home_html.contains("href=\"/docs/index.html\""));
    assert!(home_html.contains("href=\"/docs/directory.html\""));
    assert!(home_html.contains("href=\"/docs/guide/start.html\""));
    let start_html: String =
        fs::read_to_string(out_dir.join("guide/start.html")).expect("read start HTML");
    assert!(start_html.contains("href=\"/docs/guide/next.html\""));
    assert!(start_html.contains("href=\"/docs/api/signals.html\""));
    assert!(start_html.contains("class=\"pager-card"));
    let _: io::Result<()> = fs::remove_dir_all(&src_dir);
    let _: io::Result<()> = fs::remove_dir_all(&out_dir);
}

#[test]
fn clean_urls_false_search_index_sitemap_and_mobile_drawer_use_emitted_html_paths() {
    let (src_dir, out_dir): (PathBuf, PathBuf) = build_clean_url_fixture("search");
    let search_index: String =
        fs::read_to_string(out_dir.join(INDEX_JSON_NAME)).expect("read search index");
    let routes: Vec<String> = extract_json_string_field(&search_index, "route");
    assert_eq!(routes.len(), 5);
    for route in routes {
        assert!(
            route.ends_with(HTML_EXT),
            "search route must be an HTML path: {route}"
        );
        let target: PathBuf = resolve_internal_href(Path::new(INDEX_HTML_NAME), "/docs", &route)
            .expect("resolve search route");
        assert!(
            emitted_file_exists(&out_dir, &target),
            "missing search target {target:?}"
        );
    }
    let sitemap: String = fs::read_to_string(out_dir.join(SITEMAP_XML_NAME)).expect("read sitemap");
    let locations: Vec<String> = extract_xml_elements(&sitemap, "loc");
    assert_eq!(locations.len(), 6);
    for location in locations {
        assert!(
            location.ends_with(HTML_EXT),
            "sitemap location must be HTML: {location}"
        );
        let target: PathBuf = resolve_internal_href(Path::new(INDEX_HTML_NAME), "/docs", &location)
            .expect("resolve sitemap location");
        assert!(
            emitted_file_exists(&out_dir, &target),
            "missing sitemap target {target:?}"
        );
    }
    let mut html_files: Vec<PathBuf> = Vec::new();
    collect_html_files(&out_dir, &out_dir, &mut html_files);
    for relative in html_files {
        let html: String = fs::read_to_string(out_dir.join(&relative)).expect("read drawer HTML");
        assert!(html.contains("id=\"euv-mobile-nav\""));
        assert!(html.contains("href=\"/docs/index.html\">Home</a>"));
        assert!(html.contains("href=\"/docs/directory.html\">Directory</a>"));
    }
    let home_html: String =
        fs::read_to_string(out_dir.join("index.html")).expect("read home drawer");
    assert!(home_html.contains("href=\"/docs/guide/start.html\">Start</a>"));
    let directory_html: String =
        fs::read_to_string(out_dir.join("directory.html")).expect("read directory drawer");
    assert!(directory_html.contains("href=\"/docs/guide/start.html\">Start</a>"));
    let _: io::Result<()> = fs::remove_dir_all(&src_dir);
    let _: io::Result<()> = fs::remove_dir_all(&out_dir);
}

#[test]
fn static_search_index_excludes_password_protected_pages() {
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed: Duration| elapsed.as_nanos())
        .unwrap_or(0);
    let src_dir: PathBuf = env::temp_dir().join(format!("euv_docs_pw_idx_src_{stamp}"));
    let out_dir: PathBuf = env::temp_dir().join(format!("euv_docs_pw_idx_out_{stamp}"));
    let _: io::Result<()> = fs::remove_dir_all(&src_dir);
    let _: io::Result<()> = fs::remove_dir_all(&out_dir);
    fs::create_dir_all(src_dir.join("private")).unwrap();
    fs::write(
        src_dir.join("README.md"),
        "---\nhome: true\ntitle: Public Home\n---\n# Public Home\n\nVisible content.\n",
    )
    .unwrap();
    fs::write(
        src_dir.join("private/README.md"),
        "---\ntitle: Private Area\npassword: hidden-key\n---\n# Private Area\n\nTopSecretFolderBody.\n",
    )
    .unwrap();
    fs::write(
        src_dir.join("private/note.md"),
        "---\ntitle: Private Note\n---\n# Private Note\n\nTopSecretInheritedBody.\n",
    )
    .unwrap();
    let _: GeneratedSiteReport =
        build_docs_bundle(&src_dir, &out_dir, &DocsBuildOptions::default()).unwrap();
    let search_index: String =
        fs::read_to_string(out_dir.join(INDEX_JSON_NAME)).expect("read search index");
    assert!(search_index.contains("Public Home"));
    assert!(!search_index.contains("Private Area"));
    assert!(!search_index.contains("Private Note"));
    assert!(!search_index.contains("TopSecretFolderBody"));
    assert!(!search_index.contains("TopSecretInheritedBody"));
    let _: io::Result<()> = fs::remove_dir_all(&src_dir);
    let _: io::Result<()> = fs::remove_dir_all(&out_dir);
}
