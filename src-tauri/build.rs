//! Required Tauri v2 AppManifest command allowlist.
//! Merge into src-tauri/build.rs instead of calling tauri_build::build() directly.
fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new().app_manifest(
            tauri_build::AppManifest::new().commands(&[
                "pick_input_file",
                "hash_granted_file",
                "cancel_native_hash",
                "revoke_file_grant",
                "pick_input_directory",
                "list_input_directory",
                "cancel_directory_scan",
                "revoke_input_directory",
                "pick_output_directory",
                "revoke_output_directory",
            ]),
        ),
    )
    .expect("Tauri ACL generation failed");
}
