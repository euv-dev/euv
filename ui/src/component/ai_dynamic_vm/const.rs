/// Maximum permitted byte size for a single sandboxed dynamic script source (64 KiB).
pub const AI_SCRIPT_MAX_BYTES: usize = 65_536;

/// Maximum permitted interpreter fuel steps per single script execution.
pub const AI_SCRIPT_MAX_STEPS: usize = 250_000;

/// Maximum permitted AST / call-stack recursion depth inside the sandboxed dynamic script VM.
pub const AI_SCRIPT_MAX_DEPTH: usize = 48;

/// Maximum permitted array or object size created inside the sandboxed dynamic script VM.
pub const AI_SCRIPT_MAX_COLLECTION_LEN: usize = 2_048;

/// Maximum permitted 2D draw commands emitted during a single frame.
pub const AI_SCRIPT_MAX_DRAW_CMDS: usize = 2_048;

/// Maximum permitted 3D scene commands emitted during a single frame.
pub const AI_SCRIPT_MAX_SCENE3D_CMDS: usize = 512;

/// Maximum permitted audio cues or synth tones queued during a single script execution.
pub const AI_SCRIPT_MAX_AUDIO_CMDS: usize = 16;

/// Maximum permitted host bridge actions queued during a single script execution.
pub const AI_SCRIPT_MAX_HOST_CMDS: usize = 16;

/// Maximum compiled dynamic script AST entries cached per thread.
pub const AI_SCRIPT_AST_CACHE_CAPACITY: usize = 256;

/// Maximum retained cross-component event bus topics per thread.
pub const AI_SCRIPT_EVENT_BUS_CAPACITY: usize = 256;

/// Maximum permitted bus events queued during a single script execution.
pub const AI_SCRIPT_MAX_BUS_EVENTS: usize = 32;

/// Minimum permitted dynamic canvas or 3D viewport tick interval in milliseconds (240 Hz ceiling).
pub const AI_DYNAMIC_MIN_TICK_MS: u32 = 4;

/// Maximum permitted particles allocated or retained per `particle_burst` / `step_particles` call.
pub const AI_SCRIPT_MAX_PARTICLES: usize = 256;

/// Default maximum permitted estimated heap bytes allocated during a single dynamic script execution (512 KiB).
pub const AI_SCRIPT_MAX_HEAP_BYTES: usize = 524_288;

/// Default soft/hard frame execution budget in microseconds per script invocation (16 ms).
pub const AI_SCRIPT_DEFAULT_FRAME_BUDGET_US: u64 = 16_000;

/// Maximum retained recent execution records in the per-thread dynamic UI telemetry ring buffer.
pub const AI_DYNAMIC_TELEMETRY_CAPACITY: usize = 64;

/// Maximum inclusive range span iterated by a single `for x in start..end` loop.
pub(crate) const AI_SCRIPT_MAX_RANGE_SPAN: i64 = 4_096;

/// Default deterministic Xorshift64* PRNG seed when `state.__rng` is unset.
pub(crate) const AI_SCRIPT_DEFAULT_RNG_SEED: u64 = 0x9E37_79B9_7F4A_7C15;

/// Default logical canvas width fallback when unspecified.
pub(crate) const AI_SCRIPT_DEFAULT_CANVAS_W: f32 = 400.0;

/// Default logical canvas height fallback when unspecified.
pub(crate) const AI_SCRIPT_DEFAULT_CANVAS_H: f32 = 260.0;

/// Default stroke width in logical pixels for outlined canvas shapes.
pub(crate) const AI_SCRIPT_DEFAULT_STROKE_W: f32 = 2.0;

/// Default font size in logical pixels for canvas text primitives.
pub(crate) const AI_SCRIPT_DEFAULT_TEXT_SIZE: f32 = 13.0;

/// Hidden reactive state key persisting deterministic PRNG seed across frames.
pub(crate) const AI_SCRIPT_STATE_RNG_KEY: &str = "__rng";

/// Reserved script identifier accessing the reactive state map.
pub(crate) const AI_SCRIPT_IDENT_STATE: &str = "state";

/// Reserved script identifier accessing the active event payload map.
pub(crate) const AI_SCRIPT_IDENT_EVENT: &str = "event";

