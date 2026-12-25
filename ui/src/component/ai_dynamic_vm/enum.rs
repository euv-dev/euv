use super::*;

/// Horizontal text alignment for 2D canvas text draw commands.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum AiCanvasTextAlign {
    /// Leading-aligned text.
    #[default]
    Left,
    /// Center-aligned text around anchor X.
    Center,
    /// Trailing-aligned text ending at anchor X.
    Right,
}

/// Procedural 3D primitive mesh shape supported by `AiScene3dCmd::Mesh` and `AiDynamicNode::Viewport3d`.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum AiScene3dShape {
    /// Six-faced unit cube.
    #[default]
    Cube,
    /// UV sphere mesh.
    Sphere,
    /// Upright cylinder mesh.
    Cylinder,
    /// Pointed circular cone mesh.
    Cone,
    /// Square-base pyramid mesh.
    Pyramid,
    /// Parametric ring torus mesh.
    Torus,
    /// Eight-faced diamond octahedron mesh.
    Octahedron,
    /// Flat horizontal ground quad mesh.
    Plane,
}

/// GPU 2D vector drawing command emitted by `AiDynamicScriptVm` or declarative `Canvas2d` nodes and mapped 1:1 onto native `euv::DisplayList`.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum AiCanvasDrawCmd {
    /// Fills the entire canvas surface with a solid color.
    Clear {
        /// Hex color string (`#RRGGBB` or `#RRGGBBAA`).
        #[serde(default)]
        color: String,
    },
    /// Draws a filled or outlined rounded rectangle.
    Rect {
        /// Horizontal origin in logical pixels.
        x: f32,
        /// Vertical origin in logical pixels.
        y: f32,
        /// Width in logical pixels.
        w: f32,
        /// Height in logical pixels.
        h: f32,
        /// Corner radius in logical pixels.
        #[serde(default)]
        radius: f32,
        /// Optional hex color (`#RRGGBB` or `#RRGGBBAA`).
        #[serde(default)]
        color: String,
        /// Filled when `true`, stroked border when `false`.
        #[serde(default = "default_ai_vm_true")]
        filled: bool,
        /// Stroke width in logical pixels when `filled` is `false`.
        #[serde(default = "default_ai_vm_stroke")]
        stroke_width: f32,
    },
    /// Draws a two-stop linear gradient inside a rounded rectangle via `DrawCommand::LinearGradientRect`.
    GradientRect {
        /// Horizontal origin in logical pixels.
        x: f32,
        /// Vertical origin in logical pixels.
        y: f32,
        /// Width in logical pixels.
        w: f32,
        /// Height in logical pixels.
        h: f32,
        /// Corner radius in logical pixels.
        #[serde(default)]
        radius: f32,
        /// Starting hex color stop.
        color_start: String,
        /// Ending hex color stop.
        color_end: String,
        /// Gradient angle in degrees (`0` = left-to-right, `90` = top-to-bottom).
        #[serde(default)]
        angle_deg: f32,
    },
    /// Draws a two-stop radial gradient inside a rounded rectangle via `DrawCommand::RadialGradientRect`.
    RadialGradientRect {
        /// Horizontal origin in logical pixels.
        x: f32,
        /// Vertical origin in logical pixels.
        y: f32,
        /// Width in logical pixels.
        w: f32,
        /// Height in logical pixels.
        h: f32,
        /// Corner radius in logical pixels.
        #[serde(default)]
        radius: f32,
        /// Inner hex color stop.
        inner_color: String,
        /// Outer hex color stop.
        outer_color: String,
        /// Normalized horizontal center in `[0.0, 1.0]`.
        #[serde(default = "default_ai_vm_half")]
        center_x: f32,
        /// Normalized vertical center in `[0.0, 1.0]`.
        #[serde(default = "default_ai_vm_half")]
        center_y: f32,
        /// Normalized outer radius relative to `min(w, h)`.
        #[serde(default = "default_ai_vm_half")]
        grad_radius: f32,
    },
    /// Draws a two-stop angular conic gradient inside a rounded rectangle via `DrawCommand::ConicGradientRect`.
    ConicGradientRect {
        /// Horizontal origin in logical pixels.
        x: f32,
        /// Vertical origin in logical pixels.
        y: f32,
        /// Width in logical pixels.
        w: f32,
        /// Height in logical pixels.
        h: f32,
        /// Corner radius in logical pixels.
        #[serde(default)]
        radius: f32,
        /// Starting hex color stop at `start_angle_deg`.
        color_start: String,
        /// Ending hex color stop at `360` degrees.
        color_end: String,
        /// Starting sweep angle in degrees (`0.0` = top).
        #[serde(default)]
        start_angle_deg: f32,
        /// Normalized horizontal center in `[0.0, 1.0]`.
        #[serde(default = "default_ai_vm_half")]
        center_x: f32,
        /// Normalized vertical center in `[0.0, 1.0]`.
        #[serde(default = "default_ai_vm_half")]
        center_y: f32,
    },
    /// Draws a soft drop shadow under a rounded rectangle via `DrawCommand::BoxShadow`.
    BoxShadow {
        /// Horizontal origin in logical pixels.
        x: f32,
        /// Vertical origin in logical pixels.
        y: f32,
        /// Width in logical pixels.
        w: f32,
        /// Height in logical pixels.
        h: f32,
        /// Corner radius in logical pixels.
        #[serde(default)]
        radius: f32,
        /// Shadow blur radius in logical pixels.
        #[serde(default = "default_ai_vm_blur")]
        blur: f32,
        /// Horizontal shadow offset in logical pixels.
        #[serde(default)]
        offset_x: f32,
        /// Vertical shadow offset in logical pixels.
        #[serde(default)]
        offset_y: f32,
        /// Shadow hex color (`#RRGGBBAA`).
        #[serde(default)]
        color: String,
    },
    /// Draws a filled or outlined circle.
    Circle {
        /// Center X coordinate in logical pixels.
        cx: f32,
        /// Center Y coordinate in logical pixels.
        cy: f32,
        /// Radius in logical pixels.
        r: f32,
        /// Hex color string.
        #[serde(default)]
        color: String,
        /// Filled disk when `true`, ring stroke when `false`.
        #[serde(default = "default_ai_vm_true")]
        filled: bool,
        /// Stroke width in logical pixels when `filled` is `false`.
        #[serde(default = "default_ai_vm_stroke")]
        stroke_width: f32,
    },
    /// Draws a filled or outlined ellipse tessellated cleanly onto native triangles/segments.
    Ellipse {
        /// Center X coordinate in logical pixels.
        cx: f32,
        /// Center Y coordinate in logical pixels.
        cy: f32,
        /// Horizontal radius in logical pixels.
        rx: f32,
        /// Vertical radius in logical pixels.
        ry: f32,
        /// Hex color string.
        #[serde(default)]
        color: String,
        /// Filled when `true`, stroked when `false`.
        #[serde(default = "default_ai_vm_true")]
        filled: bool,
        /// Stroke width in logical pixels when `filled` is `false`.
        #[serde(default = "default_ai_vm_stroke")]
        stroke_width: f32,
    },
    /// Draws a filled 2D triangle primitive via `DrawCommand::Triangle`.
    Triangle {
        /// First vertex X.
        x0: f32,
        /// First vertex Y.
        y0: f32,
        /// Second vertex X.
        x1: f32,
        /// Second vertex Y.
        y1: f32,
        /// Third vertex X.
        x2: f32,
        /// Third vertex Y.
        y2: f32,
        /// Hex fill color.
        #[serde(default)]
        color: String,
    },
    /// Draws a filled or stroked convex/fan polygon.
    Polygon {
        /// Ordered `[x, y]` vertices in logical pixels.
        #[serde(default)]
        points: Vec<[f32; 2]>,
        /// Hex color string.
        #[serde(default)]
        color: String,
        /// Filled when `true`, stroked perimeter when `false`.
        #[serde(default = "default_ai_vm_true")]
        filled: bool,
        /// Stroke width in logical pixels when `filled` is `false`.
        #[serde(default = "default_ai_vm_stroke")]
        stroke_width: f32,
    },
    /// Draws a connected multi-segment polyline.
    Polyline {
        /// Ordered `[x, y]` points in logical pixels.
        #[serde(default)]
        points: Vec<[f32; 2]>,
        /// Stroke thickness in logical pixels.
        #[serde(default = "default_ai_vm_stroke")]
        width: f32,
        /// Hex color string.
        #[serde(default)]
        color: String,
        /// Closes the path back to the first vertex when `true`.
        #[serde(default)]
        closed: bool,
    },
    /// Draws a straight anti-aliased line segment.
    Line {
        /// Start X coordinate.
        x1: f32,
        /// Start Y coordinate.
        y1: f32,
        /// End X coordinate.
        x2: f32,
        /// End Y coordinate.
        y2: f32,
        /// Stroke thickness in logical pixels.
        #[serde(default = "default_ai_vm_stroke")]
        width: f32,
        /// Hex color string.
        #[serde(default)]
        color: String,
    },
    /// Draws a repeating dashed anti-aliased line segment via `DrawCommand::DashedLine`.
    DashedLine {
        /// Start X coordinate.
        x1: f32,
        /// Start Y coordinate.
        y1: f32,
        /// End X coordinate.
        x2: f32,
        /// End Y coordinate.
        y2: f32,
        /// Stroke thickness in logical pixels.
        #[serde(default = "default_ai_vm_stroke")]
        width: f32,
        /// Hex color string.
        #[serde(default)]
        color: String,
        /// Painted dash segment length in logical pixels.
        #[serde(default = "default_ai_vm_dash")]
        dash_len: f32,
        /// Gap length between dashes in logical pixels.
        #[serde(default = "default_ai_vm_gap")]
        gap_len: f32,
        /// Starting phase offset in logical pixels.
        #[serde(default)]
        phase: f32,
    },
    /// Draws a circular arc or pie wedge from `start_deg` to `end_deg`.
    Arc {
        /// Center X coordinate.
        cx: f32,
        /// Center Y coordinate.
        cy: f32,
        /// Radius in logical pixels.
        r: f32,
        /// Starting angle in degrees.
        start_deg: f32,
        /// Ending angle in degrees.
        end_deg: f32,
        /// Hex color string.
        #[serde(default)]
        color: String,
        /// Stroke width in logical pixels when `filled` is `false`.
        #[serde(default = "default_ai_vm_stroke")]
        width: f32,
        /// Renders a filled pie sector when `true`, stroked arc when `false`.
        #[serde(default)]
        filled: bool,
    },
    /// Draws anti-aliased text at `(x, y)` with alignment, weight, and monospace options.
    Text {
        /// Horizontal anchor in logical pixels.
        x: f32,
        /// Vertical anchor in logical pixels.
        y: f32,
        /// Text string.
        text: String,
        /// Font size in logical pixels.
        #[serde(default = "default_ai_vm_text_size")]
        size: f32,
        /// Hex color string.
        #[serde(default)]
        color: String,
        /// Uses bold font weight when `true`.
        #[serde(default)]
        bold: bool,
        /// Uses monospace font family when `true`.
        #[serde(default)]
        mono: bool,
        /// Horizontal alignment relative to `x`.
        #[serde(default)]
        align: AiCanvasTextAlign,
    },
    /// Draws a crisp orthogonal background grid across the canvas bounds.
    Grid {
        /// Horizontal cell pitch in logical pixels.
        cell_w: f32,
        /// Vertical cell pitch in logical pixels.
        cell_h: f32,
        /// Line hex color string.
        #[serde(default)]
        color: String,
        /// Grid line thickness in logical pixels.
        #[serde(default = "default_ai_vm_hairline")]
        width: f32,
    },
    /// Draws a crisp procedural pixel-art sprite from ASCII row strings and a character-to-hex color palette.
    SpriteGrid {
        /// Horizontal origin in logical pixels.
        x: f32,
        /// Vertical origin in logical pixels.
        y: f32,
        /// Logical size of each sprite pixel square.
        pixel_size: f32,
        /// Sprite row strings (`.` and spaces are transparent).
        #[serde(default)]
        rows: Vec<String>,
        /// Mapping from single-character glyph keys to hex colors.
        #[serde(default)]
        palette: BTreeMap<String, String>,
    },
    /// Pushes a rectangular or rounded clip region onto the `DisplayList` clip stack.
    PushClip {
        /// Clip X origin.
        x: f32,
        /// Clip Y origin.
        y: f32,
        /// Clip width.
        w: f32,
        /// Clip height.
        h: f32,
        /// Optional corner radius (`> 0` emits `DrawCommand::PushRoundedClip`).
        #[serde(default)]
        radius: f32,
    },
    /// Pops the most recent clip region from the `DisplayList` clip stack.
    PopClip,
}

