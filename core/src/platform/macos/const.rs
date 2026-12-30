/// Maximum 2D Metal texture and `CAMetalLayer.drawableSize` dimension supported safely across Apple Silicon and Intel GPUs.
pub(crate) const MACOS_METAL_MAX_TEXTURE_DIM: u32 = 16_384;

/// Objective-C class name for `NSApplication`.
pub(crate) const OBJC_CLS_NS_APPLICATION: &str = "NSApplication\0";

/// Objective-C class name for `NSWindow`.
pub(crate) const OBJC_CLS_NS_WINDOW: &str = "NSWindow\0";

/// Objective-C class name for `NSScreen`.
pub(crate) const OBJC_CLS_NS_SCREEN: &str = "NSScreen\0";

/// Objective-C class name for `NSString`.
pub(crate) const OBJC_CLS_NS_STRING: &str = "NSString\0";

/// Objective-C class name for `CAMetalLayer`.
pub(crate) const OBJC_CLS_CA_METAL_LAYER: &str = "CAMetalLayer\0";

/// Objective-C class name for `NSCursor`.
pub(crate) const OBJC_CLS_NS_CURSOR: &str = "NSCursor\0";

/// Objective-C class name for `NSPasteboard`.
pub(crate) const OBJC_CLS_NS_PASTEBOARD: &str = "NSPasteboard\0";

/// Objective-C class name for `NSProcessInfo`.
pub(crate) const OBJC_CLS_NS_PROCESS_INFO: &str = "NSProcessInfo\0";

/// Objective-C class name for `NSDate`.
pub(crate) const OBJC_CLS_NS_DATE: &str = "NSDate\0";

/// Objective-C class name for `NSColor`.
pub(crate) const OBJC_CLS_NS_COLOR: &str = "NSColor\0";

/// Objective-C class name for `NSEvent`.
pub(crate) const OBJC_CLS_NS_EVENT: &str = "NSEvent\0";

/// Objective-C class name for `NSTrackingArea`.
pub(crate) const OBJC_CLS_NS_TRACKING_AREA: &str = "NSTrackingArea\0";

/// Objective-C selector for `colorWithSRGBRed:green:blue:alpha:` on `NSColor`.
pub(crate) const OBJC_SEL_COLOR_WITH_SRGB: &str = "colorWithSRGBRed:green:blue:alpha:\0";

/// Objective-C selector for `setBackgroundColor:` on `NSWindow`.
pub(crate) const OBJC_SEL_SET_BACKGROUND_COLOR: &str = "setBackgroundColor:\0";

/// Objective-C selector for `distantFuture` on `NSDate`.
pub(crate) const OBJC_SEL_DISTANT_FUTURE: &str = "distantFuture\0";

/// Objective-C selector for `dateWithTimeIntervalSinceNow:` on `NSDate`.
pub(crate) const OBJC_SEL_DATE_WITH_TIME_INTERVAL_SINCE_NOW: &str =
    "dateWithTimeIntervalSinceNow:\0";

/// Objective-C selector for `isHidden` on `NSApplication`.
pub(crate) const OBJC_SEL_IS_HIDDEN: &str = "isHidden\0";

/// Objective-C selector for `processInfo` on `NSProcessInfo`.
pub(crate) const OBJC_SEL_PROCESS_INFO: &str = "processInfo\0";

/// Objective-C selector for `isLowPowerModeEnabled` on `NSProcessInfo`.
pub(crate) const OBJC_SEL_IS_LOW_POWER_MODE: &str = "isLowPowerModeEnabled\0";

/// Objective-C selector for `isActive` on `NSApplication`.
pub(crate) const OBJC_SEL_IS_ACTIVE: &str = "isActive\0";

/// Objective-C selector for `isKeyWindow` on `NSWindow`.
pub(crate) const OBJC_SEL_IS_KEY_WINDOW: &str = "isKeyWindow\0";

/// Objective-C selector for `isMiniaturized` on `NSWindow`.
pub(crate) const OBJC_SEL_IS_MINIATURIZED: &str = "isMiniaturized\0";

/// Objective-C selector for `changeCount` on `NSPasteboard`.
pub(crate) const OBJC_SEL_CHANGE_COUNT: &str = "changeCount\0";

/// Objective-C selector for `generalPasteboard` on `NSPasteboard`.
pub(crate) const OBJC_SEL_GENERAL_PASTEBOARD: &str = "generalPasteboard\0";

/// Objective-C selector for `clearContents` on `NSPasteboard`.
pub(crate) const OBJC_SEL_CLEAR_CONTENTS: &str = "clearContents\0";

/// Objective-C selector for `setString:forType:` on `NSPasteboard`.
pub(crate) const OBJC_SEL_SET_STRING_FOR_TYPE: &str = "setString:forType:\0";

/// UTI string identifier for UTF-8 plain text on macOS `NSPasteboard`.
pub(crate) const MACOS_PASTEBOARD_TYPE_UTF8: &str = "public.utf8-plain-text";

/// Objective-C selector for `arrowCursor`.
pub(crate) const OBJC_SEL_ARROW_CURSOR: &str = "arrowCursor\0";

/// Objective-C selector for `pointingHandCursor`.
pub(crate) const OBJC_SEL_POINTING_HAND_CURSOR: &str = "pointingHandCursor\0";

/// Objective-C selector for `IBeamCursor`.
pub(crate) const OBJC_SEL_IBEAM_CURSOR: &str = "IBeamCursor\0";

/// Objective-C selector for `openHandCursor`.
pub(crate) const OBJC_SEL_OPEN_HAND_CURSOR: &str = "openHandCursor\0";

/// Objective-C selector for `closedHandCursor`.
pub(crate) const OBJC_SEL_CLOSED_HAND_CURSOR: &str = "closedHandCursor\0";

/// Objective-C selector for `operationNotAllowedCursor`.
pub(crate) const OBJC_SEL_NOT_ALLOWED_CURSOR: &str = "operationNotAllowedCursor\0";

/// Objective-C selector for `crosshairCursor`.
pub(crate) const OBJC_SEL_CROSSHAIR_CURSOR: &str = "crosshairCursor\0";