/// Reserved script identifier exposing logical canvas width.
pub(crate) const AI_SCRIPT_IDENT_WIDTH: &str = "width";

/// Reserved script identifier exposing logical canvas height.
pub(crate) const AI_SCRIPT_IDENT_HEIGHT: &str = "height";

/// Reserved script constant exposing `PI`.
pub(crate) const AI_SCRIPT_IDENT_PI: &str = "PI";

/// Reserved script constant exposing `TAU`.
pub(crate) const AI_SCRIPT_IDENT_TAU: &str = "TAU";

/// Script keyword `let`.
pub(crate) const AI_SCRIPT_KW_LET: &str = "let";

/// Script keyword `const`.
pub(crate) const AI_SCRIPT_KW_CONST: &str = "const";

/// Script keyword `fn`.
pub(crate) const AI_SCRIPT_KW_FN: &str = "fn";

/// Script keyword `function` (JS alias for `fn`).
pub(crate) const AI_SCRIPT_KW_FUNCTION: &str = "function";

/// Script keyword `if`.
pub(crate) const AI_SCRIPT_KW_IF: &str = "if";

/// Script keyword `else`.
pub(crate) const AI_SCRIPT_KW_ELSE: &str = "else";

/// Script keyword `while`.
pub(crate) const AI_SCRIPT_KW_WHILE: &str = "while";

/// Script keyword `for`.
pub(crate) const AI_SCRIPT_KW_FOR: &str = "for";

/// Script keyword `in`.
pub(crate) const AI_SCRIPT_KW_IN: &str = "in";

/// Script keyword `break`.
pub(crate) const AI_SCRIPT_KW_BREAK: &str = "break";

/// Script keyword `continue`.
pub(crate) const AI_SCRIPT_KW_CONTINUE: &str = "continue";

/// Script keyword `return`.
pub(crate) const AI_SCRIPT_KW_RETURN: &str = "return";

/// Script keyword `try`.
pub(crate) const AI_SCRIPT_KW_TRY: &str = "try";

/// Script keyword `catch`.
pub(crate) const AI_SCRIPT_KW_CATCH: &str = "catch";

/// Script keyword `throw`.
pub(crate) const AI_SCRIPT_KW_THROW: &str = "throw";

/// Script keyword `match`.
pub(crate) const AI_SCRIPT_KW_MATCH: &str = "match";

/// Wildcard pattern identifier `_` inside `match` arms.
pub(crate) const AI_SCRIPT_KW_WILDCARD: &str = "_";

/// Script literal keyword `true`.
pub(crate) const AI_SCRIPT_KW_TRUE: &str = "true";

/// Script literal keyword `false`.
pub(crate) const AI_SCRIPT_KW_FALSE: &str = "false";

/// Script literal keyword `null`.
pub(crate) const AI_SCRIPT_KW_NULL: &str = "null";

/// Builtin function name `len`.
pub(crate) const AI_SCRIPT_FN_LEN: &str = "len";

/// Builtin function name `length` (JS alias for `len`).
pub(crate) const AI_SCRIPT_FN_LENGTH: &str = "length";

/// Builtin function name `push`.
pub(crate) const AI_SCRIPT_FN_PUSH: &str = "push";

/// Builtin function name `pop`.
pub(crate) const AI_SCRIPT_FN_POP: &str = "pop";

/// Builtin function name `shift`.
pub(crate) const AI_SCRIPT_FN_SHIFT: &str = "shift";

/// Builtin function name `unshift`.
pub(crate) const AI_SCRIPT_FN_UNSHIFT: &str = "unshift";

/// Builtin function name `insert`.
pub(crate) const AI_SCRIPT_FN_INSERT: &str = "insert";

/// Builtin function name `remove`.
pub(crate) const AI_SCRIPT_FN_REMOVE: &str = "remove";

/// Builtin function name `slice`.
pub(crate) const AI_SCRIPT_FN_SLICE: &str = "slice";

/// Builtin function name `concat`.
pub(crate) const AI_SCRIPT_FN_CONCAT: &str = "concat";

/// Builtin function name `reverse`.
pub(crate) const AI_SCRIPT_FN_REVERSE: &str = "reverse";

