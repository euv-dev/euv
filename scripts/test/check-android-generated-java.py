#!/usr/bin/env python3
import argparse
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--workspace", type=Path, default=Path.cwd())
    parser.add_argument("--package", default="dev.euv.showcase")
    args = parser.parse_args()
    sdk_value = os.environ.get("ANDROID_HOME") or os.environ.get("ANDROID_SDK_ROOT") or ""
    if not sdk_value:
        raise SystemExit("missing Android SDK root; set ANDROID_HOME or ANDROID_SDK_ROOT")
    sdk = Path(sdk_value)
    api_level = os.environ.get("ANDROID_API_LEVEL") or "35"
    android_jar = sdk / "platforms" / f"android-{api_level}" / "android.jar"
    if not android_jar.is_file():
        raise SystemExit(f"missing Android API {api_level} jar: {android_jar}")
    javac = shutil.which("javac")
    if javac is None:
        raise SystemExit("javac not found; install JDK 17 and put javac on PATH")
    java_dir = args.workspace / "target" / "mobile-hosts" / "android-host" / "java"
    java_dir = java_dir.joinpath(*args.package.split("."))
    sources = [java_dir / "EuvNativeBridge.java", java_dir / "EuvActivity.java"]
    for source in sources:
        if not source.is_file():
            raise SystemExit(f"missing generated Java source: {source}")
    with tempfile.TemporaryDirectory(prefix="euv-android-java-") as classes:
        subprocess.run(
            [
                javac,
                "-source",
                "11",
                "-target",
                "11",
                "-cp",
                str(android_jar),
                "-d",
                classes,
                *map(str, sources),
            ],
            check=True,
        )
    print(
        f"compiled generated EuvNativeBridge.java and EuvActivity.java against Android API {api_level}"
    )


if __name__ == "__main__":
    main()
