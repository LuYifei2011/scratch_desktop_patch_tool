#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Language {
    Chinese,
    English,
}

impl Language {
    pub fn toggle(self) -> Self {
        match self {
            Language::Chinese => Language::English,
            Language::English => Language::Chinese,
        }
    }

    pub fn button_label(self) -> &'static str {
        match self {
            Language::Chinese => "English",
            Language::English => "中文",
        }
    }
}

pub struct Strings {
    pub lang: Language,
}

#[allow(dead_code)]
impl Strings {
    pub fn new(lang: Language) -> Self {
        Self { lang }
    }

    fn zh_en(&self, zh: &'static str, en: &'static str) -> &'static str {
        match self.lang {
            Language::Chinese => zh,
            Language::English => en,
        }
    }

    pub fn window_title(&self) -> &'static str {
        self.zh_en("Scratch Desktop 修补工具", "Scratch Desktop Patch Tool")
    }

    pub fn app_description(&self) -> &'static str {
        self.zh_en(
            "将 scratchblocks 代码转换为 Scratch 积木块 - 桌面版安装程序",
            "Convert scratchblocks code to Scratch blocks - Desktop installer",
        )
    }

    pub fn detecting(&self) -> &'static str {
        self.zh_en("正在检测安装位置...", "Detecting installation paths...")
    }

    pub fn found(&self) -> &'static str {
        self.zh_en("已找到", "Found")
    }

    pub fn not_found(&self) -> &'static str {
        self.zh_en("未找到", "Not found")
    }

    pub fn not_found_hint(&self) -> &'static str {
        self.zh_en(
            "（未安装，或从 Microsoft Store 安装，无法修补）",
            "(not installed, or installed via Microsoft Store - cannot be patched)",
        )
    }

    pub fn select_target(&self) -> &'static str {
        self.zh_en("选择目标应用", "Select target application")
    }

    pub fn select_action(&self) -> &'static str {
        self.zh_en("选择操作", "Select action")
    }

    pub fn patch(&self) -> &'static str {
        self.zh_en("修补（安装脚本）", "Patch (install script)")
    }

    pub fn restore(&self) -> &'static str {
        self.zh_en("还原（移除脚本）", "Restore (remove script)")
    }

    pub fn execute(&self) -> &'static str {
        self.zh_en("执行", "Execute")
    }

    pub fn working(&self) -> &'static str {
        self.zh_en("正在执行...", "Working...")
    }

    pub fn log_label(&self) -> &'static str {
        self.zh_en("操作日志", "Operation Log")
    }

    pub fn no_app_found(&self) -> &'static str {
        self.zh_en(
            "未检测到任何可修补的应用程序",
            "No patchable application detected",
        )
    }

    pub fn select_an_app(&self) -> &'static str {
        self.zh_en("请先选择一个应用", "Please select an application first")
    }

    pub fn patch_complete(&self) -> &'static str {
        self.zh_en(
            "修补完成！请重新启动应用。",
            "Patch complete! Please restart the application.",
        )
    }

    pub fn restore_complete(&self) -> &'static str {
        self.zh_en(
            "还原完成！请重新启动应用。",
            "Restore complete! Please restart the application.",
        )
    }

    pub fn step_downloading_script(&self) -> &'static str {
        self.zh_en("正在下载脚本...", "Downloading script...")
    }

    pub fn step_backup(&self) -> &'static str {
        self.zh_en("正在备份原文件...", "Backing up original file...")
    }

    pub fn step_backup_exists(&self) -> &'static str {
        self.zh_en(
            "备份已存在，跳过备份步骤",
            "Backup already exists, skipping backup step",
        )
    }

    pub fn step_extracting(&self) -> &'static str {
        self.zh_en("正在解压 asar...", "Extracting asar...")
    }

    pub fn step_modifying_html(&self) -> &'static str {
        self.zh_en("正在修改 HTML 文件...", "Modifying HTML file...")
    }

    pub fn step_packing(&self) -> &'static str {
        self.zh_en("正在打包修改后的 asar...", "Packing modified asar...")
    }

    pub fn step_restoring(&self) -> &'static str {
        self.zh_en("正在还原 asar...", "Restoring asar...")
    }

    pub fn step_cleanup(&self) -> &'static str {
        self.zh_en("正在清理临时文件...", "Cleaning up temporary files...")
    }

    pub fn ok_label(&self) -> &'static str {
        self.zh_en("成功", "OK")
    }

    pub fn err_no_backup(&self) -> &'static str {
        self.zh_en(
            "未找到备份文件，无法还原",
            "Backup file not found, cannot restore",
        )
    }

    pub fn err_html_no_body(&self) -> &'static str {
        self.zh_en(
            "HTML 文件中未找到 </body>",
            "Could not find </body> in HTML file",
        )
    }

    pub fn err_target_dir_missing(&self) -> &'static str {
        self.zh_en("目标目录不存在", "Target directory does not exist")
    }

    pub fn script_already_injected(&self) -> &'static str {
        self.zh_en(
            "脚本已被添加，跳过重复添加",
            "Script already injected, skipping",
        )
    }

    pub fn err_no_permission(&self) -> &'static str {
        self.zh_en(
            "无权限写入目标文件，请以管理员身份运行本程序",
            "No permission to write target file. Please run as administrator.",
        )
    }

    pub fn about_label(&self) -> &'static str {
        self.zh_en("关于", "About")
    }

    pub fn about_author(&self) -> &'static str {
        self.zh_en("作者", "Author")
    }

    pub fn about_project_repo(&self) -> &'static str {
        self.zh_en("项目仓库", "Project Repository")
    }

    pub fn about_sb2s_repo(&self) -> &'static str {
        self.zh_en("sb2s 脚本仓库", "sb2s Script Repository")
    }

    pub fn about_license(&self) -> &'static str {
        self.zh_en("许可证", "License")
    }
}
