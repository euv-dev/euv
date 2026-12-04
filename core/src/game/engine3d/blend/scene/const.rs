/// Error returned when an empty `.blend` byte slice is passed to `parse_blend_bytes`.
pub(crate) const ERR_BLEND_SCENE_EMPTY: &str = "blend: empty input buffer";

/// Default scene name assigned when a `.blend` archive does not expose a named `SC` block.
pub(crate) const DEFAULT_BLEND_SCENE_NAME: &str = "Scene";

/// Default Blender frames-per-second rate when `Scene.r.frs` is absent or zero.
pub(crate) const BLEND_DEFAULT_FPS: f32 = 24.0;

/// Default Blender camera focal length in millimeters.
pub(crate) const BLEND_DEFAULT_CAMERA_LENS_MM: f32 = 50.0;

/// Default Blender camera horizontal sensor width in millimeters.
pub(crate) const BLEND_DEFAULT_SENSOR_X_MM: f32 = 36.0;

/// Default Blender camera vertical sensor height in millimeters.
pub(crate) const BLEND_DEFAULT_SENSOR_Y_MM: f32 = 24.0;

/// Default Blender orthographic camera scale.
pub(crate) const BLEND_DEFAULT_ORTHO_SCALE: f32 = 6.0;

/// Default Blender camera near clip plane distance.
pub(crate) const BLEND_DEFAULT_CLIP_START: f32 = 0.1;

/// Default Blender camera far clip plane distance.
pub(crate) const BLEND_DEFAULT_CLIP_END: f32 = 1000.0;

/// Blender `Object.type` constant for Light/Lamp objects (`OB_LAMP`).
pub(crate) const BLEND_OB_TYPE_LAMP: i32 = 10;

/// Blender `Object.type` constant for Camera objects (`OB_CAMERA`).
pub(crate) const BLEND_OB_TYPE_CAMERA: i32 = 11;

/// Blender `Light.type` constant for Point lights (`LA_LOCAL`).
pub(crate) const BLEND_LIGHT_POINT: i32 = 0;

/// Blender `Light.type` constant for Directional Sun lights (`LA_SUN`).
pub(crate) const BLEND_LIGHT_SUN: i32 = 1;

/// Blender `Light.type` constant for Spot lights (`LA_SPOT`).
pub(crate) const BLEND_LIGHT_SPOT: i32 = 2;

/// Blender `Light.type` constant for Area lights (`LA_AREA`).
pub(crate) const BLEND_LIGHT_AREA: i32 = 4;

/// Blender `CustomData` type constant for legacy `MVert` (`CD_MVERT`).
pub(crate) const BLEND_CD_MVERT: i32 = 0;

/// Blender `CustomData` type constant for vertex deform weights (`CD_MDEFORMVERT`).
pub(crate) const BLEND_CD_MDEFORMVERT: i32 = 2;

/// Blender `CustomData` type constant for 32-bit integer attributes (`CD_PROP_INT32`).
pub(crate) const BLEND_CD_PROP_INT32: i32 = 10;

/// Blender `CustomData` type constant for legacy `MLoopUV` (`CD_MLOOPUV`).
pub(crate) const BLEND_CD_MLOOPUV: i32 = 16;

/// Blender `CustomData` type constant for legacy `MLoopCol` (`CD_MLOOPCOL`).
pub(crate) const BLEND_CD_MLOOPCOL: i32 = 17;

/// Blender `CustomData` type constant for legacy `MPoly` (`CD_MPOLY`).
pub(crate) const BLEND_CD_MPOLY: i32 = 25;

/// Blender `CustomData` type constant for legacy `MLoop` (`CD_MLOOP`).
pub(crate) const BLEND_CD_MLOOP: i32 = 26;

/// Blender `CustomData` type constant for float RGBA color attributes (`CD_PROP_COLOR`).
pub(crate) const BLEND_CD_PROP_COLOR: i32 = 47;

