use super::*;

/// Shared custom validation predicate closure returning `Ok(())` or an error caption.
pub type EuvValidationPredicate = Rc<dyn Fn(&str) -> Result<(), String>>;
