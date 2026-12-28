use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=liblsl");
    println!("cargo:rerun-if-changed=pugixml");
    // docs.rs only needs the Rust declarations, not the native library
    if env::var_os("DOCS_RS").is_some() {
        return;
    }
    // TODO: find out if liblsl already present on system and usable (if so, link to that instead)
    build_liblsl();
}

// Build the liblsl library from source using cmake
fn build_liblsl() {
    let target = env::var("TARGET").unwrap();
    let manifest_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    // Collect all static libraries in one known place. (The install step would put them into lib or
    // lib64 depending on the distribution, and does not install pugixml at all.)
    let libdir = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("archives");

    let mut cfg = cmake::Config::new("liblsl");
    cfg.profile("Release")
        .define("LSL_BUILD_STATIC", "ON")
        .define("LSL_FRAMEWORK", "OFF")
        // this enables link-time optimization, whose object files rustc's linker may not understand
        .define("LSL_OPTIMIZATIONS", "OFF")
        // use our copy of pugixml instead of downloading it during the build
        .define(
            "FETCHCONTENT_SOURCE_DIR_PUGIXML",
            manifest_dir.join("pugixml"),
        )
        .define("CMAKE_ARCHIVE_OUTPUT_DIRECTORY", &libdir)
        // (multi-config generators like Visual Studio would otherwise append a subdirectory)
        .define("CMAKE_ARCHIVE_OUTPUT_DIRECTORY_RELEASE", &libdir)
        .build_target("lsl");
    if target.contains("msvc") {
        // override some C/CXX flags that the cmake crate splices in on Windows
        // (these cause the build to fail)...
        // * /EHsc sets the correct exception handling mode
        // * /GR enables RTTI
        // * /MD links in the msvcrt as a DLL instead of statically
        let cxx_args = " /nologo /EHsc /MD /GR";
        cfg.define("WIN32", "1")
            .define("_WINDOWS", "1")
            .define("CMAKE_C_FLAGS", cxx_args)
            .define("CMAKE_CXX_FLAGS", cxx_args)
            .define("CMAKE_C_FLAGS_RELEASE", cxx_args)
            .define("CMAKE_CXX_FLAGS_RELEASE", cxx_args);
    }
    cfg.build();

    // emit link directives
    println!("cargo:rustc-link-search=native={}", libdir.display());
    println!("cargo:rustc-link-lib=static=lsl");
    println!("cargo:rustc-link-lib=static=pugixml");

    // make sure we also link some additional libs
    if target.contains("linux") {
        println!("cargo:rustc-link-lib=dylib=stdc++");
    } else if target.contains("windows") {
        // system libraries used by liblsl (static libraries don't carry this information)
        for lib in &["bcrypt", "iphlpapi", "winmm", "mswsock", "ws2_32"] {
            println!("cargo:rustc-link-lib=dylib={}", lib);
        }
    } else {
        println!("cargo:rustc-link-lib=dylib=c++");
    }
}
