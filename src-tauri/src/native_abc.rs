#[tauri::command]
pub async fn open_native_abc(app: tauri::AppHandle) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use tauri::Manager;
        let path = std::env::current_exe().map_err(|e| e.to_string())?
            .with_file_name("ABCInput.exe");
        let output = tauri::async_runtime::spawn_blocking(move || std::process::Command::new(path).output())
            .await.map_err(|e| e.to_string())?.map_err(|e| e.to_string())?;
        if !output.status.success() { return Ok(()); }
        let message = String::from_utf8(output.stdout).map_err(|e| e.to_string())?;
        if message.is_empty() { return Ok(()); }
        let view = app.get_window("core").ok_or("Missing core window")?
            .get_webview("main").ok_or("Missing main view")?;
        if view.url().map_err(|e| e.to_string())?.host_str() != Some("chatgpt.com") {
            return Err("Open chatgpt.com first. Text is available on the clipboard.".into());
        }
        let json = serde_json::to_string(&message).map_err(|e| e.to_string())?;
        view.eval(&format!("window.ChatAsk?.sync({})", json)).map_err(|e| e.to_string())?;
        view.set_focus().map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    { let _ = app; Err("Windows only".into()) }
}
