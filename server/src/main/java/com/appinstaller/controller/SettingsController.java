package com.appinstaller.controller;

import com.appinstaller.service.SettingService;
import lombok.Data;
import lombok.RequiredArgsConstructor;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.*;

import java.util.Map;

@RestController
@RequestMapping("/settings")
@RequiredArgsConstructor
public class SettingsController {

    private final SettingService settingService;

    @GetMapping
    public ResponseEntity<Map<String, String>> getSettings() {
        return ResponseEntity.ok(settingService.getAllSettingsAsMap());
    }

    @PutMapping
    public ResponseEntity<Void> updateSettings(@RequestBody Map<String, String> settings) {
        settingService.updateSettings(settings);
        return ResponseEntity.ok().build();
    }

    @PutMapping("/{key}")
    public ResponseEntity<Void> updateSetting(@PathVariable String key, @RequestBody SettingValueRequest request) {
        settingService.updateSetting(key, request.getValue());
        return ResponseEntity.ok().build();
    }

    @Data
    public static class SettingValueRequest {
        private String value;
    }
}
