package com.appinstaller.entity;

import com.baomidou.mybatisplus.annotation.*;
import lombok.Data;

import java.time.LocalDateTime;

@Data
@TableName("logs")
public class Log {

    @TableId(type = IdType.AUTO)
    private Long id;

    private String level;

    private String message;

    private String module;

    @TableField(fill = FieldFill.INSERT)
    private LocalDateTime createdAt;
}
