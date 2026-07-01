package com.appinstaller.controller;

import com.appinstaller.entity.App;
import com.appinstaller.service.AppService;
import com.appinstaller.service.LogService;
import lombok.Data;
import lombok.RequiredArgsConstructor;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.*;

import java.time.LocalDateTime;
import java.util.*;

@RestController
@RequestMapping("/apps")
@RequiredArgsConstructor
public class AppController {

    private final AppService appService;
    private final LogService logService;

    @GetMapping
    public ResponseEntity<List<App>> getApps() {
        return ResponseEntity.ok(appService.getAllApps());
    }

    @GetMapping("/{id}")
    public ResponseEntity<App> getAppById(@PathVariable String id) {
        App app = appService.getAppById(id);
        if (app == null) {
            return ResponseEntity.notFound().build();
        }
        return ResponseEntity.ok(app);
    }

    @PostMapping
    public ResponseEntity<Void> addApp(@RequestBody App app) {
        appService.addApp(app);
        logService.addLog("INFO", "App added: " + app.getName() + " (v" + app.getVersion() + ")", "app");
        return ResponseEntity.ok().build();
    }

    @PutMapping
    public ResponseEntity<Void> updateApp(@RequestBody App app) {
        appService.updateApp(app);
        logService.addLog("INFO", "App updated: " + app.getName() + " (v" + app.getVersion() + ")", "app");
        return ResponseEntity.ok().build();
    }

    @DeleteMapping("/{id}")
    public ResponseEntity<Void> deleteApp(@PathVariable String id) {
        App app = appService.getAppById(id);
        String appName = app != null ? app.getName() : "Unknown";
        appService.deleteApp(id);
        logService.addLog("INFO", "App deleted: " + appName + " (" + id + ")", "app");
        return ResponseEntity.ok().build();
    }

    @PostMapping("/export")
    public ResponseEntity<Map<String, Object>> exportApps(@RequestBody ExportRequest request) {
        List<App> apps;
        if (request.getAppIds() != null && !request.getAppIds().isEmpty()) {
            apps = appService.listByIds(request.getAppIds());
        } else {
            apps = appService.getAllApps();
        }

        Map<String, Object> result = new HashMap<>();
        result.put("version", "1.0.0");
        result.put("exportedAt", LocalDateTime.now().toString());
        result.put("apps", apps);

        logService.addLog("INFO", "Apps exported: " + apps.size() + " apps", "app");
        return ResponseEntity.ok(result);
    }

    @PostMapping("/import")
    public ResponseEntity<ImportResult> importApps(@RequestBody ImportRequest request) {
        int imported = 0;
        int updated = 0;

        for (App app : request.getApps()) {
            // 首字母大写
            if (app.getName() != null && !app.getName().isEmpty()) {
                app.setName(app.getName().substring(0, 1).toUpperCase() + app.getName().substring(1));
            }

            App existing = appService.getAppByName(app.getName());
            if (existing != null) {
                App merged = appService.mergeAppData(existing, app);
                appService.updateApp(merged);
                updated++;
            } else {
                appService.addApp(app);
                imported++;
            }
        }

        logService.addLog("INFO",
                String.format("Apps imported: %d new, %d updated", imported, updated), "app");

        return ResponseEntity.ok(new ImportResult(imported, updated, 0));
    }

    @Data
    public static class ExportRequest {
        private List<String> appIds;
        private List<String> fields;
    }

    @Data
    public static class ImportRequest {
        private List<App> apps;
    }

    @Data
    public static class ImportResult {
        private final int imported;
        private final int updated;
        private final int skipped;
    }
}