/// Objective-C selector for `resizeLeftRightCursor`.
pub(crate) const OBJC_SEL_RESIZE_LEFT_RIGHT_CURSOR: &str = "resizeLeftRightCursor\0";

/// Objective-C selector for `resizeUpDownCursor`.
pub(crate) const OBJC_SEL_RESIZE_UP_DOWN_CURSOR: &str = "resizeUpDownCursor\0";

/// Objective-C selector for `resizeLeftCursor`.
pub(crate) const OBJC_SEL_RESIZE_LEFT_CURSOR: &str = "resizeLeftCursor\0";

/// Objective-C selector for `resizeRightCursor`.
pub(crate) const OBJC_SEL_RESIZE_RIGHT_CURSOR: &str = "resizeRightCursor\0";

/// Objective-C selector for `columnResizeCursor` (macOS 15+, checked via `respondsToSelector:`).
pub(crate) const OBJC_SEL_COLUMN_RESIZE_CURSOR: &str = "columnResizeCursor\0";

/// Objective-C selector for `rowResizeCursor` (macOS 15+, checked via `respondsToSelector:`).
pub(crate) const OBJC_SEL_ROW_RESIZE_CURSOR: &str = "rowResizeCursor\0";

/// Objective-C selector for `cursorUpdate:` on `NSView`.
pub(crate) const OBJC_SEL_CURSOR_UPDATE: &str = "cursorUpdate:\0";

/// Objective-C selector for `set` on `NSCursor`.
pub(crate) const OBJC_SEL_SET_CURSOR: &str = "set\0";

/// Objective-C selector for `hasPreciseScrollingDeltas` on `NSEvent`.
pub(crate) const OBJC_SEL_HAS_PRECISE_SCROLL: &str = "hasPreciseScrollingDeltas\0";

/// Objective-C selector for `sharedApplication`.
pub(crate) const OBJC_SEL_SHARED_APP: &str = "sharedApplication\0";

/// Objective-C selector for `mainScreen`.
pub(crate) const OBJC_SEL_MAIN_SCREEN: &str = "mainScreen\0";

/// Objective-C selector for `screen` on `NSWindow`.
pub(crate) const OBJC_SEL_SCREEN: &str = "screen\0";

/// Objective-C selector for `maximumFramesPerSecond` on `NSScreen`.
pub(crate) const OBJC_SEL_MAX_FPS: &str = "maximumFramesPerSecond\0";

/// Objective-C selector for `backingScaleFactor`.
pub(crate) const OBJC_SEL_BACKING_SCALE: &str = "backingScaleFactor\0";

/// Objective-C selector for `effectiveAppearance`.
pub(crate) const OBJC_SEL_EFFECTIVE_APPEARANCE: &str = "effectiveAppearance\0";

/// Objective-C selector for `name`.
pub(crate) const OBJC_SEL_NAME: &str = "name\0";

/// Objective-C selector for `UTF8String`.
pub(crate) const OBJC_SEL_UTF8_STRING: &str = "UTF8String\0";

/// Objective-C selector for `setContentsGravity:` on `CALayer`.
pub(crate) const OBJC_SEL_SET_CONTENTS_GRAVITY: &str = "setContentsGravity:\0";

/// CoreAnimation `kCAGravityTopLeft` gravity value preventing transient resize frame stretching.
pub(crate) const CA_GRAVITY_TOP_LEFT: &str = "topLeft";

/// Objective-C selector for `alloc`.
pub(crate) const OBJC_SEL_ALLOC: &str = "alloc\0";

/// Objective-C selector for `initWithContentRect:styleMask:backing:defer:`.
pub(crate) const OBJC_SEL_INIT_WINDOW: &str = "initWithContentRect:styleMask:backing:defer:\0";

/// Objective-C selector for `setTitle:`.
pub(crate) const OBJC_SEL_SET_TITLE: &str = "setTitle:\0";

/// Objective-C selector for `stringWithUTF8String:`.
pub(crate) const OBJC_SEL_STRING_WITH_UTF8: &str = "stringWithUTF8String:\0";

/// Objective-C selector for `contentView`.
pub(crate) const OBJC_SEL_CONTENT_VIEW: &str = "contentView\0";

/// Objective-C selector for `setContentView:`.
pub(crate) const OBJC_SEL_SET_CONTENT_VIEW: &str = "setContentView:\0";

/// Objective-C selector for `makeFirstResponder:`.
pub(crate) const OBJC_SEL_MAKE_FIRST_RESPONDER: &str = "makeFirstResponder:\0";

/// Objective-C selector for `inputContext`.
pub(crate) const OBJC_SEL_INPUT_CONTEXT: &str = "inputContext\0";

/// Objective-C selector for `handleEvent:`.
pub(crate) const OBJC_SEL_HANDLE_EVENT: &str = "handleEvent:\0";

/// Objective-C selector for `interpretKeyEvents:`.
pub(crate) const OBJC_SEL_INTERPRET_KEY_EVENTS: &str = "interpretKeyEvents:\0";

/// Objective-C selector for `discardMarkedText`.
pub(crate) const OBJC_SEL_DISCARD_MARKED_TEXT: &str = "discardMarkedText\0";

/// Objective-C selector for `activate`.
pub(crate) const OBJC_SEL_ACTIVATE: &str = "activate\0";

/// Objective-C selector for `retain`.
pub(crate) const OBJC_SEL_RETAIN: &str = "retain\0";

/// Objective-C selector for `release`.
pub(crate) const OBJC_SEL_RELEASE: &str = "release\0";

/// Objective-C selector for `setFrameSize:`.
pub(crate) const OBJC_SEL_SET_FRAME_SIZE: &str = "setFrameSize:\0";

/// Objective-C selector for `setFrame:` on `CALayer` / `NSView`.
pub(crate) const OBJC_SEL_SET_FRAME: &str = "setFrame:\0";

/// Objective-C selector for `setAutoresizingMask:` on `NSView`.
pub(crate) const OBJC_SEL_SET_AUTORESIZING_MASK: &str = "setAutoresizingMask:\0";

/// Objective-C selector for `inLiveResize` on `NSWindow`.
pub(crate) const OBJC_SEL_IN_LIVE_RESIZE: &str = "inLiveResize\0";

