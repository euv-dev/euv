mod r#fn;
mod r#impl;
mod r#struct;
mod r#trait;

pub use r#trait::{ReactiveDynamicHubExt, ReactiveDynamicPageOutletExt, ReactiveWasmDynamicExt};

pub(crate) use {
    r#fn::normalize_route_key,
    r#struct::{
        DynamicHubReactiveExt, DynamicHubReactiveState, WasmManagerReactiveExt,
        WasmManagerReactiveState,
    },
};

use super::*;