/// Scriptable 3D scene command rendered inside `AiDynamicNode::Viewport3d`.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum AiScene3dCmd {
    /// Sets a two-stop vertical sky gradient behind the 3D scene.
    Sky {
        /// Zenith hex color.
        top_color: String,
        /// Horizon hex color.
        bottom_color: String,
    },
    /// Overrides the 3D perspective camera eye, look-at target, and vertical FOV.
    Camera {
        /// Camera world position `[x, y, z]`.
        eye: [f32; 3],
        /// Look-at world target `[x, y, z]`.
        target: [f32; 3],
        /// Vertical field of view in degrees.
        #[serde(default = "default_ai_vm_fov")]
        fov_deg: f32,
    },
    /// Sets the primary directional light vector, tint, and intensity.
    Light {
        /// Light direction vector `[x, y, z]`.
        dir: [f32; 3],
        /// Optional light color hex tint.
        #[serde(default)]
        color: String,
        /// Intensity multiplier in `0.0..=3.0`.
        #[serde(default = "default_ai_vm_one")]
        intensity: f32,
    },
    /// Draws a 3D reference ground grid on horizontal plane `y`.
    Grid {
        /// Half-extent of the grid along X and Z.
        size: f32,
        /// Grid spacing between lines.
        step: f32,
        /// Vertical plane height.
        #[serde(default)]
        y: f32,
        /// Line hex color.
        #[serde(default)]
        color: String,
    },
    /// Renders a lit shaded/wireframe 3D primitive mesh with transform and optional picking identifier.
    Mesh {
        /// Optional stable identifier returned in `event.object_id` when clicked.
        #[serde(default)]
        id: String,
        /// Geometric primitive shape.
        #[serde(default)]
        shape: AiScene3dShape,
        /// World translation `[x, y, z]`.
        #[serde(default)]
        pos: [f32; 3],
        /// Euler rotation `[rx, ry, rz]` in radians.
        #[serde(default)]
        rot: [f32; 3],
        /// Non-uniform scale `[sx, sy, sz]`.
        #[serde(default = "default_ai_vm_scale3")]
        scale: [f32; 3],
        /// Surface base hex color.
        #[serde(default)]
        color: String,
        /// Renders wireframe edges only when `true`.
        #[serde(default)]
        wireframe: bool,
        /// Metallic PBR factor in `0.0..=1.0` (`0.0` dielectric, `1.0` conductor).
        #[serde(default)]
        metallic: f32,
        /// Surface roughness PBR factor in `0.05..=1.0` controlling specular highlight sharpness.
        #[serde(default = "default_ai_vm_roughness")]
        roughness: f32,
        /// Self-illuminating emissive boost in `0.0..=2.0`.
        #[serde(default)]
        emissive: f32,
    },
    /// Adds a local attenuated colored 3D point light affecting nearby PBR meshes.
    PointLight {
        /// World light position `[x, y, z]`.
        pos: [f32; 3],
        /// Hex light color tint.
        #[serde(default)]
        color: String,
        /// Light intensity multiplier in `0.0..=5.0`.
        #[serde(default = "default_ai_vm_one")]
        intensity: f32,
        /// Attenuation falloff radius in world units.
        #[serde(default = "default_ai_vm_point_radius")]
        radius: f32,
    },
    /// Configures atmospheric distance fog blending far triangles into the horizon tint.
    Fog {
        /// Fog horizon hex color.
        #[serde(default)]
        color: String,
        /// Start distance in camera-space units where fog begins.
        #[serde(default = "default_ai_vm_fog_near")]
        near: f32,
        /// End distance in camera-space units where fog reaches full density.
        #[serde(default = "default_ai_vm_fog_far")]
        far: f32,
        /// Maximum fog blend density in `0.0..=1.0`.
        #[serde(default = "default_ai_vm_one")]
        density: f32,
    },
    /// Projects soft planar contact shadows from scene meshes onto a horizontal ground plane.
    ShadowPlane {
        /// Horizontal ground plane world height `y`.
        #[serde(default)]
        y: f32,
        /// Maximum contact shadow alpha opacity in `0.0..=0.85`.
        #[serde(default = "default_ai_vm_shadow_opacity")]
        opacity: f32,
        /// Softness expansion scale factor in `0.8..=2.0`.
        #[serde(default = "default_ai_vm_one")]
        blur: f32,
    },
    /// Draws a 3D world-space line segment.
    Line3d {
        /// Start point `[x, y, z]`.
        from: [f32; 3],
        /// End point `[x, y, z]`.
        to: [f32; 3],
        /// Hex color string.
        #[serde(default)]
        color: String,
        /// Screen-space line width in logical pixels.
        #[serde(default = "default_ai_vm_stroke")]
        width: f32,
    },
    /// Draws a screen-aligned text billboard projected from 3D world coordinates.
    BillboardText {
        /// World anchor `[x, y, z]`.
        pos: [f32; 3],
        /// Label text.
        text: String,
        /// Font size in logical pixels.
        #[serde(default = "default_ai_vm_text_size")]
        size: f32,
        /// Hex color string.
        #[serde(default)]
        color: String,
    },
}

