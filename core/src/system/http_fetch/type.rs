use super::*;

/// Outcome of an HTTP(S) fetch request executed by [`HttpFetchClient`].
pub(crate) type HttpFetchResult = Result<HttpFetchResponse, String>;

/// Shared UI-thread one-shot completion slot for browser `window.fetch` promises.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) type WebHttpFetchDoneSlot = Rc<RefCell<Option<Box<dyn FnOnce(HttpFetchResult)>>>>;
