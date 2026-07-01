package com.appinstaller.entity;

import com.baomidou.mybatisplus.annotation.*;
import lombok.Data;

import java.time.LocalDateTime;

@Data
@TableName("custom_languages")
public class CustomLanguage {

    @TableId(type = IdType.INPUT)
    private String code;

    private String name;

    private String data;

    @TableField(fill = FieldFill.INSERT)
    private LocalDateTime createdAt;

    @TableField(fill = FieldFill.INSERT_UPDATE)
    private LocalDateTime updatedAt;
}