/// Objective-C class name for `CATransaction`.
pub(crate) const OBJC_CLS_CA_TRANSACTION: &str = "CATransaction\0";

/// Objective-C selector for `begin` on `CATransaction`.
pub(crate) const OBJC_SEL_BEGIN: &str = "begin\0";

/// Objective-C selector for `commit` on `CATransaction`.
pub(crate) const OBJC_SEL_COMMIT: &str = "commit\0";

/// Objective-C selector for `setDisableActions:` on `CATransaction`.
pub(crate) const OBJC_SEL_SET_DISABLE_ACTIONS: &str = "setDisableActions:\0";

/// Objective-C selector for `contentsScale` on `CAMetalLayer`.
pub(crate) const OBJC_SEL_CONTENTS_SCALE: &str = "contentsScale\0";

/// Objective-C selector for `drawableSize` on `CAMetalLayer`.
pub(crate) const OBJC_SEL_DRAWABLE_SIZE: &str = "drawableSize\0";

/// Objective-C selector for `presentsWithTransaction` on `CAMetalLayer`.
pub(crate) const OBJC_SEL_PRESENTS_WITH_TRANSACTION: &str = "presentsWithTransaction\0";

/// Objective-C selector for `setLayerContentsPlacement:`.
pub(crate) const OBJC_SEL_SET_LAYER_CONTENTS_PLACEMENT: &str = "setLayerContentsPlacement:\0";

/// Objective-C selector for `setLayerContentsRedrawPolicy:`.
pub(crate) const OBJC_SEL_SET_LAYER_CONTENTS_REDRAW_POLICY: &str =
    "setLayerContentsRedrawPolicy:\0";

/// AppKit `NSViewWidthSizable | NSViewHeightSizable` autoresizing mask (`2 | 16 = 18`).
pub(crate) const NS_VIEW_WIDTH_HEIGHT_SIZABLE: usize = 18;

/// AppKit `NSViewLayerContentsPlacementTopLeft` preventing frame stretching during live window resize.
pub(crate) const NS_VIEW_LAYER_CONTENTS_PLACEMENT_TOP_LEFT: isize = 11;

/// AppKit `NSViewLayerContentsRedrawNever` (`0`) preventing AppKit from clearing `CAMetalLayer` backing during view resize.
pub(crate) const NS_VIEW_LAYER_CONTENTS_REDRAW_NEVER: isize = 0;

/// Objective-C selector for `arrayWithObject:`.
pub(crate) const OBJC_SEL_ARRAY_WITH_OBJECT: &str = "arrayWithObject:\0";

/// Objective-C selector for `array`.
pub(crate) const OBJC_SEL_ARRAY: &str = "array\0";

/// Objective-C selector for `respondsToSelector:`.
pub(crate) const OBJC_SEL_RESPONDS_TO_SELECTOR: &str = "respondsToSelector:\0";

/// Objective-C selector for `string`.
pub(crate) const OBJC_SEL_STRING: &str = "string\0";

/// Objective-C class name for `NSView`.
pub(crate) const OBJC_CLS_NS_VIEW: &str = "NSView\0";

/// Objective-C class name for `NSArray`.
pub(crate) const OBJC_CLS_NS_ARRAY: &str = "NSArray\0";

/// Custom Objective-C `NSView` subclass name implementing `NSTextInputClient`.
pub(crate) const OBJC_CLS_EUV_IME_VIEW: &str = "EuvImeView\0";

/// Objective-C protocol name for `NSTextInputClient`.
pub(crate) const OBJC_PROTO_NS_TEXT_INPUT_CLIENT: &str = "NSTextInputClient\0";

/// Apple Foundation `NSNotFound` sentinel (`NSIntegerMax` on 64-bit macOS).
pub(crate) const MACOS_NS_NOT_FOUND: usize = isize::MAX as usize;

/// Objective-C selector for `setWantsLayer:`.
pub(crate) const OBJC_SEL_SET_WANTS_LAYER: &str = "setWantsLayer:\0";

/// Objective-C selector for `setLayer:`.
pub(crate) const OBJC_SEL_SET_LAYER: &str = "setLayer:\0";

/// Objective-C selector for `layer`.
pub(crate) const OBJC_SEL_LAYER: &str = "layer\0";

/// Objective-C selector for `makeKeyAndOrderFront:`.
pub(crate) const OBJC_SEL_MAKE_KEY_FRONT: &str = "makeKeyAndOrderFront:\0";

/// Objective-C selector for `orderOut:`.
pub(crate) const OBJC_SEL_ORDER_OUT: &str = "orderOut:\0";

/// Objective-C selector for `close`.
pub(crate) const OBJC_SEL_CLOSE: &str = "close\0";

/// Objective-C selector for `setReleasedWhenClosed:`.
pub(crate) const OBJC_SEL_SET_RELEASED_WHEN_CLOSED: &str = "setReleasedWhenClosed:\0";

/// Objective-C selector for `setLevel:`.
pub(crate) const OBJC_SEL_SET_LEVEL: &str = "setLevel:\0";

/// Objective-C selector for `setContentSize:`.
pub(crate) const OBJC_SEL_SET_CONTENT_SIZE: &str = "setContentSize:\0";

/// Objective-C selector for `setContentMinSize:`.
pub(crate) const OBJC_SEL_SET_CONTENT_MIN_SIZE: &str = "setContentMinSize:\0";

/// Objective-C selector for `zoom:`.
pub(crate) const OBJC_SEL_ZOOM: &str = "zoom:\0";

/// Objective-C selector for `setStyleMask:`.
pub(crate) const OBJC_SEL_SET_STYLE_MASK: &str = "setStyleMask:\0";

/// Objective-C selector for `toggleFullScreen:`.
pub(crate) const OBJC_SEL_TOGGLE_FULLSCREEN: &str = "toggleFullScreen:\0";

/// Objective-C selector for `setContents:`.
pub(crate) const OBJC_SEL_SET_CONTENTS: &str = "setContents:\0";

/// Objective-C selector for `setContentsScale:`.
pub(crate) const OBJC_SEL_SET_CONTENTS_SCALE: &str = "setContentsScale:\0";