/// Audio cue or procedural tone emitted by `AiDynamicScriptVm` for game sound effects.
#[derive(Clone, Debug, PartialEq)]
pub enum AiScriptAudioCmd {
    /// Named `euv::SoundCue` playback request.
    Cue {
        /// Cue name (e.g. `"laser"`, `"explosion"`, `"pickup"`, `"bounce"`, `"dash"`, `"click"`, `"gameover"`, `"victory"`).
        cue: String,
        /// Linear gain in `0.0..=1.0`.
        volume: f32,
        /// Stereo pan in `-1.0..=1.0`.
        pan: f32,
        /// Pitch multiplier in `0.25..=4.0`.
        pitch: f32,
    },
    /// Procedural synth tone playback request.
    Tone {
        /// Frequency in Hz (`40.0..=8000.0`).
        freq_hz: f32,
        /// Duration in milliseconds (`10..=2000`).
        duration_ms: u32,
        /// Waveform name (`"sine"`, `"square"`, `"triangle"`, `"saw"`).
        wave: String,
        /// Linear gain in `0.0..=1.0`.
        volume: f32,
    },
}

/// Host bridge command emitted by `AiDynamicScriptVm` during event execution.
#[derive(Clone, Debug, PartialEq)]
pub enum AiScriptHostCmd {
    /// Transient toast notification.
    Toast {
        /// Message text.
        message: String,
        /// Semantic tone name.
        tone: String,
    },
    /// Clipboard copy request.
    CopyText {
        /// Text to copy.
        text: String,
    },
    /// Custom host application action dispatch.
    EmitAction {
        /// Action identifier.
        action: String,
        /// Arbitrary JSON payload.
        payload: Value,
    },
    /// Request to open an HTTP(S) WebView preview.
    OpenWebView {
        /// Target URL.
        url: String,
        /// Display title.
        title: String,
    },
    /// Request to close the active WebView preview.
    CloseWebView,
    /// Follow-up prompt dispatch for agent chat hosts.
    SendPrompt {
        /// Prompt text.
        prompt: String,
    },
}