/// Builtin function name `sort`.
pub(crate) const AI_SCRIPT_FN_SORT: &str = "sort";

/// Builtin function name `sort_by`.
pub(crate) const AI_SCRIPT_FN_SORT_BY: &str = "sort_by";

/// Builtin function name `contains`.
pub(crate) const AI_SCRIPT_FN_CONTAINS: &str = "contains";

/// Builtin function name `index_of`.
pub(crate) const AI_SCRIPT_FN_INDEX_OF: &str = "index_of";

/// Builtin function name `range`.
pub(crate) const AI_SCRIPT_FN_RANGE: &str = "range";

/// Builtin function name `fill`.
pub(crate) const AI_SCRIPT_FN_FILL: &str = "fill";

/// Builtin higher-order array transform `map`.
pub(crate) const AI_SCRIPT_FN_MAP: &str = "map";

/// Builtin higher-order array predicate `filter`.
pub(crate) const AI_SCRIPT_FN_FILTER: &str = "filter";

/// Builtin higher-order array fold `reduce`.
pub(crate) const AI_SCRIPT_FN_REDUCE: &str = "reduce";

/// Builtin higher-order array search `find`.
pub(crate) const AI_SCRIPT_FN_FIND: &str = "find";

/// Builtin higher-order array existential check `some`.
pub(crate) const AI_SCRIPT_FN_SOME: &str = "some";

/// Builtin higher-order array universal check `every`.
pub(crate) const AI_SCRIPT_FN_EVERY: &str = "every";

/// Builtin cross-component event bus publisher `bus_emit`.
pub(crate) const AI_SCRIPT_FN_BUS_EMIT: &str = "bus_emit";

/// Builtin cross-component event bus reader `bus_last`.
pub(crate) const AI_SCRIPT_FN_BUS_LAST: &str = "bus_last";

/// Builtin cross-component event bus topic lister `bus_topics`.
pub(crate) const AI_SCRIPT_FN_BUS_TOPICS: &str = "bus_topics";

/// Internal tagged JSON key referencing a closure stored inside `AiScriptExecEnv::lambdas`.
pub(crate) const AI_SCRIPT_LAMBDA_TAG_KEY: &str = "__euv_lambda__";

/// Builtin function name `abs`.
pub(crate) const AI_SCRIPT_FN_ABS: &str = "abs";

/// Builtin function name `min`.
pub(crate) const AI_SCRIPT_FN_MIN: &str = "min";

/// Builtin function name `max`.
pub(crate) const AI_SCRIPT_FN_MAX: &str = "max";

/// Builtin function name `clamp`.
pub(crate) const AI_SCRIPT_FN_CLAMP: &str = "clamp";

/// Builtin function name `floor`.
pub(crate) const AI_SCRIPT_FN_FLOOR: &str = "floor";

/// Builtin function name `ceil`.
pub(crate) const AI_SCRIPT_FN_CEIL: &str = "ceil";

/// Builtin function name `round`.
pub(crate) const AI_SCRIPT_FN_ROUND: &str = "round";

/// Builtin function name `trunc`.
pub(crate) const AI_SCRIPT_FN_TRUNC: &str = "trunc";

/// Builtin function name `sqrt`.
pub(crate) const AI_SCRIPT_FN_SQRT: &str = "sqrt";

/// Builtin function name `pow`.
pub(crate) const AI_SCRIPT_FN_POW: &str = "pow";

/// Builtin function name `exp`.
pub(crate) const AI_SCRIPT_FN_EXP: &str = "exp";

/// Builtin function name `log`.
pub(crate) const AI_SCRIPT_FN_LOG: &str = "log";

/// Builtin function name `sin`.
pub(crate) const AI_SCRIPT_FN_SIN: &str = "sin";

/// Builtin function name `cos`.
pub(crate) const AI_SCRIPT_FN_COS: &str = "cos";

/// Builtin function name `tan`.
pub(crate) const AI_SCRIPT_FN_TAN: &str = "tan";

/// Builtin function name `asin`.
pub(crate) const AI_SCRIPT_FN_ASIN: &str = "asin";

