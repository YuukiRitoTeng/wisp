use super::*;
use windows::Win32::UI::Shell::*;
const PRESETS: [&str; 9] = [
    "#000000FF",
    "#0F172ABF",
    "#1E3A8ABF",
    "#0F766EBF",
    "#166534BF",
    "#6B21A8BF",
    "#9F1239BF",
    "#B45309BF",
    "#475569BF",
];
impl Settings {
    pub(super) fn page_rows(&self, page: usize, rows: &mut Vec<Control>) {
        if let Some(step) = self.welcome {
            self.welcome_rows(rows, step);
            return;
        }
        match page {
            GENERAL => self.general_rows(rows),
            DOCK => self.dock_rows(rows),
            LAUNCHER => self.launcher_rows(rows),
            APPEARANCE => self.appearance_rows(rows),
            ABOUT => self.about_rows(rows),
            _ => {}
        }
    }

    fn welcome_rows(&self, rows: &mut Vec<Control>, step: usize) {
        let edge_name = match crate::dock::logic::Edge::parse(&self.config.dock_edge).name() {
            "left" => "左侧",
            "right" => "右侧",
            _ => "底部",
        };
        let mut add =
            |id: &str, label: &str, hint: &str, kind: Kind| rows.push(Control::new(id, label, hint, kind, true));
        if step == 0 {
            add(
                "intro",
                &format!(
                    "将鼠标移到屏幕{edge_name}，唤出程序坞。按快捷键，输入应用或文件的名称，再按 Enter。"
                ),
                "",
                Kind::Heading,
            );
        }
        if step < 2 {
            self.shortcut_rows(rows, true);
        } else {
            add("autostart", "开机自启", "", Kind::Toggle(self.autostart));
            add(
                "tray-hint",
                "如需更改设置，右键单击通知区域的 Wisp 图标并选择设置。在程序坞中，图标位于 \u{2304} 按钮内。",
                "",
                Kind::Heading,
            );
        }
        if step > 0 {
            rows.push(Control::new("back", "", "", Kind::Button("返回".into()), true));
        }
        rows.push(Control::new(
            "next",
            "",
            "",
            Kind::Button(if step == 2 { "完成" } else { "下一步" }.into()),
            self.error.is_none(),
        ));
    }

    fn shortcut_rows(&self, rows: &mut Vec<Control>, welcome: bool) {
        let c = &self.config;
        let mut add_enabled = |id: &str, label: &str, hint: &str, kind, enabled| {
            rows.push(Control::new(id, label, hint, kind, enabled));
        };
        add_enabled(
            "win_key",
            "使用 Win 键",
            "单按 Win 键打开 Wisp，而非开始菜单。",
            Kind::Toggle(c.win_key),
            true,
        );
        add_enabled(
            "hotkey",
            "快捷键",
            if c.win_key && !welcome {
                "关闭「使用 Win 键」后可自定义快捷键。"
            } else {
                ""
            },
            Kind::Text(c.hotkey.clone()),
            !c.win_key,
        );
        add_enabled(
            "record",
            "",
            "",
            Kind::Button(
                if self.recording == Some("hotkey") {
                    "请按下快捷键…"
                } else {
                    "录制"
                }
                .into(),
            ),
            !c.win_key,
        );
        if !c.win_key && system::has_shortcut_conflict(&c.hotkey, self.conflict) {
            add_enabled(
                "warning",
                "PowerToys Run 也使用 Alt+Space。",
                "请选择其他快捷键，或关闭 PowerToys Run。",
                Kind::Heading,
                true,
            );
        }
    }

