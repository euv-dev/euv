/// Outer container compression detected on a `.blend` binary file.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum BlendCompression {
    /// Raw uncompressed `.blend` starting directly with `BLENDER`.
    #[default]
    None,
    /// RFC 1952 Gzip-compressed `.blend` (`0x1F 0x8B`), decoded natively via pure-Rust `inflate_gzip`.
    Gzip,
    /// Zstandard-compressed `.blend` (`0x28 0xB5 0x2F 0xFD`, Blender 3.0+ default compressed save).
    Zstd,
}

/// High-level Blender ID data-block classification extracted from 4-byte `BHead::code`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum BlendBlockKind {
    /// Scene (`SC`).
    Scene,
    /// Collection / Group (`GR`).
    Collection,
    /// Scene Object (`OB`).
    Object,
    /// Mesh Geometry (`ME`).
    Mesh,
    /// Principled/Node Material (`MA`).
    Material,
    /// Camera (`CA`).
    Camera,
    /// Light / Lamp (`LA`).
    Light,
    /// Skeletal Armature (`AR`).
    Armature,
    /// Animation Action (`AC`).
    Action,
    /// Shape Key datablock (`KE`).
    ShapeKey,
    /// World Environment & Mist datablock (`WO`).
    World,
    /// Freestyle Ink LineStyle datablock (`LS`).
    FreestyleLineStyle,
    /// Bezier / NURBS Curve datablock (`CU`).
    Curve,
    /// Particle / Hair Settings datablock (`PA`).
    ParticleSettings,
    /// Image Texture (`IM`).
    Image,
    /// Shader/Geometry Node Tree (`NT`).
    NodeTree,
    /// SDNA Schema Block (`DNA1`).
    DnaSchema,
    /// Stream Terminator (`ENDB`).
    EndOfFile,
    /// Generic or auxiliary data block (`DATA`, `GLOB`, `REND`, `TEST`, etc.).
    Other,
}
