use super::*;

/// Native OS host callback returning the live authorization status of a `SystemPermission`.
pub type PermissionProbeBridgeFn = fn(SystemPermission, PlatformKind) -> Option<PermissionStatus>;
