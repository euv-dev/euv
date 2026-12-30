---
title: Table
order: 58
---

Structured tabular data views ranging from lightweight `EuvTable` to sortable/filterable `EuvDataTable` and enterprise `EuvDataGrid`.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
view! {
    EuvTable {
        headers: vec!["Target".to_string(), "Backend".to_string(), "Status".to_string()]
        rows: vec![
            vec!["macOS".to_string(), "Metal".to_string(), "Ready".to_string()],
            vec!["Web".to_string(), "WebGPU / WebGL2".to_string(), "Ready".to_string()],
        ]
        tokens: tokens
    }
}
```

## Composition

```text
EuvTable
├── Table Surface (EuvUiPart::Root, EuvUiPart::Toolbar)
├── Header Row (EuvUiPart::Header, EuvUiPart::Title)
└── Data Rows & Cells (EuvDataTable adds EuvUiPart::Row, EuvUiPart::Cell, EuvUiPart::ActiveItem)
```

## Parts

| Part           | Export / Slot                           | Purpose                                                                                                 |
| -------------- | --------------------------------------- | ------------------------------------------------------------------------------------------------------- |
| Table          | `EuvTable`                              | Lightweight structured table (`headers: Vec<String>`, `rows: Vec<Vec<String>>`, `tokens`)               |
| Data Table     | `EuvDataTable`                          | Interactive table adding live `filter`, `sort_ascending`, and `selected_row` signals                    |
| Data Grid      | `EuvDataGrid`                           | Multi-column sortable, searchable, paginated grid with checkbox selection and column visibility toggles |
| Root / Toolbar | `EuvUiPart::Root`, `EuvUiPart::Toolbar` | Outer table container and header toolbar slots                                                          |
| Header / Title | `EuvUiPart::Header`, `EuvUiPart::Title` | Column header bar and header label slots                                                                |