    fn general_rows(&self, rows: &mut Vec<Control>) {
        rows.push(Control::new("group:shortcut", "快捷键", "", Kind::Heading, true));
        self.shortcut_rows(rows, false);
        let c = &self.config;
        let mut add_enabled = |id: &str, label: &str, hint: &str, kind, enabled| {
            rows.push(Control::new(id, label, hint, kind, enabled));
        };
        add_enabled("group:startup", "启动", "", Kind::Heading, true);
        add_enabled(
            "autostart",
            "开机自启",
            "",
            Kind::Toggle(self.autostart),
            true,
        );
        add_enabled("group:updates", "更新", "", Kind::Heading, true);
        add_enabled(
            "check_for_updates",
            "自动检查更新",
            if crate::channel::NIGHTLY {
                "每日构建版本不检查更新。"
            } else {
                "每天检查，按流量计费网络除外。"
            },
            Kind::Toggle(c.check_for_updates),
            true,
        );
        self.update_rows(rows);
        rows.push(Control::new("group:config", "配置", "", Kind::Heading, true));
        self.config_rows(rows);
    }

    pub(super) fn config_rows(&self, rows: &mut Vec<Control>) {
        rows.push(Control::new(
            "open-config",
            "配置文件",
            &self.store.path.display().to_string(),
            Kind::Button("打开".into()),
            true,
        ));
        if self.error.is_some() {
            rows.push(Control::new(
                "reload",
                "",
                "",
                Kind::Button("重新加载配置".into()),
                true,
            ));
        }
    }

    fn dock_rows(&self, rows: &mut Vec<Control>) {
        let c = &self.config;
        let edge = crate::dock::logic::Edge::parse(&c.dock_edge);
        let mut add_enabled = |id: &str, label: &str, hint: &str, kind, enabled| {
            rows.push(Control::new(id, label, hint, kind, enabled));
        };
        add_enabled("group:where", "位置", "", Kind::Heading, true);
        add_enabled("dock", "显示程序坞", "", Kind::Toggle(c.dock), true);
        let edge_choices = [("bottom", "底部"), ("left", "左侧"), ("right", "右侧")];
        let edge_selected = edge_choices
            .iter()
            .position(|(value, _)| *value == edge.name())
            .unwrap_or(0);
        add_enabled(
            "dock_edge",
            "屏幕边缘",
            "",
            Kind::Select {
                choices: edge_choices
                    .into_iter()
                    .map(|(value, label)| (value.into(), label.into()))
                    .collect(),
                selected: edge_selected,
            },
            c.dock,
        );
        let mut screens = vec![
            ("pointer".into(), "跟随鼠标".into()),
            ("main".into(), "主屏幕".into()),
        ];
        screens.extend(crate::screens::list().into_iter().map(|s| (s.id, s.name)));
        if !c.dock_screen.is_empty() && !screens.iter().any(|(v, _)| v.eq_ignore_ascii_case(&c.dock_screen)) {
            screens.push((c.dock_screen.clone(), "未连接的屏幕".into()));
        }
        let selected = screens
            .iter()
            .position(|(v, _)| v.eq_ignore_ascii_case(&c.dock_screen))
            .unwrap_or(0);
        add_enabled(
            "dock_screen",
            "屏幕",
            if !c.dock_autohide && matches!(c.dock_screen.as_str(), "" | "pointer") {
                "程序坞常驻时使用主屏幕。"
            } else {
                ""
            },
            Kind::Select {
                choices: screens,
                selected,
            },
            c.dock,
        );
        add_enabled(
            "hide_taskbar",
            "隐藏系统任务栏",
            "退出 Wisp 后恢复任务栏。",
            Kind::Toggle(c.hide_taskbar),
            true,
        );
        add_enabled("group:when", "可见性", "", Kind::Heading, true);
        add_enabled(
            "dock_autohide",
            "程序坞常驻",
            "窗口不会遮挡程序坞。",
            Kind::Toggle(!c.dock_autohide),
            c.dock,
        );
        add_enabled(
            "dock_dodge_windows",
            "仅在窗口重叠时隐藏",
            "",
            Kind::Toggle(c.dock_dodge_windows),
            c.dock && c.dock_autohide,
        );
        add_enabled(
            "dock_over_fullscreen",
            "在全屏应用上显示",
            "",
            Kind::Toggle(c.dock_over_fullscreen),
            c.dock,
        );
        add_enabled(
            "dock_hotkey",
            "锁定程序坞快捷键",
            "再次按下解锁，留空则关闭。",
            Kind::Text(c.dock_hotkey.clone()),
            c.dock,
        );
        add_enabled(
            "record_dock",
            "",
            "",
            Kind::Button(
                if self.recording == Some("dock_hotkey") {
                    "请按下快捷键…"
                } else {
                    "录制"
                }
                .into(),
            ),
            c.dock,
        );
        add_enabled("group:apps", "应用", "", Kind::Heading, true);
        add_enabled(
            "dock_search_button",
            "搜索按钮",
            "",
            Kind::Toggle(c.dock_search_button),
            c.dock,
        );
        let choices = vec![
            ("thumbnails".into(), "窗口预览".into()),
            ("multiple".into(), "仅多窗口时显示标题".into()),
            ("always".into(), "始终显示标题".into()),
            ("off".into(), "关闭".into()),
        ];
        let selected = choices.iter().position(|(v, _)| v == c.window_list.name()).unwrap_or(0);
        add_enabled(
            "window_list",
            "应用窗口列表",
            "悬停于应用图标时显示。",
            Kind::Select { choices, selected },
            c.dock,
        );
        add_enabled(
            "win_number_keys",
            "Win+数字打开程序坞应用",
            "同时按 Shift 打开新窗口。",
            Kind::Toggle(c.win_number_keys),
            c.dock,
        );
        let pins = crate::dock::pins::load(&self.store.path.with_file_name("dock-pins.toml")).len();
        add_enabled(
            "unpin",
            "固定的应用",
            &format!("已固定 {pins} 个"),
            Kind::Button("全部取消固定".into()),
            c.dock && pins > 0,
        );
        add_enabled("group:status", "状态", "", Kind::Heading, true);
        add_enabled(
            "group-status",
            "组合状态图标",
            "",
            Kind::Toggle(!c.dock_status_group.is_empty()),
            c.dock && (!c.dock_status_group.is_empty() || !c.dock_status_icons.is_empty()),
        );
        for (name, title) in [
            ("sound", "声音"),
            ("battery", "电池"),
            ("wifi", "Wi-Fi"),
            ("bluetooth", "蓝牙"),
        ] {
            let selected = if c.dock_status_group.iter().any(|s| s == name) {
                0
            } else if c.dock_status_icons.iter().any(|s| s == name) {
                1
            } else {
                2
            };
            add_enabled(
                &format!("status:{name}"),
                title,
                "",
                Kind::Select {
                    choices: vec![
                        ("group".into(), "组合显示".into()),
                        ("icon".into(), "独立图标".into()),
                        ("hidden".into(), "隐藏".into()),
                    ],
                    selected,
                },
                c.dock,
            );
        }
    }

