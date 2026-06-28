#[tauri::command]
pub async fn write_text_file(file_path: String, content: String) -> Result<(), String> {
    tokio::fs::write(&file_path, &content)
        .await
        .map_err(|e| format!("写入文件失败: {}", e))?;
    Ok(())
}

#[tauri::command]
pub async fn read_text_file(file_path: String) -> Result<String, String> {
    tokio::fs::read_to_string(&file_path)
        .await
        .map_err(|e| format!("读取文件失败: {}", e))
}

#[tauri::command]
pub async fn write_binary_file(file_path: String, content_base64: String) -> Result<(), String> {
    use base64::Engine;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(&content_base64)
        .map_err(|e| format!("Base64解码失败: {}", e))?;
    tokio::fs::write(&file_path, &bytes)
        .await
        .map_err(|e| format!("写入文件失败: {}", e))?;
    Ok(())
}

#[tauri::command]
pub async fn read_binary_file(file_path: String) -> Result<String, String> {
    use base64::Engine;
    let bytes = tokio::fs::read(&file_path)
        .await
        .map_err(|e| format!("读取文件失败: {}", e))?;
    Ok(base64::engine::general_purpose::STANDARD.encode(&bytes))
}

#[tauri::command]
pub async fn get_file_size(file_path: String) -> Result<i64, String> {
    let metadata = tokio::fs::metadata(&file_path)
        .await
        .map_err(|e| format!("读取文件信息失败: {}", e))?;
    Ok(metadata.len() as i64)
}