/// Blender `CustomData` type constant for 3D float vector attributes (`CD_PROP_FLOAT3`).
pub(crate) const BLEND_CD_PROP_FLOAT3: i32 = 48;

/// Blender `CustomData` type constant for 2D float vector attributes (`CD_PROP_FLOAT2`).
pub(crate) const BLEND_CD_PROP_FLOAT2: i32 = 49;

/// Blender `CustomData` type constant for byte RGBA color attributes (`CD_PROP_BYTE_COLOR`).
pub(crate) const BLEND_CD_PROP_BYTE_COLOR: i32 = 50;

/// Blender `bNode.type` constant for Principled BSDF (`SH_NODE_BSDF_PRINCIPLED`).
pub(crate) const BLEND_NODE_TYPE_PRINCIPLED: i32 = 193;

/// Blender `bNode.type` constant for Image Texture (`SH_NODE_TEX_IMAGE`).
pub(crate) const BLEND_NODE_TYPE_TEX_IMAGE: i32 = 143;

/// Blender `bNode.type` constant for Normal Map (`SH_NODE_NORMAL_MAP`).
pub(crate) const BLEND_NODE_TYPE_NORMAL_MAP: i32 = 192;

/// Blender `ShaderNodeBsdfPrincipled` `idname` string.
pub(crate) const BLEND_NODE_ID_PRINCIPLED: &str = "ShaderNodeBsdfPrincipled";

/// Blender `ShaderNodeTexImage` `idname` string.
pub(crate) const BLEND_NODE_ID_TEX_IMAGE: &str = "ShaderNodeTexImage";

/// Blender `ShaderNodeNormalMap` `idname` string.
pub(crate) const BLEND_NODE_ID_NORMAL_MAP: &str = "ShaderNodeNormalMap";

/// Blender `CustomDataLayer.name` for Blender 4.x/5.x vertex positions.
pub(crate) const BLEND_LAYER_POSITION: &str = "position";

/// Blender `CustomDataLayer.name` for Blender 4.x/5.x polygon corner vertex indices.
pub(crate) const BLEND_LAYER_CORNER_VERT: &str = ".corner_vert";

/// Blender `CustomDataLayer.name` for per-face material indices.
pub(crate) const BLEND_LAYER_MATERIAL_INDEX: &str = "material_index";

/// Principled BSDF input socket label for base color.
pub(crate) const SOCK_BASE_COLOR: &str = "Base Color";

/// Principled BSDF input socket label for metallic factor.
pub(crate) const SOCK_METALLIC: &str = "Metallic";

/// Principled BSDF input socket label for roughness factor.
pub(crate) const SOCK_ROUGHNESS: &str = "Roughness";

/// Principled BSDF input socket label for alpha opacity.
pub(crate) const SOCK_ALPHA: &str = "Alpha";

/// Principled BSDF 3.x input socket label for emission color.
pub(crate) const SOCK_EMISSION_3X: &str = "Emission";

/// Principled BSDF 4.x/5.x input socket label for emission color.
pub(crate) const SOCK_EMISSION_COLOR: &str = "Emission Color";

/// Principled BSDF input socket label for emission strength.
pub(crate) const SOCK_EMISSION_STRENGTH: &str = "Emission Strength";

/// Principled BSDF 3.x input socket label for clearcoat weight.
pub(crate) const SOCK_CLEARCOAT_3X: &str = "Clearcoat";

/// Principled BSDF 4.x/5.x input socket label for coat weight.
pub(crate) const SOCK_COAT_WEIGHT: &str = "Coat Weight";

/// Principled BSDF 3.x input socket label for clearcoat roughness.
pub(crate) const SOCK_CLEARCOAT_ROUGH_3X: &str = "Clearcoat Roughness";

/// Principled BSDF 4.x/5.x input socket label for coat roughness.
pub(crate) const SOCK_COAT_ROUGHNESS: &str = "Coat Roughness";

/// Principled BSDF 3.x input socket label for sheen weight.
pub(crate) const SOCK_SHEEN_3X: &str = "Sheen";

