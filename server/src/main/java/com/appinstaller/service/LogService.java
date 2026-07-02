package com.appinstaller.service;

import com.appinstaller.entity.Log;
import com.appinstaller.mapper.LogMapper;
import com.baomidou.mybatisplus.core.conditions.query.LambdaQueryWrapper;
import com.baomidou.mybatisplus.extension.plugins.pagination.Page;
import com.baomidou.mybatisplus.extension.service.impl.ServiceImpl;
import lombok.extern.slf4j.Slf4j;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

import java.util.List;

@Slf4j
@Service
public class LogService extends ServiceImpl<LogMapper, Log> {

    public List<Log> getLogs(int limit) {
        int safeLimit = Math.max(1, Math.min(limit, 1000));
        Page<Log> page = new Page<>(1, safeLimit);
        return page(page, new LambdaQueryWrapper<Log>().orderByDesc(Log::getCreatedAt)).getRecords();
    }

    @Transactional
    public void addLog(String level, String message, String module) {
        Log logEntry = new Log();
        logEntry.setLevel(level);
        logEntry.setMessage(message);
        logEntry.setModule(module);
        save(logEntry);
    }

    @Transactional
    public void clearLogs() {
        remove(new LambdaQueryWrapper<>());
        log.info("Logs cleared");
    }
}
