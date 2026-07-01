package com.appinstaller.mapper;

import com.appinstaller.entity.App;
import com.baomidou.mybatisplus.core.mapper.BaseMapper;
import org.apache.ibatis.annotations.Mapper;
import org.apache.ibatis.annotations.Param;
import org.apache.ibatis.annotations.Select;

@Mapper
public interface AppMapper extends BaseMapper<App> {

    @Select("SELECT * FROM apps WHERE LOWER(name) = LOWER(#{name}) LIMIT 1")
    App selectByName(@Param("name") String name);
}
