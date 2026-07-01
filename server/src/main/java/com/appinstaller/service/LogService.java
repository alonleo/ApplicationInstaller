package com.appinstaller.service;

import com.appinstaller.entity.Log;
import com.appinstaller.mapper.LogMapper;
import com.baomidou.mybatisplus.core.conditions.query.LambdaQueryWrapper;
import com.baomidou.mybatisplus.extension.service.impl.ServiceImpl;
import lombok.extern.slf4j.Slf4j;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

import java.time.LocalDateTime;
import java.util.List;

@Slf4j
@Service
public class LogService extends ServiceImpl<LogMapper, Log> {

    public List<Log> getLogs(int limit) {
        return list(new LambdaQueryWrapper<Log>()
                .orderByDesc(Log::getCreatedAt)
                .last("LIMIT " + limit));
    }

    @Transactional
    public void addLog(String level, String message, String module) {
        Log logEntry = new Log();
        logEntry.setLevel(level);
        logEntry.setMessage(message);
        logEntry.setModule(module);
        logEntry.setCreatedAt(LocalDateTime.now());
        save(logEntry);
    }

    @Transactional
    public void clearLogs() {
        remove(new LambdaQueryWrapper<>());
        log.info("Logs cleared");
    }
}
