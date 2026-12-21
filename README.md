# SmoothDroid

SmoothDroid is a small, native Rust desktop frontend for Google's official Android Emulator. It sets up an Android virtual device and installs APK files through ADB. The actual Android runtime, SDK, and system image are Google's software and are fetched/managed by Google's SDK Manager—not bundled here.

## Build on Windows 10

1. Install the stable Rust toolchain using [rustup](https://rustup.rs/) and the Visual Studio C++ Build Tools (Desktop development with C++).
2. Install Android Studio once, or obtain Google's Android command-line tools and install them into `%LOCALAPPDATA%\Android\Sdk`. SmoothDroid's **SDK path** shows the expected folder. The `cmdline-tools\latest\bin\sdkmanager.bat` and `avdmanager.bat` files must exist there.
3. Enable **Windows Hypervisor Platform** in Windows Features and hardware virtualization (Intel VT-x / AMD-V) in BIOS/UEFI. Reboot if Windows requests it.
4. To build locally, run:

   ```powershell
   cargo build --release
   .\target\release\smoothdroid.exe
   ```

   Alternatively, download `SmoothDroid-Windows-x64.exe` from this repository's **Actions → Windows executable → Artifacts** after a successful workflow run (artifact downloads require signing into GitHub). Version-tagged builds are also attached to GitHub Releases.

5. Press **Set up Android** (downloads Google's emulator, platform tools, and Android 15 Google APIs x86_64 image; several GB), then **Start emulator**. After Android boots, choose **Install APK…**.

## Notes

- Requires a 64-bit Windows 10 PC with hardware virtualization and a compatible GPU driver. Performance depends on the host hardware; no emulator can guarantee a particular frame rate or compatibility with every APK.
- The project is a frontend, not an Android emulator implementation. Android Emulator is Google's own virtual device application.
- For applications requiring Google Play certification or Play Store services, use an official Play Store system image and a matching device profile. This starter setup uses a Google APIs image.
- Resource controls apply at launch. Close the virtual device before changing them. Choose values that leave enough RAM and CPU for Windows.
- SDK Manager may require accepting Google's SDK license terms interactively on first use.
