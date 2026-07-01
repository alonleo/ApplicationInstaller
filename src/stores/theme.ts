import { defineStore } from "pinia";
import { ref, computed, type ComputedRef, type Ref } from "vue";
import zhCnLocale from "element-plus/dist/locale/zh-cn.mjs";
import enLocale from "element-plus/dist/locale/en.mjs";
import jaLocale from "element-plus/dist/locale/ja.mjs";
import { invoke } from "@tauri-apps/api/core";

// Type for i18n translation data (nested key-value pairs)
interface I18nData {
  [key: string]: string | I18nData;
}

// Type for a language entry in seed data
interface SeedLanguageEntry {
  name: string;
  data: I18nData;
}

// Type for a locale option
interface LocaleOption {
  value: string;
  label: string;
}

// Type for language entries returned from the database
interface DbLanguage {
  code: string;
  name: string;
  data: string; // JSON string
}

// Type for app settings returned from the database
interface AppSettings {
  theme?: string;
  language?: string;
  window_width?: string;
  window_height?: string;
  [key: string]: unknown;
}

// Seed data for built-in languages — used to populate the database on first startup
// eslint-disable-next-line @typescript-eslint/no-explicit-any
const seedData: Record<string, SeedLanguageEntry> = {
  "zh-CN": {
    name: "中文 (简体)",
    data: {
      common: {
        cancel: "取消",
        save: "保存",
        add: "添加",
        edit: "编辑",
        delete: "删除",
        refresh: "刷新",
        clear: "清空",
        search: "搜索",
        select: "选择",
        open: "打开",
        retry: "重试",
        confirm: "确定",
        optional: "可选",
        close: "关闭",
        minimize: "最小化",
        maximize: "最大化",
        saveFailed: "保存设置失败",
        selectDir: "选择目录",
        required: "是必填项",
        selectAll: "全选",
      },
      sidebar: {
        projects: "项目",
        home: "首页",
        operations: "操作",
        downloads: "下载",
        install: "安装",
        data: "数据",
        logs: "日志",
        settings: "设置",
      },
      titleBar: {
        projects: "项目",
        home: "首页",
        downloads: "下载",
        install: "安装",
        settings: "设置",
        logs: "日志",
        dataManage: "数据",
        default: "Application Installer",
      },
      category: {
        all: "全部分类",
        browser: "浏览器",
        editor: "编辑器",
        media: "媒体",
        utility: "工具",
        game: "游戏",
        other: "其他",
      },
      categoryManage: {
        manageTitle: "分类管理",
        addCategory: "添加分类",
        editCategory: "编辑分类",
        nameColumn: "分类名称",
        descriptionColumn: "描述",
        nameLabel: "分类名称",
        descriptionLabel: "描述",
        namePlaceholder: "请输入分类名称",
        descriptionPlaceholder: "请输入分类描述",
        nameRequired: "分类名称不能为空",
        added: "分类已添加",
        updated: "分类已更新",
        deleted: "分类已删除",
        deleteConfirm: "确定要删除分类「{name}」吗？",
        deleteFailed: "删除分类失败",
        displayAs: "界面显示为",
        colorLabel: "标识颜色",
      },
      configManage: {
        manageTitle: "配置管理",
        categoriesTab: "分类管理",
        downloadTypesTab: "下载类型管理",
      },
      platform: {
        windows: "Windows",
        macos: "macOS",
        linux: "Linux",
        all: "全平台",
      },

      home: {
        title: "应用程序",
        searchPlaceholder: "搜索应用...",
        addApp: "添加应用",
        empty: "暂无应用程序，点击上方按钮添加",
        noResults: "未找到匹配的应用程序",
        editApp: "编辑应用",
        addAppTitle: "添加应用",
        deleteConfirm: '确定要删除 "{name}" 吗？',
        appName: "应用名称",
        version: "版本号",
        category: "分类",
        downloadUrl: "下载URL",
        description: "描述",
        iconUrl: "图标URL",
        namePlaceholder: "例如：Chrome",
        versionPlaceholder: "1.0.0",
        urlPlaceholder: "https://example.com/app.exe",
        descPlaceholder: "应用描述（可选）",
        fillRequired: "请填写必填字段",
        appUpdated: "应用已更新",
        appAdded: "应用已添加",
        appDeleted: "应用已删除",
        downloadAdded: "下载任务已添加",
        downloadFailed: "添加下载失败",
        deleteFailed: "删除失败",
        selectAll: "全选",
        deselectAll: "取消全选",
        selectedCount: "已选择 {count} 项",
        batchDownload: "批量下载",
        batchDelete: "批量删除",
        batchSetDirs: "批量设置目录",
        clearSelection: "清除选择",
        batchDownloadResult: "下载完成：{success} 成功，{failed} 失败",
        batchDownloadSuccess: "已成功下载 {count} 个应用",
        batchDeleteConfirm: "确定要删除选中的 {count} 个应用吗？",
        batchDeleteSuccess: "已成功删除 {count} 个应用",
        batchDirTitle: "批量设置下载和安装目录",
        batchDirHint: "正在为 {count} 个应用设置目录",
        batchSetDir: "设置目录",
        batchDirNoChange: "请至少选择一个目录进行设置",
        batchDirSuccess: "已成功更新 {count} 个应用的目录设置",
        downloadConfirmTitle: "确认下载",
        jumpToDownloadConfirm: "下载已添加，是否要跳转到下载模块？",
        stayHere: "留在此页",
        goToDownloads: "前往操作",
        downloadTasks: "下载任务",
      },
      download: {
        title: "下载",
        openFolder: "打开下载目录",
        refresh: "刷新",
        empty: "暂无下载任务",
        cancelConfirm: "确定要取消此下载吗？",
        cancelled: "下载已取消",
        folderError: "打开文件夹失败",
        fileError: "打开文件失败",
        retrying: "正在重试下载...",
        retryError: "重试失败",
        completedToast: "下载完成: {name}",
        failedToast: "下载失败: {name} - {error}",
        deleteFailed: "删除任务失败",
        desktopOnly: "此功能仅在桌面应用中可用",
      },
      dataManage: {
        title: "数据",
        searchPlaceholder: "搜索应用...",
        addApp: "添加应用",
        refresh: "刷新",
        empty: "暂无应用程序，点击上方按钮添加",
        editApp: "编辑应用",
        addAppTitle: "添加应用",
        nameColumn: "应用名称",
        versionColumn: "版本",
        categoryColumn: "分类",
        platformColumn: "平台",
        fileSizeColumn: "文件大小",
        createdAtColumn: "创建时间",
        actionsColumn: "操作",
        recordCount: "共 {count} 条记录",
        formAppName: "应用名称",
        formVersion: "版本号",
        formPlatform: "平台",
        formCategory: "分类",
        formDownloadUrl: "下载URL",
        formDescription: "描述",
        formAuthor: "作者",
        formHomepageUrl: "官网URL",
        formIconUrl: "图标URL",
        formIcon: "图标",
        formFileHash: "文件校验 (SHA256)",
        formSilentArgs: "静默安装参数",
        formDownloadType: "下载类型",
        formDownloadDir: "下载目录",
        formInstallDir: "安装目录",
        useDefault: "使用默认目录",
        downloadTypeColumn: "类型",
        namePlaceholder: "例如：Chrome",
        versionPlaceholder: "1.0.0",
        urlPlaceholder: "https://example.com/app.exe",
        descPlaceholder: "应用描述（可选）",
        optional: "可选",
        silentPlaceholder: "例如：/S /silent",
        fillRequired: "请填写必填字段（名称、版本、下载URL）",
        appUpdated: "应用已更新",
        appAdded: "应用已添加",
        appDeleted: "应用已删除",
        deleteConfirm: '确定要删除应用 "{name}" (v{version}) 吗？',
        deleteFailed: "删除失败",
        exportApps: "导出数据",
        importApps: "导入数据",
        exportSuccess: "应用数据已导出",
        importSuccess: "成功导入 {imported} 个，更新 {updated} 个",
        importConfirm: "确定要导入应用数据吗？",
        importError: "导入失败",
        importSelectHint: "请选择要导入的数据文件类型",
        importAsJson: "导入 JSON 文件",
        importAsXlsx: "导入 XLSX 文件",
        exportNoSelection: "您没有选择任何应用，是否导出全部应用？",
        template: "模板",
        templateHint: "下载模板文件以了解数据结构",
        exportAsJson: "导出为 JSON",
        exportAsXlsx: "导出为 XLSX",
        templateJson: "JSON 模板",
        templateXlsx: "XLSX 模板",
        templateDownloaded: "模板已下载",
        exportFieldSelectTitle: "选择导出字段",
        exportFieldSelectHint: "请选择要导出的数据字段：",
        exportSelectHint: "请选择要导出的格式",
        loadLocalFile: "加载本地文件",
        exclusionRules: "排除规则",
        exclusionRulesHint: "输入要排除的文本，用逗号分隔（如：x64, setup）",
        exclusionRulesPlaceholder: "x64, setup, install",
        caseSensitive: "区分大小写",
        namePreview: "名称预览",
      },
      log: {
        title: "日志",
        refresh: "刷新",
        clear: "清空",
        empty: "暂无日志",
        clearConfirm: "确定要清空所有日志吗？",
        cleared: "日志已清空",
        clearFailed: "清空失败",
      },
      operation: {
        title: "操作",
      },
      settings: {
        title: "设置",
        basicSettings: "基本设置",
        appSettings: "应用设置",
        downloadDir: "下载目录",
        installDir: "安装目录",
        select: "选择",
        maxConcurrent: "最大并发下载数",
        speedLimit: "下载速度限制 (KB/s)",
        unlimited: "0 表示不限速",
        downloadThreads: "每文件下载线程数",
        threadsHint: "增加线程数可加速大文件下载，建议1-8",
        autoCheckUpdates: "自动检查更新",
        language: "语言",
        theme: "主题",
        dark: "深色模式",
        light: "浅色模式",
        system: "跟随系统",
        langZh: "简体中文",
        langEn: "英文",
        langJa: "日文",
        langDirHint: "自定义语言文件目录",
        windowSize: "初始窗口尺寸",
        windowWidth: "窗口宽度",
        windowHeight: "窗口高度",
        nameExclusionRules: "排除规则",
        nameExclusionRulesHint:
          "输入要排除的文本，用逗号分隔（如: x64, setup）",
        nameExclusionRulesPlaceholder: "x64, x86, setup, install",
        nameExclusionCaseSensitive: "区分大小写",
        nameRemoveSpaces: "去除名称空格",
        showJumpDownloadConfirm: "下载时询问是否跳转",
        showExitDownloadConfirm: "退出时询问下载任务处理",
        serverSettings: "服务端设置",
        useServerStorage: "使用服务端存储",
        useServerStorageHint: "开启后，持久化数据将保存到服务端数据库",
        serverUrl: "服务端地址",
        serverUrlPlaceholder: "http://localhost:8080/api",
        testConnection: "测试连接",
        connected: "已连接",
        disconnected: "未连接",
        connectionSuccess: "连接成功",
        connectionFailed: "连接失败",
        syncStatus: "同步状态",
        online: "在线",
        offline: "离线",
        lastSync: "上次同步",
        pendingChanges: "{count} 个待同步更改",
        syncNow: "立即同步",
        syncSuccess: "同步成功",
        syncFailed: "同步失败",
      },
      exitConfirm: {
        title: "退出确认",
        hasActiveDownloads: "当前有 {count} 个正在下载的任务",
        message: "请选择如何处理这些下载任务：",
        pauseAll: "暂停所有下载",
        clearAll: "清除所有下载",
        cancel: "取消",
        pauseSuccess: "已暂停所有下载任务",
        clearSuccess: "已清除所有下载任务",
      },
      install: {
        install: "安装",
        installSelected: "安装选中",
        selectAll: "全选",
        empty: "没有已下载完成的应用",
        downloaded: "下载时间",
        installed: "已安装",
        installSuccess: "{name} 安装程序已启动",
        installFailed: "{name} 安装失败",
        batchSuccess: "已成功安装 {count} 个应用",
        batchFailed: "批量安装失败",
        totalCount: "共 {count} 项",
        installOptions: "安装选项",
        createShortcut: "创建桌面快捷方式",
        createShortcutHint: "在桌面创建一个快捷方式图标",
        addToPath: "添加到系统环境变量 PATH",
        addToPathHint: "将安装目录添加到系统 PATH 环境变量中",
        extractTo: "解压到目录",
        launchInstaller: "启动安装程序",
        batchInstallTitle: "批量安装",
        batchAppsCount: "共 {count} 个应用",
        deleteSelected: "删除选中",
        deleteConfirm: "确定要删除选中的 {count} 个应用吗？",
        deleteFiles: "同时删除下载目录中的文件",
        deleteSuccess: "已成功删除 {deleted} 个任务，删除文件 {files} 个",
        deleteFailed: "删除失败",
      },
      appCard: {
        download: "下载",
        noDescription: "暂无描述",
        downloadType: "类型",
      },
      iconUploader: {
        dropHint: "拖拽图片到此处，或点击选择",
        urlPlaceholder: "或输入图片URL地址",
        uploadTab: "本地图片",
        urlTab: "图片URL",
      },
      downloadItem: {
        downloading: "下载中",
        paused: "已暂停",
        completed: "已完成",
        failed: "失败",
        cancelled: "已取消",
        pending: "等待中",
        processing: "处理中",
        pause: "暂停",
        resume: "继续",
        openFile: "打开文件",
        retry: "重试",
        cancel: "取消",
        unknownSize: "未知大小",
      },
      downloadType: {
        title: "下载类型管理",
        allTypes: "全部类型",
        addType: "添加类型",
        editType: "编辑类型",
        typeName: "类型名称",
        descriptionName: "描述",
        descPlaceholder: "请输入描述",
        addSuccess: "类型已添加",
        updateSuccess: "类型已更新",
        deleteConfirm: '确定要删除下载类型 "{name}" 吗？',
        deleteSuccess: "类型已删除",
      },
      languageEdit: {
        createTitle: "创建语言",
        langName: "语言名称",
        langNamePlaceholder: "请输入语言名称",
        langCode: "语言代码",
        editHint: "编辑下方每个文本对应的翻译内容",
        nameRequired: "语言名称不能为空",
        saveSuccess: "语言已保存",
        editTitle: "编辑语言",
        deleteConfirm: "确定要删除语言「{name}」吗？",
        deleteSuccess: "语言已删除",
        manageTitle: "语言管理",
        manageAdd: "添加语言",
        manageEdit: "编辑语言",
        manageDelete: "删除语言",
        codeColumn: "语言代码",
        nameColumn: "语言名称",
        deleteLangConfirm: "确定要删除语言「{name}」吗？",
      },
    },
  },
  "en-US": {
    name: "English (US)",
    data: {
      common: {
        cancel: "Cancel",
        save: "Save",
        add: "Add",
        edit: "Edit",
        delete: "Delete",
        refresh: "Refresh",
        clear: "Clear",
        search: "Search",
        select: "Select",
        open: "Open",
        retry: "Retry",
        confirm: "Confirm",
        optional: "Optional",
        close: "Close",
        minimize: "Minimize",
        maximize: "Maximize",
        saveFailed: "Failed to save settings",
        required: " is required",
        selectAll: "Select All",
      },
      sidebar: {
        projects: "Projects",
        home: "Home",
        operations: "Operations",
        install: "Install",
        data: "Data",
        logs: "Logs",
        settings: "Settings",
      },
      titleBar: {
        projects: "Projects",
        home: "Home",
        downloads: "Downloads",
        install: "Install",
        settings: "Settings",
        logs: "Logs",
        dataManage: "Data",
        default: "Application Installer",
      },
      category: {
        all: "All Categories",
        browser: "Browser",
        editor: "Editor",
        media: "Media",
        utility: "Utility",
        game: "Game",
        other: "Other",
      },
      categoryManage: {
        manageTitle: "Category Management",
        addCategory: "Add Category",
        editCategory: "Edit Category",
        nameColumn: "Category Name",
        descriptionColumn: "Description",
        nameLabel: "Category Name",
        descriptionLabel: "Description",
        namePlaceholder: "Enter category name",
        descriptionPlaceholder: "Enter category description",
        nameRequired: "Category name cannot be empty",
        added: "Category added",
        updated: "Category updated",
        deleted: "Category deleted",
        deleteConfirm: 'Are you sure you want to delete category "{name}"?',
        deleteFailed: "Failed to delete category",
        displayAs: "Displayed as",
        colorLabel: "Color",
      },
      configManage: {
        manageTitle: "Configuration Management",
        categoriesTab: "Category Management",
        downloadTypesTab: "Download Type Management",
      },
      platform: {
        windows: "Windows",
        macos: "macOS",
        linux: "Linux",
        all: "All Platforms",
      },

      home: {
        title: "Applications",
        searchPlaceholder: "Search apps...",
        addApp: "Add Application",
        empty: "No applications yet, click the button above to add",
        noResults: "No matching applications found",
        editApp: "Edit Application",
        addAppTitle: "Add Application",
        deleteConfirm: 'Are you sure you want to delete "{name}"?',
        appName: "Application Name",
        version: "Version",
        category: "Category",
        downloadUrl: "Download URL",
        description: "Description",
        iconUrl: "Icon URL",
        namePlaceholder: "e.g. Chrome",
        versionPlaceholder: "1.0.0",
        urlPlaceholder: "https://example.com/app.exe",
        descPlaceholder: "App description (optional)",
        fillRequired: "Please fill in required fields",
        appUpdated: "Application updated",
        appAdded: "Application added",
        appDeleted: "Application deleted",
        downloadAdded: "Download task added",
        downloadFailed: "Failed to add download",
        deleteFailed: "Failed to delete",
        selectAll: "Select All",
        deselectAll: "Deselect All",
        selectedCount: "Selected {count} items",
        batchDownload: "Batch Download",
        batchDelete: "Batch Delete",
        batchSetDirs: "Batch Set Directories",
        clearSelection: "Clear Selection",
        batchDownloadResult:
          "Download complete: {success} succeeded, {failed} failed",
        batchDownloadSuccess: "Successfully downloaded {count} apps",
        batchDeleteConfirm:
          "Are you sure you want to delete the selected {count} apps?",
        batchDeleteSuccess: "Successfully deleted {count} apps",
        batchDirTitle: "Batch Set Download & Install Directories",
        batchDirHint: "Setting directories for {count} apps",
        batchSetDir: "Set Directory",
        batchDirNoChange: "Please select at least one directory to set",
        batchDirSuccess: "Successfully updated directories for {count} apps",
        downloadConfirmTitle: "Confirm Download",
        jumpToDownloadConfirm: "Download added, jump to download module?",
        stayHere: "Stay here",
        goToDownloads: "Go to Operations",
        downloadTasks: "Download Tasks",
      },
      download: {
        title: "Downloads",
        openFolder: "Open Download Folder",
        refresh: "Refresh",
        empty: "No download tasks",
        cancelConfirm: "Are you sure you want to cancel this download?",
        cancelled: "Download cancelled",
        folderError: "Failed to open folder",
        fileError: "Failed to open file",
        retrying: "Retrying download...",
        retryError: "Retry failed",
        completedToast: "Download complete: {name}",
        failedToast: "Download failed: {name} - {error}",
        deleteFailed: "Failed to delete task",
        desktopOnly: "This feature is only available in the desktop app",
      },
      dataManage: {
        title: "Data",
        searchPlaceholder: "Search apps...",
        addApp: "Add Application",
        refresh: "Refresh",
        empty: "No applications yet, click the button above to add",
        editApp: "Edit Application",
        addAppTitle: "Add Application",
        nameColumn: "Application Name",
        versionColumn: "Version",
        categoryColumn: "Category",
        platformColumn: "Platform",
        fileSizeColumn: "File Size",
        createdAtColumn: "Created At",
        actionsColumn: "Actions",
        recordCount: "Total {count} records",
        formAppName: "Application Name",
        formVersion: "Version",
        formPlatform: "Platform",
        formCategory: "Category",
        formDownloadUrl: "Download URL",
        formDescription: "Description",
        formAuthor: "Author",
        formHomepageUrl: "Website URL",
        formIconUrl: "Icon URL",
        formIcon: "Icon",
        formFileHash: "File Hash (SHA256)",
        formSilentArgs: "Silent Install Args",
        formDownloadType: "Download Type",
        formDownloadDir: "Download Directory",
        formInstallDir: "Install Directory",
        useDefault: "Use Default Directory",
        downloadTypeColumn: "Type",
        namePlaceholder: "e.g. Chrome",
        versionPlaceholder: "1.0.0",
        urlPlaceholder: "https://example.com/app.exe",
        descPlaceholder: "App description (optional)",
        optional: "Optional",
        silentPlaceholder: "e.g. /S /silent",
        fillRequired:
          "Please fill in required fields (name, version, download URL)",
        appUpdated: "Application updated",
        appAdded: "Application added",
        appDeleted: "Application deleted",
        deleteConfirm: 'Are you sure you want to delete "{name}" (v{version})?',
        deleteFailed: "Failed to delete",
        exportApps: "Export",
        importApps: "Import",
        exportSuccess: "Data exported successfully",
        importSuccess: "Imported {imported}, updated {updated}",
        importConfirm: "Are you sure you want to import app data?",
        importError: "Import failed",
        importSelectHint: "Select the data file type to import",
        importAsJson: "Import JSON File",
        importAsXlsx: "Import XLSX File",
        exportNoSelection: "No apps selected. Export all apps?",
        template: "Template",
        templateHint:
          "Download a template file to understand the data structure",
        exportAsJson: "Export as JSON",
        exportAsXlsx: "Export as XLSX",
        templateJson: "JSON Template",
        templateXlsx: "XLSX Template",
        templateDownloaded: "Template downloaded",
        exportFieldSelectTitle: "Select Export Fields",
        exportFieldSelectHint: "Select the fields you want to export:",
        exportSelectHint: "Select export format",
        loadLocalFile: "Load Local File",
        exclusionRules: "Exclusion Rules",
        exclusionRulesHint:
          "Enter text to exclude, comma separated (e.g.: x64, setup)",
        exclusionRulesPlaceholder: "x64, setup, install",
        caseSensitive: "Case Sensitive",
        namePreview: "Name Preview",
      },
      log: {
        title: "Log",
        refresh: "Refresh",
        clear: "Clear",
        empty: "No logs",
        clearConfirm: "Are you sure you want to clear all logs?",
        cleared: "Logs cleared",
        clearFailed: "Failed to clear logs",
      },
      operation: {
        title: "Operations",
      },
      settings: {
        title: "Settings",
        basicSettings: "Basic Settings",
        appSettings: "Application Settings",
        downloadDir: "Download Directory",
        installDir: "Install Directory",
        select: "Select",
        maxConcurrent: "Max Concurrent Downloads",
        speedLimit: "Download Speed Limit (KB/s)",
        unlimited: "0 means unlimited",
        downloadThreads: "Download Threads Per File",
        threadsHint:
          "More threads speed up large file downloads, recommended 1-8",
        autoCheckUpdates: "Auto Check Updates",
        language: "Language",
        theme: "Theme",
        dark: "Dark Mode",
        light: "Light Mode",
        system: "Follow System",
        langZh: "Simplified Chinese",
        langEn: "English",
        langJa: "Japanese",
        langDirHint: "Custom language file directory",
        windowSize: "Initial Window Size",
        windowWidth: "Window Width",
        windowHeight: "Window Height",
        nameExclusionRules: "Exclusion Rules",
        nameExclusionRulesHint:
          "Enter text to exclude, comma separated (e.g.: x64, setup)",
        nameExclusionRulesPlaceholder: "x64, x86, setup, install",
        nameExclusionCaseSensitive: "Case Sensitive",
        nameRemoveSpaces: "Remove spaces in name",
        showJumpDownloadConfirm: "Ask to jump when downloading",
        showExitDownloadConfirm: "Ask about downloads on exit",
        serverSettings: "Server Settings",
        useServerStorage: "Use Server Storage",
        useServerStorageHint: "When enabled, persistent data will be saved to server database",
        serverUrl: "Server URL",
        serverUrlPlaceholder: "http://localhost:8080/api",
        testConnection: "Test Connection",
        connected: "Connected",
        disconnected: "Disconnected",
        connectionSuccess: "Connection successful",
        connectionFailed: "Connection failed",
        syncStatus: "Sync Status",
        online: "Online",
        offline: "Offline",
        lastSync: "Last synced",
        pendingChanges: "{count} pending change(s)",
        syncNow: "Sync Now",
        syncSuccess: "Sync successful",
        syncFailed: "Sync failed",
      },
      exitConfirm: {
        title: "Exit Confirmation",
        hasActiveDownloads: "There are {count} active download(s)",
        message: "How would you like to handle these downloads?",
        pauseAll: "Pause All Downloads",
        clearAll: "Clear All Downloads",
        cancel: "Cancel",
        pauseSuccess: "All downloads paused",
        clearSuccess: "All downloads cleared",
      },
      install: {
        install: "Install",
        installSelected: "Install Selected",
        selectAll: "Select All",
        empty: "No completed downloads",
        downloaded: "Downloaded",
        installed: "Installed",
        installSuccess: "Installer launched for {name}",
        installFailed: "Failed to install {name}",
        batchSuccess: "Successfully installed {count} apps",
        batchFailed: "Batch installation failed",
        totalCount: "Total {count} items",
        installOptions: "Install Options",
        createShortcut: "Create Desktop Shortcut",
        createShortcutHint: "Create a shortcut icon on the desktop",
        addToPath: "Add to System PATH",
        addToPathHint:
          "Add the install directory to the system PATH environment variable",
        extractTo: "Extract to",
        launchInstaller: "Launch installer",
        batchInstallTitle: "Batch Install",
        batchAppsCount: "{count} apps",
        deleteSelected: "Delete Selected",
        deleteConfirm:
          "Are you sure you want to delete {count} selected items?",
        deleteFiles: "Also delete files in the download directory",
        deleteSuccess: "Deleted {deleted} tasks, {files} files removed",
        deleteFailed: "Delete failed",
      },
      appCard: {
        download: "Download",
        noDescription: "No description",
        downloadType: "Type",
      },
      iconUploader: {
        dropHint: "Drop an image here, or click to select",
        urlPlaceholder: "Or enter an image URL",
        uploadTab: "Local Image",
        urlTab: "Image URL",
      },
      downloadItem: {
        downloading: "Downloading",
        paused: "Paused",
        completed: "Completed",
        failed: "Failed",
        cancelled: "Cancelled",
        pending: "Pending",
        processing: "Processing",
        pause: "Pause",
        resume: "Resume",
        openFile: "Open File",
        retry: "Retry",
        cancel: "Cancel",
        unknownSize: "Unknown size",
      },
      downloadType: {
        title: "Download Type Management",
        allTypes: "All Types",
        addType: "Add Type",
        editType: "Edit Type",
        typeName: "Type Name",
        descriptionName: "Description",
        descPlaceholder: "Enter description",
        addSuccess: "Type added",
        updateSuccess: "Type updated",
        deleteConfirm:
          'Are you sure you want to delete download type "{name}"?',
        deleteSuccess: "Type deleted",
      },
      languageEdit: {
        createTitle: "Create Language",
        langName: "Language Name",
        langNamePlaceholder: "Enter language name",
        langCode: "Language Code",
        editHint: "Edit the translations for each text below",
        nameRequired: "Language name is required",
        saveSuccess: "Language saved successfully",
        editTitle: "Edit Language",
        deleteConfirm: 'Are you sure you want to delete language "{name}"?',
        deleteSuccess: "Language deleted",
        manageTitle: "Language Management",
        manageAdd: "Add Language",
        manageEdit: "Edit Language",
        manageDelete: "Delete Language",
        codeColumn: "Language Code",
        nameColumn: "Language Name",
        deleteLangConfirm: 'Are you sure you want to delete language "{name}"?',
      },
    },
  },
  "ja-JP": {
    name: "日本語",
    data: {
      common: {
        cancel: "キャンセル",
        save: "保存",
        add: "追加",
        edit: "編集",
        delete: "削除",
        refresh: "更新",
        clear: "クリア",
        search: "検索",
        select: "選択",
        open: "開く",
        retry: "リトライ",
        confirm: "確認",
        optional: "任意",
        close: "閉じる",
        minimize: "最小化",
        maximize: "最大化",
        saveFailed: "設定の保存に失敗しました",
        required: "は必須です",
        selectAll: "すべて選択",
      },
      sidebar: {
        projects: "プロジェクト",
        home: "ホーム",
        operations: "操作",
        install: "インストール",
        data: "データ",
        logs: "ログ",
        settings: "設定",
      },
      titleBar: {
        projects: "プロジェクト",
        home: "ホーム",
        downloads: "ダウンロード",
        install: "インストール",
        settings: "設定",
        logs: "ログ",
        dataManage: "データ",
        default: "Application Installer",
      },
      category: {
        all: "すべてのカテゴリ",
        browser: "ブラウザ",
        editor: "エディタ",
        media: "メディア",
        utility: "ユーティリティ",
        game: "ゲーム",
        other: "その他",
      },
      categoryManage: {
        manageTitle: "カテゴリ管理",
        addCategory: "カテゴリ追加",
        editCategory: "カテゴリ編集",
        nameColumn: "カテゴリ名",
        descriptionColumn: "説明",
        nameLabel: "カテゴリ名",
        descriptionLabel: "説明",
        namePlaceholder: "カテゴリ名を入力",
        descriptionPlaceholder: "カテゴリの説明を入力",
        nameRequired: "カテゴリ名は必須です",
        added: "カテゴリを追加しました",
        updated: "カテゴリを更新しました",
        deleted: "カテゴリを削除しました",
        deleteConfirm: "カテゴリ「{name}」を削除してもよろしいですか？",
        deleteFailed: "カテゴリの削除に失敗しました",
        displayAs: "表示名",
        colorLabel: "色",
      },
      configManage: {
        manageTitle: "設定管理",
        categoriesTab: "カテゴリ管理",
        downloadTypesTab: "ダウンロードタイプ管理",
      },
      platform: {
        windows: "Windows",
        macos: "macOS",
        linux: "Linux",
        all: "すべてのプラットフォーム",
      },

      home: {
        title: "アプリケーション",
        searchPlaceholder: "アプリを検索...",
        addApp: "アプリを追加",
        empty: "アプリケーションがありません。上のボタンをクリックして追加",
        noResults: "一致するアプリケーションが見つかりません",
        editApp: "アプリケーションを編集",
        addAppTitle: "アプリケーションを追加",
        deleteConfirm: '"{name}" を削除してもよろしいですか？',
        appName: "アプリケーション名",
        version: "バージョン",
        category: "カテゴリ",
        downloadUrl: "ダウンロードURL",
        description: "説明",
        iconUrl: "アイコンURL",
        namePlaceholder: "例：Chrome",
        versionPlaceholder: "1.0.0",
        urlPlaceholder: "https://example.com/app.exe",
        descPlaceholder: "アプリの説明（任意）",
        fillRequired: "必須項目を入力してください",
        appUpdated: "アプリケーションを更新しました",
        appAdded: "アプリケーションを追加しました",
        appDeleted: "アプリケーションを削除しました",
        downloadAdded: "ダウンロードタスクを追加しました",
        downloadFailed: "ダウンロードの追加に失敗しました",
        deleteFailed: "削除に失敗しました",
        selectAll: "すべて選択",
        deselectAll: "すべて解除",
        selectedCount: "{count} 件選択中",
        batchDownload: "一括ダウンロード",
        batchDelete: "一括削除",
        batchSetDirs: "一括ディレクトリ設定",
        clearSelection: "選択をクリア",
        batchDownloadResult: "ダウンロード完了：{success} 成功、{failed} 失敗",
        batchDownloadSuccess: "{count} 個のアプリをダウンロードしました",
        batchDeleteConfirm:
          "選択した {count} 個のアプリを削除してもよろしいですか？",
        batchDeleteSuccess: "{count} 個のアプリを削除しました",
        batchDirTitle: "一括ダウンロードとインストールディレクトリ設定",
        batchDirHint: "{count} 個のアプリのディレクトリを設定中",
        batchSetDir: "ディレクトリを設定",
        batchDirNoChange: "少なくとも1つのディレクトリを選択してください",
        batchDirSuccess: "{count} 個のアプリのディレクトリ設定を更新しました",
        downloadConfirmTitle: "ダウンロード確認",
        jumpToDownloadConfirm:
          "ダウンロードを追加しました。ダウンロードモジュールに移動しますか？",
        stayHere: "このページに留まる",
        goToDownloads: "操作へ",
        downloadTasks: "ダウンロードタスク",
      },
      download: {
        title: "ダウンロード",
        openFolder: "ダウンロードフォルダを開く",
        refresh: "更新",
        empty: "ダウンロードタスクはありません",
        cancelConfirm: "このダウンロードをキャンセルしてもよろしいですか？",
        cancelled: "ダウンロードをキャンセルしました",
        folderError: "フォルダを開けませんでした",
        fileError: "ファイルを開けませんでした",
        retrying: "ダウンロードを再試行中...",
        retryError: "再試行に失敗しました",
        completedToast: "ダウンロード完了: {name}",
        failedToast: "ダウンロード失敗: {name} - {error}",
        deleteFailed: "タスクの削除に失敗しました",
        desktopOnly: "この機能はデスクトップアプリでのみ利用可能です",
      },
      dataManage: {
        title: "データ",
        searchPlaceholder: "アプリを検索...",
        addApp: "アプリを追加",
        refresh: "更新",
        empty: "アプリケーションがありません。上のボタンをクリックして追加",
        editApp: "アプリケーションを編集",
        addAppTitle: "アプリケーションを追加",
        nameColumn: "アプリケーション名",
        versionColumn: "バージョン",
        categoryColumn: "カテゴリ",
        platformColumn: "プラットフォーム",
        fileSizeColumn: "ファイルサイズ",
        createdAtColumn: "作成日時",
        actionsColumn: "操作",
        recordCount: "合計 {count} 件",
        formAppName: "アプリケーション名",
        formVersion: "バージョン",
        formPlatform: "プラットフォーム",
        formCategory: "カテゴリ",
        formDownloadUrl: "ダウンロードURL",
        formDescription: "説明",
        formAuthor: "作者",
        formHomepageUrl: "ウェブサイトURL",
        formIconUrl: "アイコンURL",
        formIcon: "アイコン",
        formFileHash: "ファイルハッシュ (SHA256)",
        formSilentArgs: "サイレントインストール引数",
        formDownloadType: "ダウンロードタイプ",
        formDownloadDir: "ダウンロードディレクトリ",
        formInstallDir: "インストールディレクトリ",
        useDefault: "デフォルトディレクトリを使用",
        downloadTypeColumn: "タイプ",
        namePlaceholder: "例：Chrome",
        versionPlaceholder: "1.0.0",
        urlPlaceholder: "https://example.com/app.exe",
        descPlaceholder: "アプリの説明（任意）",
        optional: "任意",
        silentPlaceholder: "例：/S /silent",
        fillRequired:
          "必須項目（名前、バージョン、ダウンロードURL）を入力してください",
        appUpdated: "アプリケーションを更新しました",
        appAdded: "アプリケーションを追加しました",
        appDeleted: "アプリケーションを削除しました",
        deleteConfirm: '"{name}" (v{version}) を削除してもよろしいですか？',
        deleteFailed: "削除に失敗しました",
        exportApps: "エクスポート",
        importApps: "インポート",
        exportSuccess: "データをエクスポートしました",
        importSuccess: "{imported} 件インポート、{updated} 件更新",
        importConfirm: "アプリデータをインポートしてもよろしいですか？",
        importError: "インポートに失敗しました",
        importSelectHint:
          "インポートするデータファイルの種類を選択してください",
        importAsJson: "JSONファイルをインポート",
        importAsXlsx: "XLSXファイルをインポート",
        exportNoSelection:
          "アプリが選択されていません。すべてのアプリをエクスポートしますか？",
        template: "テンプレート",
        templateHint:
          "データ構造を理解するためにテンプレートファイルをダウンロードします",
        exportAsJson: "JSONとしてエクスポート",
        exportAsXlsx: "XLSXとしてエクスポート",
        templateJson: "JSONテンプレート",
        templateXlsx: "XLSXテンプレート",
        templateDownloaded: "テンプレートをダウンロードしました",
        exportFieldSelectTitle: "エクスポートフィールドを選択",
        exportFieldSelectHint: "エクスポートするフィールドを選択してください：",
        exportSelectHint: "エクスポート形式を選択",
        loadLocalFile: "ローカルファイルを読み込む",
        exclusionRules: "除外ルール",
        exclusionRulesHint:
          "除外するテキストをカンマ区切りで入力（例：x64, setup）",
        exclusionRulesPlaceholder: "x64, setup, install",
        caseSensitive: "大文字と小文字を区別",
        namePreview: "名称プレビュー",
      },
      log: {
        title: "ログ",
        refresh: "更新",
        clear: "クリア",
        empty: "ログはありません",
        clearConfirm: "すべてのログをクリアしてもよろしいですか？",
        cleared: "ログをクリアしました",
        clearFailed: "ログのクリアに失敗しました",
      },
      operation: {
        title: "操作",
      },
      settings: {
        title: "設定",
        basicSettings: "基本設定",
        appSettings: "アプリケーション設定",
        downloadDir: "ダウンロードディレクトリ",
        installDir: "インストールディレクトリ",
        select: "選択",
        maxConcurrent: "最大同時ダウンロード数",
        speedLimit: "ダウンロード速度制限 (KB/s)",
        unlimited: "0 は無制限",
        downloadThreads: "ファイルごとのダウンロードスレッド数",
        threadsHint:
          "スレッド数を増やすと大容量ファイルのダウンロードが高速化します（推奨1-8）",
        autoCheckUpdates: "更新を自動確認",
        language: "言語",
        theme: "テーマ",
        dark: "ダークモード",
        light: "ライトモード",
        system: "システムに従う",
        langZh: "簡体字中国語",
        langEn: "英語",
        langJa: "日本語",
        langDirHint: "カスタム言語ファイルディレクトリ",
        windowSize: "初期ウィンドウサイズ",
        windowWidth: "ウィンドウ幅",
        windowHeight: "ウィンドウ高さ",
        nameExclusionRules: "除外ルール",
        nameExclusionRulesHint:
          "除外するテキストをカンマ区切りで入力（例：x64, setup）",
        nameExclusionRulesPlaceholder: "x64, x86, setup, install",
        nameExclusionCaseSensitive: "大文字と小文字を区別",
        nameRemoveSpaces: "名前のスペースを削除",
        showJumpDownloadConfirm: "ダウンロード時に移動確認",
        showExitDownloadConfirm: "終了時にダウンロード処理を確認",
        serverSettings: "サーバー設定",
        useServerStorage: "サーバー保存を使用",
        useServerStorageHint: "有効にすると、永続データがサーバーDBに保存されます",
        serverUrl: "サーバーURL",
        serverUrlPlaceholder: "http://localhost:8080/api",
        testConnection: "接続テスト",
        connected: "接続済み",
        disconnected: "未接続",
        connectionSuccess: "接続成功",
        connectionFailed: "接続失敗",
        syncStatus: "同期状態",
        online: "オンライン",
        offline: "オフライン",
        lastSync: "前回同期",
        pendingChanges: "{count} 件の保留中変更",
        syncNow: "今すぐ同期",
        syncSuccess: "同期成功",
        syncFailed: "同期失敗",
      },
      exitConfirm: {
        title: "終了確認",
        hasActiveDownloads: "ダウンロード中のタスクが {count} 件あります",
        message: "これらのダウンロードタスクの処理方法を選択してください：",
        pauseAll: "すべての一時停止",
        clearAll: "すべてクリア",
        cancel: "キャンセル",
        pauseSuccess: "すべてのダウンロードを一時停止しました",
        clearSuccess: "すべてのダウンロードをクリアしました",
      },
      install: {
        install: "インストール",
        installSelected: "選択をインストール",
        selectAll: "すべて選択",
        empty: "ダウンロード完了したアプリはありません",
        downloaded: "ダウンロード日時",
        installed: "インストール済み",
        installSuccess: "{name} のインストーラーを起動しました",
        installFailed: "{name} のインストールに失敗しました",
        batchSuccess: "{count} 個のアプリをインストールしました",
        batchFailed: "一括インストールに失敗しました",
        totalCount: "合計 {count} 件",
        installOptions: "インストールオプション",
        createShortcut: "デスクトップショートカットを作成",
        createShortcutHint: "デスクトップにショートカットアイコンを作成します",
        addToPath: "システム環境変数 PATH に追加",
        addToPathHint:
          "インストールディレクトリをシステムの PATH 環境変数に追加します",
        extractTo: "展開先",
        launchInstaller: "インストーラーを起動",
        batchInstallTitle: "一括インストール",
        batchAppsCount: "{count} 個のアプリ",
        deleteSelected: "選択を削除",
        deleteConfirm: "選択した {count} 件を削除してもよろしいですか？",
        deleteFiles: "ダウンロードディレクトリのファイルも削除する",
        deleteSuccess: "{deleted} 件のタスクを削除、{files} 個のファイルを削除",
        deleteFailed: "削除に失敗しました",
      },
      appCard: {
        download: "ダウンロード",
        noDescription: "説明なし",
        downloadType: "タイプ",
      },
      iconUploader: {
        dropHint: "画像をここにドロップするか、クリックして選択",
        urlPlaceholder: "または画像URLを入力",
        uploadTab: "ローカル画像",
        urlTab: "画像URL",
      },
      downloadItem: {
        downloading: "ダウンロード中",
        paused: "一時停止",
        completed: "完了",
        failed: "失敗",
        cancelled: "キャンセル済み",
        pending: "待機中",
        processing: "処理中",
        pause: "一時停止",
        resume: "再開",
        openFile: "ファイルを開く",
        retry: "リトライ",
        cancel: "キャンセル",
        unknownSize: "不明なサイズ",
      },
      downloadType: {
        title: "ダウンロードタイプ管理",
        allTypes: "すべてのタイプ",
        addType: "タイプ追加",
        editType: "タイプ編集",
        typeName: "タイプ名",
        descriptionName: "説明",
        descPlaceholder: "説明を入力",
        addSuccess: "タイプを追加しました",
        updateSuccess: "タイプを更新しました",
        deleteConfirm:
          'ダウンロードタイプ "{name}" を削除してもよろしいですか？',
        deleteSuccess: "タイプを削除しました",
      },
      languageEdit: {
        createTitle: "言語を作成",
        langName: "言語名",
        langNamePlaceholder: "言語名を入力",
        langCode: "言語コード",
        editHint: "以下の各テキストの翻訳を編集します",
        nameRequired: "言語名は必須です",
        saveSuccess: "言語を保存しました",
        editTitle: "言語を編集",
        deleteConfirm: "言語「{name}」を削除してもよろしいですか？",
        deleteSuccess: "言語を削除しました",
        manageTitle: "言語管理",
        manageAdd: "言語を追加",
        manageEdit: "言語を編集",
        manageDelete: "言語を削除",
        codeColumn: "言語コード",
        nameColumn: "言語名",
        deleteLangConfirm: "言語「{name}」を削除してもよろしいですか？",
      },
    },
  },
};