/// Lexical token produced by the sandboxed dynamic script tokenizer.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum AiScriptToken {
    /// Identifier or keyword.
    Ident(String),
    /// Numeric literal.
    Number(f64),
    /// String literal.
    String(String),
    /// Boolean literal.
    Bool(bool),
    /// Null literal.
    Null,
    /// `(`
    LParen,
    /// `)`
    RParen,
    /// `[`
    LBracket,
    /// `]`
    RBracket,
    /// `{`
    LBrace,
    /// `}`
    RBrace,
    /// `,`
    Comma,
    /// `:`
    Colon,
    /// `;`
    Semi,
    /// `.`
    Dot,
    /// `..`
    DotDot,
    /// `?`
    Question,
    /// `??`
    NullCoalesce,
    /// `=`
    Assign,
    /// `+=`
    PlusAssign,
    /// `-=`
    MinusAssign,
    /// `*=`
    StarAssign,
    /// `/=`
    SlashAssign,
    /// `%=`
    RemAssign,
    /// `+`
    Plus,
    /// `-`
    Minus,
    /// `*`
    Star,
    /// `/`
    Slash,
    /// `%`
    Percent,
    /// `==`
    Eq,
    /// `!=`
    Ne,
    /// `<`
    Lt,
    /// `<=`
    Le,
    /// `>`
    Gt,
    /// `>=`
    Ge,
    /// `&&`
    And,
    /// `||`
    Or,
    /// `!`
    Not,
    /// `&`
    BitAnd,
    /// `|`
    BitOr,
    /// `^`
    BitXor,
    /// `<<`
    Shl,
    /// `>>`
    Shr,
    /// `=>`
    FatArrow,
}

