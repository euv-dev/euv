use super::*;

#[cfg(target_arch = "wasm32")]
thread_local! {
    pub(crate) static WEB_DOCS_RUNTIME: RefCell<Option<(App, DocsViewerState)>> =
        const { RefCell::new(None) };
}
