/// Active browser rendering context acquired for an `HTMLCanvasElement`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum WebCanvasContextKind {
    /// Hardware WebGPU `GPUCanvasContext` (`navigator.gpu` + `getContext("webgpu")`).
    WebGpu,
    /// Hardware-composited WebGL2 `WebGL2RenderingContext` (`getContext("webgl2", ...)`).
    WebGl2,
    /// Last-resort software `CanvasRenderingContext2d` (`getContext("2d")`) when GPU contexts fail.
    #[default]
    Canvas2d,
}
