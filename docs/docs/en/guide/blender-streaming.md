---
title: Blender 3D Pipeline, Hardware PBR & Asset Streaming
order: 6
section: guide
tagline: Pure-Rust .blend/.glb/.euv3d v2 import, hardware GPU EuvViewport3D PBR rendering, zero-copy .euvpak mmap VFS, and frame-budgeted progressive mipmap streaming.
---

## Pure-Rust Blender & 3D Asset Import

`euv` parses Blender `.blend` scenes (3.x, 4.x, and 5.x, including uncompressed, gzip, and Zstd-compressed archives), binary glTF 2.0 `.glb` assets, and quantized `.euv3d` v2 packages directly in Rust with zero external Blender installation required at runtime.

```rust
use euv::*;

let mut world: World3D = World3D::default();
let _blend_objs: Vec<usize> = world.load_blend_bytes(blend_bytes)?;
let _glb_objs: Vec<usize> = world.load_glb_bytes(glb_bytes)?;
let _euv3d_objs: Vec<usize> = world.load_euv3d_bytes(euv3d_v2_bytes)?;
```

- **Pure-Rust `.blend` Import (`parse_blend_bytes`)**: Decodes `BHead` / `LargeBHead8` blocks and `DNA1` schemas directly on Desktop, Mobile, and WebAssembly to extract meshes, UVs, normals, vertex weights, Shape Keys, Principled BSDF materials, collections, cameras, lights, armatures, and animations.
- **glTF 2.0 / GLB v2 (`parse_glb_bytes`)**: Supports Principled metallic-roughness, clearcoat, sheen, transmission, emissive strength, punctual lights, multi-camera definitions, skeletal skins, morph targets, and NLA animation clips.
- **Quantized `.euv3d` v2 (`Euv3dPackage`)**: Compresses geometry into 24-byte `QuantizedVertex3D` vertices and 16-byte `QuantizedSkinVertex3D` skinning sidecars with precomputed meshlets, QEM `LOD0..LOD3` chains, local BVH4 trees, and mip-tail-first streamable textures.

## CLI Cooking & Packing (`euv blender`)

Prepare production assets offline with `euv-cli` to eliminate runtime parse overhead and loose-file syscall storms:

```sh
# Inspect blocks, collections, cameras, and schemas inside a .blend file
euv blender inspect assets/character.blend

# Cook .blend or .glb into a quantized .euv3d v2 package with LOD0..LOD3 & meshlets
euv blender cook assets/character.blend --output dist/character.euv3d

# Pack cooked scenes and texture files (with contiguous mip-tails) into a 64B-aligned .euvpak VFS bundle
euv blender pack dist/character.euv3d assets/albedo.ktx2 --output dist/world.euvpak

# Stream live scene deltas from a local studio session over SSE
euv blender live-sync --port 9877
```

## Hardware GPU `EuvViewport3D` Component

`EuvViewport3D` submits `DirectGpuScenePass::PbrScene` natively across Metal (macOS/iOS/iPadOS), WebGL2 (Web WASM), EGL/GLES3 (Android/Linux), and Direct3D 11 (Windows), and automatically falls back to CPU `Renderer3D::render_world` only on headless or software rasterization backends.

```rust
use euv::*;
use euv_ui::*;

let viewport: NodeId = view! {
    EuvViewport3D {
        title: "Studio Viewport".to_string()
        studio()
        camera: camera_sig
        fullscreen: fullscreen_sig
        debug_view: debug_view_sig
        active_camera: active_cam_sig
        animation_state: anim_sig
        picked_hit: picked_hit_sig
        scene_summary: Some(summary_sig)
        world: Some(world_rc)
        upload_belt: Some(upload_belt_rc)
        on_pick: on_pick_cb
        tokens: tokens
    }
};
```

Key interactive capabilities built into `EuvViewport3D`:

