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
    use std::io::Read;
    use std::time::Duration;

    // Verify the file exists before launching
    if !file_path.exists() {
        log::error!("Install file not found: {:?}", file_path);
        return Err("安装文件不存在，请检查文件是否已下载完成".to_string());
    }

    let path_str = file_path.to_string_lossy().replace('\'', "''");

    // Build the PowerShell command. Use -Wait so PowerShell waits for the
    // elevated installer to complete, allowing us to check the exit code.
    // The Installer is launched via Start-Process -Verb RunAs with -Wait
    // so the PowerShell process doesn't exit until the installer finishes.
    let ps_command = if let Some(args_str) = args {
        let escaped_args = args_str.replace('\'', "''");
        format!(
            "Start-Process -FilePath '{}' -ArgumentList '{}' -Verb RunAs -Wait",
            path_str, escaped_args
        )
    } else {
        format!("Start-Process -FilePath '{}' -Verb RunAs -Wait", path_str)
    };

    log::info!("Running elevated: {}", ps_command);

    // Spawn PowerShell with a timeout to prevent hanging indefinitely.
    // Normal installers complete within minutes, so 10 minutes is safe.
    let mut child = Command::new("powershell")
        .args(["-NoProfile", "-Command", &ps_command])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| {
            log::error!("Failed to start PowerShell: {}", e);
            "无法启动安装程序，请检查系统是否已安装 PowerShell".to_string()
        })?;

    // Wait up to 10 minutes for the installer to complete.
    // Use try_wait in a loop since wait_timeout is not available on all platforms.
    let deadline = std::time::Instant::now() + Duration::from_secs(600);
    let exit_status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if std::time::Instant::now() > deadline {
                    // Timeout - installer is taking too long, kill it
                    log::error!("Installer timed out after 10 minutes for: {:?}", file_path);
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err("安装程序执行超时（超过10分钟），已终止安装进程".to_string());
                }
                std::thread::sleep(Duration::from_millis(500));
            }
            Err(e) => {
                log::error!("Failed to wait for PowerShell: {}", e);
                return Err(format!("等待安装程序异常: {}", e));
            }
        }
    };

    if !exit_status.success() {
        let mut stderr = String::new();
        let mut stdout = String::new();
        if let Some(ref mut s) = child.stderr {
            let _ = s.read_to_string(&mut stderr);
        }
        if let Some(ref mut s) = child.stdout {
            let _ = s.read_to_string(&mut stdout);
        }

        log::error!(
            "PowerShell failed (exit {:?}):\nstdout: {}\nstderr: {}",
            exit_status.code(),
            stdout.trim(),
            stderr.trim()
        );

        let user_msg = if stderr.trim().is_empty() {
            format!("安装程序异常退出（退出码: {:?}）", exit_status.code())
        } else {
            format!("安装程序启动失败: {}", stderr.trim())
        };
        return Err(user_msg);
    }

    log::info!("Installer completed successfully for: {:?}", file_path);

    Ok(())
}

/// Run a process with elevated (administrator) privileges.
///
/// On non-Windows platforms, runs the installer directly and waits for completion.
#[cfg(not(target_os = "windows"))]
pub fn run_elevated(file_path: &Path, args: Option<&str>) -> Result<(), String> {
    use std::time::Duration;

    if !file_path.exists() {
        return Err("安装文件不存在，请检查文件是否已下载完成".to_string());
    }

    let mut cmd = Command::new(file_path);
    if let Some(args_str) = args {
        if !args_str.is_empty() {
            cmd.args(args_str.split_whitespace());
        }
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("启动安装程序失败: {}", e))?;

    // Wait up to 10 minutes for the installer to complete.
    let deadline = std::time::Instant::now() + Duration::from_secs(600);
    let exit_status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if std::time::Instant::now() > deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err("安装程序执行超时（超过10分钟），已终止安装进程".to_string());
                }
                std::thread::sleep(Duration::from_millis(500));
            }
            Err(e) => {
                return Err(format!("等待安装程序异常: {}", e));
            }
        }
    };

    if !exit_status.success() {
        return Err(format!(
            "安装程序异常退出（退出码: {:?}）",
            exit_status.code()
        ));
    }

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

