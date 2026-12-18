/// Maximum 2D Metal texture and `CAMetalLayer.drawableSize` dimension supported safely on Apple GPUs.
pub(crate) const IOS_METAL_MAX_TEXTURE_DIM: u32 = 16_384;

/// Objective-C class name for `UIDevice`.
pub(crate) const UIKIT_CLS_UI_DEVICE: &str = "UIDevice\0";

/// Objective-C class name for `UIScreen`.
pub(crate) const UIKIT_CLS_UI_SCREEN: &str = "UIScreen\0";

/// Objective-C class name for `UIWindow`.
pub(crate) const UIKIT_CLS_UI_WINDOW: &str = "UIWindow\0";

/// Objective-C class name for `UIView`.
pub(crate) const UIKIT_CLS_UI_VIEW: &str = "UIView\0";

/// Objective-C class name for `CAMetalLayer`.
pub(crate) const UIKIT_CLS_CA_METAL_LAYER: &str = "CAMetalLayer\0";

/// Objective-C selector for `currentDevice`.
pub(crate) const UIKIT_SEL_CURRENT_DEVICE: &str = "currentDevice\0";

/// Objective-C selector for `userInterfaceIdiom`.
pub(crate) const UIKIT_SEL_USER_INTERFACE_IDIOM: &str = "userInterfaceIdiom\0";

/// Objective-C selector for `mainScreen`.
pub(crate) const UIKIT_SEL_MAIN_SCREEN: &str = "mainScreen\0";

/// Objective-C selector for `nativeScale`.
pub(crate) const UIKIT_SEL_NATIVE_SCALE: &str = "nativeScale\0";

/// Objective-C selector for `traitCollection`.
pub(crate) const UIKIT_SEL_TRAIT_COLLECTION: &str = "traitCollection\0";

/// Objective-C selector for `userInterfaceStyle`.
pub(crate) const UIKIT_SEL_USER_INTERFACE_STYLE: &str = "userInterfaceStyle\0";

/// Objective-C selector for `alloc`.
pub(crate) const UIKIT_SEL_ALLOC: &str = "alloc\0";

/// Objective-C selector for `init`.
pub(crate) const UIKIT_SEL_INIT: &str = "init\0";

/// Objective-C selector for `layer`.
pub(crate) const UIKIT_SEL_LAYER: &str = "layer\0";

/// Objective-C selector for `setContents:`.
pub(crate) const UIKIT_SEL_SET_CONTENTS: &str = "setContents:\0";

/// Objective-C selector for `contentsScale` on `CAMetalLayer`.
pub(crate) const UIKIT_SEL_CONTENTS_SCALE: &str = "contentsScale\0";

/// Objective-C selector for `setContentsScale:` on `CAMetalLayer`.
pub(crate) const UIKIT_SEL_SET_CONTENTS_SCALE: &str = "setContentsScale:\0";

/// Objective-C selector for `drawableSize` on `CAMetalLayer`.
pub(crate) const UIKIT_SEL_DRAWABLE_SIZE: &str = "drawableSize\0";

/// Objective-C selector for `setDrawableSize:` on `CAMetalLayer`.
pub(crate) const UIKIT_SEL_SET_DRAWABLE_SIZE: &str = "setDrawableSize:\0";

/// Objective-C selector for `setPresentsWithTransaction:` on `CAMetalLayer`.
pub(crate) const UIKIT_SEL_SET_PRESENTS_WITH_TRANSACTION: &str = "setPresentsWithTransaction:\0";

/// Objective-C selector for `setPaused:` on `CADisplayLink`.
pub(crate) const UIKIT_SEL_SET_PAUSED: &str = "setPaused:\0";

/// Objective-C selector for `invalidate` on `CADisplayLink`.
pub(crate) const UIKIT_SEL_INVALIDATE: &str = "invalidate\0";

/// Objective-C selector for `release` on retained UIKit/QuartzCore objects.
pub(crate) const UIKIT_SEL_RELEASE: &str = "release\0";

/// Objective-C selector for `maximumFramesPerSecond` on `UIScreen`.
pub(crate) const UIKIT_SEL_MAX_FPS: &str = "maximumFramesPerSecond\0";

/// Objective-C selector for `setMaximumDrawableCount:` on `CAMetalLayer`.
pub(crate) const UIKIT_SEL_SET_MAX_DRAWABLE_COUNT: &str = "setMaximumDrawableCount:\0";

/// Objective-C selector for `setFramebufferOnly:` on `CAMetalLayer`.
pub(crate) const UIKIT_SEL_SET_FRAMEBUFFER_ONLY: &str = "setFramebufferOnly:\0";

/// Objective-C selector for `setPreferredFramesPerSecond:` on `CADisplayLink`.
pub(crate) const UIKIT_SEL_SET_PREFERRED_FPS: &str = "setPreferredFramesPerSecond:\0";

/// Objective-C selector for `setPreferredFrameRateRange:` on `CADisplayLink` (iOS 15+).
pub(crate) const UIKIT_SEL_SET_PREFERRED_FRAME_RATE_RANGE: &str = "setPreferredFrameRateRange:\0";

/// Objective-C selector for `respondsToSelector:`.
pub(crate) const UIKIT_SEL_RESPONDS_TO_SELECTOR: &str = "respondsToSelector:\0";

/// Triple-buffered drawable count for `CAMetalLayer` eliminating 120Hz ProMotion frame stalls.
pub(crate) const IOS_METAL_TRIPLE_BUFFER_COUNT: usize = 3;

