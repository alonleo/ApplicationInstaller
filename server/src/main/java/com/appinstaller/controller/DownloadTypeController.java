package com.appinstaller.controller;

import com.appinstaller.entity.DownloadType;
import com.appinstaller.service.DownloadTypeService;
import com.appinstaller.service.LogService;
import lombok.RequiredArgsConstructor;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.*;

import java.util.List;

@RestController
@RequestMapping("/download-types")
@RequiredArgsConstructor
public class DownloadTypeController {

    private final DownloadTypeService downloadTypeService;
    private final LogService logService;

    @GetMapping
    public ResponseEntity<List<DownloadType>> getDownloadTypes() {
        return ResponseEntity.ok(downloadTypeService.getAllDownloadTypes());
    }

    @PostMapping
    public ResponseEntity<Void> addDownloadType(@RequestBody DownloadType downloadType) {
        downloadTypeService.addDownloadType(downloadType);
        logService.addLog("INFO", "Download type added: " + downloadType.getName(), "download-type");
        return ResponseEntity.ok().build();
    }

    @PutMapping
    public ResponseEntity<Void> updateDownloadType(@RequestBody DownloadType downloadType) {
        downloadTypeService.updateDownloadType(downloadType);
        logService.addLog("INFO", "Download type updated: " + downloadType.getName(), "download-type");
        return ResponseEntity.ok().build();
    }

    @DeleteMapping("/{name}")
    public ResponseEntity<Void> deleteDownloadType(@PathVariable String name) {
        downloadTypeService.deleteDownloadType(name);
        logService.addLog("INFO", "Download type deleted: " + name, "download-type");
        return ResponseEntity.ok().build();
    }
}