/// Binary operator inside a sandboxed script expression.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum AiScriptBinOp {
    /// `+`
    Add,
    /// `-`
    Sub,
    /// `*`
    Mul,
    /// `/`
    Div,
    /// `%`
    Rem,
    /// `==`
    Eq,
    /// `!=`
    Ne,
    /// `<`
    Lt,
    /// `<=`
    Le,
    /// `>`
    Gt,
    /// `>=`
    Ge,
    /// `&&`
    And,
    /// `||`
    Or,
    /// `??`
    NullCoalesce,
    /// `&`
    BitAnd,
    /// `|`
    BitOr,
    /// `^`
    BitXor,
    /// `<<`
    Shl,
    /// `>>`
    Shr,
}

/// Unary prefix operator inside a sandboxed script expression.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum AiScriptUnaryOp {
    /// Arithmetic negation (`-x`).
    Neg,
    /// Logical negation (`!x`).
    Not,
}

/// Compound or plain assignment operator inside a sandboxed script statement.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum AiScriptAssignOp {
    /// `=`
    Set,
    /// `+=`
    Add,
    /// `-=`
    Sub,
    /// `*=`
    Mul,
    /// `/=`
    Div,
    /// `%=`
    Rem,
}

/// Path segment indexing into a variable, state map, object property, or array element.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum AiScriptPathSeg {
    /// Property name (`.field`).
    Field(String),
    /// Dynamic index expression (`[expr]`).
    Index(AiScriptExpr),
}

