use super::*;

fn host_workspace(label: &str) -> PathBuf {
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root: PathBuf = env::temp_dir().join(format!("euv-mobile-lifecycle-{label}-{stamp}"));
    fs::create_dir_all(&root).unwrap();
    root
}

fn run_host_command(command: &mut Command) -> String {
    let output: Output = command.output().unwrap();
    assert!(
        output.status.success(),
        "host command failed: {output:?}\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn write_host_workspace_manifest(root: &Path) {
    fs::create_dir_all(root.join("showcase")).unwrap();
    fs::write(
        root.join("Cargo.toml"),
        "[workspace.package]\nversion = \"1.2.3\"\nedition = \"2024\"\n",
    )
    .unwrap();
}

fn generate_android_java_host(root: &Path) -> PathBuf {
    write_host_workspace_manifest(root);
    let icon_cb = |path: &Path, _size_px: u32| -> io::Result<()> { fs::write(path, b"PNG") };
    let mut cfg: AndroidBuildConfig = AndroidBuildConfig::default();
    let _: &mut AndroidBuildConfig = cfg
        .set_workspace_root(root.to_path_buf())
        .set_shell_only(true);
    let report: AndroidBuildReport = build_android_apk(&cfg, Some(&icon_cb)).unwrap();
    report.get_build_dir().join("java/dev/euv/showcase")
}

#[cfg(target_os = "macos")]
fn generate_ios_main_m(root: &Path) -> PathBuf {
    write_host_workspace_manifest(root);
    let icon_cb = |path: &Path, _size_px: u32| -> io::Result<()> { fs::write(path, b"PNG") };
    let mut cfg: AppleBuildConfig = AppleBuildConfig::default();
    let _: &mut AppleBuildConfig = cfg
        .set_workspace_root(root.to_path_buf())
        .set_target_kind(AppleTargetKind::IosSim)
        .set_shell_only(true)
        .set_no_launch(true);
    let report: AppleBuildReport = build_apple_bundle(&cfg, Some(&icon_cb)).unwrap();
    report.get_build_dir().join("main.m")
}

fn java_method(source: &str, signature: &str) -> String {
    let start: usize = source.find(signature).unwrap();
    let open: usize = source[start..].find('{').unwrap() + start;
    let mut depth: usize = 0;
    let mut quote: Option<char> = None;
    let mut escaped: bool = false;
    for (offset, ch) in source[open..].char_indices() {
        if let Some(active) = quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == active {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return source[start..open + offset + 1].to_string();
                }
            }
            _ => {}
        }
    }
    panic!("unterminated Java method: {signature}");
}

#[cfg(target_os = "macos")]
fn objc_method(source: &str, signature: &str) -> String {
    let start: usize = source.find(signature).unwrap();
    let open: usize = source[start..].find('{').unwrap() + start;
    let mut depth: usize = 0;
    let mut quote: Option<char> = None;
    let mut escaped: bool = false;
    for (offset, ch) in source[open..].char_indices() {
        if let Some(active) = quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == active {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' => quote = Some(ch),
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return source[start..open + offset + 1].to_string();
                }
            }
            _ => {}
        }
    }
    panic!("unterminated Objective-C method: {signature}");
}

