package com.appinstaller.service;

import com.appinstaller.entity.CustomLanguage;
import com.appinstaller.mapper.CustomLanguageMapper;
import com.baomidou.mybatisplus.extension.service.impl.ServiceImpl;
import lombok.extern.slf4j.Slf4j;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

import java.time.LocalDateTime;
import java.util.List;

@Slf4j
@Service
public class CustomLanguageService extends ServiceImpl<CustomLanguageMapper, CustomLanguage> {

    public List<CustomLanguage> getAllLanguages() {
        return list();
    }

    public CustomLanguage getLanguageByCode(String code) {
        return getById(code);
    }

    @Transactional
    public void saveLanguage(CustomLanguage language) {
        language.setCreatedAt(LocalDateTime.now());
        language.setUpdatedAt(LocalDateTime.now());
        saveOrUpdate(language);
        log.info("Language saved: {} ({})", language.getName(), language.getCode());
    }

    @Transactional
    public void deleteLanguage(String code) {
        removeById(code);
        log.info("Language deleted: {}", code);
    }
}