/// Parsed expression AST node for the sandboxed dynamic script VM.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum AiScriptExpr {
    /// Scalar JSON literal.
    Literal(Value),
    /// Variable identifier read.
    Ident(String),
    /// Array literal `[a, b, ...]`.
    Array(Vec<AiScriptExpr>),
    /// Object literal `{ k: v, ... }`.
    Object(Vec<(String, AiScriptExpr)>),
    /// Property access `target.field`.
    Field {
        /// Receiver expression.
        target: Box<AiScriptExpr>,
        /// Property key name.
        field: String,
    },
    /// Index access `target[index]`.
    Index {
        /// Receiver array or object.
        target: Box<AiScriptExpr>,
        /// Index expression.
        index: Box<AiScriptExpr>,
    },
    /// Unary prefix operation.
    Unary {
        /// Operator kind.
        op: AiScriptUnaryOp,
        /// Operand expression.
        expr: Box<AiScriptExpr>,
    },
    /// Binary infix operation.
    Binary {
        /// Operator kind.
        op: AiScriptBinOp,
        /// Left operand.
        left: Box<AiScriptExpr>,
        /// Right operand.
        right: Box<AiScriptExpr>,
    },
    /// Conditional ternary expression `cond ? then_expr : else_expr`.
    Ternary {
        /// Condition expression.
        cond: Box<AiScriptExpr>,
        /// True branch expression.
        then_expr: Box<AiScriptExpr>,
        /// False branch expression.
        else_expr: Box<AiScriptExpr>,
    },
    /// Free function, user function, or draw/3D/audio builtin invocation `name(args...)`.
    Call {
        /// Function name.
        name: String,
        /// Argument expressions.
        args: Vec<AiScriptExpr>,
    },
    /// Method call `receiver.method(args...)` routed onto collection/string builtins.
    MethodCall {
        /// Receiver expression.
        receiver: Box<AiScriptExpr>,
        /// Method name.
        method: String,
        /// Argument expressions.
        args: Vec<AiScriptExpr>,
    },
    /// First-class arrow lambda expression `(a, b) => expr` or `x => expr`.
    Lambda {
        /// Ordered parameter identifiers.
        params: Vec<String>,
        /// Body expression evaluated on invocation.
        body: Box<AiScriptExpr>,
    },
}

