// @Time    : 2026/11/5 12:22
// @Author  : fzf
// @FileName: palette.rs
// @Software: Siskin

//! 命令面板状态与指令层操作。查询串、选中项、过滤排序和结果执行
//! 都在这里；动作本身由 `Action::run` 执行。

use super::SiskinApp;
use super::fuzzy::fuzzy_match;
use super::palette_entries::PaletteEntry;
use crate::domain::Action;

#[derive(Clone, Debug, Default)]
pub(crate) struct CommandPalette {
    pub query: String,
    pub selected: usize,
}

impl CommandPalette {
    pub fn type_char(&mut self, ch: char) {
        if !ch.is_control() {
            self.query.push(ch);
            self.selected = 0;
        }
    }

    pub fn backspace(&mut self) {
        self.query.pop();
        self.selected = 0;
    }

    /// 条目的最高相关分。label 命中权重最高，其次是 keywords、
    /// keys、hint；空查询返回 0（全部展示，由 `ranked` 排最近优先）。
    pub fn score(&self, entry: &PaletteEntry) -> Option<i32> {
        let query = self.query.trim();
        if query.is_empty() {
            return Some(0);
        }
        let label = fuzzy_match(query, entry.label).map(|m| m.score * 2);
        let keywords = fuzzy_match(query, entry.keywords).map(|m| m.score);
        let keys = fuzzy_match(query, entry.keys).map(|m| m.score);
        let hint = fuzzy_match(query, entry.hint).map(|m| m.score);
        [label, keywords, keys, hint].into_iter().flatten().max()
    }

    /// 查询在 label 里的命中区间（字节偏移），供 UI 高亮；
    /// label 没命中时为空，UI 就不画高亮。
    pub fn label_ranges(&self, entry: &PaletteEntry) -> Vec<(usize, usize)> {
        fuzzy_match(self.query.trim(), entry.label)
            .map(|m| m.ranges)
            .unwrap_or_default()
    }

    /// 排好序的条目下标（下标指向 `PALETTE_ENTRIES`），附带分数：
    /// 空查询时最近操作在前、其余按原顺序；有查询时按模糊分从高到低，
    /// 最近操作加 20 分置前加权，同分保持原顺序。
    pub fn ranked(&self, recent: &[Action]) -> Vec<(usize, i32)> {
        let empty = self.query.trim().is_empty();
        let mut ranked: Vec<(usize, i32, usize)> = super::PALETTE_ENTRIES
            .iter()
            .enumerate()
            .filter_map(|(index, entry)| {
                let mut score = self.score(entry)?;
                let recent_rank = recent
                    .iter()
                    .position(|action| *action == entry.action)
                    .unwrap_or(usize::MAX);
                if recent_rank != usize::MAX {
                    score += 20;
                }
                Some((index, score, recent_rank))
            })
            .collect();
        ranked.sort_by(|a, b| {
            if empty {
                // 空查询：最近在前，同级按原顺序。
                a.2.cmp(&b.2).then(a.0.cmp(&b.0))
            } else {
                b.1.cmp(&a.1).then(a.0.cmp(&b.0))
            }
        });
        ranked
            .into_iter()
            .map(|(index, score, _)| (index, score))
            .collect()
    }

    pub fn move_selection(&mut self, down: bool, count: usize) {
        if count == 0 {
            return;
        }
        self.selected = if down {
            (self.selected + 1).min(count - 1)
        } else {
            self.selected.saturating_sub(1)
        };
    }
}

/// 指令层的一条结果。动作模式沿用 `PALETTE_ENTRIES`，其余模式按需生成。
#[derive(Clone)]
pub(crate) enum PaletteItem {
    Action(&'static PaletteEntry),
    /// 标签下标与显示标题。
    Session(usize, String),
    /// 回滚搜索的查询词。
    Search(String),
    Settings(crate::settings::SettingsSection),
}

impl PaletteItem {
    /// 标题、说明、右侧键位提示。
    pub fn texts(&self) -> (String, String, String) {
        match self {
            Self::Action(entry) => (entry.label.into(), entry.hint.into(), entry.keys.into()),
            Self::Session(_, title) => (title.clone(), "切换到该会话".into(), "@".into()),
            Self::Search(query) => (
                format!("在回滚中搜索「{query}」"),
                "打开搜索条并填入查询词".into(),
                "/".into(),
            ),
            Self::Settings(section) => (
                section.title().into(),
                section.description().into(),
                ":".into(),
            ),
        }
    }
}

// ---- 指令层（从 `app/mod.rs` 移入，行为不变） ----

impl SiskinApp {
    pub(crate) fn open_palette(&mut self) {
        self.font_picker = None;
        self.color_edit = None;
        self.set_surface(
            self.surface
                .with_overlay(crate::domain::surface::Overlay::Command(
                    crate::domain::surface::LayerMode::Actions,
                )),
        );
        self.palette = Some(CommandPalette::default());
        self.request_focus = true;
    }

