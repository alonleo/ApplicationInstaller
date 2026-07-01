package com.appinstaller.entity;

import com.baomidou.mybatisplus.annotation.*;
import lombok.Data;

import java.time.LocalDateTime;

@Data
@TableName("download_tasks")
public class DownloadTask {

    @TableId(type = IdType.ASSIGN_UUID)
    private String id;

    private String appId;

    private String url;

    private String fileName;

    private Long fileSize;

    private Long downloadedSize;

    private String status;

    private String errorMessage;

    @TableField(fill = FieldFill.INSERT)
    private LocalDateTime createdAt;

    @TableField(fill = FieldFill.INSERT_UPDATE)
    private LocalDateTime updatedAt;
}
