use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AppSettings {
    pub download_dir: String,
    pub install_dir: String,
    pub max_concurrent_downloads: u32,
    pub download_speed_limit: u64,
    pub download_threads: u32,
    pub auto_check_updates: bool,
    pub language: String,
    pub theme: String,
    pub window_width: u32,
    pub window_height: u32,
    pub name_exclusion_rules: String,
    pub name_exclusion_case_sensitive: bool,
    pub name_remove_spaces: bool,
    pub show_jump_download_confirm: bool,
    pub show_exit_download_confirm: bool,
    pub server_url: String,
    pub use_server_storage: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        AppSettings {
            download_dir: String::new(),
            install_dir: String::new(),
            max_concurrent_downloads: 3,
            download_speed_limit: 0,
            download_threads: 3,
            auto_check_updates: true,
            language: "zh-CN".to_string(),
            theme: "light".to_string(),
            window_width: 1500,
            window_height: 1150,
            name_exclusion_rules: "x64,x86,setup,install,installer".to_string(),
            name_exclusion_case_sensitive: false,
            name_remove_spaces: false,
            show_jump_download_confirm: true,
            show_exit_download_confirm: true,
            server_url: "http://localhost:8080/api".to_string(),
            use_server_storage: false,
        }
    }
}

impl AppSettings {
    pub fn from_map(map: &HashMap<String, String>) -> Self {
        let get = |key: &str, default: &str| -> String {
            map.get(key).cloned().unwrap_or_else(|| default.to_string())
        };

        AppSettings {
            download_dir: get("download_dir", ""),
            install_dir: get("install_dir", ""),
            max_concurrent_downloads: get("max_concurrent_downloads", "3").parse().unwrap_or(3),
            download_speed_limit: get("download_speed_limit", "0").parse().unwrap_or(0),
            download_threads: get("download_threads", "3").parse().unwrap_or(3),
            auto_check_updates: get("auto_check_updates", "true") == "true",
            language: get("language", "zh-CN"),
            theme: get("theme", "light"),
            window_width: get("window_width", "1500").parse().unwrap_or(1500),
            window_height: get("window_height", "1150").parse().unwrap_or(1150),
            name_exclusion_rules: get("name_exclusion_rules", "x64,x86,setup,install,installer"),
            name_exclusion_case_sensitive: get("name_exclusion_case_sensitive", "false") == "true",
            name_remove_spaces: get("name_remove_spaces", "false") == "true",
            show_jump_download_confirm: get("show_jump_download_confirm", "true") == "true",
            show_exit_download_confirm: get("show_exit_download_confirm", "true") == "true",
            server_url: get("server_url", "http://localhost:8080/api"),
            use_server_storage: get("use_server_storage", "false") == "true",
        }
    }