/// Objective-C selector for `setDrawableSize:` on `CAMetalLayer`.
pub(crate) const OBJC_SEL_SET_DRAWABLE_SIZE: &str = "setDrawableSize:\0";

/// Objective-C selector for `setFramebufferOnly:` on `CAMetalLayer`.
pub(crate) const OBJC_SEL_SET_FRAMEBUFFER_ONLY: &str = "setFramebufferOnly:\0";

/// Objective-C selector for `setMaximumDrawableCount:` on `CAMetalLayer`.
pub(crate) const OBJC_SEL_SET_MAX_DRAWABLE_COUNT: &str = "setMaximumDrawableCount:\0";

/// Objective-C selector for `setDisplaySyncEnabled:` on `CAMetalLayer`.
pub(crate) const OBJC_SEL_SET_DISPLAY_SYNC_ENABLED: &str = "setDisplaySyncEnabled:\0";

/// Objective-C selector for `setColorspace:` on `CAMetalLayer`.
pub(crate) const OBJC_SEL_SET_COLORSPACE: &str = "setColorspace:\0";

/// Objective-C class name for `NSWorkspace`.
pub(crate) const OBJC_CLS_NS_WORKSPACE: &str = "NSWorkspace\0";

/// Objective-C selector for `sharedWorkspace`.
pub(crate) const OBJC_SEL_SHARED_WORKSPACE: &str = "sharedWorkspace\0";

/// Objective-C selector for `accessibilityDisplayShouldReduceMotion`.
pub(crate) const OBJC_SEL_REDUCE_MOTION: &str = "accessibilityDisplayShouldReduceMotion\0";

/// Objective-C selector for `accessibilityDisplayShouldIncreaseContrast`.
pub(crate) const OBJC_SEL_INCREASE_CONTRAST: &str = "accessibilityDisplayShouldIncreaseContrast\0";

/// Objective-C selector for `isVoiceOverEnabled`.
pub(crate) const OBJC_SEL_VOICEOVER_ENABLED: &str = "isVoiceOverEnabled\0";

/// Objective-C selector for `setActivationPolicy:`.
pub(crate) const OBJC_SEL_SET_ACTIVATION_POLICY: &str = "setActivationPolicy:\0";

/// Objective-C selector for `finishLaunching`.
pub(crate) const OBJC_SEL_FINISH_LAUNCHING: &str = "finishLaunching\0";

/// Objective-C selector for `activateIgnoringOtherApps:`.
pub(crate) const OBJC_SEL_ACTIVATE_IGNORING: &str = "activateIgnoringOtherApps:\0";

/// Objective-C selector for `center`.
pub(crate) const OBJC_SEL_CENTER: &str = "center\0";

/// Objective-C selector for `updateWindows`.
pub(crate) const OBJC_SEL_UPDATE_WINDOWS: &str = "updateWindows\0";

/// Objective-C selector for `nextEventMatchingMask:untilDate:inMode:dequeue:`.
pub(crate) const OBJC_SEL_NEXT_EVENT: &str = "nextEventMatchingMask:untilDate:inMode:dequeue:\0";

/// Objective-C selector for `sendEvent:`.
pub(crate) const OBJC_SEL_SEND_EVENT: &str = "sendEvent:\0";

/// Objective-C selector for `isVisible`.
pub(crate) const OBJC_SEL_IS_VISIBLE: &str = "isVisible\0";

/// Objective-C selector for `setAcceptsMouseMovedEvents:`.
pub(crate) const OBJC_SEL_SET_ACCEPTS_MOUSE_MOVED: &str = "setAcceptsMouseMovedEvents:\0";

/// Objective-C selector for `type`.
pub(crate) const OBJC_SEL_TYPE: &str = "type\0";

/// Objective-C selector for `window`.
pub(crate) const OBJC_SEL_WINDOW: &str = "window\0";

/// Objective-C selector for `locationInWindow`.
pub(crate) const OBJC_SEL_LOCATION_IN_WINDOW: &str = "locationInWindow\0";

/// Objective-C selector for `windowNumber` on `NSWindow`.
pub(crate) const OBJC_SEL_WINDOW_NUMBER: &str = "windowNumber\0";

/// Objective-C selector for `windowNumberAtPoint:belowWindowWithWindowNumber:` on `NSWindow`.
pub(crate) const OBJC_SEL_WINDOW_NUMBER_AT_POINT: &str =
    "windowNumberAtPoint:belowWindowWithWindowNumber:\0";

/// Objective-C selector for `convertPointToScreen:` on `NSWindow`.
pub(crate) const OBJC_SEL_CONVERT_POINT_TO_SCREEN: &str = "convertPointToScreen:\0";

/// Objective-C selector for `convertPointFromScreen:` on `NSWindow`.
pub(crate) const OBJC_SEL_CONVERT_POINT_FROM_SCREEN: &str = "convertPointFromScreen:\0";

/// Objective-C selector for `convertPoint:fromView:` on `NSView`.
pub(crate) const OBJC_SEL_CONVERT_POINT_FROM_VIEW: &str = "convertPoint:fromView:\0";

/// Objective-C selector for `mouseLocation` on `NSEvent`.
pub(crate) const OBJC_SEL_MOUSE_LOCATION: &str = "mouseLocation\0";

/// Objective-C selector for `initWithRect:options:owner:userInfo:` on `NSTrackingArea`.
pub(crate) const OBJC_SEL_INIT_TRACKING_AREA: &str = "initWithRect:options:owner:userInfo:\0";

/// Objective-C selector for `addTrackingArea:` on `NSView`.
pub(crate) const OBJC_SEL_ADD_TRACKING_AREA: &str = "addTrackingArea:\0";

/// Objective-C selector for `scrollingDeltaX`.
pub(crate) const OBJC_SEL_SCROLLING_DELTA_X: &str = "scrollingDeltaX\0";

/// Objective-C selector for `scrollingDeltaY`.
pub(crate) const OBJC_SEL_SCROLLING_DELTA_Y: &str = "scrollingDeltaY\0";

/// Objective-C selector for `deltaX` on `NSEvent` providing raw relative horizontal mouse deltas.
pub(crate) const OBJC_SEL_DELTA_X: &str = "deltaX\0";

