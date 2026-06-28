use std::fs;
use std::path::Path;
use std::process::Command;

/// Determine if a file is a compressed archive based on its extension.
pub fn is_compressed_file(file_name: &str) -> bool {
    let lower = file_name.to_lowercase();
    lower.ends_with(".zip")
        || lower.ends_with(".tar")
        || lower.ends_with(".tar.gz")
        || lower.ends_with(".tgz")
        || lower.ends_with(".gz")
        || lower.ends_with(".7z")
        || lower.ends_with(".rar")
}

/// Extract a compressed archive into the destination directory.
/// Supports .zip, .tar.gz/.tgz, .tar, .gz, and other common formats.
pub fn extract_archive(file_path: &Path, dest_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(dest_dir).map_err(|e| format!("创建目标目录失败: {}", e))?;

    let file_name = file_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_lowercase();

    if file_name.ends_with(".zip") {
        extract_zip(file_path, dest_dir)
    } else if file_name.ends_with(".tar.gz") || file_name.ends_with(".tgz") {
        extract_tar_gz(file_path, dest_dir)
    } else if file_name.ends_with(".tar") {
        extract_tar(file_path, dest_dir)
    } else if file_name.ends_with(".gz") && !file_name.ends_with(".tar.gz") {
        extract_gzip(file_path, dest_dir)
    } else {
        // For unsupported archive types (7z, rar, bz2, xz), return error
        Err(format!("不支持的压缩格式: {}", file_name))
    }
}

fn extract_zip(file_path: &Path, dest_dir: &Path) -> Result<(), String> {
    let file = fs::File::open(file_path).map_err(|e| format!("无法打开ZIP文件: {}", e))?;

    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("无法读取ZIP文件: {}", e))?;

    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("读取ZIP条目失败: {}", e))?;

        let entry_path = entry.mangled_name();
        let full_path = dest_dir.join(&entry_path);

        // Prevent zip slip vulnerability
        if !full_path.starts_with(dest_dir) {
            log::warn!("Skipping zip entry with unsafe path: {:?}", entry_path);
            continue;
        }

        if entry.is_dir() {
            fs::create_dir_all(&full_path)
                .map_err(|e| format!("创建目录失败 {:?}: {}", full_path, e))?;
        } else {
            if let Some(parent) = full_path.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("创建父目录失败 {:?}: {}", parent, e))?;
            }
            let mut outfile = fs::File::create(&full_path)
                .map_err(|e| format!("创建文件失败 {:?}: {}", full_path, e))?;
            std::io::copy(&mut entry, &mut outfile)
                .map_err(|e| format!("写入文件失败 {:?}: {}", full_path, e))?;
        }
    }

    log::info!("Extracted ZIP archive: {:?} -> {:?}", file_path, dest_dir);
    Ok(())
}

fn extract_tar_gz(file_path: &Path, dest_dir: &Path) -> Result<(), String> {
    let file = fs::File::open(file_path).map_err(|e| format!("无法打开文件: {}", e))?;
    let decoder = flate2::read::GzDecoder::new(file);
    let mut archive = tar::Archive::new(decoder);
    archive
        .unpack(dest_dir)
        .map_err(|e| format!("解压tar.gz失败: {}", e))?;
    log::info!(
        "Extracted tar.gz archive: {:?} -> {:?}",
        file_path,
        dest_dir
    );
    Ok(())
}

fn extract_tar(file_path: &Path, dest_dir: &Path) -> Result<(), String> {
    let file = fs::File::open(file_path).map_err(|e| format!("无法打开文件: {}", e))?;
    let mut archive = tar::Archive::new(file);
    archive
        .unpack(dest_dir)
        .map_err(|e| format!("解压tar失败: {}", e))?;
    log::info!("Extracted tar archive: {:?} -> {:?}", file_path, dest_dir);
    Ok(())
}

fn extract_gzip(file_path: &Path, dest_dir: &Path) -> Result<(), String> {
    let file = fs::File::open(file_path).map_err(|e| format!("无法打开文件: {}", e))?;
    let mut decoder = flate2::read::GzDecoder::new(file);
    let output_name = file_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("extracted");
    let output_path = dest_dir.join(output_name);
    let mut outfile = fs::File::create(&output_path).map_err(|e| format!("创建文件失败: {}", e))?;
    std::io::copy(&mut decoder, &mut outfile).map_err(|e| format!("解压写入失败: {}", e))?;
    log::info!("Extracted gzip: {:?} -> {:?}", file_path, output_path);
    Ok(())
}

/// Create a desktop shortcut for the given application.
/// Works on Windows using PowerShell.
pub fn create_desktop_shortcut(app_name: &str, target_path: &Path) -> Result<(), String> {
    let desktop = dirs::desktop_dir().ok_or_else(|| "无法获取桌面路径".to_string())?;

    let shortcut_path = desktop.join(format!("{}.lnk", app_name));

    #[cfg(target_os = "windows")]
    {
        // Use PowerShell to create a .lnk shortcut
        let ps_script = format!(
            r#"$WshShell = New-Object -ComObject WScript.Shell; $Shortcut = $WshShell.CreateShortcut("{}"); $Shortcut.TargetPath = "{}"; $Shortcut.Save()"#,
            shortcut_path.to_string_lossy().replace("'", "''"),
            target_path.to_string_lossy().replace("'", "''")
        );

        let output = std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", &ps_script])
            .output()
            .map_err(|e| format!("创建桌面快捷方式失败: {}", e))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("创建桌面快捷方式失败: {}", stderr));
        }

        log::info!("Created desktop shortcut: {:?}", shortcut_path);
        Ok(())
    }

    #[cfg(not(target_os = "windows"))]
    {
        // On macOS/Linux, create a .desktop file or .command file
        let desktop_entry = format!(
            "[Desktop Entry]\nName={}\nExec={}\nType=Application\nTerminal=false\n",
            app_name,
            target_path.to_string_lossy()
        );

        let desktop_file_path = desktop.join(format!("{}.desktop", app_name));
        std::fs::write(&desktop_file_path, &desktop_entry)
            .map_err(|e| format!("创建桌面快捷方式失败: {}", e))?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&desktop_file_path, std::fs::Permissions::from_mode(0o755))
                .ok();
        }

        log::info!("Created desktop shortcut: {:?}", desktop_file_path);
        Ok(())
    }
}

