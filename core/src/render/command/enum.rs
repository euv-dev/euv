use super::*;

/// Backend-agnostic vector/UI drawing primitive emitted by `PaintPass` and consumed by all renderers.
#[derive(Clone, Debug, PartialEq)]
pub enum DrawCommand {
    /// Clears the target surface to `Color`.
    Clear(Color),
    /// Draws a rounded or sharp filled rectangle with optional border stroke.
    FillRoundedRect {
        /// Bounds in logical pixels.
        rect: Rect,
        /// Fill color.
        color: Color,
        /// Corner radii.
        radius: CornerRadius,
        /// Optional border stroke.
        border: Border,
    },
    /// Draws a two-stop linear gradient inside a rounded rectangle.
    LinearGradientRect {
        /// Bounds in logical pixels.
        rect: Rect,
        /// Gradient specification.
        gradient: LinearGradient,
        /// Corner radii.
        radius: CornerRadius,
    },
    /// Draws a two-stop radial gradient inside a rounded rectangle.
    RadialGradientRect {
        /// Bounds in logical pixels.
        rect: Rect,
        /// Radial gradient specification.
        gradient: RadialGradient,
        /// Corner radii.
        radius: CornerRadius,
    },
    /// Draws a two-stop angular conic gradient inside a rounded rectangle.
    ConicGradientRect {
        /// Bounds in logical pixels.
        rect: Rect,
        /// Conic gradient specification.
        gradient: ConicGradient,
        /// Corner radii.
        radius: CornerRadius,
    },
    /// Draws a soft drop shadow under a rounded rectangle.
    BoxShadow {
        /// Casting box bounds.
        rect: Rect,
        /// Corner radii.
        radius: CornerRadius,
        /// Shadow parameters.
        shadow: Shadow,
    },
    /// Applies a backdrop blur sampling the previously rendered pixels beneath `rect`.
    BackdropBlur {
        /// Output bounds in logical pixels.
        rect: Rect,
        /// Corner radii mask in logical pixels.
        radius: CornerRadius,
        /// Gaussian blur radius in logical pixels.
        blur_radius: f32,
    },
    /// Draws a laid-out text run using the shared deterministic glyph atlas.
    TextRun {
        /// Bounding rectangle in logical pixels.
        rect: Rect,
        /// UTF-8 text string.
        text: String,
        /// Typography style.
        style: TextStyle,
    },
    /// Draws a blinking text-input caret aligned to exact rasterized glyph advances.
    TextCaret {
        /// Text layout bounding rectangle in logical pixels.
        text_rect: Rect,
        /// Input inner content clip rectangle in logical pixels.
        content_rect: Rect,
        /// Active input text preceding the caret.
        text: String,
        /// Typography style matching the input's `TextRun`.
        style: TextStyle,
        /// Caret height in logical pixels.
        caret_height: f32,
        /// Caret fill color.
        color: Color,
        /// Whether the input wraps across multiple lines.
        multiline: bool,
    },
    /// Blits a decoded RGBA8 image buffer into `rect`.
    Image {
        /// Destination bounds.
        rect: Rect,
        /// Image pixel buffer.
        buffer: ImageBuffer,
        /// Corner radii mask.
        radius: CornerRadius,
        /// Effective opacity multiplier in `[0.0, 1.0]`.
        opacity: f32,
    },
    /// Blits a reference-counted pooled RGBA8 pixel buffer into `rect` with zero per-frame copy.
    SharedImage {
        /// Destination bounds.
        rect: Rect,
        /// Image width in pixels.
        width: u32,
        /// Image height in pixels.
        height: u32,
        /// Shared RGBA8 pixel bytes (`width * height * 4`).
        pixels: Arc<Vec<u8>>,
        /// Corner radii mask.
        radius: CornerRadius,
        /// Effective opacity multiplier in `[0.0, 1.0]`.
        opacity: f32,
    },
    /// Draws a straight anti-aliased line segment (used by custom canvases and dividers).
    Line {
        /// Start point.
        from: Point,
        /// End point.
        to: Point,
        /// Line color.
        color: Color,
        /// Stroke width.
        width: f32,
    },
    /// Draws a repeating dashed anti-aliased line segment using `StrokeDash`.
    DashedLine {
        /// Start point.
        from: Point,
        /// End point.
        to: Point,
        /// Stroke color.
        color: Color,
        /// Stroke width.
        width: f32,
        /// Repeating dash and gap pattern.
        dash: StrokeDash,
    },
    /// Draws a filled anti-aliased circle (used by badges, avatars, spinners, and custom canvases).
    Circle {
        /// Center point.
        center: Point,
        /// Circle radius.
        radius: f32,
        /// Fill color.
        color: Color,
    },
    /// Draws a filled triangle primitive (used by 2D game meshes, spaceships, lasers, and polygons).
    Triangle {
        /// First vertex in logical pixels.
        p0: Point,
        /// Second vertex in logical pixels.
        p1: Point,
        /// Third vertex in logical pixels.
        p2: Point,
        /// Fill color.
        color: Color,
    },
    /// Blits a cropped sub-region of an `ImageBuffer` sprite sheet with optional tint color.
    SpriteRegion {
        /// Destination bounds in logical pixels.
        rect: Rect,
        /// Source sprite-sheet RGBA8 buffer.
        buffer: ImageBuffer,
        /// Source pixel sub-rectangle `(x, y, w, h)`.
        src_rect: Rect,
        /// Multiplicative tint color (`COLOR_WHITE` for untinted).
        tint: Color,
    },
    /// Composites the hardware GPU offscreen scene render target (`external_tex`) directly into `rect`.
    ExternalSurface {
        /// Destination bounds in logical pixels.
        rect: Rect,
        /// Corner radii mask in logical pixels.
        radius: CornerRadius,
    },
    /// Pushes an axis-aligned clip rectangle onto the clip stack.
    PushClip(Rect),
    /// Pushes a rounded-rectangle clip mask onto the clip stack, balanced by `PopClip`.
    PushRoundedClip {
        /// Clip rectangle bounds in logical pixels.
        rect: Rect,
        /// Corner radii in logical pixels.
        radius: CornerRadius,
    },
    /// Pops the top clip rectangle from the clip stack.
    PopClip,
}

