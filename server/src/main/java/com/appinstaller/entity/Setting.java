package com.appinstaller.entity;

import com.baomidou.mybatisplus.annotation.*;
import lombok.Data;

import java.time.LocalDateTime;

@Data
@TableName("settings")
public class Setting {

    @TableId(type = IdType.INPUT)
    @TableField("setting_key")
    private String key;

    @TableField("setting_value")
    private String value;

    @TableField(fill = FieldFill.INSERT_UPDATE)
    private LocalDateTime updatedAt;
}