/// Objective-C selector for `deltaY` on `NSEvent` providing raw relative vertical mouse deltas.
pub(crate) const OBJC_SEL_DELTA_Y: &str = "deltaY\0";

/// CoreGraphics main display identifier (`kCGNullDirectDisplay = 0`) used for cursor hide/show during pointer lock.
pub(crate) const MACOS_CG_MAIN_DISPLAY_ID: u32 = 0;

/// Objective-C selector for `keyCode`.
pub(crate) const OBJC_SEL_KEY_CODE: &str = "keyCode\0";

/// Objective-C selector for `modifierFlags`.
pub(crate) const OBJC_SEL_MODIFIER_FLAGS: &str = "modifierFlags\0";

/// Objective-C selector for `characters`.
pub(crate) const OBJC_SEL_CHARACTERS: &str = "characters\0";

/// Objective-C selector for `charactersIgnoringModifiers`.
pub(crate) const OBJC_SEL_CHARS_IGNORING_MODS: &str = "charactersIgnoringModifiers\0";

/// Objective-C selector for `setTitlebarAppearsTransparent:`.
pub(crate) const OBJC_SEL_SET_TITLEBAR_TRANSPARENT: &str = "setTitlebarAppearsTransparent:\0";

/// Objective-C selector for `setTitleVisibility:`.
pub(crate) const OBJC_SEL_SET_TITLE_VISIBILITY: &str = "setTitleVisibility:\0";

/// Objective-C selector for `bounds`.
pub(crate) const OBJC_SEL_BOUNDS: &str = "bounds\0";

/// AppKit `NSEventTypeLeftMouseDown` constant.
pub(crate) const NS_EVENT_LEFT_MOUSE_DOWN: usize = 1;

/// AppKit `NSEventTypeLeftMouseUp` constant.
pub(crate) const NS_EVENT_LEFT_MOUSE_UP: usize = 2;

/// AppKit `NSEventTypeRightMouseDown` constant.
pub(crate) const NS_EVENT_RIGHT_MOUSE_DOWN: usize = 3;

/// AppKit `NSEventTypeRightMouseUp` constant.
pub(crate) const NS_EVENT_RIGHT_MOUSE_UP: usize = 4;

/// AppKit `NSEventTypeMouseMoved` constant.
pub(crate) const NS_EVENT_MOUSE_MOVED: usize = 5;

/// AppKit `NSEventTypeLeftMouseDragged` constant.
pub(crate) const NS_EVENT_LEFT_MOUSE_DRAGGED: usize = 6;

/// AppKit `NSEventTypeMouseExited` constant.
pub(crate) const NS_EVENT_MOUSE_EXITED: usize = 9;

/// AppKit `NSTrackingMouseEnteredAndExited` option flag (`0x01`).
pub(crate) const NS_TRACKING_MOUSE_ENTERED_AND_EXITED: usize = 0x01;

/// AppKit `NSTrackingCursorUpdate` option keeping the view's custom cursor active across tracking updates.
pub(crate) const NS_TRACKING_CURSOR_UPDATE: usize = 0x04;

/// AppKit `NSTrackingActiveAlways` option flag (`0x80`).
pub(crate) const NS_TRACKING_ACTIVE_ALWAYS: usize = 0x80;

/// AppKit `NSTrackingInVisibleRect` option flag (`0x200`).
pub(crate) const NS_TRACKING_IN_VISIBLE_RECT: usize = 0x200;

/// AppKit `NSEventTypeKeyDown` constant.
pub(crate) const NS_EVENT_KEY_DOWN: usize = 10;

/// AppKit `NSEventTypeKeyUp` constant.
pub(crate) const NS_EVENT_KEY_UP: usize = 11;

/// AppKit `NSEventTypeScrollWheel` constant.
pub(crate) const NS_EVENT_SCROLL_WHEEL: usize = 22;

/// AppKit `NSEventModifierFlagShift` bit.
pub(crate) const NS_MOD_SHIFT: usize = 1 << 17;

/// AppKit `NSEventModifierFlagControl` bit.
pub(crate) const NS_MOD_CTRL: usize = 1 << 18;

/// AppKit `NSEventModifierFlagOption` bit.
pub(crate) const NS_MOD_ALT: usize = 1 << 19;

/// AppKit `NSEventModifierFlagCommand` bit.
pub(crate) const NS_MOD_CMD: usize = 1 << 20;

/// Objective-C default RunLoop mode name.
pub(crate) const NS_DEFAULT_RUN_LOOP_MODE: &str = "kCFRunLoopDefaultMode";

/// AppKit event mask matching any event (`NSEventMaskAny`).
pub(crate) const NS_EVENT_MASK_ANY: usize = usize::MAX;

/// Foundation `NSUserDefaults` / `CFPreferences` key storing macOS Dark/Light appearance (`AppleInterfaceStyle`).
pub(crate) const MACOS_APPLE_INTERFACE_STYLE_KEY: &str = "AppleInterfaceStyle";
/// CoreFoundation distributed notification posted when macOS Light/Dark appearance switches live.
pub(crate) const MACOS_APPLE_INTERFACE_THEME_CHANGED_NOTIF: &str =
    "AppleInterfaceThemeChangedNotification";
/// CoreFoundation suspension behavior delivering distributed theme notifications immediately (`4`).
pub(crate) const CF_NOTIFICATION_SUSPENSION_BEHAVIOR_DELIVER_IMMEDIATELY: isize = 4;

/// AppKit style mask bit for titled window.
pub(crate) const NS_WINDOW_STYLE_TITLED: usize = 1 << 0;

/// AppKit style mask bit for closable window.
pub(crate) const NS_WINDOW_STYLE_CLOSABLE: usize = 1 << 1;

/// AppKit style mask bit for miniaturizable window.
pub(crate) const NS_WINDOW_STYLE_MINIATURIZABLE: usize = 1 << 2;

/// AppKit style mask bit for resizable window.
pub(crate) const NS_WINDOW_STYLE_RESIZABLE: usize = 1 << 3;

/// AppKit style mask bit for macOS native fullscreen space (`NSWindowStyleMaskFullScreen = 1 << 14`).
pub(crate) const NS_WINDOW_STYLE_FULLSCREEN: usize = 1 << 14;

