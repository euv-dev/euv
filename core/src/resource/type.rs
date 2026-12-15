/// Boxed panic-isolated work closure executed on [`ResourceIsolationPool`].
pub type ResourceJob = Box<dyn FnOnce() + Send + 'static>;
