/*
REQUIRED
rustup install nightly
rustup override set nightly

TESTING
export GTK_DEBUG=interactive
$env:GTK_DEBUG="interactive"

COMPILE
glib-compile-res res/gtk4/linux.gresources.xml --target=res/res.gresources
glib-compile-resources.exe res/gtk4/windows.gresources.xml --target=res/res.gresources
glib-compile-res res/gtk4/macos.gresources.xml --target=res/res.gresources

WINDOWS TEST BUILD
gdk-pixbuf-query-loaders --update-cache

$env:PATH="C:\Windows\System32;C:\Windows"
Start-Process -FilePath .\target\release\uv.exe

WINDOWS BUILD
cargo build --release
powershell -ExecutionPolicy Bypass -File tools\package.ps1
*/

fn main() {
    #[cfg(profile = "debug")]
    println!("cargo:rustc-env=PROFILE=DEBUG");

    #[cfg(profile = "nightly")]
    println!("cargo:rustc-env=PROFILE=NIGHTLY");

    #[cfg(profile = "release")]
    println!("cargo:rustc-env=PROFILE=RELEASE");

    println!("cargo:rerun-if-env-changed=PROFILE");
}
