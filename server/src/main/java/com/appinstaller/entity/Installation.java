package com.appinstaller.entity;

import com.baomidou.mybatisplus.annotation.*;
import lombok.Data;

import java.time.LocalDateTime;

@Data
@TableName("installations")
public class Installation {

    @TableId(type = IdType.ASSIGN_UUID)
    private String id;

    private String taskId;

    private String appId;

    private String appName;

    private String fileName;

    private String status;

    private String errorMessage;

    private LocalDateTime installedAt;

    @TableField(fill = FieldFill.INSERT)
    private LocalDateTime createdAt;

    @TableField(fill = FieldFill.INSERT_UPDATE)
    private LocalDateTime updatedAt;
}
