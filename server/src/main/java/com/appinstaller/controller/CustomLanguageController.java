package com.appinstaller.controller;

import com.appinstaller.entity.CustomLanguage;
import com.appinstaller.service.CustomLanguageService;
import com.appinstaller.service.LogService;
import lombok.RequiredArgsConstructor;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.*;

import java.util.List;

@RestController
@RequestMapping("/languages")
@RequiredArgsConstructor
public class CustomLanguageController {

    private final CustomLanguageService customLanguageService;
    private final LogService logService;

    @GetMapping
    public ResponseEntity<List<CustomLanguage>> getLanguages() {
        return ResponseEntity.ok(customLanguageService.getAllLanguages());
    }

    @GetMapping("/{code}")
    public ResponseEntity<CustomLanguage> getLanguage(@PathVariable String code) {
        CustomLanguage language = customLanguageService.getLanguageByCode(code);
        if (language == null) {
            return ResponseEntity.notFound().build();
        }
        return ResponseEntity.ok(language);
    }

    @PostMapping
    public ResponseEntity<Void> saveLanguage(@RequestBody CustomLanguage language) {
        customLanguageService.saveLanguage(language);
        logService.addLog("INFO", "Language saved: " + language.getName(), "language");
        return ResponseEntity.ok().build();
    }

    @DeleteMapping("/{code}")
    public ResponseEntity<Void> deleteLanguage(@PathVariable String code) {
        customLanguageService.deleteLanguage(code);
        logService.addLog("INFO", "Language deleted: " + code, "language");
        return ResponseEntity.ok().build();
    }
}