/// Builtin function name `acos`.
pub(crate) const AI_SCRIPT_FN_ACOS: &str = "acos";

/// Builtin function name `atan`.
pub(crate) const AI_SCRIPT_FN_ATAN: &str = "atan";

/// Builtin function name `atan2`.
pub(crate) const AI_SCRIPT_FN_ATAN2: &str = "atan2";

/// Builtin function name `hypot`.
pub(crate) const AI_SCRIPT_FN_HYPOT: &str = "hypot";

/// Builtin function name `lerp`.
pub(crate) const AI_SCRIPT_FN_LERP: &str = "lerp";

/// Builtin function name `sign`.
pub(crate) const AI_SCRIPT_FN_SIGN: &str = "sign";

/// Builtin function name `dist2d`.
pub(crate) const AI_SCRIPT_FN_DIST2D: &str = "dist2d";

/// Builtin function name `aabb_overlap`.
pub(crate) const AI_SCRIPT_FN_AABB_OVERLAP: &str = "aabb_overlap";

/// Builtin function name `circle_overlap`.
pub(crate) const AI_SCRIPT_FN_CIRCLE_OVERLAP: &str = "circle_overlap";

/// Builtin function name `smoothstep`.
pub(crate) const AI_SCRIPT_FN_SMOOTHSTEP: &str = "smoothstep";

/// Builtin function name `rand`.
pub(crate) const AI_SCRIPT_FN_RAND: &str = "rand";

/// Builtin function name `rand_int`.
pub(crate) const AI_SCRIPT_FN_RAND_INT: &str = "rand_int";

/// Builtin function name `noise2d`.
pub(crate) const AI_SCRIPT_FN_NOISE2D: &str = "noise2d";

/// Builtin function name `str`.
pub(crate) const AI_SCRIPT_FN_STR: &str = "str";

/// Builtin function name `num`.
pub(crate) const AI_SCRIPT_FN_NUM: &str = "num";

/// Builtin function name `int`.
pub(crate) const AI_SCRIPT_FN_INT: &str = "int";

/// Builtin function name `bool`.
pub(crate) const AI_SCRIPT_FN_BOOL: &str = "bool";

/// Builtin function name `lower`.
pub(crate) const AI_SCRIPT_FN_LOWER: &str = "lower";

/// Builtin function name `upper`.
pub(crate) const AI_SCRIPT_FN_UPPER: &str = "upper";

/// Builtin function name `trim`.
pub(crate) const AI_SCRIPT_FN_TRIM: &str = "trim";

/// Builtin function name `split`.
pub(crate) const AI_SCRIPT_FN_SPLIT: &str = "split";

/// Builtin function name `join`.
pub(crate) const AI_SCRIPT_FN_JOIN: &str = "join";

/// Builtin function name `replace`.
pub(crate) const AI_SCRIPT_FN_REPLACE: &str = "replace";

/// Builtin function name `starts_with`.
pub(crate) const AI_SCRIPT_FN_STARTS_WITH: &str = "starts_with";

/// Builtin function name `ends_with`.
pub(crate) const AI_SCRIPT_FN_ENDS_WITH: &str = "ends_with";

/// Builtin function name `substr`.
pub(crate) const AI_SCRIPT_FN_SUBSTR: &str = "substr";

/// Builtin function name `keys`.
pub(crate) const AI_SCRIPT_FN_KEYS: &str = "keys";

/// Builtin function name `values`.
pub(crate) const AI_SCRIPT_FN_VALUES: &str = "values";

/// Builtin function name `has_key`.
pub(crate) const AI_SCRIPT_FN_HAS_KEY: &str = "has_key";

/// Builtin function name `delete_key`.
pub(crate) const AI_SCRIPT_FN_DELETE_KEY: &str = "delete_key";

/// Builtin function name `merge`.
pub(crate) const AI_SCRIPT_FN_MERGE: &str = "merge";

/// Builtin function name `clone`.
pub(crate) const AI_SCRIPT_FN_CLONE: &str = "clone";

/// Builtin function name `json_parse`.
pub(crate) const AI_SCRIPT_FN_JSON_PARSE: &str = "json_parse";

