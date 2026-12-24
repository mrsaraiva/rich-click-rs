{
  "variables": {
    "rich_click_ffi_include_dir%": "<(module_root_dir)/include",
    "rich_click_ffi_static%": "<(module_root_dir)/../../ffi/target/release/librich_click_ffi.a"
  },
  "targets": [{
    "target_name": "rich_click_native",
    "sources": ["src/addon.cc"],
    "include_dirs": [
      "<!@(node -p \"require('node-addon-api').include\")",
      "<(rich_click_ffi_include_dir)"
    ],
    "defines": ["NAPI_VERSION=10", "NAPI_CPP_EXCEPTIONS"],
    "cflags": ["-Wall", "-Wextra", "-Wpedantic", "-Werror"],
    "cflags_cc": ["-std=c++20", "-fexceptions", "-fno-rtti"],
    "cflags_cc!": ["-fno-exceptions", "-frtti"],
    "libraries": ["<(rich_click_ffi_static)", "-lpthread", "-ldl", "-lm"]
  }]
}