    pub fn to_map(&self) -> HashMap<String, String> {
        let mut map = HashMap::new();
        map.insert("download_dir".to_string(), self.download_dir.clone());
        map.insert("install_dir".to_string(), self.install_dir.clone());
        map.insert(
            "max_concurrent_downloads".to_string(),
            self.max_concurrent_downloads.to_string(),
        );
        map.insert(
            "download_speed_limit".to_string(),
            self.download_speed_limit.to_string(),
        );
        map.insert(
            "download_threads".to_string(),
            self.download_threads.to_string(),
        );
        map.insert(
            "auto_check_updates".to_string(),
            self.auto_check_updates.to_string(),
        );
        map.insert("language".to_string(), self.language.clone());
        map.insert("theme".to_string(), self.theme.clone());
        map.insert("window_width".to_string(), self.window_width.to_string());
        map.insert("window_height".to_string(), self.window_height.to_string());
        map.insert(
            "name_exclusion_rules".to_string(),
            self.name_exclusion_rules.clone(),
        );
        map.insert(
            "name_exclusion_case_sensitive".to_string(),
            self.name_exclusion_case_sensitive.to_string(),
        );
        map.insert(
            "name_remove_spaces".to_string(),
            self.name_remove_spaces.to_string(),
        );
        map.insert(
            "show_jump_download_confirm".to_string(),
            self.show_jump_download_confirm.to_string(),
        );
        map.insert(
            "show_exit_download_confirm".to_string(),
            self.show_exit_download_confirm.to_string(),
        );
        map.insert("server_url".to_string(), self.server_url.clone());
        map.insert(
            "use_server_storage".to_string(),
            self.use_server_storage.to_string(),
        );
        map
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_default_settings() {
        let settings = AppSettings::default();
        assert_eq!(settings.download_dir, "");
        assert_eq!(settings.install_dir, "");
        assert_eq!(settings.max_concurrent_downloads, 3);
        assert_eq!(settings.download_speed_limit, 0);
        assert_eq!(settings.download_threads, 3);
        assert_eq!(settings.auto_check_updates, true);
        assert_eq!(settings.language, "zh-CN");
        assert_eq!(settings.theme, "light");
        assert_eq!(settings.window_width, 1500);
        assert_eq!(settings.window_height, 1150);
        assert_eq!(settings.show_jump_download_confirm, true);
    }

    #[test]
    fn test_from_map_with_all_values() {
        let mut map = HashMap::new();
        map.insert("download_dir".to_string(), "/tmp/downloads".to_string());
        map.insert("install_dir".to_string(), "/tmp/installs".to_string());
        map.insert("max_concurrent_downloads".to_string(), "5".to_string());
        map.insert("download_speed_limit".to_string(), "1024".to_string());
        map.insert("download_threads".to_string(), "4".to_string());
        map.insert("auto_check_updates".to_string(), "false".to_string());
        map.insert("language".to_string(), "en-US".to_string());
        map.insert("theme".to_string(), "light".to_string());
        map.insert("window_width".to_string(), "1024".to_string());
        map.insert("window_height".to_string(), "768".to_string());

        let settings = AppSettings::from_map(&map);
        assert_eq!(settings.download_dir, "/tmp/downloads");
        assert_eq!(settings.install_dir, "/tmp/installs");
        assert_eq!(settings.max_concurrent_downloads, 5);
        assert_eq!(settings.download_speed_limit, 1024);
        assert_eq!(settings.download_threads, 4);
        assert_eq!(settings.auto_check_updates, false);
        assert_eq!(settings.language, "en-US");
        assert_eq!(settings.theme, "light");
        assert_eq!(settings.window_width, 1024);
        assert_eq!(settings.window_height, 768);
    }

    #[test]
    fn test_from_map_with_empty_map_uses_defaults() {
        let map = HashMap::new();
        let settings = AppSettings::from_map(&map);
        assert_eq!(settings.download_dir, "");
        assert_eq!(settings.max_concurrent_downloads, 3);
        assert_eq!(settings.download_speed_limit, 0);
        assert_eq!(settings.download_threads, 3);
        assert_eq!(settings.auto_check_updates, true);
        assert_eq!(settings.language, "zh-CN");
        assert_eq!(settings.theme, "light");
        assert_eq!(settings.window_width, 1500);
        assert_eq!(settings.window_height, 1150);
    }

    #[test]
    fn test_from_map_with_invalid_numbers_uses_defaults() {
        let mut map = HashMap::new();
        map.insert(
            "max_concurrent_downloads".to_string(),
            "invalid".to_string(),
        );
        map.insert(
            "download_speed_limit".to_string(),
            "not_a_number".to_string(),
        );

        let settings = AppSettings::from_map(&map);
        assert_eq!(settings.max_concurrent_downloads, 3);
        assert_eq!(settings.download_speed_limit, 0);
    }

    #[test]
    fn test_to_map_contains_all_keys() {
        let settings = AppSettings::default();
        let map = settings.to_map();

        assert_eq!(map.get("download_dir").unwrap(), "");
        assert_eq!(map.get("install_dir").unwrap(), "");
        assert_eq!(map.get("max_concurrent_downloads").unwrap(), "3");
        assert_eq!(map.get("download_speed_limit").unwrap(), "0");
        assert_eq!(map.get("auto_check_updates").unwrap(), "true");
        assert_eq!(map.get("language").unwrap(), "zh-CN");
        assert_eq!(map.get("theme").unwrap(), "light");
        assert_eq!(map.get("download_threads").unwrap(), "3");
        assert_eq!(map.get("window_width").unwrap(), "1500");
        assert_eq!(map.get("window_height").unwrap(), "1150");
        assert_eq!(
            map.get("name_exclusion_rules").unwrap(),
            "x64,x86,setup,install,installer"
        );
        assert_eq!(map.get("name_exclusion_case_sensitive").unwrap(), "false");
        assert_eq!(map.get("name_remove_spaces").unwrap(), "false");
        assert_eq!(map.get("show_jump_download_confirm").unwrap(), "true");
        assert_eq!(map.get("show_exit_download_confirm").unwrap(), "true");
        assert_eq!(map.get("server_url").unwrap(), "http://localhost:8080/api");
        assert_eq!(map.get("use_server_storage").unwrap(), "false");
        assert_eq!(map.len(), 17);
    }

    #[test]
    fn test_to_map_and_from_map_roundtrip() {
        let original = AppSettings {
            download_dir: "/custom/path".to_string(),
            install_dir: "/custom/installs".to_string(),
            max_concurrent_downloads: 8,
            download_speed_limit: 2048,
            download_threads: 6,
            auto_check_updates: false,
            language: "ja-JP".to_string(),
            theme: "light".to_string(),
            window_width: 1200,
            window_height: 800,
            name_exclusion_rules: "x64,setup".to_string(),
            name_exclusion_case_sensitive: true,
            name_remove_spaces: true,
            show_jump_download_confirm: false,
            show_exit_download_confirm: false,
            server_url: "http://custom-server:9090/api".to_string(),
            use_server_storage: true,
        };

        let map = original.to_map();
        let restored = AppSettings::from_map(&map);

        assert_eq!(restored.download_dir, original.download_dir);
        assert_eq!(restored.install_dir, original.install_dir);
        assert_eq!(
            restored.max_concurrent_downloads,
            original.max_concurrent_downloads
        );
        assert_eq!(restored.download_speed_limit, original.download_speed_limit);
        assert_eq!(restored.download_threads, original.download_threads);
        assert_eq!(restored.auto_check_updates, original.auto_check_updates);
        assert_eq!(restored.language, original.language);
        assert_eq!(restored.theme, original.theme);
        assert_eq!(restored.window_width, original.window_width);
        assert_eq!(restored.window_height, original.window_height);
        assert_eq!(
            restored.show_jump_download_confirm,
            original.show_jump_download_confirm
        );
        assert_eq!(
            restored.show_exit_download_confirm,
            original.show_exit_download_confirm
        );
        assert_eq!(restored.server_url, original.server_url);
        assert_eq!(restored.use_server_storage, original.use_server_storage);
    }
}
