mod r#fn;
mod r#struct;

thread_local! {
    static IME_CALLS: RefCell<Option<Vec<(String, String)>>> = const { RefCell::new(None) };
}

use r#struct::*;

use super::*;