/// Pattern matched by a single arm of [`AiScriptStmt::Match`].
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum AiScriptMatchPattern {
    /// Catch-all wildcard pattern `_`.
    Wildcard,
    /// One or more OR-separated expressions (`"a" | "b"`).
    Values(Vec<AiScriptExpr>),
}

/// Parsed statement AST node for the sandboxed dynamic script VM.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum AiScriptStmt {
    /// User-defined function declaration `fn name(p1, p2) { ... }`.
    FnDecl {
        /// Function identifier.
        name: String,
        /// Ordered parameter names.
        params: Vec<String>,
        /// Function body statements.
        body: Vec<AiScriptStmt>,
    },
    /// Local variable binding `let name = expr;`.
    Let {
        /// Local variable name.
        name: String,
        /// Initializer expression.
        value: AiScriptExpr,
    },
    /// Assignment into a local variable or nested `state` path.
    Assign {
        /// Root identifier (`state` or local).
        root: String,
        /// Nested field/index path segments.
        path: Vec<AiScriptPathSeg>,
        /// Assignment operator.
        op: AiScriptAssignOp,
        /// Right-hand value expression.
        value: AiScriptExpr,
    },
    /// Expression statement (draw call, function call, etc.).
    Expr(AiScriptExpr),
    /// Conditional statement `if cond { ... } else { ... }`.
    If {
        /// Condition expression.
        cond: AiScriptExpr,
        /// True branch statements.
        then_body: Vec<AiScriptStmt>,
        /// False branch statements.
        else_body: Vec<AiScriptStmt>,
    },
    /// Bounded `while cond { ... }` loop.
    While {
        /// Loop condition.
        cond: AiScriptExpr,
        /// Loop body statements.
        body: Vec<AiScriptStmt>,
    },
    /// Bounded numeric range loop `for var in start..end { ... }`.
    ForRange {
        /// Loop variable name.
        var: String,
        /// Inclusive start expression.
        start: AiScriptExpr,
        /// Exclusive end expression.
        end: AiScriptExpr,
        /// Loop body statements.
        body: Vec<AiScriptStmt>,
    },
    /// Bounded iterable loop `for var in iterable { ... }`.
    ForIn {
        /// Loop variable name.
        var: String,
        /// Iterable array expression.
        iterable: AiScriptExpr,
        /// Loop body statements.
        body: Vec<AiScriptStmt>,
    },
    /// Exits the innermost active loop.
    Break,
    /// Continues to the next iteration of the innermost active loop.
    Continue,
    /// Returns early from a function or script entrypoint.
    Return(Option<AiScriptExpr>),
    /// Structured exception handler `try { ... } catch (err) { ... }`.
    TryCatch {
        /// Guarded statement block.
        try_body: Vec<AiScriptStmt>,
        /// Optional variable name bound to the caught value.
        catch_var: Option<String>,
        /// Recovery statement block executed when `try_body` throws.
        catch_body: Vec<AiScriptStmt>,
    },
    /// Raises a structured runtime exception value caught by the nearest `try`/`catch`.
    Throw(AiScriptExpr),
    /// Multi-arm pattern match statement `match expr { pat => { ... }, _ => { ... } }`.
    Match {
        /// Scrutinee expression evaluated once.
        scrutinee: AiScriptExpr,
        /// Ordered match arms checked top-to-bottom.
        arms: Vec<AiScriptMatchArm>,
    },
}

/// Control-flow unwinding signal propagated during statement execution.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum AiScriptFlow {
    /// Normal sequential completion.
    Next,
    /// Active `break` unwinding to nearest loop.
    Break,
    /// Active `continue` unwinding to nearest loop.
    Continue,
    /// Active `return` unwinding to current function or script entrypoint.
    Return(Value),
    /// Active `throw` unwinding to the nearest `try`/`catch` or script entrypoint.
    Throw(Value),
}
