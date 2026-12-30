use super::*;

#[test]
fn codec_roundtrip_covers_empty_single_ascii_cjk_and_code_blocks() {
    let cases: [&[u8]; 6] = [
        b"",
        b"x",
        b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "中文文档标题：产品与工具\n\n日本語ドキュメント：製品とツール\n\n한국어 문서: 제품 및 도구\n".as_bytes(),
        "```rust\npub fn render(node: NodeId) -> u64 {\n    let mut sum: u64 = 0;\n    for i in 0..16 {\n        sum = sum.wrapping_add(i);\n    }\n    sum\n}\n```\n".as_bytes(),
        &[0u8, 1, 2, 3, 255, 254, 253, 128, 127, 0, 0, 0, 255, 255, 255, 42],
    ];
    for sample in cases.iter() {
        let compressed: Vec<u8> = compress_docs_bytes(sample);
        assert!(compressed.starts_with(&CODEC_MAGIC));
        let restored: Vec<u8> = decompress_docs_bytes(&compressed).unwrap();
        assert_eq!(restored.as_slice(), *sample);
    }
}

#[test]
fn codec_achieves_strong_ratio_on_realistic_multipage_markdown_json() {
    let mut pages: Vec<DocPage> = Vec::new();
    for idx in 0..48usize {
        let md: String = format!(
            "---\ntitle: Guide Module {idx}\norder: {idx}\n---\n\n# Guide Module {idx}\n\n## Overview\n\nEuv delivers zero-WebView native Rust UI across 13 targets with deterministic layout, reactive signals, and 480Hz frame pacing.\n\n## 日本語セクション {idx}\n\n製品とツールの一覧、設定ガイド、パフォーマンス計測、およびマルチプラットフォーム構成を説明します。\n\n## API Reference\n\n```rust\nlet counter: Signal<i32> = Signal::new({idx});\nlet label: String = format!(\"count={{}}\", counter.get());\n```\n\n| Feature | Native | WebAssembly | Mobile |\n| :--- | :--- | :--- | :--- |\n| Retained Scene | Supported | Supported | Supported |\n| Zero-Copy Upload | Supported | Supported | Supported |\n"
        );
        let route: String = format!("/guide/module-{idx}");
        let page: DocPage = DocPage::parse_markdown(&route, "guide", &md);
        pages.push(page);
    }
    let home_md: String = "---\nhome: true\ntitle: Docs Home\n---\n\n# Docs Home\n\n## 製品とツール\n\nWelcome to the documentation portal.\n".to_string();
    let mut home_page: DocPage = DocPage::parse_markdown("/", "root", &home_md);
    home_page.set_home_meta(
        true,
        Some("Docs Home".to_string()),
        Vec::new(),
        Vec::new(),
        Vec::new(),
    );
    pages.insert(0, home_page);
    let mut site: DocSite =
        DocSite::new("Euv Docs".to_string(), "Native Rust UI".to_string(), pages);
    site.set_release_marker(EUV_DOCS_RELEASE_MARKER.to_string());
    let raw_json: String = to_string(&site).unwrap();
    let packed: PackedSiteBundle = DocSite::pack_bundle(&site).unwrap();
    let total_packed: usize = packed.get_shell_json().len() + packed.get_compressed_bodies().len();
    assert!(raw_json.len() * 10 >= total_packed * 25);
    assert!(packed.get_shell_json().contains("製品とツール"));
    assert!(packed.get_shell_json().contains(EUV_DOCS_RELEASE_MARKER));
    let unpacked: DocSite =
        DocSite::unpack_bundle(packed.get_shell_json(), packed.get_compressed_bodies()).unwrap();
    assert_eq!(unpacked.get_pages().len(), site.get_pages().len());
    assert_eq!(
        unpacked.get_pages()[0].get_markdown_body(),
        site.get_pages()[0].get_markdown_body()
    );
    assert_eq!(
        unpacked.get_pages()[25].get_markdown_body(),
        site.get_pages()[25].get_markdown_body()
    );
    assert!(unpacked.get_pages()[25].matches_query("480hz frame pacing"));
    let search: Vec<SearchIndexEntry> = unpacked.search_entries();
    assert_eq!(search.len(), site.get_pages().len());
    assert!(!search[25].get_excerpt().is_empty());
}

#[test]
fn codec_roundtrip_handles_multiblock_and_high_entropy_streams() {
    let mut payload: Vec<u8> = Vec::with_capacity(200_000);
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    for item_index in 0..140_000usize {
        if (item_index % 1024) < 256 {
            payload.push((item_index % 13) as u8 + b'a');
        } else {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            payload.push((state >> 56) as u8);
        }
    }
    let compressed: Vec<u8> = compress_docs_bytes(&payload);
    let restored: Vec<u8> = decompress_docs_bytes(&compressed).unwrap();
    assert_eq!(restored, payload);
}

#[test]
fn codec_preserves_fallback_blocks_and_rejects_corrupt_streams() {
    let fallback_page: DocPage = DocPage::new(
        "/fallback".to_string(),
        "Fallback".to_string(),
        1,
        "guide".to_string(),
        "Summary".to_string(),
        vec![DocBlock::Paragraph("Only blocks body".to_string())],
        Vec::new(),
    );
    let site: DocSite = DocSite::new(
        "Docs".to_string(),
        "Tagline".to_string(),
        vec![fallback_page],
    );
    let packed: PackedSiteBundle = DocSite::pack_bundle(&site).unwrap();
    let unpacked: DocSite =
        DocSite::unpack_bundle(packed.get_shell_json(), packed.get_compressed_bodies()).unwrap();
    assert_eq!(unpacked.get_pages()[0].get_blocks().len(), 1);
    assert!(unpacked.get_pages()[0].matches_query("only blocks body"));
    assert_eq!(
        decompress_docs_bytes(b"NOPE\x01\x00"),
        Err(DocsCodecError::BadMagic)
    );
    assert_eq!(
        decompress_docs_bytes(b"EUVZ\x99\x00"),
        Err(DocsCodecError::UnsupportedVersion(0x99))
    );
    assert_eq!(
        decompress_docs_bytes(b"EUVZ"),
        Err(DocsCodecError::Truncated)
    );
}

#[test]
fn codec_rejects_overflowing_varint_trailing_zero_bytes_and_inflated_capacity() {
    let mut overflow_varint: Vec<u8> = Vec::from(&CODEC_MAGIC[..]);
    overflow_varint.push(CODEC_VERSION);
    overflow_varint.extend_from_slice(&[0x80; 9]);
    overflow_varint.push(0x02);
    assert_eq!(
        decompress_docs_bytes(&overflow_varint),
        Err(DocsCodecError::Truncated)
    );
    assert_eq!(decompress_docs_bytes(b"EUVZ\x01\x00"), Ok(Vec::new()));
    assert_eq!(
        decompress_docs_bytes(b"EUVZ\x01\x00extra"),
        Err(DocsCodecError::LengthMismatch)
    );
    let mut inflated_len: Vec<u8> = Vec::from(&CODEC_MAGIC[..]);
    inflated_len.push(CODEC_VERSION);
    inflated_len.extend_from_slice(&[0x80, 0x80, 0x80, 0x10]);
    assert_eq!(
        decompress_docs_bytes(&inflated_len),
        Err(DocsCodecError::Truncated)
    );
}