/// AppKit style mask bit for immersive full-size content view behind transparent titlebar.
pub(crate) const NS_WINDOW_STYLE_FULL_SIZE_CONTENT: usize = 1 << 15;

/// AppKit style mask for borderless window.
pub(crate) const NS_WINDOW_STYLE_BORDERLESS: usize = 0;

/// Objective-C selector for `styleMask` on `NSWindow`.
pub(crate) const OBJC_SEL_STYLE_MASK: &str = "styleMask\0";

/// Objective-C selector for `frame` on `NSWindow` and `NSScreen`.
pub(crate) const OBJC_SEL_FRAME: &str = "frame\0";

/// Objective-C selector for `setFrame:display:` on `NSWindow`.
pub(crate) const OBJC_SEL_SET_FRAME_DISPLAY: &str = "setFrame:display:\0";

/// Objective-C selector for `setPresentationOptions:` on `NSApplication`.
pub(crate) const OBJC_SEL_SET_PRESENTATION_OPTIONS: &str = "setPresentationOptions:\0";

/// AppKit `NSApplicationPresentationAutoHideDock | NSApplicationPresentationAutoHideMenuBar` (`(1 << 0) | (1 << 2)`).
pub(crate) const NS_APP_PRESENTATION_IMMERSIVE: usize = (1 << 0) | (1 << 2);

/// AppKit buffered backing store constant (`NSBackingStoreBuffered = 2`).
pub(crate) const NS_BACKING_STORE_BUFFERED: usize = 2;

/// AppKit floating window level (`NSFloatingWindowLevel = 3`).
pub(crate) const NS_FLOATING_WINDOW_LEVEL: isize = 3;

/// AppKit normal window level (`NSNormalWindowLevel = 0`).
pub(crate) const NS_NORMAL_WINDOW_LEVEL: isize = 0;

/// CoreGraphics bitmap info flags for RGBA8 straight-alpha (`kCGBitmapByteOrder32Big | kCGImageAlphaLast`).
pub(crate) const CG_BITMAP_INFO_RGBA8: u32 = (4 << 12) | 3;

/// Triple-buffered `CAMetalLayer.maximumDrawableCount` preventing CPU/GPU swapchain stalls.
pub(crate) const MACOS_METAL_MAX_DRAWABLE_COUNT: usize = 3;

/// Minimum interval in milliseconds between slow system metadata polls (pasteboard, theme, low-power).
pub(crate) const MACOS_SYSTEM_POLL_INTERVAL_MS: u64 = 250;

/// Error message when `objc_getClass` fails to resolve AppKit class.
pub(crate) const ERR_MACOS_APPKIT_MISSING: &str = "AppKit class resolution failed";

/// Error message when direct Metal presentation is requested without an initialized `CAMetalLayer` or Metal GPU pipeline.
pub(crate) const ERR_MACOS_METAL_DIRECT_UNAVAILABLE: &str =
    "macOS direct Metal presentation requires a live CAMetalLayer and compiled Metal pipeline";

/// Error message when software `CGImage` presentation is requested with a null `CALayer` handle.
pub(crate) const ERR_MACOS_LAYER_MISSING: &str =
    "macOS software presentation requires a live CALayer handle";

/// Objective-C class name for WebKit `WKWebView`.
pub(crate) const OBJC_CLS_WK_WEB_VIEW: &str = "WKWebView\0";

/// Objective-C class name for Foundation `NSURL`.
pub(crate) const OBJC_CLS_NS_URL: &str = "NSURL\0";

/// Objective-C class name for Foundation `NSURLRequest`.
pub(crate) const OBJC_CLS_NS_URL_REQUEST: &str = "NSURLRequest\0";

/// Objective-C selector for `initWithFrame:` on `NSView` / `WKWebView`.
pub(crate) const OBJC_SEL_INIT_WITH_FRAME: &str = "initWithFrame:\0";

/// Objective-C selector for `addSubview:` on `NSView`.
pub(crate) const OBJC_SEL_ADD_SUBVIEW: &str = "addSubview:\0";

/// Objective-C selector for `removeFromSuperview` on `NSView`.
pub(crate) const OBJC_SEL_REMOVE_FROM_SUPERVIEW: &str = "removeFromSuperview\0";

/// Objective-C selector for `URLWithString:` on `NSURL`.
pub(crate) const OBJC_SEL_URL_WITH_STRING: &str = "URLWithString:\0";

/// Objective-C selector for `requestWithURL:` on `NSURLRequest`.
pub(crate) const OBJC_SEL_REQUEST_WITH_URL: &str = "requestWithURL:\0";

/// Objective-C selector for `loadRequest:` on `WKWebView`.
pub(crate) const OBJC_SEL_LOAD_REQUEST: &str = "loadRequest:\0";

/// Objective-C selector for `reload` on `WKWebView`.
pub(crate) const OBJC_SEL_WEBVIEW_RELOAD: &str = "reload\0";

/// Objective-C selector for `stopLoading` on `WKWebView`.
pub(crate) const OBJC_SEL_STOP_LOADING: &str = "stopLoading\0";

/// Objective-C selector for `setAlphaValue:` on `NSView`.
pub(crate) const OBJC_SEL_SET_ALPHA_VALUE: &str = "setAlphaValue:\0";

/// Objective-C selector for `setHidden:` on `NSView`.
pub(crate) const OBJC_SEL_SET_HIDDEN: &str = "setHidden:\0";

/// Blank page URL loaded when hiding a pooled macOS `WKWebView` so audio, timers, and stale frames stop.
pub(crate) const MACOS_WEBVIEW_BLANK_URL: &str = "about:blank";

/// Logical pixel tolerance for deduplicating redundant macOS `WKWebView` `setFrame:` calls.
pub(crate) const MACOS_WEBVIEW_POS_EPSILON: f32 = 0.25;

/// Opacity tolerance for deduplicating redundant macOS `WKWebView` `setAlphaValue:` calls.
pub(crate) const MACOS_WEBVIEW_ALPHA_EPSILON: f32 = 0.005;

/// Objective-C class name for `NSObject`.
pub(crate) const OBJC_CLS_NS_OBJECT: &str = "NSObject\0";

