package com.appinstaller.controller;

import com.appinstaller.entity.DownloadTask;
import com.appinstaller.entity.Installation;
import com.appinstaller.service.DownloadTaskService;
import com.appinstaller.service.InstallationService;
import com.appinstaller.service.LogService;
import lombok.Data;
import lombok.RequiredArgsConstructor;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.*;

import java.util.*;

@RestController
@RequestMapping("/downloads")
@RequiredArgsConstructor
public class DownloadController {

    private final DownloadTaskService downloadTaskService;
    private final InstallationService installationService;
    private final LogService logService;

    @GetMapping("/tasks")
    public ResponseEntity<List<DownloadTask>> getDownloadTasks() {
        return ResponseEntity.ok(downloadTaskService.getAllTasks());
    }

    @PostMapping("/start")
    public ResponseEntity<DownloadTask> startDownload(@RequestBody StartDownloadRequest request) {
        DownloadTask task = new DownloadTask();
        task.setAppId(request.getAppId());
        task.setUrl(request.getUrl());
        task.setFileName(request.getFileName());
        task.setFileSize(request.getFileSize() != null ? request.getFileSize() : 0L);
        task.setDownloadedSize(0L);
        task.setStatus("pending");

        downloadTaskService.addTask(task);
        logService.addLog("INFO", "Download started: " + task.getFileName(), "download");

        return ResponseEntity.ok(task);
    }

    @PostMapping("/{taskId}/pause")
    public ResponseEntity<Void> pauseDownload(@PathVariable String taskId) {
        downloadTaskService.updateTaskStatus(taskId, "paused");
        return ResponseEntity.ok().build();
    }

    @PostMapping("/{taskId}/resume")
    public ResponseEntity<Void> resumeDownload(@PathVariable String taskId) {
        downloadTaskService.updateTaskStatus(taskId, "downloading");
        return ResponseEntity.ok().build();
    }

    @PostMapping("/{taskId}/cancel")
    public ResponseEntity<Void> cancelDownload(@PathVariable String taskId) {
        downloadTaskService.deleteTask(taskId);
        logService.addLog("INFO", "Download cancelled: " + taskId, "download");
        return ResponseEntity.ok().build();
    }

    @PostMapping("/pause-all")
    public ResponseEntity<List<String>> pauseAllDownloads() {
        List<String> ids = downloadTaskService.pauseAllDownloads();
        return ResponseEntity.ok(ids);
    }

    @PostMapping("/cancel-all")
    public ResponseEntity<List<String>> cancelAllDownloads() {
        List<String> ids = downloadTaskService.cancelAllDownloads();
        return ResponseEntity.ok(ids);
    }

    @GetMapping("/pending-apps")
    public ResponseEntity<List<Map<String, Object>>> getPendingInstallableApps() {
        List<DownloadTask> completedTasks = downloadTaskService.getTasksByStatus("completed");

        // Batch fetch all installations for completed tasks to avoid N+1 query
        Set<String> taskIds = completedTasks.stream().map(DownloadTask::getId).collect(java.util.stream.Collectors.toSet());
        Map<String, Installation> installationMap = installationService.getByTaskIds(taskIds);

        List<Map<String, Object>> result = new ArrayList<>();
        for (DownloadTask task : completedTasks) {
            Installation installation = installationMap.get(task.getId());
            if (installation == null || !"completed".equals(installation.getStatus())) {
                Map<String, Object> item = new HashMap<>();
                item.put("taskId", task.getId());
                item.put("appId", task.getAppId());
                item.put("fileName", task.getFileName());
                item.put("fileSize", task.getFileSize());
                item.put("downloadedAt", task.getUpdatedAt());
                item.put("installed", installation != null && "completed".equals(installation.getStatus()));
                result.add(item);
            }
        }

        return ResponseEntity.ok(result);
    }

    @PostMapping("/install")
    public ResponseEntity<Void> installApp(@RequestBody InstallRequest request) {
        Installation installation = new Installation();
        installation.setTaskId(request.getTaskId());
        installation.setAppId(request.getAppId());
        installation.setAppName(request.getAppName());
        installation.setFileName(request.getFileName());
        installation.setStatus("pending");

        installationService.addInstallation(installation);
        logService.addLog("INFO", "Installation started: " + request.getAppName(), "install");

        return ResponseEntity.ok().build();
    }

    @GetMapping("/installed")
    public ResponseEntity<List<Installation>> getInstalledApps() {
        return ResponseEntity.ok(installationService.getAllInstallations());
    }

    @DeleteMapping("/tasks/{taskId}")
    public ResponseEntity<Void> deleteInstallTask(@PathVariable String taskId) {
        installationService.deleteByTaskId(taskId);
        downloadTaskService.deleteTask(taskId);
        return ResponseEntity.ok().build();
    }

    @Data
    public static class StartDownloadRequest {
        private String appId;
        private String url;
        private String fileName;
        private Long fileSize;
    }

    @Data
    public static class InstallRequest {
        private String taskId;
        private String appId;
        private String appName;
        private String fileName;
    }
}