// Messages object populated from seed data, then overwritten from the database at runtime
// eslint-disable-next-line @typescript-eslint/no-explicit-any
const messages: Record<string, any> = {} as Record<string, any>;
for (const code of Object.keys(seedData)) {
  messages[code] = seedData[code].data;
}

// eslint-disable-next-line @typescript-eslint/no-explicit-any
const localeMap: Record<string, any> = {
  "zh-CN": zhCnLocale,
  "en-US": enLocale,
  "ja-JP": jaLocale,
};

export const useThemeStore = defineStore("theme", () => {
  const currentTheme: Ref<string> = ref<string>("dark");
  const resolvedTheme: Ref<string> = ref<string>("dark");
  const currentLocale: Ref<string> = ref<string>("zh-CN");
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const localeObj = computed<any>(
    () => localeMap[currentLocale.value] || zhCnLocale,
  );
  const customLanguageNames: Ref<Record<string, string>> = ref<
    Record<string, string>
  >({});
  const customLanguageCodes: Ref<string[]> = ref<string[]>([]);
  const customLanguagesLoaded: Ref<boolean> = ref<boolean>(false);

  // Combined list of all available languages from the database
  const availableLanguages: ComputedRef<LocaleOption[]> = computed<
    LocaleOption[]
  >(() => {
    const list: LocaleOption[] = [];
    for (const code of customLanguageCodes.value) {
      const displayName = customLanguageNames.value[code] || code;
      list.push({ value: code, label: displayName });
    }
    return list;
  });

  function setLocale(lang: string): void {
    // Accept any language code that exists in the DB or localeMap
    if (localeMap[lang] || customLanguageCodes.value.includes(lang)) {
      currentLocale.value = lang;
    }
  }

  /**
   * Translate a dot-separated key using the current locale.
   * @param key - e.g. "sidebar.home"
   * @param params - optional interpolation values, e.g. { name: "Chrome" }
   */
  function t(key: string, params: Record<string, unknown> = {}): string {
    const msgs: Record<string, unknown> =
      (messages[currentLocale.value] as Record<string, unknown>) ||
      (messages["zh-CN"] as Record<string, unknown>);
    const value: unknown = key
      .split(".")
      .reduce<unknown>(
        (obj, k) =>
          obj && typeof obj === "object"
            ? (obj as Record<string, unknown>)[k]
            : undefined,
        msgs,
      );
    if (value === undefined || value === null) return key;
    if (Object.keys(params).length === 0) return String(value);
    return Object.entries(params).reduce(
      (str, [k, v]) => str.replace(`{${k}}`, String(v)),
      String(value),
    );
  }

  // Apply resolved theme to <html>
  function applyTheme(mode: string): void {
    resolvedTheme.value = mode;
    if (mode === "dark") {
      document.documentElement.classList.add("dark");
    } else {
      document.documentElement.classList.remove("dark");
    }
  }

  // Resolve "system" to actual light/dark
  function resolveTheme(theme: string): string {
    if (theme === "system") {
      return window.matchMedia("(prefers-color-scheme: dark)").matches
        ? "dark"
        : "light";
    }
    return theme;
  }

  // System preference change listener
  let systemMediaQuery: MediaQueryList | null = null;
  function listenSystemPreference(): void {
    if (systemMediaQuery) return;
    systemMediaQuery = window.matchMedia("(prefers-color-scheme: dark)");
    systemMediaQuery.addEventListener("change", (e: MediaQueryListEvent) => {
      if (currentTheme.value === "system") {
        applyTheme(e.matches ? "dark" : "light");
      }
    });
  }

  /**
   * Load custom languages from the database.
   */
  async function loadCustomLanguages(): Promise<void> {
    if (customLanguagesLoaded.value) return;
    await reloadCustomLanguages();
    customLanguagesLoaded.value = true;
  }

  /**
   * Deep merge two objects — fills missing keys from source (template) into target (stored data).
   * The stored data values always take precedence.
   */
  function deepMerge(
    target: Record<string, unknown>,
    source: Record<string, unknown>,
  ): Record<string, unknown> {
    const result: Record<string, unknown> = { ...target };
    for (const key of Object.keys(source)) {
      if (
        source[key] &&
        typeof source[key] === "object" &&
        !Array.isArray(source[key]) &&
        target[key] &&
        typeof target[key] === "object" &&
        !Array.isArray(target[key])
      ) {
        result[key] = deepMerge(
          target[key] as Record<string, unknown>,
          source[key] as Record<string, unknown>,
        );
      } else if (source[key] !== undefined && source[key] !== null) {
        result[key] = source[key];
      }
    }
    return result;
  }

  /**
   * Reload all languages from the database (used after save/delete).
   * On first run, seeds the database with built-in languages from seedData.
   * All languages (built-in + custom) are stored and managed through the database.
   */
  async function reloadCustomLanguages(): Promise<void> {
    try {
      const languages: DbLanguage[] | null = await invoke<DbLanguage[] | null>(
        "get_custom_languages",
      );

      // Clear all messages
      for (const code of Object.keys(messages)) {
        delete messages[code];
      }
      customLanguageCodes.value = [];
      customLanguageNames.value = {};

      // Use zh-CN seed data as the template to fill in any missing keys
      const template: Record<string, unknown> = getDefaultTemplate();

      if (!languages || languages.length === 0) {
        // First run — seed the database with built-in languages
        for (const code of Object.keys(seedData)) {
          const lang: SeedLanguageEntry = seedData[code];
          try {
            await invoke("save_custom_language", {
              code,
              name: lang.name,
              data: JSON.stringify(lang.data),
            });
          } catch (e) {
            console.warn(`Failed to seed language "${code}":`, e);
          }
        }
        // Re-fetch after seeding
        const seededLangs: DbLanguage[] | null = await invoke<
          DbLanguage[] | null
        >("get_custom_languages");
        if (seededLangs) {
          for (const lang of seededLangs) {
            try {
              const langData: Record<string, unknown> = JSON.parse(lang.data);
              // Deep merge with template to fill any missing keys
              messages[lang.code] = deepMerge(
                JSON.parse(JSON.stringify(template)),
                langData,
              );
              customLanguageNames.value[lang.code] = lang.name;
              customLanguageCodes.value.push(lang.code);
            } catch (e) {
              console.warn(
                `Failed to parse seeded language "${lang.code}":`,
                e,
              );
            }
          }
        }
      } else {
        // Load all languages from DB
        for (const lang of languages) {
          try {
            const langData: Record<string, unknown> = JSON.parse(lang.data);
            // Deep merge with template to fill any missing keys (e.g., newly added keys)
            const merged: Record<string, unknown> = deepMerge(
              JSON.parse(JSON.stringify(template)),
              langData,
            );
            messages[lang.code] = merged;
            customLanguageNames.value[lang.code] = lang.name;
            customLanguageCodes.value.push(lang.code);
          } catch (e) {
            console.warn(`Failed to parse language "${lang.code}":`, e);
          }
        }
      }
    } catch (e) {
      console.warn("Failed to load languages:", e);
      // Fallback: load seed data directly into messages
      for (const code of Object.keys(seedData)) {
        const lang: SeedLanguageEntry = seedData[code];
        messages[code] = lang.data as Record<string, unknown>;
        customLanguageNames.value[code] = lang.name;
        customLanguageCodes.value.push(code);
      }
    }
  }

  /**
   * Get the default translation template structure (based on zh-CN).
   * Used by the LanguageEditDialog to initialize the edit form.
   */
  function getDefaultTemplate(): Record<string, unknown> {
    // Use seed data zh-CN as the template for creating new languages
    const template: SeedLanguageEntry | undefined = seedData["zh-CN"];
    if (template && template.data) {
      return JSON.parse(JSON.stringify(template.data));
    }
    // Fallback: use whatever is in messages
    return JSON.parse(JSON.stringify(messages["zh-CN"]));
  }

  /**
   * Check if built-in languages (zh-CN, en-US, ja-JP) exist in the DB
   * and add any that are missing.
   */
  async function reseedMissingLanguages(): Promise<void> {
    try {
      const languages: DbLanguage[] | null = await invoke<DbLanguage[] | null>(
        "get_custom_languages",
      );
      const existingCodes: Set<string> = new Set(
        (languages || []).map((l: DbLanguage) => l.code),
      );

      for (const code of Object.keys(seedData)) {
        if (!existingCodes.has(code)) {
          const lang: SeedLanguageEntry = seedData[code];
          try {
            await invoke("save_custom_language", {
              code,
              name: lang.name,
              data: JSON.stringify(lang.data),
            });
            console.log(`Reseeded missing language: ${code}`);
          } catch (e) {
            console.warn(`Failed to reseed language "${code}":`, e);
          }
        }
      }

      // Reload everything after reseeding
      await reloadCustomLanguages();
    } catch (e) {
      console.warn("Failed to reseed missing languages:", e);
    }
  }

  /**
   * Detect system language from the browser/OS locale settings.
   */
  function detectSystemLanguage(): string {
    const browserLang: string = navigator.language || "en-US";
    if (browserLang.startsWith("zh")) return "zh-CN";
    if (browserLang.startsWith("ja")) return "ja-JP";
    return "en-US";
  }

  // Initialize theme from saved value
  async function initTheme(): Promise<void> {
    // Detect the OS/browser locale — used as default if no user preference is saved
    const systemLang: string = detectSystemLanguage();

    try {
      const settings: AppSettings = await invoke<AppSettings>("get_settings");
      if (settings.theme) {
        setTheme(settings.theme);
      }
      // Use the saved language if set, otherwise default to zh-CN
      if (settings.language) {
        setLocale(settings.language);
      } else {
        setLocale("zh-CN");
      }

      // Apply saved window size on startup (clamped to screen dimensions)
      if (settings.window_width && settings.window_height) {
        try {
          const { getCurrentWindow, LogicalSize } =
            await import("@tauri-apps/api/window");
          const appWindow = getCurrentWindow();

          // Get screen dimensions to clamp window size
          const screenWidth = window.screen?.availWidth || 1920;
          const screenHeight = window.screen?.availHeight || 1080;

          // Clamp window size to not exceed screen dimensions
          const clampedWidth = Math.min(
            parseInt(settings.window_width) || 1500,
            screenWidth
          );
          const clampedHeight = Math.min(
            parseInt(settings.window_height) || 1150,
            screenHeight
          );

          await appWindow.setSize(
            new LogicalSize(clampedWidth, clampedHeight),
          );
        } catch {
          // Not in Tauri or API not available
        }
      }

      // Load custom languages after settings
      await loadCustomLanguages();
      // Reseed missing built-in languages (zh-CN, en-US, ja-JP)
      await reseedMissingLanguages();
      return;
    } catch {
      // Not in Tauri — try localStorage fallback
    }
    // Browser mode — try localStorage
    try {
      const saved: string | null = localStorage.getItem("app_settings");
      if (saved) {
        const settings: AppSettings = JSON.parse(saved);
        if (settings.theme) {
          setTheme(settings.theme);
        }
        // In browser mode, "zh-CN" may be a saved user preference, so always honor it
        if (settings.language) {
          setLocale(settings.language);
        } else {
          setLocale(systemLang);
        }
        return;
      }
    } catch {
      // ignore
    }
    // No saved settings — default to Chinese and light theme
    setLocale("zh-CN");
    setTheme("light");
  }

  // Set theme and apply it
  function setTheme(theme: string): void {
    currentTheme.value = theme;
    const resolved: string = resolveTheme(theme);
    applyTheme(resolved);
    listenSystemPreference();
  }

  /**
   * Get translation data for a specific language code.
   * Used by LanguageEditDialog to populate the edit form.
   */
  function getLanguageData(code: string): Record<string, unknown> | undefined {
    return messages[code];
  }

  return {
    currentTheme,
    resolvedTheme,
    currentLocale,
    localeObj,
    availableLanguages,
    customLanguageNames,
    customLanguageCodes,
    customLanguagesLoaded,
    initTheme,
    setTheme,
    setLocale,
    t,
    loadCustomLanguages,
    reloadCustomLanguages,
    getDefaultTemplate,
    getLanguageData,
  };
});
