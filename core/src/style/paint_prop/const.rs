/// Fixed entry count for the stack-resident pre-interpolated gradient color lookup table.
pub const GRADIENT_LUT_LEN: usize = 256;

/// Hard upper bound on emitted dash segments per `StrokeDash::emit_segments` call to guarantee bounded frame time.
pub const MAX_STROKE_DASH_SEGMENTS: usize = 1_024;

/// Centered 4x4 Bayer ordered micro-dither matrix offsets in `[-0.46875, +0.46875]` eliminating 8-bit gradient banding.
pub(crate) const BAYER_4X4_OFFSET: [f32; 16] = [
    -0.468_75, 0.031_25, -0.343_75, 0.156_25, 0.281_25, -0.218_75, 0.406_25, -0.093_75, -0.281_25,
    0.218_75, -0.406_25, 0.093_75, 0.468_75, -0.031_25, 0.343_75, -0.156_25,
];