    fn appearance_rows(&self, rows: &mut Vec<Control>) {
        let c = &self.config;
        let mut add = |id: &str, label: &str, hint: &str, kind: Kind, enabled| {
            rows.push(Control::new(id, label, hint, kind, enabled))
        };
        add("group:theme", "主题", "", Kind::Heading, true);
        for (id, label, hint, values, current) in [
            (
                "theme",
                "主题",
                "",
                vec![("system", "跟随系统"), ("dark", "深色"), ("light", "浅色")],
                c.theme.name(),
            ),
            (
                "backdrop",
                "背景材质",
                "",
                vec![("acrylic", "亚克力"), ("mica", "云母"), ("solid", "纯色")],
                c.backdrop.name(),
            ),
        ] {
            let selected = values.iter().position(|(v, _)| *v == current).unwrap_or(0);
            add(
                id,
                label,
                hint,
                Kind::Select {
                    choices: values.into_iter().map(|(v, l)| (v.into(), l.into())).collect(),
                    selected,
                },
                true,
            );
        }
        add(
            "transparency",
            "透明度",
            "适用于亚克力和云母材质。",
            Kind::Slider {
                value: i64::from(c.transparency),
                min: 0,
                max: 100,
            },
            c.backdrop != Backdrop::Solid,
        );
        add("group:color", "颜色", "", Kind::Heading, true);
        // The Windows accent, a few named colors, and a color set in config.toml.
        let mut choices: Vec<(String, String)> = std::iter::once(("", "Windows 强调色"))
            .chain(HIGHLIGHTS.iter().copied())
            .map(|(value, label)| (value.into(), label.into()))
            .collect();
        let current = c.highlight_color.trim().to_uppercase();
        if !current.is_empty() && !choices.iter().any(|(value, _)| *value == current) {
            choices.push((current.clone(), format!("自定义 {current}")));
        }
        let selected = choices.iter().position(|(value, _)| *value == current).unwrap_or(0);
        add(
            "highlight_color",
            "高亮颜色",
            "启动器中选中项和匹配文字的颜色。",
            Kind::Select { choices, selected },
            true,
        );
        let tint_on = !c.dock_color.is_empty();
        add(
            "custom-color",
            "为程序坞和启动器着色",
            "",
            Kind::Toggle(tint_on),
            true,
        );
        let color = self.shown_color();
        add(
            "preset",
            "程序坞颜色",
            "",
            Kind::Select {
                choices: PRESETS.iter().map(|s| (s.to_string(), s.to_string())).collect(),
                selected: if c.dock_color.is_empty() && self.pending_color.is_none() {
                    PRESETS.len()
                } else {
                    PRESETS
                        .iter()
                        .position(|s| s.eq_ignore_ascii_case(color))
                        .unwrap_or(PRESETS.len())
                },
            },
            tint_on,
        );
        add(
            "picker",
            "自定义颜色",
            "不透明度仅适用于亚克力材质。",
            Kind::Button(color.into()),
            tint_on,
        );
        if tint_on && self.picker {
            add("dock_color_hex", "十六进制", "", Kind::Text(color.into()), true);
            for ((id, label), value) in [
                ("red", "红色"),
                ("green", "绿色"),
                ("blue", "蓝色"),
                ("alpha", "不透明度"),
            ]
            .into_iter()
            .zip(rgba(color))
            {
                add(
                    id,
                    label,
                    "",
                    Kind::Text(value.to_string()),
                    id != "alpha" || c.backdrop == Backdrop::Acrylic,
                );
            }
        }
        add("group:spacing", "大小", "", Kind::Heading, true);
        add(
            "dock_icon_size",
            "应用图标大小",
            "",
            Kind::Slider {
                value: c.dock_icon_size as i64,
                min: 24,
                max: 40,
            },
            c.dock,
        );
        add(
            "dock_margin",
            "程序坞边距",
            "",
            Kind::Slider {
                value: i64::from(c.dock_margin),
                min: 0,
                max: 24,
            },
            c.dock,
        );
    }