/// Builtin function name `json_stringify`.
pub(crate) const AI_SCRIPT_FN_JSON_STRINGIFY: &str = "json_stringify";

/// Builtin host function `toast`.
pub(crate) const AI_SCRIPT_FN_TOAST: &str = "toast";

/// Builtin host function `copy_text`.
pub(crate) const AI_SCRIPT_FN_COPY_TEXT: &str = "copy_text";

/// Builtin host function `emit_action`.
pub(crate) const AI_SCRIPT_FN_EMIT_ACTION: &str = "emit_action";

/// Builtin host function `open_webview`.
pub(crate) const AI_SCRIPT_FN_OPEN_WEBVIEW: &str = "open_webview";

/// Builtin host function `close_webview`.
pub(crate) const AI_SCRIPT_FN_CLOSE_WEBVIEW: &str = "close_webview";

/// Builtin host function `send_prompt`.
pub(crate) const AI_SCRIPT_FN_SEND_PROMPT: &str = "send_prompt";

/// Builtin audio function `play_sound`.
pub(crate) const AI_SCRIPT_FN_PLAY_SOUND: &str = "play_sound";

/// Builtin audio function `play_tone`.
pub(crate) const AI_SCRIPT_FN_PLAY_TONE: &str = "play_tone";

/// Builtin 2D draw function `clear`.
pub(crate) const AI_SCRIPT_DRAW_CLEAR: &str = "clear";

/// Builtin 2D draw function `rect`.
pub(crate) const AI_SCRIPT_DRAW_RECT: &str = "rect";

/// Builtin 2D draw function `rect_stroke`.
pub(crate) const AI_SCRIPT_DRAW_RECT_STROKE: &str = "rect_stroke";

/// Builtin 2D draw function `gradient_rect`.
pub(crate) const AI_SCRIPT_DRAW_GRADIENT_RECT: &str = "gradient_rect";

/// Builtin 2D draw function `radial_gradient`.
pub(crate) const AI_SCRIPT_DRAW_RADIAL_GRADIENT: &str = "radial_gradient";

/// Builtin 2D draw function `conic_gradient`.
pub(crate) const AI_SCRIPT_DRAW_CONIC_GRADIENT: &str = "conic_gradient";

/// Builtin 2D draw function `shadow`.
pub(crate) const AI_SCRIPT_DRAW_SHADOW: &str = "shadow";

/// Builtin 2D draw function `circle`.
pub(crate) const AI_SCRIPT_DRAW_CIRCLE: &str = "circle";

/// Builtin 2D draw function `circle_stroke`.
pub(crate) const AI_SCRIPT_DRAW_CIRCLE_STROKE: &str = "circle_stroke";

/// Builtin 2D draw function `ellipse`.
pub(crate) const AI_SCRIPT_DRAW_ELLIPSE: &str = "ellipse";

/// Builtin 2D draw function `triangle`.
pub(crate) const AI_SCRIPT_DRAW_TRIANGLE: &str = "triangle";

/// Builtin 2D draw function `polygon`.
pub(crate) const AI_SCRIPT_DRAW_POLYGON: &str = "polygon";

/// Builtin 2D draw function `polyline`.
pub(crate) const AI_SCRIPT_DRAW_POLYLINE: &str = "polyline";

/// Builtin 2D draw function `line`.
pub(crate) const AI_SCRIPT_DRAW_LINE: &str = "line";

/// Builtin 2D draw function `dashed_line`.
pub(crate) const AI_SCRIPT_DRAW_DASHED_LINE: &str = "dashed_line";

/// Builtin 2D draw function `arc`.
pub(crate) const AI_SCRIPT_DRAW_ARC: &str = "arc";

/// Builtin 2D draw function `text`.
pub(crate) const AI_SCRIPT_DRAW_TEXT: &str = "text";

/// Builtin 2D draw function `grid`.
pub(crate) const AI_SCRIPT_DRAW_GRID: &str = "grid";

/// Builtin 2D draw function `sprite_grid`.
pub(crate) const AI_SCRIPT_DRAW_SPRITE_GRID: &str = "sprite_grid";

/// Builtin 2D draw function `clip_rect`.
pub(crate) const AI_SCRIPT_DRAW_CLIP_RECT: &str = "clip_rect";

