package com.appinstaller.service;

import com.appinstaller.entity.Installation;
import com.appinstaller.mapper.InstallationMapper;
import com.baomidou.mybatisplus.core.conditions.query.LambdaQueryWrapper;
import com.baomidou.mybatisplus.extension.service.impl.ServiceImpl;
import lombok.extern.slf4j.Slf4j;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

import java.time.LocalDateTime;
import java.util.List;

@Slf4j
@Service
public class InstallationService extends ServiceImpl<InstallationMapper, Installation> {

    public List<Installation> getAllInstallations() {
        return list(new LambdaQueryWrapper<Installation>().orderByDesc(Installation::getCreatedAt));
    }

    public Installation getByTaskId(String taskId) {
        return getOne(new LambdaQueryWrapper<Installation>().eq(Installation::getTaskId, taskId));
    }

    @Transactional
    public void addInstallation(Installation installation) {
        installation.setCreatedAt(LocalDateTime.now());
        installation.setUpdatedAt(LocalDateTime.now());
        if (installation.getStatus() == null) {
            installation.setStatus("pending");
        }
        save(installation);
        log.info("Installation added: {} for task {}", installation.getAppName(), installation.getTaskId());
    }

    @Transactional
    public void updateStatus(String id, String status) {
        Installation installation = getById(id);
        if (installation != null) {
            installation.setStatus(status);
            installation.setUpdatedAt(LocalDateTime.now());
            if ("completed".equals(status)) {
                installation.setInstalledAt(LocalDateTime.now());
            }
            updateById(installation);
        }
    }

    @Transactional
    public void deleteByTaskId(String taskId) {
        remove(new LambdaQueryWrapper<Installation>().eq(Installation::getTaskId, taskId));
    }

    @Transactional
    public void deleteByIds(List<String> ids) {
        removeByIds(ids);
    }
}