/// Principled BSDF 4.x/5.x input socket label for sheen weight.
pub(crate) const SOCK_SHEEN_WEIGHT: &str = "Sheen Weight";

/// Principled BSDF input socket label for sheen tint color.
pub(crate) const SOCK_SHEEN_TINT: &str = "Sheen Tint";

/// Principled BSDF input socket label for sheen roughness.
pub(crate) const SOCK_SHEEN_ROUGHNESS: &str = "Sheen Roughness";

/// Principled BSDF 3.x input socket label for specular factor.
pub(crate) const SOCK_SPECULAR_3X: &str = "Specular";

/// Principled BSDF 4.x/5.x input socket label for specular IOR level.
pub(crate) const SOCK_SPECULAR_IOR_LEVEL: &str = "Specular IOR Level";

/// Principled BSDF 3.x input socket label for optical transmission.
pub(crate) const SOCK_TRANSMISSION_3X: &str = "Transmission";

/// Principled BSDF 4.x/5.x input socket label for optical transmission weight.
pub(crate) const SOCK_TRANSMISSION_WEIGHT: &str = "Transmission Weight";

/// Principled BSDF input socket label for tangent-space normal input.
pub(crate) const SOCK_NORMAL: &str = "Normal";

/// Normal Map node input socket label for normal strength.
pub(crate) const SOCK_STRENGTH: &str = "Strength";

/// Normal Map node input socket label for color texture input.
pub(crate) const SOCK_COLOR: &str = "Color";

/// SDNA struct name `MVert`.
pub(crate) const TYPE_MVERT: &str = "MVert";

/// SDNA struct name `MPoly`.
pub(crate) const TYPE_MPOLY: &str = "MPoly";

/// SDNA struct name `MLoop`.
pub(crate) const TYPE_MLOOP: &str = "MLoop";

/// SDNA struct name `MLoopUV`.
pub(crate) const TYPE_MLOOPUV: &str = "MLoopUV";

/// SDNA struct name `MDeformVert`.
pub(crate) const TYPE_MDEFORMVERT: &str = "MDeformVert";

/// SDNA struct name `MDeformWeight`.
pub(crate) const TYPE_MDEFORMWEIGHT: &str = "MDeformWeight";

/// SDNA struct name `CustomDataLayer`.
pub(crate) const TYPE_CUSTOM_DATA_LAYER: &str = "CustomDataLayer";

/// SDNA struct name `KeyBlock`.
pub(crate) const TYPE_KEYBLOCK: &str = "KeyBlock";

/// SDNA struct name `PackedFile`.
pub(crate) const TYPE_PACKED_FILE: &str = "PackedFile";

/// SDNA struct name `ImagePackedFile`.
pub(crate) const TYPE_IMAGE_PACKED_FILE: &str = "ImagePackedFile";

/// SDNA struct name `bNodeTree`.
pub(crate) const TYPE_BNODE_TREE: &str = "bNodeTree";

/// SDNA struct name `bNode`.
pub(crate) const TYPE_BNODE: &str = "bNode";

/// SDNA struct name `bNodeSocket`.
pub(crate) const TYPE_BNODE_SOCKET: &str = "bNodeSocket";

/// SDNA struct name `bNodeLink`.
pub(crate) const TYPE_BNODE_LINK: &str = "bNodeLink";

/// SDNA struct name `bNodeSocketValueRGBA`.
pub(crate) const TYPE_SOCK_VAL_RGBA: &str = "bNodeSocketValueRGBA";

/// SDNA struct name `bNodeSocketValueFloat`.
pub(crate) const TYPE_SOCK_VAL_FLOAT: &str = "bNodeSocketValueFloat";

/// SDNA struct name `Bone`.
pub(crate) const TYPE_BONE: &str = "Bone";

/// SDNA struct name `bDeformGroup`.
pub(crate) const TYPE_DEFORM_GROUP: &str = "bDeformGroup";