/// Builtin 2D draw function `clip_rounded`.
pub(crate) const AI_SCRIPT_DRAW_CLIP_ROUNDED: &str = "clip_rounded";

/// Builtin 2D draw function `pop_clip`.
pub(crate) const AI_SCRIPT_DRAW_POP_CLIP: &str = "pop_clip";

/// Builtin 3D scene function `scene3d_sky`.
pub(crate) const AI_SCRIPT_S3D_SKY: &str = "scene3d_sky";

/// Builtin 3D scene function `scene3d_camera`.
pub(crate) const AI_SCRIPT_S3D_CAMERA: &str = "scene3d_camera";

/// Builtin 3D scene function `scene3d_light`.
pub(crate) const AI_SCRIPT_S3D_LIGHT: &str = "scene3d_light";

/// Builtin 3D scene function `scene3d_grid`.
pub(crate) const AI_SCRIPT_S3D_GRID: &str = "scene3d_grid";

/// Builtin 3D scene function `scene3d_mesh`.
pub(crate) const AI_SCRIPT_S3D_MESH: &str = "scene3d_mesh";

/// Builtin 3D scene function `scene3d_line`.
pub(crate) const AI_SCRIPT_S3D_LINE: &str = "scene3d_line";

/// Builtin 3D scene function `scene3d_text`.
pub(crate) const AI_SCRIPT_S3D_TEXT: &str = "scene3d_text";

/// Builtin 3D scene function `scene3d_pbr_mesh`.
pub(crate) const AI_SCRIPT_S3D_PBR_MESH: &str = "scene3d_pbr_mesh";

/// Builtin 3D scene function `scene3d_point_light`.
pub(crate) const AI_SCRIPT_S3D_POINT_LIGHT: &str = "scene3d_point_light";

/// Builtin 3D scene function `scene3d_fog`.
pub(crate) const AI_SCRIPT_S3D_FOG: &str = "scene3d_fog";

/// Builtin 3D scene function `scene3d_shadow_plane`.
pub(crate) const AI_SCRIPT_S3D_SHADOW_PLANE: &str = "scene3d_shadow_plane";

/// Builtin 3D physics ray-vs-sphere intersection function `ray_sphere_hit`.
pub(crate) const AI_SCRIPT_FN_RAY_SPHERE_HIT: &str = "ray_sphere_hit";

/// Builtin 3D physics ray-vs-AABB intersection function `ray_aabb_hit`.
pub(crate) const AI_SCRIPT_FN_RAY_AABB_HIT: &str = "ray_aabb_hit";

/// Builtin 2D elastic circle collision solver `resolve_circle_collision`.
pub(crate) const AI_SCRIPT_FN_RESOLVE_CIRCLE: &str = "resolve_circle_collision";

/// Builtin 2D particle emitter `particle_burst`.
pub(crate) const AI_SCRIPT_FN_PARTICLE_BURST: &str = "particle_burst";

/// Builtin 2D particle integrator `step_particles`.
pub(crate) const AI_SCRIPT_FN_STEP_PARTICLES: &str = "step_particles";

/// Builtin 2D particle renderer `draw_particles`.
pub(crate) const AI_SCRIPT_FN_DRAW_PARTICLES: &str = "draw_particles";

/// Builtin i18n RTL locale detector `is_rtl`.
pub(crate) const AI_SCRIPT_FN_IS_RTL: &str = "is_rtl";

/// Builtin i18n CLDR plural category classifier `plural_category`.
pub(crate) const AI_SCRIPT_FN_PLURAL_CATEGORY: &str = "plural_category";

/// Builtin i18n locale number formatter `format_number`.
pub(crate) const AI_SCRIPT_FN_FORMAT_NUMBER: &str = "format_number";

/// Builtin i18n locale currency formatter `format_currency`.
pub(crate) const AI_SCRIPT_FN_FORMAT_CURRENCY: &str = "format_currency";

/// Plural category token `"zero"`.
pub(crate) const AI_SCRIPT_PLURAL_ZERO: &str = "zero";

/// Plural category token `"one"`.
pub(crate) const AI_SCRIPT_PLURAL_ONE: &str = "one";