/// Check if an application is installed by searching the Windows registry.
///
/// Searches the standard uninstall registry locations:
/// - HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall
/// - HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall (32-bit apps on 64-bit)
/// - HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall
///
/// Returns `true` if a registry entry with a matching `DisplayName` is found.
#[cfg(target_os = "windows")]
pub fn check_app_installed_via_registry(app_name: &str) -> Result<bool, String> {
    use std::io;
    use winreg::enums::*;
    use winreg::RegKey;

    let app_name_lower = app_name.to_lowercase();

    // Define the registry paths to search
    let search_paths = [
        (
            HKEY_LOCAL_MACHINE,
            "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
        ),
        (
            HKEY_LOCAL_MACHINE,
            "SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
        ),
        (
            HKEY_CURRENT_USER,
            "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
        ),
    ];

    for (hkey, path) in &search_paths {
        let key = RegKey::predef(*hkey);
        match key.open_subkey_with_flags(path, KEY_READ) {
            Ok(subkey) => {
                // Enumerate all subkeys (each represents an installed app)
                let subkeys = subkey.enum_keys();
                for subkey_name in subkeys {
                    if let Ok(subkey_name) = subkey_name {
                        if let Ok(app_key) = subkey.open_subkey_with_flags(&subkey_name, KEY_READ) {
                            // Try to read DisplayName
                            if let Ok(display_name) = app_key.get_value::<String, _>("DisplayName")
                            {
                                if display_name.to_lowercase().contains(&app_name_lower) {
                                    log::info!(
                                        "Found installed app '{}' in registry: {}\\{}\\{}",
                                        display_name,
                                        if *hkey == HKEY_LOCAL_MACHINE {
                                            "HKLM"
                                        } else {
                                            "HKCU"
                                        },
                                        path,
                                        subkey_name
                                    );
                                    return Ok(true);
                                }
                            }
                        }
                    }
                }
            }
            Err(ref e) if e.kind() == io::ErrorKind::NotFound => {
                // Path doesn't exist, that's ok - continue to next location
                continue;
            }
            Err(e) => {
                log::warn!("Failed to open registry key {}\\{}: {}", hkey, path, e);
                continue;
            }
        }
    }

    log::info!("App '{}' not found in registry uninstall entries", app_name);
    Ok(false)
}

/// Stub for non-Windows platforms - always returns false since registry is Windows-only.
#[cfg(not(target_os = "windows"))]
pub fn check_app_installed_via_registry(_app_name: &str) -> Result<bool, String> {
    log::debug!("Registry check skipped - not on Windows");
    Ok(false)
}

/// Poll the Windows registry to check if an application was installed successfully.
///
/// After launching an elevated installer (which may take time to complete),
/// this function polls the registry at intervals to detect when the app appears.
///
/// # Arguments
/// * `app_name` - The application name to search for
/// * `max_wait_secs` - Maximum time to wait in seconds (default: 30)
/// * `poll_interval_secs` - Interval between polls in seconds (default: 3)
///
/// Returns `true` if found within the timeout, `false` otherwise.
#[cfg(target_os = "windows")]
pub fn poll_registry_for_installation(
    app_name: &str,
    max_wait_secs: u64,
    poll_interval_secs: u64,
) -> Result<bool, String> {
    use std::thread;
    use std::time::Duration;

    let deadline = std::time::Instant::now() + Duration::from_secs(max_wait_secs);

    // Initial short delay to let the installer start
    thread::sleep(Duration::from_secs(2));

    while std::time::Instant::now() < deadline {
        match check_app_installed_via_registry(app_name) {
            Ok(true) => {
                log::info!("Registry poll: '{}' found after waiting", app_name);
                return Ok(true);
            }
            Ok(false) => {
                log::debug!(
                    "Registry poll: '{}' not yet found, waiting {}s...",
                    app_name,
                    poll_interval_secs
                );
                thread::sleep(Duration::from_secs(poll_interval_secs));
            }
            Err(e) => {
                log::warn!("Registry poll error: {}", e);
                thread::sleep(Duration::from_secs(poll_interval_secs));
            }
        }
    }

    log::warn!(
        "Registry poll: '{}' not found within {}s timeout",
        app_name,
        max_wait_secs
    );
    Ok(false)
}

/// Stub for non-Windows platforms.
#[cfg(not(target_os = "windows"))]
pub fn poll_registry_for_installation(
    _app_name: &str,
    _max_wait_secs: u64,
    _poll_interval_secs: u64,
) -> Result<bool, String> {
    log::debug!("Registry poll skipped - not on Windows");
    Ok(false)
}
