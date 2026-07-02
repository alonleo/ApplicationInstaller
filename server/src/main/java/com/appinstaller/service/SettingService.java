package com.appinstaller.service;

import com.appinstaller.entity.Setting;
import com.appinstaller.mapper.SettingMapper;
import com.baomidou.mybatisplus.extension.service.impl.ServiceImpl;
import lombok.extern.slf4j.Slf4j;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

import java.util.HashMap;
import java.util.List;
import java.util.Map;

@Slf4j
@Service
public class SettingService extends ServiceImpl<SettingMapper, Setting> {

    public Map<String, String> getAllSettingsAsMap() {
        List<Setting> settings = list();
        Map<String, String> map = new HashMap<>();
        for (Setting setting : settings) {
            map.put(setting.getKey(), setting.getValue());
        }
        return map;
    }

    public String getSetting(String key) {
        Setting setting = getById(key);
        return setting != null ? setting.getValue() : null;
    }

    @Transactional
    public void updateSetting(String key, String value) {
        Setting setting = new Setting();
        setting.setKey(key);
        setting.setValue(value);
        saveOrUpdate(setting);
        log.info("Setting updated: {} = {}", key, value);
    }

    @Transactional
    public void updateSettings(Map<String, String> settings) {
        for (Map.Entry<String, String> entry : settings.entrySet()) {
            Setting setting = new Setting();
            setting.setKey(entry.getKey());
            setting.setValue(entry.getValue());
            saveOrUpdate(setting);
        }
        log.info("Settings updated: {} entries", settings.size());
    }
}
