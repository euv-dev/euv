use super::*;

/// Retained shared Web DOM event listener closure handle.
pub(crate) type WebDomEventListener = Rc<Closure<dyn FnMut(web_sys::Event)>>;
