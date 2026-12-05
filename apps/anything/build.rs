//! Windows only: embed the app icon and version info (VERSIONINFO) into `anything.exe`.
//!
//! On every other target this does nothing for Windows resources. On all targets, the build
//! channel comes from `ANYTHING_BUILD_CHANNEL`: `nightly-v1` compiles a Nightly build with
//! its own version identity, `stable`/unset is the stable build, and anything else is refused.

#[path = "src/build_channel.rs"]
mod build_channel;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/build_channel.rs");
    println!("cargo:rerun-if-changed=../../assets/app-icon/anything.ico");
    println!("cargo:rerun-if-changed=../../assets/app-icon/anything-nightly.ico");
    println!("cargo:rerun-if-env-changed=ANYTHING_REQUIRE_WINRES");
    println!("cargo:rerun-if-env-changed=ANYTHING_BUILD_SHA");
    println!("cargo:rerun-if-env-changed=ANYTHING_BUILD_CHANNEL");
    println!("cargo:rerun-if-env-changed=ANYTHING_VERSION");
    println!("cargo:rustc-check-cfg=cfg(anything_nightly_v1)");

    let nightly = match std::env::var("ANYTHING_BUILD_CHANNEL").as_deref() {
        Ok("nightly-v1") => {
            println!("cargo:rustc-cfg=anything_nightly_v1");
            true
        }
        Ok("stable" | "") | Err(std::env::VarError::NotPresent) => false,
        _ => {
            eprintln!("unsupported ANYTHING_BUILD_CHANNEL (expected stable or nightly-v1)");
            std::process::exit(1);
        }
    };
    let built_version = if nightly {
        match std::env::var("ANYTHING_VERSION") {
            Ok(version) if build_channel::is_nightly_version(&version) => version,
            _ => {
                eprintln!("nightly-v1 requires an explicit ANYTHING_VERSION feed identity");
                std::process::exit(1);
            }
        }
    } else {
        std::env::var("CARGO_PKG_VERSION").unwrap_or_default()
    };
    println!("cargo:rustc-env=ANYTHING_BUILT_VERSION={built_version}");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon(build_channel::windows_icon_path(nightly))
        .set("ProductName", if nightly { "CraftAnything Nightly" } else { "Anything" })
        .set(
            "FileDescription",
            if nightly { "Anything Nightly: find out how any software works" } else { "Anything: find out how any software works" },
        )
        .set("LegalCopyright", "Copyright (c) the Anything Team and the Anything contributors. MIT OR Apache-2.0.")
        .set("OriginalFilename", "anything.exe")
        .set("InternalName", "anything");
    if nightly {
        // The Launcher verifies the PE ProductVersion against the exact feed identity, not FileVersion.
        res.set("ProductVersion", &built_version);
    }
    if let Err(e) = res.compile() {
        if std::env::var_os("ANYTHING_REQUIRE_WINRES").is_some() {
            println!("cargo::error=embedding Windows resources failed: {e}");
            return;
        }
        println!("cargo:warning=anything.exe built without icon/version resources: {e}");
    }
}