/// Plural category token `"two"`.
pub(crate) const AI_SCRIPT_PLURAL_TWO: &str = "two";

/// Plural category token `"few"`.
pub(crate) const AI_SCRIPT_PLURAL_FEW: &str = "few";

/// Plural category token `"many"`.
pub(crate) const AI_SCRIPT_PLURAL_MANY: &str = "many";

/// Plural category token `"other"`.
pub(crate) const AI_SCRIPT_PLURAL_OTHER: &str = "other";

/// Particle object JSON field `life`.
pub(crate) const AI_SCRIPT_KEY_LIFE: &str = "life";

/// Particle object JSON field `max_life`.
pub(crate) const AI_SCRIPT_KEY_MAX_LIFE: &str = "max_life";

/// Particle object JSON field `size`.
pub(crate) const AI_SCRIPT_KEY_SIZE: &str = "size";

/// Particle object JSON field `color`.
pub(crate) const AI_SCRIPT_KEY_COLOR: &str = "color";

/// Collision response JSON field `overlap`.
pub(crate) const AI_SCRIPT_KEY_OVERLAP: &str = "overlap";

/// Default particle hex color fallback.
pub(crate) const AI_SCRIPT_DEFAULT_PARTICLE_COLOR: &str = "#38bdf8";

/// Default audio synth waveform name (`sine`).
pub(crate) const AI_SCRIPT_WAVE_SINE: &str = "sine";

/// Default alignment label (`left`).
pub(crate) const AI_SCRIPT_ALIGN_LEFT: &str = "left";

/// Alignment label (`center`).
pub(crate) const AI_SCRIPT_ALIGN_CENTER: &str = "center";

/// Alignment label (`right`).
pub(crate) const AI_SCRIPT_ALIGN_RIGHT: &str = "right";

/// Text style token (`bold`).
pub(crate) const AI_SCRIPT_WEIGHT_BOLD: &str = "bold";

/// Text style token (`mono`).
pub(crate) const AI_SCRIPT_FONT_MONO: &str = "mono";

/// Error returned when script source exceeds `AI_SCRIPT_MAX_BYTES`.
pub(crate) const AI_SCRIPT_ERR_SIZE_LIMIT: &str = "dynamic script exceeded 64 KiB byte limit";

/// Error returned when interpreter fuel exceeds `AI_SCRIPT_MAX_STEPS`.
pub(crate) const AI_SCRIPT_ERR_STEP_LIMIT: &str = "dynamic script exceeded execution fuel limit";

/// Error returned when AST or call stack depth exceeds `AI_SCRIPT_MAX_DEPTH`.
pub(crate) const AI_SCRIPT_ERR_DEPTH_LIMIT: &str = "dynamic script exceeded recursion depth limit";

/// Error returned when collection size exceeds `AI_SCRIPT_MAX_COLLECTION_LEN`.
pub(crate) const AI_SCRIPT_ERR_COLLECTION_LIMIT: &str =
    "dynamic script exceeded collection size limit";

/// Error returned on unexpected end of script input.
pub(crate) const AI_SCRIPT_ERR_EOF: &str = "unexpected end of dynamic script";

/// Error returned on unterminated string literal.
pub(crate) const AI_SCRIPT_ERR_STRING: &str = "unterminated string literal in dynamic script";

/// Error returned on invalid assignment target.
pub(crate) const AI_SCRIPT_ERR_LVALUE: &str = "invalid assignment target in dynamic script";

/// Error returned on unexpected comma or delimiter in object literal.
pub(crate) const AI_SCRIPT_ERR_OBJ_DELIM: &str = "expected `,` or `}` in dynamic script object";

/// Error returned on missing identifier after `let` or `fn`.
pub(crate) const AI_SCRIPT_ERR_IDENT: &str = "expected identifier in dynamic script";

/// Error returned on missing `in` keyword in `for` loop.
pub(crate) const AI_SCRIPT_ERR_FOR_IN: &str = "expected `in` keyword in for loop";

/// Error returned on invalid numeric literal.
pub(crate) const AI_SCRIPT_ERR_NUMBER: &str = "invalid numeric literal in dynamic script";