#[test]
fn android_native_library_load_failure_is_reported_without_killing_host_thread() {
    let root: PathBuf = host_workspace("native-load");
    let java_dir: PathBuf = generate_android_java_host(&root);
    let source: String = fs::read_to_string(java_dir.join("EuvNativeBridge.java")).unwrap();
    let source: &str = &source;
    let fields_start: usize = source
        .find("private static volatile boolean nativeLibLoaded")
        .unwrap();
    let fields_end: usize = source[fields_start..]
        .find("private static WeakReference<Activity>")
        .unwrap()
        + fields_start;
    let load_lock: &str = source
        .lines()
        .find(|line: &&str| {
            line.trim() == "private static final Object NATIVE_LOAD_LOCK = new Object();"
        })
        .unwrap();
    let method: String = java_method(source, "public static void ensureNativeLibraryLoaded()");
    let instrumented: String = method.replace(
        "System.loadLibrary(\"euv_android_host\");",
        "NativeLoadProbe.load();",
    );
    let bridge: String = format!(
        "import android.util.Log;\npublic final class EuvNativeBridge {{\n{}\n{}\n{}\n}}\n",
        load_lock,
        &source[fields_start..fields_end],
        instrumented.replace(
            "public static void ensureNativeLibraryLoaded()",
            "static void ensureNativeLibraryLoaded()"
        )
    );
    fs::write(root.join("EuvNativeBridge.java"), bridge).unwrap();
    fs::create_dir_all(root.join("android/util")).unwrap();
    fs::write(
        root.join("android/util/Log.java"),
        "package android.util;\npublic final class Log {\n    public static volatile int errors = 0;\n    public static int e(String tag, String message, Throwable error) {\n        errors += 1;\n        return 0;\n    }\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("NativeLoadProbe.java"),
        "public final class NativeLoadProbe {\n    static int attempts = 0;\n    static void load() {\n        attempts += 1;\n        throw new UnsatisfiedLinkError(\"injected missing host library\");\n    }\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("NativeLoadHost.java"),
        "import android.util.Log;\nimport java.util.concurrent.CountDownLatch;\nimport java.util.concurrent.TimeUnit;\nimport java.util.concurrent.atomic.AtomicReference;\npublic final class NativeLoadHost {\n    public static void main(String[] args) throws Exception {\n        AtomicReference<Throwable> uncaught = new AtomicReference<>();\n        CountDownLatch finished = new CountDownLatch(1);\n        Thread worker = new Thread(() -> {\n            try {\n                EuvNativeBridge.ensureNativeLibraryLoaded();\n            } finally {\n                finished.countDown();\n            }\n        }, \"euv-render\");\n        worker.setUncaughtExceptionHandler((thread, error) -> uncaught.set(error));\n        worker.start();\n        if (!finished.await(2, TimeUnit.SECONDS)) throw new AssertionError(\"load hung\");\n        worker.join(1000);\n        if (worker.isAlive()) throw new AssertionError(\"worker did not finish\");\n        if (uncaught.get() != null) throw new AssertionError(\"uncaught native load failure\", uncaught.get());\n        if (Log.errors != 1) throw new AssertionError(\"expected one error report, got \" + Log.errors);\n        if (NativeLoadProbe.attempts != 1) throw new AssertionError(\"expected one load attempt\");\n        System.out.print(\"uncaught=none errors=1 attempts=1\");\n    }\n}\n",
    )
    .unwrap();
    let classes: PathBuf = root.join("classes");
    fs::create_dir_all(&classes).unwrap();
    run_host_command(
        Command::new("javac")
            .arg("-d")
            .arg(&classes)
            .arg(root.join("EuvNativeBridge.java"))
            .arg(root.join("android/util/Log.java"))
            .arg(root.join("NativeLoadProbe.java"))
            .arg(root.join("NativeLoadHost.java")),
    );
    let stdout: String = run_host_command(
        Command::new("java")
            .arg("-cp")
            .arg(&classes)
            .arg("NativeLoadHost"),
    );
    assert_eq!(stdout, "uncaught=none errors=1 attempts=1");
    let _: io::Result<()> = fs::remove_dir_all(&root);
}

#[test]
fn android_resume_defers_choreographer_loop_until_surface_is_ready() {
    let root: PathBuf = host_workspace("resume-surface");
    let java_dir: PathBuf = generate_android_java_host(&root);
    let source: String = fs::read_to_string(java_dir.join("EuvActivity.java")).unwrap();
    let source: &str = &source;
    let resumed: String = java_method(source, "void onActivityResumed()");
    let start: String = java_method(source, "private void startLoopOnRenderThread()");
    let schedule: String = java_method(
        source,
        "private void scheduleNextFrameOnRenderThread(boolean forcePresent)",
    );
    let host: String = format!(
        r#"
final class Surface {{ boolean isValid() {{ return true; }} }}
interface SurfaceHolder {{ Surface getSurface(); }}
final class Handler {{
    boolean post(Runnable action) {{ action.run(); return true; }}
    void removeCallbacks(Runnable action) {{}}
}}
final class Choreographer {{
    interface FrameCallback {{ void doFrame(long frameTimeNanos); }}
    static final Choreographer INSTANCE = new Choreographer();
    int posts = 0;
    static Choreographer getInstance() {{ return INSTANCE; }}
    void postFrameCallback(FrameCallback callback) {{ posts += 1; }}
    void removeFrameCallback(FrameCallback callback) {{}}
}}
final class EuvNativeBridge {{
    static int nativeIsRunning(long handle) {{ return 1; }}
    static void nativeSetSurface(long handle, Surface surface, int width, int height, float scale) {{}}
    static void nativeSystemLifecycle(long handle, int tag) {{}}
}}
final class ActivityHost {{
    boolean destroyed = false;
    boolean activityResumed = false;
    boolean surfaceReady = false;
    boolean running = false;
    boolean pumpActive = false;
    boolean choreographerArmed = false;
    long handle = 1;
    long activeLoopGen = 0;
    int surfaceW = 0;
    int surfaceH = 0;
    long lastNanos = 0;
    float renderScale = 1.0f;
    float targetFps = 60.0f;
    boolean pendingForcePresent = false;
    final Object moveLock = new Object();
    final Handler renderHandler = new Handler();
    final Runnable idleSettleRunnable = () -> {{}};
    final Choreographer.FrameCallback renderFrameCallback = frameTime -> {{}};
    final SurfaceHolder holder = () -> new Surface();
    SurfaceHolder getHolder() {{ return holder; }}
    int getWidth() {{ return 0; }}
    int getHeight() {{ return 0; }}
    void ensureSurfaceFrameRateLocked(boolean active) {{}}
    void ensureLiveHandleOnRenderThread(int width, int height, float scale) {{
        if (handle == 0) handle = 1;
    }}
    {resumed}
    {start}
    {schedule}
    public static void main(String[] args) {{
        ActivityHost host = new ActivityHost();
        host.onActivityResumed();
        if (Choreographer.INSTANCE.posts != 0 || host.running) {{
            throw new AssertionError("resume without a Surface started the VSYNC loop");
        }}
        host.surfaceReady = true;
        host.scheduleNextFrameOnRenderThread(false);
        if (Choreographer.INSTANCE.posts != 1 || !host.running || !host.choreographerArmed) {{
            throw new AssertionError("ready Surface did not start exactly one VSYNC loop");
        }}
        System.out.print("resume-without-surface-callbacks=0 ready-surface-callbacks=1");
    }}
}}
"#
    );
    fs::write(root.join("ActivityHost.java"), host).unwrap();
    let classes: PathBuf = root.join("classes");
    fs::create_dir_all(&classes).unwrap();
    run_host_command(
        Command::new("javac")
            .arg("-d")
            .arg(&classes)
            .arg(root.join("ActivityHost.java")),
    );
    let stdout: String = run_host_command(
        Command::new("java")
            .arg("-cp")
            .arg(&classes)
            .arg("ActivityHost"),
    );
    assert_eq!(
        stdout,
        "resume-without-surface-callbacks=0 ready-surface-callbacks=1"
    );
    let _: io::Result<()> = fs::remove_dir_all(&root);
}

