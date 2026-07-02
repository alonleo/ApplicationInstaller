package com.appinstaller.service;

import com.appinstaller.entity.App;
import com.appinstaller.mapper.AppMapper;
import com.baomidou.mybatisplus.core.conditions.query.LambdaQueryWrapper;
import com.baomidou.mybatisplus.extension.service.impl.ServiceImpl;
import lombok.extern.slf4j.Slf4j;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

import java.time.LocalDateTime;
import java.util.List;

@Slf4j
@Service
public class AppService extends ServiceImpl<AppMapper, App> {

    /**
     * 获取所有应用
     */
    public List<App> getAllApps() {
        return list(new LambdaQueryWrapper<App>().orderByDesc(App::getCreatedAt));
    }

    /**
     * 根据ID获取应用
     */
    public App getAppById(String id) {
        return getById(id);
    }

    /**
     * 根据名称获取应用
     */
    public App getAppByName(String name) {
        if (name == null || name.isEmpty()) {
            return null;
        }
        return getOne(new LambdaQueryWrapper<App>()
                .apply("LOWER(name) = LOWER({0})", name)
                .last("LIMIT 1"));
    }

    /**
     * 添加应用
     */
    @Transactional
    public void addApp(App app) {
        if (app.getName() != null && !app.getName().isEmpty()) {
            app.setName(capitalize(app.getName()));
        }
        if (app.getFileHash() != null) {
            app.setFileHash(stripHashPrefix(app.getFileHash()));
        }
        save(app);
        log.info("App added: {} (v{})", app.getName(), app.getVersion());
    }

    /**
     * 更新应用
     */
    @Transactional
    public boolean updateApp(App app) {
        if (app.getId() == null || getById(app.getId()) == null) {
            return false;
        }
        if (app.getName() != null && !app.getName().isEmpty()) {
            app.setName(capitalize(app.getName()));
        }
        if (app.getFileHash() != null) {
            app.setFileHash(stripHashPrefix(app.getFileHash()));
        }
        boolean result = updateById(app);
        log.info("App updated: {} (v{})", app.getName(), app.getVersion());
        return result;
    }

    /**
     * 删除应用
     */
    @Transactional
    public boolean deleteApp(String id) {
        App app = getById(id);
        if (app == null) {
            return false;
        }
        removeById(id);
        log.info("App deleted: {} ({})", app.getName(), id);
        return true;
    }

    /**
     * 首字母大写
     */
    private String capitalize(String s) {
        if (s == null || s.isEmpty()) {
            return s;
        }
        return s.substring(0, 1).toUpperCase() + s.substring(1);
    }

    /**
     * 去除哈希前缀
     */
    private String stripHashPrefix(String hash) {
        if (hash == null || hash.isEmpty()) {
            return hash;
        }
        String lower = hash.toLowerCase();
        String[] prefixes = {
            "sha256:", "sha1:", "sha512:", "sha384:", "md5:",
            "sha3-256:", "sha3-384:", "sha3-512:",
            "sha3_256:", "sha3_384:", "sha3_512:",
            "blake2b:", "blake2s:",
            "sha256：", "sha1：", "sha512：", "sha384：", "md5：",
            "sha3-256：", "sha3-384：", "sha3-512：",
            "sha3_256：", "sha3_384：", "sha3_512：",
            "blake2b：", "blake2s："
        };
        for (String prefix : prefixes) {
            if (lower.startsWith(prefix)) {
                return hash.substring(prefix.length()).trim();
            }
        }
        return hash.trim();
    }

    /**
     * 合并导入的应用数据
     */
    public App mergeAppData(App existing, App imported) {
        App result = new App();
        result.setId(existing.getId());
        result.setCreatedAt(existing.getCreatedAt());

        // 字符串字段：仅在非空且不同时覆盖
        result.setName(existing.getName());
        result.setVersion(nonEmptyOrDefault(imported.getVersion(), existing.getVersion()));
        result.setDownloadUrl(nonEmptyOrDefault(imported.getDownloadUrl(), existing.getDownloadUrl()));
        result.setCategory(nonEmptyOrDefault(imported.getCategory(), existing.getCategory()));
        result.setPlatform(nonEmptyOrDefault(imported.getPlatform(), existing.getPlatform()));
        result.setDescription(nonEmptyOrDefault(imported.getDescription(), existing.getDescription()));
        result.setIconUrl(nonEmptyOrDefault(imported.getIconUrl(), existing.getIconUrl()));
        result.setAuthor(nonEmptyOrDefault(imported.getAuthor(), existing.getAuthor()));
        result.setHomepageUrl(nonEmptyOrDefault(imported.getHomepageUrl(), existing.getHomepageUrl()));
        result.setSilentArgs(nonEmptyOrDefault(imported.getSilentArgs(), existing.getSilentArgs()));
        result.setDownloadType(nonEmptyOrDefault(imported.getDownloadType(), existing.getDownloadType()));
        result.setDownloadDir(nonEmptyOrDefault(imported.getDownloadDir(), existing.getDownloadDir()));
        result.setInstallDir(nonEmptyOrDefault(imported.getInstallDir(), existing.getInstallDir()));

        // 文件哈希处理
        if (imported.getFileHash() != null && !imported.getFileHash().isEmpty()) {
            result.setFileHash(stripHashPrefix(imported.getFileHash()));
        } else {
            result.setFileHash(existing.getFileHash());
        }

        // 文件大小
        result.setFileSize(imported.getFileSize() != null ? imported.getFileSize() : existing.getFileSize());

        result.setUpdatedAt(LocalDateTime.now());
        return result;
    }

    private String nonEmptyOrDefault(String value, String defaultValue) {
        if (value != null && !value.isEmpty()) {
            return value;
        }
        return defaultValue;
    }
}