/// Run a process with elevated (administrator) privileges.
///
/// On Windows, uses PowerShell `Start-Process -Verb RunAs` to trigger the UAC prompt.
/// On non-Windows platforms, runs the process directly since elevation is typically not needed.
#[cfg(target_os = "windows")]
pub fn run_elevated(file_path: &Path, args: Option<&str>) -> Result<(), String> {
    let path_str = file_path.to_string_lossy().replace('\'', "''");

    let ps_command = if let Some(args_str) = args {
        let escaped_args = args_str.replace('\'', "''");
        format!(
            "Start-Process -FilePath '{}' -ArgumentList '{}' -Verb RunAs",
            path_str, escaped_args
        )
    } else {
        format!("Start-Process -FilePath '{}' -Verb RunAs", path_str)
    };

    log::info!("Running elevated: {}", ps_command);

    Command::new("powershell")
        .args(["-NoProfile", "-Command", &ps_command])
        .spawn()
        .map_err(|e| format!("启动安装程序失败(需要管理员权限): {}", e))?;

    Ok(())
}

/// Run a process with elevated (administrator) privileges.
///
/// On non-Windows platforms, just runs the process directly.
#[cfg(not(target_os = "windows"))]
pub fn run_elevated(file_path: &Path, args: Option<&str>) -> Result<(), String> {
    let mut cmd = Command::new(file_path);
    if let Some(args_str) = args {
        if !args_str.is_empty() {
            cmd.args(args_str.split_whitespace());
        }
    }
    cmd.spawn()
        .map_err(|e| format!("启动安装程序失败: {}", e))?;
    Ok(())
}

/// Add a directory to the user's PATH environment variable.
/// On Windows, modifies the registry. On other platforms, updates shell config.
pub fn add_to_user_path(target_dir: &Path) -> Result<(), String> {
    let dir_str = target_dir.to_string_lossy().to_string();

    #[cfg(target_os = "windows")]
    {
        // Get current user PATH from registry
        let get_path_script = r#"[Environment]::GetEnvironmentVariable("Path", "User")"#;
        let output = Command::new("powershell")
            .args(["-NoProfile", "-Command", get_path_script])
            .output()
            .map_err(|e| format!("读取PATH失败: {}", e))?;

        let current_path = String::from_utf8_lossy(&output.stdout).trim().to_string();

        // Check if path is already in PATH
        let path_entries: Vec<&str> = current_path.split(';').collect();
        if path_entries.iter().any(|p| p.trim() == dir_str.as_str()) {
            log::info!("Path already in PATH: {}", dir_str);
            return Ok(());
        }

        // Add to PATH
        let new_path = if current_path.is_empty() {
            dir_str.clone()
        } else {
            format!("{};{}", current_path, dir_str)
        };

        let set_path_script = format!(
            r#"[Environment]::SetEnvironmentVariable("Path", "{}", "User")"#,
            new_path.replace('"', "''")
        );

        let output = Command::new("powershell")
            .args(["-NoProfile", "-Command", &set_path_script])
            .output()
            .map_err(|e| format!("设置PATH失败: {}", e))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("设置PATH失败: {}", stderr));
        }

        log::info!("Added to user PATH: {}", dir_str);
        Ok(())
    }

    #[cfg(target_os = "macos")]
    {
        // Add to ~/.zshrc or ~/.bash_profile
        let home = dirs::home_dir().ok_or_else(|| "无法获取用户主目录".to_string())?;
        let rc_file = if home.join(".zshrc").exists() {
            home.join(".zshrc")
        } else if home.join(".bash_profile").exists() {
            home.join(".bash_profile")
        } else {
            home.join(".bash_profile")
        };

        let path_line = format!("\nexport PATH=\"$PATH:{}\"\n", dir_str);
        let mut content = std::fs::read_to_string(&rc_file).unwrap_or_default();
        if !content.contains(&dir_str) {
            content.push_str(&path_line);
            std::fs::write(&rc_file, &content)
                .map_err(|e| format!("写入 {} 失败: {}", rc_file.display(), e))?;
            log::info!("Added to PATH in {}: {}", rc_file.display(), dir_str);
        }
        Ok(())
    }

    #[cfg(target_os = "linux")]
    {
        // Add to ~/.bashrc
        let home = dirs::home_dir().ok_or_else(|| "无法获取用户主目录".to_string())?;
        let rc_file = home.join(".bashrc");
        let path_line = format!("\nexport PATH=\"$PATH:{}\"\n", dir_str);
        let mut content = std::fs::read_to_string(&rc_file).unwrap_or_default();
        if !content.contains(&dir_str) {
            content.push_str(&path_line);
            std::fs::write(&rc_file, &content)
                .map_err(|e| format!("写入 {} 失败: {}", rc_file.display(), e))?;
            log::info!("Added to PATH in {}: {}", rc_file.display(), dir_str);
        }
        Ok(())
    }
}