    /// `Ctrl+Shift+O`：打开指令层并预填 `@`，直接进会话模式。
    pub(crate) fn open_session_layer(&mut self) {
        self.open_palette();
        if let Some(palette) = self.palette.as_mut() {
            palette.type_char('@');
        }
        self.sync_layer_mode();
    }

    pub(crate) fn close_palette(&mut self) {
        self.palette = None;
        if matches!(
            self.surface.overlay(),
            Some(crate::domain::surface::Overlay::Command(_))
        ) {
            self.surface = self.surface.without_overlay();
        }
    }

    /// 查询词前缀决定指令层模式（`>` `@` `/` `:`）。
    fn sync_layer_mode(&mut self) {
        let Some(palette) = self.palette.as_ref() else {
            return;
        };
        let (mode, _) = crate::domain::surface::LayerMode::from_query(&palette.query);
        self.surface = self
            .surface
            .with_overlay(crate::domain::surface::Overlay::Command(mode));
    }

    pub(crate) fn palette_open(&self) -> bool {
        matches!(
            self.surface.overlay(),
            Some(crate::domain::surface::Overlay::Command(_))
        ) && self.palette.is_some()
    }

    /// 按查询前缀生成结果：`>`/无前缀为动作，`@` 会话，`/` 回滚搜索，`:` 设置分区。
    pub(crate) fn palette_items(&self) -> Vec<PaletteItem> {
        use crate::domain::surface::LayerMode;
        let query = self
            .palette
            .as_ref()
            .map(|palette| palette.query.clone())
            .unwrap_or_default();
        let (mode, rest) = LayerMode::from_query(&query);
        let rest = rest.trim();
        let hit = |text: &str| rest.is_empty() || fuzzy_match(rest, text).is_some();
        match mode {
            LayerMode::Actions => {
                let palette = CommandPalette {
                    query: rest.to_string(),
                    selected: 0,
                };
                palette
                    .ranked(&self.palette_recent)
                    .into_iter()
                    .map(|(index, _)| PaletteItem::Action(&super::PALETTE_ENTRIES[index]))
                    .collect()
            }
            LayerMode::Sessions => self
                .tab_indices()
                .into_iter()
                .filter_map(|index| {
                    let title = self.sessions.get(index)?.display_title();
                    hit(&title).then_some(PaletteItem::Session(index, title))
                })
                .collect(),
            LayerMode::Scrollback => {
                if rest.is_empty() {
                    Vec::new()
                } else {
                    vec![PaletteItem::Search(rest.to_string())]
                }
            }
            LayerMode::Settings => crate::settings::SettingsSection::ALL
                .into_iter()
                .filter(|section| hit(section.title()))
                .map(PaletteItem::Settings)
                .collect(),
            // A1-3 接上请求后在这里显示候选命令。
            LayerMode::Ask => Vec::new(),
        }
    }

    pub(crate) fn run_palette_item(&mut self, item: PaletteItem) {
        match item {
            PaletteItem::Action(entry) => {
                self.dispatch(entry.action);
            }
            PaletteItem::Session(index, _) => self.select_session(index),
            PaletteItem::Search(query) => {
                self.open_search();
                for ch in query.chars() {
                    self.search_type(ch);
                }
            }
            PaletteItem::Settings(section) => {
                self.open_settings();
                self.select_settings_section(section);
            }
        }
    }

    /// 命令面板的“最近操作”：最多 5 条，最新的在前；打开面板
    /// 本身不记，避免每次打开都把它顶到第一位。
    pub(crate) fn record_recent(&mut self, action: Action) {
        self.palette_recent.retain(|&item| item != action);
        self.palette_recent.insert(0, action);
        self.palette_recent.truncate(5);
    }

    pub(crate) fn palette_type(&mut self, ch: char) {
        if let Some(palette) = self.palette.as_mut() {
            palette.type_char(ch);
        }
        self.sync_layer_mode();
    }

    pub(crate) fn palette_backspace(&mut self) {
        if let Some(palette) = self.palette.as_mut() {
            palette.backspace();
        }
        self.sync_layer_mode();
    }

    pub(crate) fn palette_move(&mut self, down: bool) {
        let count = self.palette_items().len();
        if let Some(palette) = self.palette.as_mut() {
            palette.move_selection(down, count);
        }
    }

    pub(crate) fn palette_confirm(&mut self) {
        let Some(palette) = self.palette.clone() else {
            return;
        };
        let items = self.palette_items();
        let Some(item) = items
            .get(palette.selected.min(items.len().saturating_sub(1)))
            .cloned()
        else {
            self.close_palette();
            return;
        };
        self.close_palette();
        self.run_palette_item(item);
    }
}