/// Dynamic Objective-C `NSWindowDelegate` subclass name registered for synchronous macOS live resize.
pub(crate) const OBJC_CLS_EUV_WINDOW_DELEGATE: &str = "EuvWindowDelegate\0";

/// Objective-C selector for `init`.
pub(crate) const OBJC_SEL_INIT: &str = "init\0";

/// Objective-C selector for `setDelegate:` on `NSWindow`.
pub(crate) const OBJC_SEL_SET_DELEGATE: &str = "setDelegate:\0";

/// Objective-C selector for `object` on `NSNotification`.
pub(crate) const OBJC_SEL_OBJECT: &str = "object\0";

/// Objective-C selector for `setPresentsWithTransaction:` on `CAMetalLayer`.
pub(crate) const OBJC_SEL_SET_PRESENTS_WITH_TRANSACTION: &str = "setPresentsWithTransaction:\0";

/// Objective-C selector for `windowWillStartLiveResize:` on `NSWindowDelegate`.
pub(crate) const OBJC_SEL_WINDOW_WILL_START_LIVE_RESIZE: &str = "windowWillStartLiveResize:\0";

/// Objective-C selector for `windowDidResize:` on `NSWindowDelegate`.
pub(crate) const OBJC_SEL_WINDOW_DID_RESIZE: &str = "windowDidResize:\0";

/// Objective-C selector for `windowDidEndLiveResize:` on `NSWindowDelegate`.
pub(crate) const OBJC_SEL_WINDOW_DID_END_LIVE_RESIZE: &str = "windowDidEndLiveResize:\0";

/// Objective-C selector for `windowDidChangeBackingProperties:` on `NSWindowDelegate`.
pub(crate) const OBJC_SEL_WINDOW_DID_CHANGE_BACKING: &str = "windowDidChangeBackingProperties:\0";

/// Objective-C selector for `windowShouldClose:` on `NSWindowDelegate`.
pub(crate) const OBJC_SEL_WINDOW_SHOULD_CLOSE: &str = "windowShouldClose:\0";

/// Objective-C selector for `windowWillClose:` on `NSWindowDelegate`.
pub(crate) const OBJC_SEL_WINDOW_WILL_CLOSE: &str = "windowWillClose:\0";

/// Objective-C selector for `windowDidMove:` on `NSWindowDelegate`.
pub(crate) const OBJC_SEL_WINDOW_DID_MOVE: &str = "windowDidMove:\0";

/// Objective-C selector for `windowWillEnterFullScreen:` on `NSWindowDelegate`.
pub(crate) const OBJC_SEL_WINDOW_WILL_ENTER_FULLSCREEN: &str = "windowWillEnterFullScreen:\0";

/// Objective-C selector for `windowDidEnterFullScreen:` on `NSWindowDelegate`.
pub(crate) const OBJC_SEL_WINDOW_DID_ENTER_FULLSCREEN: &str = "windowDidEnterFullScreen:\0";

/// Objective-C selector for `windowWillExitFullScreen:` on `NSWindowDelegate`.
pub(crate) const OBJC_SEL_WINDOW_WILL_EXIT_FULLSCREEN: &str = "windowWillExitFullScreen:\0";

/// Objective-C selector for `windowDidExitFullScreen:` on `NSWindowDelegate`.
pub(crate) const OBJC_SEL_WINDOW_DID_EXIT_FULLSCREEN: &str = "windowDidExitFullScreen:\0";

/// Objective-C selector for `CGColor` on `NSColor`.
pub(crate) const OBJC_SEL_CG_COLOR: &str = "CGColor\0";

/// Objective-C selector for `setOpaque:` on `NSWindow` and `CALayer`.
pub(crate) const OBJC_SEL_SET_OPAQUE: &str = "setOpaque:\0";

/// Objective-C selector for `invalidateCharacterCoordinates` on `NSTextInputContext`.
pub(crate) const OBJC_SEL_INVALIDATE_CHAR_COORDS: &str = "invalidateCharacterCoordinates\0";

/// Objective-C selector for `convertRect:toView:` on `NSView`.
pub(crate) const OBJC_SEL_CONVERT_RECT_TO_VIEW: &str = "convertRect:toView:\0";

/// Objective-C selector for `convertRectToScreen:` on `NSWindow`.
pub(crate) const OBJC_SEL_CONVERT_RECT_TO_SCREEN: &str = "convertRectToScreen:\0";

/// Objective-C class name for `NSAttributedString`.
pub(crate) const OBJC_CLS_NS_ATTRIBUTED_STRING: &str = "NSAttributedString\0";

/// Objective-C selector for `initWithString:` on `NSAttributedString`.
pub(crate) const OBJC_SEL_INIT_WITH_STRING: &str = "initWithString:\0";

/// Objective-C selector for `autorelease` on `NSObject`.
pub(crate) const OBJC_SEL_AUTORELEASE: &str = "autorelease\0";

/// Objective-C selector for creating synthetic application-defined wake events on `NSEvent`.
pub(crate) const OBJC_SEL_OTHER_EVENT: &str = "otherEventWithType:location:modifierFlags:timestamp:windowNumber:context:subtype:data1:data2:\0";

/// Objective-C selector for `postEvent:atStart:` on `NSApplication`.
pub(crate) const OBJC_SEL_POST_EVENT_AT_START: &str = "postEvent:atStart:\0";

/// Objective-C method type encoding for `void (id, SEL, NSNotification *)`.
pub(crate) const OBJC_ENC_VOID_ID_SEL_ID: &str = "v@:@\0";

/// Objective-C method type encoding for `BOOL (id, SEL, id)`.
pub(crate) const OBJC_ENC_BOOL_ID_SEL_ID: &str = "c@:@\0";

/// `NSEventTypeApplicationDefined` synthetic event type waking idle `nextEventMatchingMask:` immediately.
pub(crate) const NS_EVENT_APPLICATION_DEFINED: usize = 15;

/// Objective-C runtime type encoding for methods returning `NSRange` with `(id, SEL)` arguments.
pub(crate) const OBJC_ENC_NSRANGE_RET: &str = "{_NSRange=QQ}@:\0";

/// AppKit `NSEventTypeFlagsChanged` modifier-key event type code (`12`).
pub(crate) const NS_EVENT_FLAGS_CHANGED: usize = 12;

