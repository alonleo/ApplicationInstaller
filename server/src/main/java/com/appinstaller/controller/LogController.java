package com.appinstaller.controller;

import com.appinstaller.entity.Log;
import com.appinstaller.service.LogService;
import lombok.RequiredArgsConstructor;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.*;

import java.util.List;

@RestController
@RequestMapping("/logs")
@RequiredArgsConstructor
public class LogController {

    private final LogService logService;

    @GetMapping
    public ResponseEntity<List<Log>> getLogs(@RequestParam(defaultValue = "100") int limit) {
        return ResponseEntity.ok(logService.getLogs(limit));
    }

    @DeleteMapping
    public ResponseEntity<Void> clearLogs() {
        logService.clearLogs();
        return ResponseEntity.ok().build();
    }
}