/// Slab-backed zero-String-allocation representation of `DrawCommand` stored inside `PaintFragmentCache`.
#[derive(Clone, Debug)]
pub(crate) enum CachedDrawCommand {
    /// Clears the target surface to `Color`.
    Clear(Color),
    /// Draws a rounded or sharp filled rectangle with optional border stroke.
    FillRoundedRect {
        /// Bounds in logical pixels.
        rect: Rect,
        /// Fill color.
        color: Color,
        /// Corner radii.
        radius: CornerRadius,
        /// Optional border stroke.
        border: Border,
    },
    /// Draws a two-stop linear gradient inside a rounded rectangle.
    LinearGradientRect {
        /// Bounds in logical pixels.
        rect: Rect,
        /// Gradient specification.
        gradient: LinearGradient,
        /// Corner radii.
        radius: CornerRadius,
    },
    /// Draws a two-stop radial gradient inside a rounded rectangle.
    RadialGradientRect {
        /// Bounds in logical pixels.
        rect: Rect,
        /// Radial gradient specification.
        gradient: RadialGradient,
        /// Corner radii.
        radius: CornerRadius,
    },
    /// Draws a two-stop angular conic gradient inside a rounded rectangle.
    ConicGradientRect {
        /// Bounds in logical pixels.
        rect: Rect,
        /// Conic gradient specification.
        gradient: ConicGradient,
        /// Corner radii.
        radius: CornerRadius,
    },
    /// Draws a soft drop shadow under a rounded rectangle.
    BoxShadow {
        /// Casting box bounds.
        rect: Rect,
        /// Corner radii.
        radius: CornerRadius,
        /// Shadow parameters.
        shadow: Shadow,
    },
    /// Applies a backdrop blur sampling the previously rendered pixels beneath `rect`.
    BackdropBlur {
        /// Output bounds in logical pixels.
        rect: Rect,
        /// Corner radii mask in logical pixels.
        radius: CornerRadius,
        /// Gaussian blur radius in logical pixels.
        blur_radius: f32,
    },
    /// Draws a laid-out text run backed by byte slice `[text_start..text_start + text_len]` in `PaintFragmentCache::text_slab`.
    TextRun {
        /// Bounding rectangle in logical pixels.
        rect: Rect,
        /// Start UTF-8 byte offset inside `text_slab`.
        text_start: u32,
        /// UTF-8 byte length inside `text_slab`.
        text_len: u32,
        /// Typography style.
        style: TextStyle,
    },
    /// Draws a blinking text-input caret backed by byte slice `[text_start..text_start + text_len]` in `PaintFragmentCache::text_slab`.
    TextCaret {
        /// Text layout bounding rectangle in logical pixels.
        text_rect: Rect,
        /// Input inner content clip rectangle in logical pixels.
        content_rect: Rect,
        /// Start UTF-8 byte offset inside `text_slab`.
        text_start: u32,
        /// UTF-8 byte length inside `text_slab`.
        text_len: u32,
        /// Typography style matching the input's `TextRun`.
        style: TextStyle,
        /// Caret height in logical pixels.
        caret_height: f32,
        /// Caret fill color.
        color: Color,
        /// Whether the input wraps across multiple lines.
        multiline: bool,
    },
    /// Blits a decoded RGBA8 image buffer into `rect`.
    Image {
        /// Destination bounds.
        rect: Rect,
        /// Image pixel buffer.
        buffer: ImageBuffer,
        /// Corner radii mask.
        radius: CornerRadius,
        /// Effective opacity multiplier in `[0.0, 1.0]`.
        opacity: f32,
    },
    /// Blits a reference-counted pooled RGBA8 pixel buffer into `rect` with zero per-frame copy.
    SharedImage {
        /// Destination bounds.
        rect: Rect,
        /// Image width in pixels.
        width: u32,
        /// Image height in pixels.
        height: u32,
        /// Shared RGBA8 pixel bytes (`width * height * 4`).
        pixels: Arc<Vec<u8>>,
        /// Corner radii mask.
        radius: CornerRadius,
        /// Effective opacity multiplier in `[0.0, 1.0]`.
        opacity: f32,
    },
    /// Draws a straight anti-aliased line segment.
    Line {
        /// Start point.
        from: Point,
        /// End point.
        to: Point,
        /// Line color.
        color: Color,
        /// Stroke width.
        width: f32,
    },
    /// Draws a repeating dashed anti-aliased line segment.
    DashedLine {
        /// Start point.
        from: Point,
        /// End point.
        to: Point,
        /// Stroke color.
        color: Color,
        /// Stroke width.
        width: f32,
        /// Repeating dash and gap pattern.
        dash: StrokeDash,
    },
    /// Draws a filled anti-aliased circle.
    Circle {
        /// Center point.
        center: Point,
        /// Circle radius.
        radius: f32,
        /// Fill color.
        color: Color,
    },
    /// Draws a filled triangle primitive.
    Triangle {
        /// First vertex in logical pixels.
        p0: Point,
        /// Second vertex in logical pixels.
        p1: Point,
        /// Third vertex in logical pixels.
        p2: Point,
        /// Fill color.
        color: Color,
    },
    /// Blits a cropped sub-region of an `ImageBuffer` sprite sheet with optional tint color.
    SpriteRegion {
        /// Destination bounds in logical pixels.
        rect: Rect,
        /// Source sprite-sheet RGBA8 buffer.
        buffer: ImageBuffer,
        /// Source pixel sub-rectangle `(x, y, w, h)`.
        src_rect: Rect,
        /// Multiplicative tint color.
        tint: Color,
    },
    /// Composites the hardware GPU offscreen scene render target (`external_tex`) directly into `rect`.
    ExternalSurface {
        /// Destination bounds in logical pixels.
        rect: Rect,
        /// Corner radii mask in logical pixels.
        radius: CornerRadius,
    },
    /// Pushes an axis-aligned clip rectangle onto the clip stack.
    PushClip(Rect),
    /// Pushes a rounded-rectangle clip mask onto the clip stack, balanced by `PopClip`.
    PushRoundedClip {
        /// Clip rectangle bounds in logical pixels.
        rect: Rect,
        /// Corner radii in logical pixels.
        radius: CornerRadius,
    },
    /// Pops the top clip rectangle from the clip stack.
    PopClip,
}