/// SDNA struct name `CollectionChild`.
pub(crate) const TYPE_COLLECTION_CHILD: &str = "CollectionChild";

/// SDNA struct name `CollectionObject`.
pub(crate) const TYPE_COLLECTION_OBJECT: &str = "CollectionObject";

/// SDNA struct name `Collection`.
pub(crate) const TYPE_COLLECTION: &str = "Collection";

/// SDNA struct name `FCurve`.
pub(crate) const TYPE_FCURVE: &str = "FCurve";

/// SDNA struct name `BezTriple`.
pub(crate) const TYPE_BEZ_TRIPLE: &str = "BezTriple";

/// SDNA struct name `AnimData`.
pub(crate) const TYPE_ANIM_DATA: &str = "AnimData";

/// SDNA struct name `ActionLayer`.
pub(crate) const TYPE_ACTION_LAYER: &str = "ActionLayer";

/// SDNA struct name `ActionStrip`.
pub(crate) const TYPE_ACTION_STRIP: &str = "ActionStrip";

/// SDNA struct name `ActionChannelbag`.
pub(crate) const TYPE_ACTION_CHANNELBAG: &str = "ActionChannelbag";

/// SDNA field name `packedfile`.
pub(crate) const FLD_PACKEDFILE: &str = "packedfile";

/// SDNA field name `packedfiles`.
pub(crate) const FLD_PACKEDFILES: &str = "packedfiles";

/// SDNA field name `size`.
pub(crate) const FLD_SIZE: &str = "size";

/// SDNA field name `data`.
pub(crate) const FLD_DATA: &str = "data";

/// SDNA field name `nodetree`.
pub(crate) const FLD_NODETREE: &str = "nodetree";

/// SDNA field name `nodes`.
pub(crate) const FLD_NODES: &str = "nodes";

/// SDNA field name `links`.
pub(crate) const FLD_LINKS: &str = "links";

/// SDNA field name `idname`.
pub(crate) const FLD_IDNAME: &str = "idname";

/// SDNA field name `type`.
pub(crate) const FLD_TYPE: &str = "type";

/// SDNA field name `inputs`.
pub(crate) const FLD_INPUTS: &str = "inputs";

/// SDNA field name `default_value`.
pub(crate) const FLD_DEFAULT_VALUE: &str = "default_value";

/// SDNA field name `value`.
pub(crate) const FLD_VALUE: &str = "value";

/// SDNA field name `tosock`.
pub(crate) const FLD_TOSOCK: &str = "tosock";

/// SDNA field name `fromnode`.
pub(crate) const FLD_FROMNODE: &str = "fromnode";

/// SDNA field name `metallic`.
pub(crate) const FLD_METALLIC: &str = "metallic";

/// SDNA field name `roughness`.
pub(crate) const FLD_ROUGHNESS: &str = "roughness";

/// SDNA field name `totvert`.
pub(crate) const FLD_TOTVERT: &str = "totvert";

/// SDNA field name `verts_num`.
pub(crate) const FLD_VERTS_NUM: &str = "verts_num";

/// SDNA field name `totpoly`.
pub(crate) const FLD_TOTPOLY: &str = "totpoly";

/// SDNA field name `faces_num`.
pub(crate) const FLD_FACES_NUM: &str = "faces_num";

/// SDNA field name `totloop`.
pub(crate) const FLD_TOTLOOP: &str = "totloop";

/// SDNA field name `corners_num`.
pub(crate) const FLD_CORNERS_NUM: &str = "corners_num";

/// SDNA field name `mvert`.
pub(crate) const FLD_MVERT: &str = "mvert";

/// SDNA field name `mpoly`.
pub(crate) const FLD_MPOLY: &str = "mpoly";

/// SDNA field name `mloop`.
pub(crate) const FLD_MLOOP: &str = "mloop";

/// SDNA field name `mloopuv`.
pub(crate) const FLD_MLOOPUV: &str = "mloopuv";

