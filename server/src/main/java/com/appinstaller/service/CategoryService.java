package com.appinstaller.service;

import com.appinstaller.entity.Category;
import com.appinstaller.mapper.CategoryMapper;
import com.baomidou.mybatisplus.extension.service.impl.ServiceImpl;
import lombok.extern.slf4j.Slf4j;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

import java.time.LocalDateTime;
import java.util.List;

@Slf4j
@Service
public class CategoryService extends ServiceImpl<CategoryMapper, Category> {

    public List<Category> getAllCategories() {
        return list();
    }

    @Transactional
    public void addCategory(Category category) {
        category.setCreatedAt(LocalDateTime.now());
        category.setUpdatedAt(LocalDateTime.now());
        save(category);
        log.info("Category added: {}", category.getName());
    }

    @Transactional
    public void updateCategory(Category category) {
        category.setUpdatedAt(LocalDateTime.now());
        updateById(category);
        log.info("Category updated: {}", category.getName());
    }

    @Transactional
    public void deleteCategory(String id) {
        removeById(id);
        log.info("Category deleted: {}", id);
    }
}