    fn launcher_rows(&self, rows: &mut Vec<Control>) {
        let c = &self.config;
        let edge = crate::dock::logic::Edge::parse(&c.dock_edge);
        let mut add = |id: &str, label: &str, hint: &str, kind: Kind, enabled| {
            rows.push(Control::new(id, label, hint, kind, enabled))
        };
        add("group:results", "结果", "", Kind::Heading, true);
        add(
            "max_results",
            "显示结果数量",
            "",
            Kind::Slider {
                value: c.max_results as i64,
                min: 1,
                max: 20,
            },
            true,
        );
        add(
            "show_recent",
            "最近使用的应用",
            "输入前显示。",
            Kind::Toggle(c.show_recent),
            true,
        );
        add(
            "clear_search",
            "打开后清空搜索",
            "",
            Kind::Toggle(c.clear_search),
            true,
        );
        add("group:placement", "位置", "", Kind::Heading, true);
        add(
            "position",
            "启动器显示在底部",
            "",
            Kind::Toggle(c.position == Position::Bottom),
            !c.dock || !edge.vertical(),
        );
        add("group:web", "网页", "", Kind::Heading, true);
        add(
            "search_url",
            "网页搜索网址",
            "使用 {query} 作为搜索词占位符。",
            Kind::Text(c.search_url.clone()),
            true,
        );
        add("group:files", "文件", "", Kind::Heading, true);
        add("file_search", "文件搜索", "", Kind::Toggle(c.file_search), true);
        add(
            "file_search_everything",
            "使用 Everything",
            "Everything 运行时搜索所有驱动器。",
            Kind::Toggle(c.file_search_everything),
            c.file_search,
        );
        add(
            "folder",
            "排除的文件夹",
            "始终跳过以点开头的文件夹。",
            Kind::Text(self.folder.clone()),
            c.file_search,
        );
        add("add-folder", "", "", Kind::Button("添加".into()), c.file_search);
        for (i, name) in c.file_search_exclude.iter().enumerate() {
            add(
                &format!("remove:{i}"),
                name,
                "",
                Kind::Button("移除".into()),
                c.file_search,
            );
        }
    }