/// SDNA field name `mloopcol`.
pub(crate) const FLD_MLOOPCOL: &str = "mloopcol";

/// SDNA field name `dvert`.
pub(crate) const FLD_DVERT: &str = "dvert";

/// SDNA field name `vdata`.
pub(crate) const FLD_VDATA: &str = "vdata";

/// SDNA field name `ldata`.
pub(crate) const FLD_LDATA: &str = "ldata";

/// SDNA field name `pdata`.
pub(crate) const FLD_PDATA: &str = "pdata";

/// SDNA field name `layers`.
pub(crate) const FLD_LAYERS: &str = "layers";

/// SDNA field name `totlayer`.
pub(crate) const FLD_TOTLAYER: &str = "totlayer";

/// SDNA field name `face_offset_indices`.
pub(crate) const FLD_FACE_OFFSETS: &str = "face_offset_indices";

/// SDNA field name `loopstart`.
pub(crate) const FLD_LOOPSTART: &str = "loopstart";

/// SDNA field name `mat_nr`.
pub(crate) const FLD_MAT_NR: &str = "mat_nr";

/// SDNA field name `totcol`.
pub(crate) const FLD_TOTCOL: &str = "totcol";

/// SDNA field name `totweight`.
pub(crate) const FLD_TOTWEIGHT: &str = "totweight";

/// SDNA field name `def_nr`.
pub(crate) const FLD_DEF_NR: &str = "def_nr";

/// SDNA field name `weight`.
pub(crate) const FLD_WEIGHT: &str = "weight";

/// SDNA field name `block`.
pub(crate) const FLD_BLOCK: &str = "block";

/// SDNA field name `totelem`.
pub(crate) const FLD_TOTELEM: &str = "totelem";

/// SDNA field name `curval`.
pub(crate) const FLD_CURVAL: &str = "curval";

/// SDNA field name `bonebase`.
pub(crate) const FLD_BONEBASE: &str = "bonebase";

/// SDNA field name `childbase`.
pub(crate) const FLD_CHILDBASE: &str = "childbase";

/// SDNA field name `arm_mat`.
pub(crate) const FLD_ARM_MAT: &str = "arm_mat";

/// SDNA field name `arm_head`.
pub(crate) const FLD_ARM_HEAD: &str = "arm_head";

/// SDNA field name `obmat`.
pub(crate) const FLD_OBMAT: &str = "obmat";

/// SDNA field name `parent`.
pub(crate) const FLD_PARENT: &str = "parent";

/// SDNA field name `quat`.
pub(crate) const FLD_QUAT: &str = "quat";

/// SDNA field name `scale`.
pub(crate) const FLD_SCALE: &str = "scale";

/// SDNA field name `defbase`.
pub(crate) const FLD_DEFBASE: &str = "defbase";

/// SDNA field name `vertex_group_names`.
pub(crate) const FLD_VGROUP_NAMES: &str = "vertex_group_names";

/// SDNA field name `restrictflag`.
pub(crate) const FLD_RESTRICTFLAG: &str = "restrictflag";

/// SDNA field name `visibility_flag`.
pub(crate) const FLD_VISIBILITY_FLAG: &str = "visibility_flag";

/// SDNA field name `master_collection`.
pub(crate) const FLD_MASTER_COLLECTION: &str = "master_collection";

/// SDNA field name `children`.
pub(crate) const FLD_CHILDREN: &str = "children";

/// SDNA field name `gobject`.
pub(crate) const FLD_GOBJECT: &str = "gobject";

/// SDNA field name `collection`.
pub(crate) const FLD_COLLECTION: &str = "collection";

/// SDNA field name `lens`.
pub(crate) const FLD_LENS: &str = "lens";

/// SDNA field name `sensor_x`.
pub(crate) const FLD_SENSOR_X: &str = "sensor_x";

/// SDNA field name `sensor_y`.
pub(crate) const FLD_SENSOR_Y: &str = "sensor_y";

/// SDNA field name `ortho_scale`.
pub(crate) const FLD_ORTHO_SCALE: &str = "ortho_scale";