/// `UIUserInterfaceIdiomPad` enum integer value (`1`).
pub(crate) const UI_USER_INTERFACE_IDIOM_PAD: isize = 1;

/// `UIUserInterfaceStyleDark` enum integer value (`2`).
pub(crate) const UI_USER_INTERFACE_STYLE_DARK: isize = 2;

/// Default iOS phone top safe-area inset (Dynamic Island / status bar) in logical points.
pub(crate) const IOS_DEFAULT_SAFE_TOP: f32 = 47.0;

/// Default iOS phone bottom home-indicator safe-area inset in logical points.
pub(crate) const IOS_DEFAULT_SAFE_BOTTOM: f32 = 34.0;

/// Default iPadOS top status-bar safe-area inset in logical points.
pub(crate) const IPADOS_DEFAULT_SAFE_TOP: f32 = 24.0;

/// Default iPadOS bottom gesture-bar safe-area inset in logical points.
pub(crate) const IPADOS_DEFAULT_SAFE_BOTTOM: f32 = 20.0;

/// CoreGraphics RGBA8 bitmap info flags.
pub(crate) const IOS_CG_BITMAP_INFO_RGBA8: u32 = (4 << 12) | 1;

/// Objective-C class name for `NSUserDefaults`.
pub(crate) const UIKIT_CLS_NS_USER_DEFAULTS: &str = "NSUserDefaults\0";

/// Objective-C class name for `NSString`.
pub(crate) const UIKIT_CLS_NS_STRING: &str = "NSString\0";

/// Objective-C selector for `standardUserDefaults`.
pub(crate) const UIKIT_SEL_STANDARD_USER_DEFAULTS: &str = "standardUserDefaults\0";

/// Objective-C selector for `stringWithUTF8String:`.
pub(crate) const UIKIT_SEL_STRING_WITH_UTF8: &str = "stringWithUTF8String:\0";

/// Objective-C selector for `stringForKey:`.
pub(crate) const UIKIT_SEL_STRING_FOR_KEY: &str = "stringForKey:\0";

/// Objective-C selector for `setObject:forKey:`.
pub(crate) const UIKIT_SEL_SET_OBJECT_FOR_KEY: &str = "setObject:forKey:\0";

/// Objective-C selector for `removeObjectForKey:`.
pub(crate) const UIKIT_SEL_REMOVE_OBJECT_FOR_KEY: &str = "removeObjectForKey:\0";

/// Objective-C selector for `UTF8String`.
pub(crate) const UIKIT_SEL_UTF8_STRING: &str = "UTF8String\0";

/// Objective-C class name for `NSBundle`.
pub(crate) const UIKIT_CLS_NS_BUNDLE: &str = "NSBundle\0";

/// Objective-C class name for `NSMutableDictionary`.
pub(crate) const UIKIT_CLS_NS_MUTABLE_DICTIONARY: &str = "NSMutableDictionary\0";

/// Objective-C class name for `NSData`.
pub(crate) const UIKIT_CLS_NS_DATA: &str = "NSData\0";

/// Objective-C selector for `mainBundle`.
pub(crate) const UIKIT_SEL_MAIN_BUNDLE: &str = "mainBundle\0";

/// Objective-C selector for `bundleIdentifier`.
pub(crate) const UIKIT_SEL_BUNDLE_IDENTIFIER: &str = "bundleIdentifier\0";

/// Objective-C selector for `dictionary`.
pub(crate) const UIKIT_SEL_DICTIONARY: &str = "dictionary\0";

/// Objective-C selector for `dataWithBytes:length:`.
pub(crate) const UIKIT_SEL_DATA_WITH_BYTES_LENGTH: &str = "dataWithBytes:length:\0";

/// Objective-C selector for `bytes`.
pub(crate) const UIKIT_SEL_BYTES: &str = "bytes\0";

/// Objective-C selector for `length`.
pub(crate) const UIKIT_SEL_LENGTH: &str = "length\0";

/// Objective-C selector for `count`.
pub(crate) const UIKIT_SEL_COUNT: &str = "count\0";

/// Objective-C selector for `objectAtIndex:`.
pub(crate) const UIKIT_SEL_OBJECT_AT_INDEX: &str = "objectAtIndex:\0";

/// Objective-C selector for `objectForKey:`.
pub(crate) const UIKIT_SEL_OBJECT_FOR_KEY: &str = "objectForKey:\0";

/// Objective-C selector for `synchronize`.
pub(crate) const UIKIT_SEL_SYNCHRONIZE: &str = "synchronize\0";

/// Default fallback bundle identifier prefix for iOS Keychain preference storage.
pub(crate) const IOS_KEYCHAIN_FALLBACK_BUNDLE: &str = "dev.euv.app";

/// Service suffix appended to the bundle identifier for iOS Keychain preference items.
pub(crate) const IOS_KEYCHAIN_SERVICE_SUFFIX: &str = ".euv.prefs";

/// Sentinel key stored in `NSUserDefaults` indicating Keychain rehydration already ran for this install.
pub(crate) const IOS_KEYCHAIN_HYDRATED_KEY: &str = "euv_prefs_rehydrated_v1";

/// Sentinel value written into `NSUserDefaults` once Keychain rehydration completes.
pub(crate) const IOS_KEYCHAIN_HYDRATED_VALUE: &str = "1";

/// Apple Security framework `errSecSuccess` status code.
pub(crate) const IOS_ERR_SEC_SUCCESS: i32 = 0;

/// Apple Security framework `errSecItemNotFound` status code.
pub(crate) const IOS_ERR_SEC_ITEM_NOT_FOUND: i32 = -25_300;
