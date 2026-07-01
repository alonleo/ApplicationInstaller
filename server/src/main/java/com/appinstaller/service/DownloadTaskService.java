package com.appinstaller.service;

import com.appinstaller.entity.DownloadTask;
import com.appinstaller.mapper.DownloadTaskMapper;
import com.baomidou.mybatisplus.core.conditions.query.LambdaQueryWrapper;
import com.baomidou.mybatisplus.extension.service.impl.ServiceImpl;
import lombok.extern.slf4j.Slf4j;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

import java.time.LocalDateTime;
import java.util.List;

@Slf4j
@Service
public class DownloadTaskService extends ServiceImpl<DownloadTaskMapper, DownloadTask> {

    public List<DownloadTask> getAllTasks() {
        return list(new LambdaQueryWrapper<DownloadTask>().orderByDesc(DownloadTask::getCreatedAt));
    }

    public List<DownloadTask> getTasksByStatus(String status) {
        return list(new LambdaQueryWrapper<DownloadTask>()
                .eq(DownloadTask::getStatus, status)
                .orderByDesc(DownloadTask::getCreatedAt));
    }

    public List<DownloadTask> getTasksByAppId(String appId) {
        return list(new LambdaQueryWrapper<DownloadTask>()
                .eq(DownloadTask::getAppId, appId)
                .orderByDesc(DownloadTask::getCreatedAt));
    }

    @Transactional
    public void addTask(DownloadTask task) {
        task.setCreatedAt(LocalDateTime.now());
        task.setUpdatedAt(LocalDateTime.now());
        if (task.getStatus() == null) {
            task.setStatus("pending");
        }
        if (task.getFileSize() == null) {
            task.setFileSize(0L);
        }
        if (task.getDownloadedSize() == null) {
            task.setDownloadedSize(0L);
        }
        save(task);
        log.info("Download task added: {} for app {}", task.getFileName(), task.getAppId());
    }

    @Transactional
    public void updateTaskStatus(String id, String status) {
        DownloadTask task = getById(id);
        if (task != null) {
            task.setStatus(status);
            task.setUpdatedAt(LocalDateTime.now());
            updateById(task);
        }
    }

    @Transactional
    public void updateTaskProgress(String id, Long downloadedSize, Long fileSize) {
        DownloadTask task = getById(id);
        if (task != null) {
            task.setDownloadedSize(downloadedSize);
            task.setFileSize(fileSize);
            task.setUpdatedAt(LocalDateTime.now());
            updateById(task);
        }
    }

    @Transactional
    public void updateTaskError(String id, String errorMessage) {
        DownloadTask task = getById(id);
        if (task != null) {
            task.setErrorMessage(errorMessage);
            task.setStatus("failed");
            task.setUpdatedAt(LocalDateTime.now());
            updateById(task);
        }
    }

    @Transactional
    public void deleteTask(String id) {
        removeById(id);
        log.info("Download task deleted: {}", id);
    }

    public boolean hasActiveDownloads() {
        return count(new LambdaQueryWrapper<DownloadTask>()
                .in(DownloadTask::getStatus, "pending", "downloading", "processing")) > 0;
    }

    @Transactional
    public List<String> pauseAllDownloads() {
        List<DownloadTask> activeTasks = list(new LambdaQueryWrapper<DownloadTask>()
                .in(DownloadTask::getStatus, "pending", "downloading", "processing"));
        List<String> ids = activeTasks.stream().map(DownloadTask::getId).toList();
        for (DownloadTask task : activeTasks) {
            task.setStatus("paused");
            task.setUpdatedAt(LocalDateTime.now());
            updateById(task);
        }
        log.info("Paused {} download tasks", ids.size());
        return ids;
    }

    @Transactional
    public List<String> cancelAllDownloads() {
        List<DownloadTask> activeTasks = list(new LambdaQueryWrapper<DownloadTask>()
                .in(DownloadTask::getStatus, "pending", "downloading", "processing"));
        List<String> ids = activeTasks.stream().map(DownloadTask::getId).toList();
        removeByIds(ids);
        log.info("Cancelled {} download tasks", ids.size());
        return ids;
    }
}
