package com.appinstaller.entity;

import com.baomidou.mybatisplus.annotation.*;
import lombok.Data;

import java.time.LocalDateTime;

@Data
@TableName("settings")
public class Setting {

    @TableId(type = IdType.INPUT)
    private String key;

    private String value;

    @TableField(fill = FieldFill.INSERT_UPDATE)
    private LocalDateTime updatedAt;
}
