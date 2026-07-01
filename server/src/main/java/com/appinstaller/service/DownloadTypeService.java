package com.appinstaller.service;

import com.appinstaller.entity.DownloadType;
import com.appinstaller.mapper.DownloadTypeMapper;
import com.baomidou.mybatisplus.extension.service.impl.ServiceImpl;
import lombok.extern.slf4j.Slf4j;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

import java.util.List;

@Slf4j
@Service
public class DownloadTypeService extends ServiceImpl<DownloadTypeMapper, DownloadType> {

    public List<DownloadType> getAllDownloadTypes() {
        return list();
    }

    @Transactional
    public void addDownloadType(DownloadType downloadType) {
        save(downloadType);
        log.info("Download type added: {}", downloadType.getName());
    }

    @Transactional
    public void updateDownloadType(DownloadType downloadType) {
        updateById(downloadType);
        log.info("Download type updated: {}", downloadType.getName());
    }

    @Transactional
    public void deleteDownloadType(String name) {
        removeById(name);
        log.info("Download type deleted: {}", name);
    }
}
