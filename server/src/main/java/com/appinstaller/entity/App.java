package com.appinstaller.entity;

import com.baomidou.mybatisplus.annotation.*;
import lombok.Data;

import java.time.LocalDateTime;

@Data
@TableName("apps")
public class App {

    @TableId(type = IdType.ASSIGN_UUID)
    private String id;

    private String name;

    private String version;

    private String downloadUrl;

    private String description;

    private String iconUrl;

    private Long fileSize;

    private String category;

    private String author;

    private String homepageUrl;

    private String fileHash;

    private String silentArgs;

    private String platform;

    private String downloadType;

    private String downloadDir;

    private String installDir;

    @TableField(fill = FieldFill.INSERT)
    private LocalDateTime createdAt;

    @TableField(fill = FieldFill.INSERT_UPDATE)
    private LocalDateTime updatedAt;
}