#[cfg(target_os = "macos")]
#[test]
fn ios_memory_warning_preserves_background_display_link_pause() {
    let root: PathBuf = host_workspace("memory-warning");
    let main_m: PathBuf = generate_ios_main_m(&root);
    let source: String = fs::read_to_string(main_m).unwrap();
    let source: &str = &source;
    let wake: String = objc_method(source, "- (void)wakeDisplayLink {");
    let warning: String = objc_method(source, "- (void)onMemoryWarning:(NSNotification *)note {");
    let host: String = format!(
        r#"
#import <Foundation/Foundation.h>
typedef enum {{ UIApplicationStateActive, UIApplicationStateInactive, UIApplicationStateBackground }} UIApplicationState;
@interface UIApplication : NSObject
@property(nonatomic, assign) UIApplicationState applicationState;
+ (instancetype)sharedApplication;
@end
@implementation UIApplication
+ (instancetype)sharedApplication {{
    static UIApplication *shared;
    if (!shared) shared = [[UIApplication alloc] init];
    return shared;
}}
@end
@interface TestDisplayLink : NSObject
@property(nonatomic, assign) BOOL paused;
@end
@implementation TestDisplayLink
@end
static int warnings = 0;
void euv_ios_memory_warning(void *handle) {{ warnings += 1; }}
@interface EuvCanvasView : NSObject
@property(nonatomic, assign) void *handle;
@property(nonatomic, strong) TestDisplayLink *displayLink;
@property(nonatomic, assign) NSUInteger idleSettleGeneration;
@property(nonatomic, assign) double lastTimestamp;
@property(nonatomic, assign) float targetRefreshHz;
- (void)applyActiveDisplayLinkFrameRateRange;
- (void)wakeDisplayLink;
- (void)onMemoryWarning:(NSNotification *)note;
@end
@implementation EuvCanvasView
- (void)applyActiveDisplayLinkFrameRateRange {{}}
{wake}
{warning}
@end
int main(void) {{
    @autoreleasepool {{
        EuvCanvasView *view = [[EuvCanvasView alloc] init];
        view.handle = (void *)0x1;
        view.displayLink = [[TestDisplayLink alloc] init];
        view.displayLink.paused = YES;
        UIApplication.sharedApplication.applicationState = UIApplicationStateBackground;
        [view onMemoryWarning:nil];
        if (!view.displayLink.paused || warnings != 1) {{
            NSLog(@"background memory warning reactivated display link");
            return 1;
        }}
        UIApplication.sharedApplication.applicationState = UIApplicationStateActive;
        [view onMemoryWarning:nil];
        if (view.displayLink.paused || warnings != 2) {{
            NSLog(@"active memory warning did not resume display link");
            return 2;
        }}
        UIApplication.sharedApplication.applicationState = UIApplicationStateInactive;
        view.displayLink.paused = YES;
        [view onMemoryWarning:nil];
        if (!view.displayLink.paused || warnings != 3) {{
            NSLog(@"inactive memory warning reactivated display link");
            return 3;
        }}
        printf("background-paused=1 active-resumed=1 native-warnings=3");
    }}
    return 0;
}}
"#
    );
    fs::write(root.join("MemoryWarningHost.m"), host).unwrap();
    let binary: PathBuf = root.join("memory-warning-host");
    run_host_command(
        Command::new("xcrun")
            .arg("--sdk")
            .arg("macosx")
            .arg("clang")
            .arg("-fobjc-arc")
            .arg("-framework")
            .arg("Foundation")
            .arg(root.join("MemoryWarningHost.m"))
            .arg("-o")
            .arg(&binary),
    );
    let stdout: String = run_host_command(&mut Command::new(&binary));
    assert_eq!(
        stdout,
        "background-paused=1 active-resumed=1 native-warnings=3"
    );
    let _: io::Result<()> = fs::remove_dir_all(&root);
}
