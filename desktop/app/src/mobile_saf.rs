//! Регистрация Kotlin SAF-плагина. Только Android; на desktop не компилируется.
#![cfg(target_os = "android")]

pub fn init() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri::plugin::Builder::new("saf")
        .setup(|_app, api| {
            api.register_android_plugin("com.fileforge.desktop", "SafPlugin")?;
            Ok(())
        })
        .build()
}