/// Objective-C protocol name for `NSDraggingDestination`.
pub(crate) const OBJC_PROTO_NS_DRAGGING_DESTINATION: &str = "NSDraggingDestination\0";

/// Objective-C selector for `registerForDraggedTypes:` on `NSView`.
pub(crate) const OBJC_SEL_REGISTER_FOR_DRAGGED_TYPES: &str = "registerForDraggedTypes:\0";

/// Objective-C selector for `arrayWithObjects:count:` on `NSArray`.
pub(crate) const OBJC_SEL_ARRAY_WITH_OBJECTS_COUNT: &str = "arrayWithObjects:count:\0";

/// Objective-C selector for `count` on `NSArray`.
pub(crate) const OBJC_SEL_COUNT: &str = "count\0";

/// Objective-C selector for `objectAtIndex:` on `NSArray`.
pub(crate) const OBJC_SEL_OBJECT_AT_INDEX: &str = "objectAtIndex:\0";

/// Objective-C selector for `draggingEntered:` on `NSDraggingDestination`.
pub(crate) const OBJC_SEL_DRAGGING_ENTERED: &str = "draggingEntered:\0";

/// Objective-C selector for `draggingUpdated:` on `NSDraggingDestination`.
pub(crate) const OBJC_SEL_DRAGGING_UPDATED: &str = "draggingUpdated:\0";

/// Objective-C selector for `draggingExited:` on `NSDraggingDestination`.
pub(crate) const OBJC_SEL_DRAGGING_EXITED: &str = "draggingExited:\0";

/// Objective-C selector for `prepareForDragOperation:` on `NSDraggingDestination`.
pub(crate) const OBJC_SEL_PREPARE_FOR_DRAG_OPERATION: &str = "prepareForDragOperation:\0";

/// Objective-C selector for `performDragOperation:` on `NSDraggingDestination`.
pub(crate) const OBJC_SEL_PERFORM_DRAG_OPERATION: &str = "performDragOperation:\0";

/// Objective-C selector for `wantsPeriodicDraggingUpdates` on `NSDraggingDestination`.
pub(crate) const OBJC_SEL_WANTS_PERIODIC_DRAGGING_UPDATES: &str = "wantsPeriodicDraggingUpdates\0";

/// Objective-C selector for `draggingPasteboard` on `NSDraggingInfo`.
pub(crate) const OBJC_SEL_DRAGGING_PASTEBOARD: &str = "draggingPasteboard\0";

/// Objective-C selector for `draggingLocation` on `NSDraggingInfo`.
pub(crate) const OBJC_SEL_DRAGGING_LOCATION: &str = "draggingLocation\0";

/// Objective-C selector for `pasteboardItems` on `NSPasteboard`.
pub(crate) const OBJC_SEL_PASTEBOARD_ITEMS: &str = "pasteboardItems\0";

/// Objective-C selector for `stringForType:` on `NSPasteboardItem`.
pub(crate) const OBJC_SEL_STRING_FOR_TYPE: &str = "stringForType:\0";

/// Objective-C selector for `propertyListForType:` on `NSPasteboard`.
pub(crate) const OBJC_SEL_PROPERTY_LIST_FOR_TYPE: &str = "propertyListForType:\0";

/// Objective-C selector for `filePathURL` on `NSURL`.
pub(crate) const OBJC_SEL_FILE_PATH_URL: &str = "filePathURL\0";

/// Objective-C selector for `isFileURL` on `NSURL`.
pub(crate) const OBJC_SEL_IS_FILE_URL: &str = "isFileURL\0";

/// Objective-C selector for `path` on `NSURL`.
pub(crate) const OBJC_SEL_PATH: &str = "path\0";

/// Objective-C method type encoding for `NSDragOperation (id, SEL, id)`.
pub(crate) const OBJC_ENC_USIZE_ID_SEL_ID: &str = "Q@:@\0";

/// Objective-C method type encoding for `BOOL (id, SEL)`.
pub(crate) const OBJC_ENC_BOOL_ID_SEL: &str = "c@:\0";

/// UTI string identifier for file URLs on macOS `NSPasteboard` (`NSPasteboardTypeFileURL`).
pub(crate) const MACOS_PASTEBOARD_TYPE_FILE_URL: &str = "public.file-url";

/// Legacy macOS pasteboard type identifier for dragged filename arrays (`NSFilenamesPboardType`).
pub(crate) const MACOS_PASTEBOARD_TYPE_FILENAMES: &str = "NSFilenamesPboardType";

/// AppKit `NSDragOperationNone` (`0`) indicating a drag payload is rejected.
pub(crate) const NS_DRAG_OPERATION_NONE: usize = 0;

/// AppKit `NSDragOperationCopy` (`1`) indicating dragged files can be dropped onto the window.
pub(crate) const NS_DRAG_OPERATION_COPY: usize = 1;

/// Dynamic Objective-C `NSWindow` subclass name allowing borderless fullscreen windows to retain key and main status.
pub(crate) const OBJC_CLS_EUV_NATIVE_WINDOW: &str = "EuvNativeWindow\0";

/// Objective-C selector for `canBecomeKeyWindow` on `NSWindow`.
pub(crate) const OBJC_SEL_CAN_BECOME_KEY_WINDOW: &str = "canBecomeKeyWindow\0";

/// Objective-C selector for `canBecomeMainWindow` on `NSWindow`.
pub(crate) const OBJC_SEL_CAN_BECOME_MAIN_WINDOW: &str = "canBecomeMainWindow\0";

/// Objective-C selector for `visibleFrame` on `NSScreen`.
pub(crate) const OBJC_SEL_VISIBLE_FRAME: &str = "visibleFrame\0";

/// Objective-C selector for `safeAreaInsets` on `NSScreen` (macOS 12+).
pub(crate) const OBJC_SEL_SAFE_AREA_INSETS: &str = "safeAreaInsets\0";

/// Minimum top safe-area clearance in logical points during macOS fullscreen so headers and exit buttons sit below notch and auto-hide menu bar triggers.
pub(crate) const MACOS_FULLSCREEN_MIN_TOP_INSET: f32 = 38.0;