/// SDNA field name `clip_start`.
pub(crate) const FLD_CLIP_START: &str = "clip_start";

/// SDNA field name `clipsta`.
pub(crate) const FLD_CLIPSTA: &str = "clipsta";

/// SDNA field name `clip_end`.
pub(crate) const FLD_CLIP_END: &str = "clip_end";

/// SDNA field name `clipend`.
pub(crate) const FLD_CLIPEND: &str = "clipend";

/// SDNA field name `energy`.
pub(crate) const FLD_ENERGY: &str = "energy";

/// SDNA field name `spotsize`.
pub(crate) const FLD_SPOTSIZE: &str = "spotsize";

/// SDNA field name `spotblend`.
pub(crate) const FLD_SPOTBLEND: &str = "spotblend";

/// SDNA field name `area_size`.
pub(crate) const FLD_AREA_SIZE: &str = "area_size";

/// SDNA field name `area_sizey`.
pub(crate) const FLD_AREA_SIZEY: &str = "area_sizey";

/// SDNA field name `dist`.
pub(crate) const FLD_DIST: &str = "dist";

/// SDNA field name `cutoff_distance`.
pub(crate) const FLD_CUTOFF_DISTANCE: &str = "cutoff_distance";

/// SDNA field name `curves`.
pub(crate) const FLD_CURVES: &str = "curves";

/// SDNA field name `rna_path`.
pub(crate) const FLD_RNA_PATH: &str = "rna_path";

/// SDNA field name `array_index`.
pub(crate) const FLD_ARRAY_INDEX: &str = "array_index";

/// SDNA field name `bezt`.
pub(crate) const FLD_BEZT: &str = "bezt";

/// SDNA field name `action`.
pub(crate) const FLD_ACTION: &str = "action";

/// SDNA field name `layer_array_num`.
pub(crate) const FLD_LAYER_ARRAY_NUM: &str = "layer_array_num";

/// SDNA field name `strip_array_num`.
pub(crate) const FLD_STRIP_ARRAY_NUM: &str = "strip_array_num";

/// SDNA field name `strips`.
pub(crate) const FLD_STRIPS: &str = "strips";

/// SDNA field name `channelbag_array_num`.
pub(crate) const FLD_CHANNELBAG_ARRAY_NUM: &str = "channelbag_array_num";

/// SDNA field name `channelbags`.
pub(crate) const FLD_CHANNELBAGS: &str = "channelbags";

/// SDNA field name `fcurve_array_num`.
pub(crate) const FLD_FCURVE_ARRAY_NUM: &str = "fcurve_array_num";

/// SDNA field name `fcurves`.
pub(crate) const FLD_FCURVES: &str = "fcurves";

/// SDNA field name `frs_sec`.
pub(crate) const FLD_FRS_SEC: &str = "frs_sec";

/// RNA path for object translation keyframes.
pub(crate) const RNA_LOCATION: &str = "location";

/// RNA path for object Euler rotation keyframes.
pub(crate) const RNA_ROTATION_EULER: &str = "rotation_euler";

/// RNA path for object quaternion rotation keyframes.
pub(crate) const RNA_ROTATION_QUAT: &str = "rotation_quaternion";

/// RNA path for object scale keyframes.
pub(crate) const RNA_SCALE: &str = "scale";

/// RNA path prefix for pose bone keyframes.
pub(crate) const RNA_POSE_BONES_PREFIX: &str = "pose.bones[\"";

/// RNA path prefix for shape key keyframes.
pub(crate) const RNA_KEY_BLOCKS_PREFIX: &str = "key_blocks[\"";

/// RNA path suffix closing a quoted identifier before the property name.
pub(crate) const RNA_BRACKET_DOT: &str = "\"].";

/// Error returned when packed TGA image bytes are truncated or unsupported.
pub(crate) const ERR_BLEND_TGA_INVALID: &str = "blend: unsupported or truncated TGA packed image";