/// Error returned when `try` is not followed by a `catch` block.
pub(crate) const AI_SCRIPT_ERR_CATCH: &str = "expected `catch` block after `try` in dynamic script";

/// Error returned when a `match` arm omits `=>`.
pub(crate) const AI_SCRIPT_ERR_MATCH_ARROW: &str = "expected `=>` in match arm in dynamic script";

/// Error prefix returned when a `throw` escapes top-level script execution.
pub(crate) const AI_SCRIPT_ERR_UNCAUGHT_PREFIX: &str = "uncaught script error: ";

/// Error returned when invoking a non-callable value in a higher-order helper.
pub(crate) const AI_SCRIPT_ERR_NOT_CALLABLE: &str = "value is not callable in dynamic script";

/// Structured diagnostic code for syntax and parse failures.
pub(crate) const AI_SCRIPT_DIAG_SYNTAX: &str = "E_SCRIPT_SYNTAX";

/// Structured diagnostic code for execution fuel exhaustion.
pub(crate) const AI_SCRIPT_DIAG_FUEL: &str = "E_SCRIPT_FUEL";

/// Structured diagnostic code for AST or call-stack recursion limit errors.
pub(crate) const AI_SCRIPT_DIAG_DEPTH: &str = "E_SCRIPT_DEPTH";

/// Structured diagnostic code for collection or source size limit errors.
pub(crate) const AI_SCRIPT_DIAG_LIMIT: &str = "E_SCRIPT_LIMIT";

/// Structured diagnostic code for uncaught `throw` values.
pub(crate) const AI_SCRIPT_DIAG_THROW: &str = "E_SCRIPT_THROW";

/// Structured diagnostic code for general script runtime errors.
pub(crate) const AI_SCRIPT_DIAG_RUNTIME: &str = "E_SCRIPT_RUNTIME";

/// Structured diagnostic code for script heap-byte quota violations.
pub(crate) const AI_SCRIPT_DIAG_MEMORY: &str = "E_SCRIPT_MEMORY";

/// Structured diagnostic code for script frame-budget watchdog timeouts.
pub(crate) const AI_SCRIPT_DIAG_BUDGET: &str = "E_SCRIPT_BUDGET";

/// Structured diagnostic code for capability sandbox policy denials.
pub(crate) const AI_SCRIPT_DIAG_POLICY: &str = "E_SANDBOX_POLICY";

/// Error returned when a script exceeds its sandbox heap-byte quota.
pub(crate) const AI_SCRIPT_ERR_MEMORY_LIMIT: &str =
    "dynamic script exceeded sandbox heap memory quota";

/// Error returned when a script exceeds its sandbox frame time budget.
pub(crate) const AI_SCRIPT_ERR_BUDGET_LIMIT: &str =
    "dynamic script exceeded sandbox frame time budget";

/// Error returned when script execution is disabled by [`AiDynamicSandboxPolicy`].
pub(crate) const AI_SCRIPT_ERR_POLICY_SCRIPT: &str =
    "sandbox policy denied dynamic script execution";

/// Error returned when audio cues or tones are disabled by [`AiDynamicSandboxPolicy`].
pub(crate) const AI_SCRIPT_ERR_POLICY_AUDIO: &str = "sandbox policy denied dynamic audio playback";

/// Error returned when embedded WebView actions are disabled by [`AiDynamicSandboxPolicy`].
pub(crate) const AI_SCRIPT_ERR_POLICY_WEBVIEW: &str =
    "sandbox policy denied dynamic webview action";

/// Error returned when host bridge actions are disabled by [`AiDynamicSandboxPolicy`].
pub(crate) const AI_SCRIPT_ERR_POLICY_HOST: &str = "sandbox policy denied dynamic host action";

/// Error returned when event bus emissions are disabled by [`AiDynamicSandboxPolicy`].
pub(crate) const AI_SCRIPT_ERR_POLICY_BUS: &str = "sandbox policy denied dynamic event bus publish";

/// Telemetry record kind for dynamic script executions.
pub(crate) const AI_TELEMETRY_KIND_SCRIPT: &str = "script";

/// Telemetry record kind for sandbox policy denials.
pub(crate) const AI_TELEMETRY_KIND_POLICY: &str = "policy";
