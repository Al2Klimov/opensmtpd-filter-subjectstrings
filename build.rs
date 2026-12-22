use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=wrapper.h");

    let gmime = pkg_config::Config::new()
        .atleast_version("3.0")
        .probe("gmime-3.0")
        .expect("gmime-3.0 not found via pkg-config");
    let pcre2 = pkg_config::Config::new()
        .probe("libpcre2-8")
        .expect("libpcre2-8 not found via pkg-config");

    let mut builder = bindgen::Builder::default()
        .header("wrapper.h")
        .allowlist_function("pcre2_.*_8")
        .allowlist_type("pcre2_.*_8")
        .allowlist_var("PCRE2_.*")
        .allowlist_function("g_mime_init")
        .allowlist_function("g_mime_stream_mem_new_with_buffer")
        .allowlist_function("g_mime_parser_new_with_stream")
        .allowlist_function("g_mime_parser_construct_message")
        .allowlist_function("g_mime_message_get_subject")
        .allowlist_function("g_object_unref");

    for path in gmime.include_paths.iter().chain(pcre2.include_paths.iter()) {
        builder = builder.clang_arg(format!("-I{}", path.display()));
    }

    builder
        .generate()
        .expect("unable to generate bindings")
        .write_to_file(PathBuf::from(env::var("OUT_DIR").unwrap()).join("bindings.rs"))
        .expect("unable to write bindings");
}
