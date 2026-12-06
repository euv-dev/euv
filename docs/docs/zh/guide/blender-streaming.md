---
title: Blender 3D 资产管线、硬件 PBR 渲染与海量资产流式加载
order: 5
section: guide
tagline: 纯 Rust 解析 .blend/.glb/.euv3d v2、EuvViewport3D 硬件 GPU PBR 渲染、零拷贝 .euvpak mmap 虚拟文件系统与帧预算渐进式 Mipmap 流式加载。
---

## 纯 Rust Blender 与 3D 资产直接导入

`euv` 在运行时完全不依赖外部 Blender 可执行程序，纯 Rust 直接解析 Blender 3.x / 4.x / 5.x 的 `.blend` 场景文件（支持未压缩、gzip 与 Zstd 压缩）、glTF 2.0 二进制 `.glb` 以及量化烘焙的 `.euv3d` v2 资产包，可在桌面端、移动端与 WebAssembly 离线一致运行。

```rust
use euv::*;

let mut world: World3D = World3D::default();
let _blend_objs: Vec<usize> = world.load_blend_bytes(blend_bytes)?;
let _glb_objs: Vec<usize> = world.load_glb_bytes(glb_bytes)?;
let _euv3d_objs: Vec<usize> = world.load_euv3d_bytes(euv3d_v2_bytes)?;
```

- **纯 Rust `.blend` 解析（`parse_blend_bytes`）**：直接解码 `BHead` / `LargeBHead8` 数据块与 `DNA1` 结构定义，提取网格、UV、法线、骨骼权重、形态键（Shape Keys）、Principled BSDF 材质、集合（Collections）、相机、灯光、骨架与动画。
- **glTF 2.0 / GLB v2（`parse_glb_bytes`）**：完整支持金属度/粗糙度、清漆（Clearcoat）、光泽（Sheen）、透射、自发光强度、多相机、骨骼蒙皮、形态目标与 NLA 动画片段。
- **量化 `.euv3d` v2（`Euv3dPackage`）**：将顶点压缩至 24 字节 `QuantizedVertex3D` 与 16 字节 `QuantizedSkinVertex3D` 蒙皮副缓冲，预构建 Meshlet、QEM `LOD0..LOD3` 链、局部 BVH4 以及 Mip-Tail 优先的可流式纹理段。

## CLI 烘焙与打包工作流（`euv blender`）

通过 `euv-cli` 在离线阶段完成资产烘焙与打包，消除运行期解析开销与散文件 I/O 风暴：

```sh
# 检查 .blend 文件内部的数据块、集合、相机与 DNA 结构
euv blender inspect assets/character.blend

# 将 .blend 或 .glb 烘焙为含 LOD0..LOD3 与 Meshlet 的量化 .euv3d v2 资产包
euv blender cook assets/character.blend --output dist/character.euv3d

# 将含连续 Mip-Tail 的纹理与网格打包为 64 字节对齐的 .euvpak 虚拟文件系统归档
euv blender pack dist/assets/ --output dist/world.euvpak

# 启动本地 SSE 实时同步服务用于增量热更新
euv blender live-sync --port 9877
```

## 硬件 GPU 加速的 `EuvViewport3D` 组件

`EuvViewport3D` 在 Metal（macOS / iOS / iPadOS）、WebGL2（Web WASM）、EGL/GLES3（Android / Linux）与 Direct3D 11（Windows）后端直接提交 `DirectGpuScenePass::PbrScene` 硬件渲染通道；仅在无头（Headless）或纯软件光栅后端自动回退到 CPU `Renderer3D::render_world`。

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

内置核心交互能力：

- **射线点击拾取（Raycast Picking）**：点击或轻触画布调用 `World3D::pick_object_ray(u, v, aspect)`，高亮选中目标并通过 `on_pick` 回调返回 `Option<ScenePickHit3D>`。
- **相机导航与多相机切换**：支持指针轨道旋转/平移、滚轮缩放、双指捏合缩放、`WASD`/方向键/`Q`/`E`/`R` 键盘控制、`F` 键全屏切换，以及在自由轨道相机与导入的 Blender 相机之间一键切换（`World3D::set_active_scene_camera`）。
- **动画、蒙皮与形态键控制**：支持 NLA 片段切换、播放/暂停、时间轴步进、线性混合蒙皮（`LinearBlend` / LBS）与双四元数蒙皮（`DualQuaternion` / DQS）切换，以及 Shape Key 权重实时滑块调节。
- **集合可见性、Principled BSDF 材质与调试视图**：支持按集合开关可见性（`World3D::set_collection_visible`）、实时调节基础色/金属度/粗糙度/清漆/自发光强度，以及在 `LitPbr`、`Meshlets`、`LodHeatmap`、`MipResidency` 四种硬件调试视图间实时切换。

## 零拷贝 `.euvpak` 虚拟文件系统

将上千张纹理与数百个网格打包为单一 `.euvpak` 归档，可将海量散文件的 `open`/`stat`/`read` 系统调用降为一次映射，并将全部 `16x16`/`32x32` Mip-Tail 连续放置在头部超块中，实现首帧零黑屏立即可见：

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

// 原生平台通过单次 OS mmap 零拷贝挂载；WebAssembly 通过 Arc<Vec<u8>> 零拷贝挂载
let archive: Arc<EuvPakArchive> = Arc::new(EuvPakArchive::from_bytes(Arc::new(bytes))?);
let slice_opt: Option<EuvPakSlice<'_>> = archive.lookup_hash(tex_hash);
```

## 渐进式 Mipmap 流式加载与帧预算 GPU 上传带

结合 `AssetStreamCoordinator` 与 `GpuUploadBelt`，可在流式突发加载 1,024 张 PBR 纹理与 256 个骨骼 LOD 网格时保持主线程零卡顿且严格不超显存预算：

```rust
use euv::*;

let budget: AssetStreamBudget = AssetStreamBudget::new(
    256 * 1024 * 1024, // 256 MiB 内存上限
    128 * 1024 * 1024, // 128 MiB 显存上限
    1_500,             // 每帧协作解码时间片上限 <= 1.5 ms
    GPU_UPLOAD_BELT_MAX_BYTES_PER_FRAME,   // 每帧 GPU 上传字节上限 <= 4 MiB
    GPU_UPLOAD_BELT_MAX_TIME_US_PER_FRAME, // 每帧 GPU 暂存耗时上限 <= 1.5 ms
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

- **四级优先级队列与请求合并/取消**：按 `Critical`、`VisibleHigh`、`PrefetchMedium`、`BackgroundLow` 调度，对同键并发请求自动合并去重，并在视锥外通过 `CancelToken` 即时取消过时任务。
- **Mip-Tail 优先与无闪烁显存回收**：可见纹理首帧即绑定低分辨率 Mip-Tail，随屏幕像素覆盖率提升逐步晋升至 `MidMip` / `FullRes`；显存逼近上限时将冷纹理安全降级回 `MipTail`，避免整张纹理卸载导致的黑块闪烁。
- **严格单帧上传硬上限**：`GpuUploadBelt` 将增量纹理 Mip、网格几何、骨骼与材质上传严格限制在 `<= 4 MiB/帧` 且 `<= 1.5 ms/帧`，保障 60 / 120 / 180Hz 丝滑帧率。