    fn about_rows(&self, rows: &mut Vec<Control>) {
        let mut add =
            |id: &str, label: &str, hint: &str, kind: Kind| rows.push(Control::new(id, label, hint, kind, true));
        add("group:project", "项目", "", Kind::Heading);
        let version = format!("版本 {}", env!("CARGO_PKG_VERSION"));
        add("version", "Wisp", &version, Kind::Heading);
        add(
            "source",
            "源代码",
            "github.com/YuukiRitoTeng/wisp",
            Kind::Button("打开".into()),
        );
        // Also under General, beside the automatic check.
        self.update_status_rows(rows);
    }

    fn update_rows(&self, rows: &mut Vec<Control>) {
        self.update_status_rows(rows);
        if !self.preview && crate::install::standalone::can_install() {
            rows.push(Control::new(
                "install",
                "安装 Wisp",
                "将 Wisp 添加到开始菜单及设置 → 应用。",
                Kind::Button("安装".into()),
                true,
            ));
        }
    }

    fn update_status_rows(&self, rows: &mut Vec<Control>) {
        let mut add = |id, label, hint: &str, kind| rows.push(Control::new(id, label, hint, kind, true));
        let (status, label) = match &self.updates {
            Updates::Idle => ("".into(), "检查更新"),
            Updates::Checking => ("正在检查更新…".into(), "检查中…"),
            Updates::Latest => (
                if crate::channel::NIGHTLY {
                    "每日构建版本不检查更新。"
                } else {
                    "已是最新版本。"
                }
                .into(),
                "再次检查",
            ),
            Updates::Available(release) => (
                format!("Wisp {} 已发布。", release.version()),
                "安装并重启",
            ),
            Updates::Installing => ("正在安装并重启…".into(), "安装中…"),
            Updates::Failed(error) => (error.clone(), "重试"),
        };
        // Package-manager installs update through their manager.
        let status = match crate::install::current_manager() {
            Some(manager) if status.is_empty() => manager.instruction().to_string(),
            _ => status,
        };
        let status = match self.update_notice.status(crate::util::now_secs()) {
            Some(last) if status.is_empty() => last,
            Some(last) => format!("{status} {last}"),
            None => status,
        };
        add("update-action", "更新状态", &status, Kind::Button(label.into()));
        if matches!(self.updates, Updates::Available(_)) {
            add("release-notes", "", "", Kind::Link("更新内容".into()));
        }
    }
    pub(super) fn shown_color(&self) -> &str {
        self.pending_color
            .as_deref()
            .unwrap_or(if self.config.dock_color.is_empty() {
                &self.color
            } else {
                &self.config.dock_color
            })
    }
    pub(super) fn cancel_color(&mut self) {
        self.pending_color = None;
        if !self.hwnd.is_invalid() {
            unsafe {
                let _ = KillTimer(Some(self.hwnd), super::COLOR_TIMER);
            }
        }
    }
    pub(super) fn flush_color(&mut self) {
        let value = self.pending_color.take();
        self.cancel_color();
        if let Some(value) = value
            && value != self.config.dock_color
        {
            self.save("dock_color", value.into());
        }
    }
    fn queue_color(&mut self, value: String) {
        self.color = value.clone();
        self.pending_color = Some(value);
        if !self.hwnd.is_invalid() {
            unsafe {
                SetTimer(Some(self.hwnd), super::COLOR_TIMER, 250, None);
            }
        }
        self.rebuild();
    }
    pub(super) fn edit_color(&mut self, text: &str, channel: Option<&str>) {
        let mut color = rgba(self.shown_color());
        if let Some(channel) = channel {
            let Ok(value) = text.parse::<u8>() else {
                self.error = Some("请输入 0 到 255 的整数。".into());
                self.rebuild();
                return;
            };
            color[match channel {
                "red" => 0,
                "green" => 1,
                "blue" => 2,
                _ => 3,
            }] = value;
        } else {
            if text.is_empty() || crate::settings_config::validate_color(text).is_err() {
                self.error = Some("使用 #RRGGBB 或 #RRGGBBAA 格式。".into());
                self.rebuild();
                return;
            }
            let alpha = color[3];
            color = rgba(text);
            if text.trim().len() == 7 {
                color[3] = alpha;
            }
        }
        self.error = None;
        self.queue_color(format!(
            "#{:02X}{:02X}{:02X}{:02X}",
            color[0], color[1], color[2], color[3]
        ));
    }
    pub(super) fn add_folder(&mut self, text: &str) {
        let name = text.trim();
        if name.is_empty() || name.contains(['/', '\\']) {
            self.error = Some("请输入文件夹名称，例如 node_modules。".into());
        } else if self
            .config
            .file_search_exclude
            .iter()
            .any(|s| s.eq_ignore_ascii_case(name))
        {
            self.error = Some("该文件夹名称已在列表中。".into());
        } else {
            let mut folders = self.config.file_search_exclude.clone();
            folders.push(name.into());
            self.folder.clear();
            if self
                .focus
                .and_then(|i| self.controls.get(i))
                .is_some_and(|c| c.id == "folder")
            {
                self.editor = Editor::default();
            }
            self.save(
                "file_search_exclude",
                toml_edit::Value::Array(folders.iter().map(String::as_str).collect()),
            );
        }
        self.rebuild();
    }
    pub(super) fn page_action(&mut self, c: &Control, delta: i64, popup: bool, choice: Option<usize>) -> bool {
        if let Some(index) = c.id.strip_prefix("remove:").and_then(|s| s.parse::<usize>().ok()) {
            let mut folders = self.config.file_search_exclude.clone();
            if index < folders.len() {
                folders.remove(index);
                self.save(
                    "file_search_exclude",
                    toml_edit::Value::Array(folders.iter().map(String::as_str).collect()),
                );
            }
            return true;
        }
        match c.id.as_str() {
            "picker" => {
                self.picker = !self.picker;
            }
            "custom-color" => {
                if !self.config.dock_color.is_empty() {
                    self.color = self.shown_color().into();
                }
                self.cancel_color();
                self.save(
                    "dock_color",
                    if self.config.dock_color.is_empty() {
                        self.color.clone()
                    } else {
                        String::new()
                    }
                    .into(),
                );
            }
            "preset" => {
                if let Kind::Select { choices, selected } = &c.kind
                    && let Some(i) = self.choose(&c.rect, choices, *selected, delta, popup, choice)
                {
                    self.queue_color(choices[i].0.clone());
                }
            }
            "add-folder" => {
                self.add_folder(&self.folder.clone());
            }
            "update-action" => {
                if matches!(self.updates, Updates::Available(_)) {
                    self.install_update();
                } else if !self.preview {
                    self.check_updates();
                }
            }
            "install" => {
                if let Err(error) = crate::install::standalone::install_from_settings() {
                    crate::util::error_box(&error);
                }
            }
            "source" | "release-notes" => {
                let url = windows::core::HSTRING::from(if c.id == "source" {
                    "https://github.com/YuukiRitoTeng/wisp"
                } else {
                    "https://github.com/YuukiRitoTeng/wisp/releases/latest"
                });
                unsafe {
                    ShellExecuteW(
                        Some(self.hwnd),
                        windows::core::w!("open"),
                        PCWSTR(url.as_ptr()),
                        None,
                        None,
                        SW_SHOWNORMAL,
                    );
                }
            }
            "back" | "next" => {
                self.recording = None;
                if c.id == "next" && self.welcome == Some(2) {
                    unsafe {
                        let _ = PostMessageW(Some(self.hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
                    }
                } else {
                    if c.id == "next"
                        && !self.config.win_key
                        && let Err(error) = self.store.set("hotkey", self.config.hotkey.clone().into())
                    {
                        // Say why the step stays, rather than ignore the click.
                        self.error = Some(error);
                        self.rebuild();
                        return true;
                    }
                    self.welcome = self.welcome.map(|s| {
                        if c.id == "back" {
                            s.saturating_sub(1)
                        } else {
                            (s + 1).min(2)
                        }
                    });
                    self.conflict = system::powertoys_run_enabled().unwrap_or(false);
                    self.scroll = 0.;
                    self.focus = None;
                }
            }
            _ => return false,
        }
        self.rebuild();
        true
    }
    pub(super) fn text_changed(&mut self) {
        if self.focus == Some(0) {
            self.filter_changed();
            return;
        }
        let id = self
            .focus
            .and_then(|i| self.controls.get(i))
            .map(|c| c.id.clone())
            .unwrap_or_default();
        let text = self.editor.text().to_owned();
        match id.as_str() {
            "hotkey" => {
                self.error = crate::hotkey::parse(&text)
                    .err()
                    .or_else(|| crate::settings_config::shortcut_clash(&id, &text, &self.config));
            }
            "dock_hotkey" => {
                self.error = (!text.trim().is_empty())
                    .then(|| crate::hotkey::parse(&text).err())
                    .flatten()
                    .or_else(|| crate::settings_config::shortcut_clash(&id, &text, &self.config));
            }
            // Checked as it is typed, and saved when the field is left.
            "search_url" => self.error = crate::settings_config::validate_url(&text).err(),
            "dock_color_hex" | "red" | "green" | "blue" | "alpha" if !text.is_empty() => {
                self.edit_color(&text, if id == "dock_color_hex" { None } else { Some(&id) });
            }
            _ => {}
        }
        self.rebuild();
    }
    pub(super) fn hit(&self, lp: LPARAM) -> Option<usize> {
        let scale = self.dpi() as f32 / 96.;
        let x = (lp.0 as u16 as i16) as f32 / scale;
        let y = ((lp.0 >> 16) as u16 as i16) as f32 / scale;
        self.controls.iter().enumerate().rposition(|(i, c)| {
            let yy = y + if i >= SIDEBAR_COUNT { self.scroll } else { 0. };
            c.focusable()
                && (i < SIDEBAR_COUNT || y >= controls::HEADER)
                && x >= c.rect.left
                && x < c.rect.right
                && yy >= c.rect.top
                && yy < c.rect.bottom
        })
    }
}
pub(super) fn rgba(text: &str) -> [u8; 4] {
    let hex = text.trim().trim_start_matches('#');
    let mut result = [0, 0, 0, 255];
    for (i, value) in result.iter_mut().enumerate() {
        if let Some(part) = hex.get(i * 2..i * 2 + 2) {
            *value = u8::from_str_radix(part, 16).unwrap_or(0);
        }
    }
    result
}

/// Highlight colors offered in Settings, dark enough for text on the light theme.
const HIGHLIGHTS: [(&str, &str); 8] = [
    ("#73559C", "紫色"),
    ("#0F6CBD", "蓝色"),
    ("#0E7C86", "青色"),
    ("#107C41", "绿色"),
    ("#C4511F", "橙色"),
    ("#C42B1C", "红色"),
    ("#B4178E", "粉色"),
    ("#5F5F6B", "石墨灰"),
];
