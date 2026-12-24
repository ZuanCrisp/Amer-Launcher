use std::env;

fn main() {
    println!("cargo:rerun-if-env-changed=AMER_BUILD");
    let build = env::var("AMER_BUILD").ok().filter(|v| v.parse::<u64>().is_ok());
    println!("cargo:rustc-env=AMER_BUILD={}", build.as_deref().unwrap_or("0"));
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        // As larp-more-better's launcher: the process that waits for the game loads no graphics stack.
        println!("cargo:rustc-link-arg=delayimp.lib");
        for name in ["dxgi", "d3d12", "xinput1_4"] {
            println!("cargo:rustc-link-arg=/DELAYLOAD:{name}.dll");
        }
        // Static imports come from System32, never from a mod's DLL beside the launcher.
        println!("cargo:rustc-link-arg=/DEPENDENTLOADFLAG:0x800");
    }
    tauri_build::build();
}
