# SmoothDroid

SmoothDroid is a Rust desktop frontend for launching **user-supplied, Android-x86-compatible images** with QEMU on Windows. It does not use Google's Android Emulator or a Google Android system image, and it does not bundle an operating system, QEMU, or Google apps.

## What you need

- 64-bit Windows 10 and a recent x86_64 QEMU build for Windows with WHPX support.
- An Android-x86-compatible bootable ISO or installed disk image, obtained from a source whose license permits your use. Clean AOSP-derived images generally omit Google apps and Play services.
- Optional: `adb.exe` (Android Debug Bridge) if you want to install APKs from the app. The guest image must have ADB enabled and reachable on port 5555.
- Hardware virtualization enabled in BIOS/UEFI and Windows Hypervisor Platform enabled for WHPX acceleration.

## Run

1. Install Rust using [rustup](https://rustup.rs/) and the Visual Studio C++ Build Tools (Desktop development with C++).
2. Build with `cargo build --release`, or download the Windows x64 artifact from **Actions → Windows executable → Artifacts** after a successful workflow run.
3. Open SmoothDroid. Choose `qemu-system-x86_64.exe`, then choose an Android-compatible `.iso`, `.qcow2`, `.img`, or `.raw` image.
4. Adjust RAM and CPU and press **Start Android in QEMU**. An ISO normally boots an installer/live environment; to keep changes, install the OS to a virtual disk image following that guest OS's own instructions, then select the installed disk image.
5. For APK installation, choose `adb.exe`, ensure ADB over TCP is enabled in the guest on port 5555, press **Connect ADB**, then **Install APK…**. Not all Android-x86 builds support this configuration out of the box.

## Limitations

This app is a QEMU launcher, not a new Android operating system or emulator engine. Android-x86 compatibility, graphics acceleration, APK compatibility, and speed depend on the selected image and PC; performance is not guaranteed to exceed Google's emulator. Apps requiring Google Play Services, Play Integrity, ARM-only native libraries, or certified devices may not work. Windows QEMU builds differ; if WHPX is unavailable, acceleration may be slow or launch may fail.

SmoothDroid does not download or endorse a specific Android image. Review the image provider's terms and licenses before using or redistributing images.
