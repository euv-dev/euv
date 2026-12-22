use super::*;

thread_local! {
    pub(crate) static UI_I18N_SIG: RefCell<Option<Signal<UiI18nStrings>>> = const { RefCell::new(None) };
}
