package com.appinstaller.entity;

import com.baomidou.mybatisplus.annotation.*;
import lombok.Data;

@Data
@TableName("download_types")
public class DownloadType {

    @TableId(type = IdType.INPUT)
    private String name;

    private String description;

    private String color;

    private String installTool;

    private String installArgs;
}
