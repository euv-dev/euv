---
title: Sidebar
order: 52
---

A vertical sidebar navigation list (`EuvSidebarNav`) built from `EuvNavItem` descriptors with optional section headings and reactive route highlighting.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let active_route: Signal<String> = Signal::new("/overview".to_string());
let items: Vec<EuvNavItem> = vec![
    EuvNavItem::new("/overview".to_string(), "Overview".to_string()).section("WORKSPACE"),
    EuvNavItem::new("/settings".to_string(), "Settings".to_string()).section("WORKSPACE"),
];
view! {
    EuvSidebarNav {
        items: items
        active_route: active_route
        tokens: tokens
    }
}
```

## Composition

```text
EuvSidebarNav
├── Sidebar Column (EuvUiPart::Root, EuvUiPart::Sidebar)
├── Category Section Header (EuvUiPart::Header)
├── Navigation Item Row (EuvUiPart::Item, EuvUiPart::ActiveItem, EuvUiPart::ItemHover)
└── Active Indicator & Label (EuvUiPart::Indicator, EuvUiPart::Label, EuvUiPart::Text)
```

## Parts

| Part                     | Export / Slot                                                      | Purpose                                                                                                |
| ------------------------ | ------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------ |
| Sidebar Nav              | `EuvSidebarNav`                                                    | Vertical route navigation sidebar (`items: Vec<EuvNavItem>`, `active_route: Signal<String>`, `tokens`) |
| Nav Item                 | `EuvNavItem`                                                       | Navigation destination descriptor (`path`, `label`, optional `.section(...)` group heading)            |
| Root / Sidebar / Header  | `EuvUiPart::Root`, `EuvUiPart::Sidebar`, `EuvUiPart::Header`       | Outer sidebar container and section heading slots                                                      |
| Item / Active / Hover    | `EuvUiPart::Item`, `EuvUiPart::ActiveItem`, `EuvUiPart::ItemHover` | Navigation row surface and state override slots                                                        |
| Indicator / Label / Text | `EuvUiPart::Indicator`, `EuvUiPart::Label`, `EuvUiPart::Text`      | Active route marker and item label typography slots                                                    |
