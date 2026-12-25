# Reproduction environment
Windows host Ryzen 7 7730U, 16 GB nominal RAM. QEMU installed at C:\Program Files\qemu. Debian 13.8 ARM64 VM, 16 GB qcow2, guest user anton, SSH ssh -p 2222 anton@127.0.0.1. DHCP enp0s3. Extra 2 GB swapfile created but persistence unverified. Rust 1.101.0, GTK3/WebKitGTK4.1/ALSA deps installed. Guest checkout ~/aeon-A1/software/ytm-rs.

Windows CMD (historical working topology):
```cmd
cd /d C:\DAP-Simulation
"C:\Program Files\qemu\qemu-system-aarch64.exe" ^
-machine virt ^
-cpu max ^
-accel tcg,thread=multi ^
-smp 8 ^
-m 4096 ^
-bios "C:\Program Files\qemu\share\edk2-aarch64-code.fd" ^
-drive file=dap.qcow2,format=qcow2,if=virtio ^
-device virtio-gpu-pci ^
-device qemu-xhci ^
-device usb-kbd ^
-device usb-tablet ^
-netdev user,id=net0,hostfwd=tcp:127.0.0.1:2222-:22 ^
-device virtio-net-pci,netdev=net0 ^
-audiodev sdl,id=audio0 ^
-device intel-hda ^
-device hda-output,audiodev=audio0
```
Start Weston on local guest console as anton:
```sh
weston --backend=drm --renderer=pixman --socket=wayland-0 --log="$HOME/weston.log"
```
Build workaround and launch via SSH:
```sh
cd ~/aeon-A1/software/ytm-rs
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 OPENSSL_NO_VENDOR=1 cargo rustc --release --locked --bin ytm-rs -j 2 -- -C opt-level=0
AEON_EMBEDDED=1 XDG_RUNTIME_DIR=/run/user/$(id -u) WAYLAND_DISPLAY=wayland-0 GDK_BACKEND=wayland LIBGL_ALWAYS_SOFTWARE=1 LP_NUM_THREADS=2 ./target/release/ytm-rs
```
Weston 14.0.2, virtual DRM output Virtual-1; arbitrary portrait mode not verified. Preserve network topology when changing RAM. Remove forced software GL on real hardware when validating acceleration. Never expose SSH beyond loopback without explicit need.

For Japanese, Korean (Hangul), and Chinese titles with matching regular and bold weights, install `fonts-noto-cjk` on Debian 13 guests instead of partial Japanese-only fallbacks like `fonts-droid-fallback`:
```sh
sudo apt update && sudo apt install -y fonts-noto-cjk
```