- **Raycast Click-to-Pick**: Clicking or tapping the canvas calls `World3D::pick_object_ray(u, v, aspect)`, draws a crisp selection frame over the hit object, and fires `on_pick` with `Option<ScenePickHit3D>`.
- **Camera Navigation & Multi-Camera Switcher**: Supports pointer orbit/pan, wheel zoom, two-finger touch pinch zoom, `WASD`/`Arrows`/`Q`/`E`/`R` keyboard movement, `F` fullscreen toggle, and switching between Studio Orbit and imported Blender cameras (`World3D::set_active_scene_camera`).
- **Animation, Skinning & Morph Controls**: Switch NLA clips, Play/Pause, scrub timeline timestamps, toggle `SkinningMode::LinearBlend` (LBS) vs `SkinningMode::DualQuaternion` (DQS), and drive Shape Key blend weights live.
- **Collections, Live Principled Materials & Debug Views**: Toggle Blender Collection visibility (`World3D::set_collection_visible`), adjust Base Color, Metallic, Roughness, Clearcoat, and Emissive live, and inspect GPU shading via `EuvViewport3DDebugView` (`LitPbr`, `Meshlets`, `LodHeatmap`, `MipResidency`).

## Zero-Copy `.euvpak` Virtual Filesystem

Packing hundreds or thousands of textures and meshes into a single `.euvpak` container eliminates per-file `open`/`stat`/`read` syscall overhead while keeping all low-resolution `16x16`/`32x32` mip-tails contiguous at the start of the archive for instant Frame-1 visibility:

```rust
use euv::*;
use std::sync::Arc;

let mut writer: EuvPakWriter = EuvPakWriter::default();
let _tail_hash: u64 = writer.add_mip_tail("textures/albedo_0001.miptail", &mip_tail_bytes);
let tex_hash: u64 = writer.add_entry(
    "textures/albedo_0001.ktx2",
    &full_tex_bytes,
    EuvPakEntryKind::TextureMip,
    true,
);
let bytes: Vec<u8> = writer.finish_bytes()?;

// Native targets mount with a single OS mmap; WebAssembly mounts zero-copy via Arc<Vec<u8>>
let archive: Arc<EuvPakArchive> = Arc::new(EuvPakArchive::from_bytes(Arc::new(bytes))?);
let slice_opt: Option<EuvPakSlice<'_>> = archive.lookup_hash(tex_hash);
```

## Progressive Mipmap Streaming & Frame-Budgeted GPU Uploads

Pair `AssetStreamCoordinator` with `GpuUploadBelt` to stream 1,000+ PBR textures and 200+ rigged meshes without main-thread hitches or VRAM overshoot:

```rust
use euv::*;

let budget: AssetStreamBudget = AssetStreamBudget::new(
    256 * 1024 * 1024, // 256 MiB RAM ceiling
    128 * 1024 * 1024, // 128 MiB VRAM ceiling
    1_500,             // <= 1.5 ms cooperative decode slice per frame
    GPU_UPLOAD_BELT_MAX_BYTES_PER_FRAME,   // <= 4 MiB GPU uploads per frame
    GPU_UPLOAD_BELT_MAX_TIME_US_PER_FRAME, // <= 1.5 ms GPU staging per frame
);
let mut coordinator: AssetStreamCoordinator = AssetStreamCoordinator::new(budget, Some(archive));
let mut belt: GpuUploadBelt = GpuUploadBelt::default();

let _handle: StreamRequestHandle =
    coordinator.request_asset(tex_hash, StreamPriority::VisibleHigh);
let _prefetched: usize = coordinator.update_camera_prefetch(cam_pos, cam_vel, 26.0);
let _completed: usize = coordinator.pump_frame(budget.get_max_decode_us_per_frame());

let mut uploads: Vec<GpuTextureMipUpload> = Vec::new();
let _staged_bytes: usize = coordinator.drain_gpu_uploads(
    belt.remaining_bytes(),
    belt.remaining_time_us(),
    &mut uploads,
);
let telemetry: StreamingTelemetrySnapshot = coordinator.telemetry_snapshot();
```

- **4-Lane Priority Scheduling & Coalescing**: Orders work across `Critical`, `VisibleHigh`, `PrefetchMedium`, and `BackgroundLow`, deduplicating concurrent same-key requests and cancelling rear-frustum jobs cleanly via `CancelToken`.
- **Mip-Tail First, Zero Pop-In**: Every visible texture binds its contiguous mip-tail immediately, promotes to `MidMip` / `FullRes` as screen-space coverage increases, and safely demotes cold textures back to `MipTail` when VRAM reaches its configured cap.
- **Hard Per-Frame Upload Ceilings**: `GpuUploadBelt` strictly bounds incremental texture mip, geometry, skinning, and material uploads to `<= 4 MiB/frame` and `<= 1.5 ms/frame` to preserve locked 60/120/180Hz frame pacing.
