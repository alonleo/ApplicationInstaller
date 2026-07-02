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
import java.util.Map;
import java.util.Set;
import java.util.stream.Collectors;

@Slf4j
@Service
public class InstallationService extends ServiceImpl<InstallationMapper, Installation> {

    public List<Installation> getAllInstallations() {
        return list(new LambdaQueryWrapper<Installation>().orderByDesc(Installation::getCreatedAt));
    }

    public Installation getByTaskId(String taskId) {
        return getOne(new LambdaQueryWrapper<Installation>().eq(Installation::getTaskId, taskId));
    }

    public Map<String, Installation> getByTaskIds(Set<String> taskIds) {
        if (taskIds == null || taskIds.isEmpty()) {
            return java.util.Collections.emptyMap();
        }
        List<Installation> installations = list(new LambdaQueryWrapper<Installation>()
                .in(Installation::getTaskId, taskIds));
        return installations.stream()
                .collect(Collectors.toMap(Installation::getTaskId, i -> i, (a, b) -> a));
    }

    @Transactional
    public void addInstallation(Installation installation) {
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
