// @Time    : 2026/11/4 23:30
// @Author  : fzf
// @FileName: palettes.rs
// @Software: Siskin

//! 内置配色。色值以官方色板为准（Catppuccin Mocha、Tokyo Night
//! 取自各自上游色板，见 `docs/themes.md`）；其余四套按同一套
//! WCAG 4.5:1 标尺校准过，`theme::tests` 里逐套断言。

use super::{Palette, ThemeId};

pub const PAPER: Palette = Palette {
    id: ThemeId::Paper,
    dark: false,
    // HTML 设计稿的默认浅色：蓝灰画布、接近白的终端与柔和蓝强调。
    canvas: 0xedf4ff,
    window: 0xffffff,
    sidebar: 0xf2f7fe,
    terminal: 0xf9fbfe,
    ink: 0x172033,
    muted: 0x47566d,
    faint: 0x66738a,
    border: 0xcbd8e8,
    hairline: 0xdce5f1,
    tint: 0xeaf4ff,
    accent: 0x176ac6,
    accent_soft: 0xaed0f7,
    badge: 0xeaf4ff,
    success: 0x07845b,
    prompt: 0x8067e8,
    command: 0x1d2b3d,
    output: 0x1d2b3d,
    system: 0x536178,
    path: 0x176ac6,
    ok: 0x07845b,
    warn: 0x9a6200,
    error: 0xb7374d,
    link: 0x176ac6,
    faint_text: 0x66738a,
};

pub const GRAPHITE: Palette = Palette {
    id: ThemeId::Graphite,
    dark: true,
    // 设计稿的深色版本不是中性灰，而是同一信息架构下的深蓝工作台。
    canvas: 0x101724,
    window: 0x1b2536,
    sidebar: 0x121b28,
    terminal: 0x0d1521,
    ink: 0xedf3ff,
    muted: 0xa7b4c7,
    faint: 0x8798b1,
    border: 0x4a5b75,
    hairline: 0x34435a,
    tint: 0x1c3c66,
    accent: 0x64abff,
    accent_soft: 0x2b5688,
    badge: 0x263248,
    success: 0x6de3ad,
    prompt: 0xc5a5ef,
    command: 0xe6eefb,
    output: 0xc6d3e5,
    system: 0x8798b1,
    path: 0x74b5ff,
    ok: 0x6de3ad,
    warn: 0xf5ca71,
    error: 0xfb8292,
    link: 0x8dc3ff,
    faint_text: 0x8798b1,
};

pub const MOSS: Palette = Palette {
    id: ThemeId::Moss,
    dark: false,
    canvas: 0xdde5d9,
    window: 0xf4f8f0,
    sidebar: 0xe8efdf,
    terminal: 0xfbfdf7,
    ink: 0x222a22,
    // 旧 muted 0x66735f 只有 4.7:1，压深一档给 faint 留出梯度。
    muted: 0x5b6854,
    // 旧 faint 0x8d9a86 在窗口底上只有 2.8:1；取旧 muted 的值，仍弱于 muted。
    faint: 0x66735f,
    border: 0xcbd7c2,
    hairline: 0xdde7d5,
    tint: 0xdcebd3,
    accent: 0x2f6b3c,
    accent_soft: 0xc4d9b9,
    badge: 0xe3ecdb,
    success: 0x2f6b3c,
    prompt: 0x6a4f8f,
    command: 0x222a22,
    output: 0x3f4a3d,
    // 旧 system 0x76836f 在终端底上只有 3.9:1；与 muted 对齐。
    system: 0x5b6854,
    path: 0x2f6b3c,
    ok: 0x2f6b3c,
    warn: 0x8a6414,
    error: 0x9c3b34,
    link: 0x38628f,
    // 旧 faint_text 0x9aa691 在终端底上只有 2.5:1；与 faint 对齐。
    faint_text: 0x66735f,
};

pub const DUSK: Palette = Palette {
    id: ThemeId::Dusk,
    dark: true,
    canvas: 0x171a24,
    window: 0x1e222e,
    sidebar: 0x1a1e29,
    terminal: 0x161923,
    ink: 0xe4e6ef,
    muted: 0xa0a6b8,
    // 旧 faint 0x717892 在窗口底上只有 3.6:1；取 system 的值，仍弱于 muted。
    faint: 0x8b92a8,
    border: 0x2f3546,
    hairline: 0x252a38,
    tint: 0x27324a,
    accent: 0x7fa6e8,
    accent_soft: 0x33415e,
    badge: 0x272c3a,
    success: 0x7fc9a2,
    prompt: 0xc3a6ef,
    command: 0xf0f2fa,
    output: 0xc6cbdb,
    system: 0x8b92a8,
    path: 0x7fc9a2,
    ok: 0x7fc9a2,
    warn: 0xe0b96f,
    error: 0xe48b8b,
    link: 0x8db6f0,
    // 旧 faint_text 0x646b82 在终端底上只有 3.3:1；与 faint 对齐。
    faint_text: 0x8b92a8,
};

/// Catppuccin Mocha。色值取自上游色板（`docs/themes.md` 有来源）：
/// base/mantle/crust 作四级底色，text/subtext 作三级文字，
/// mauve 作强调色（也是光标色），surface 作选区与边框。
pub const CATPPUCCIN_MOCHA: Palette = Palette {
    id: ThemeId::CatppuccinMocha,
    dark: true,
    canvas: 0x11111b,
    window: 0x1e1e2e,
    sidebar: 0x181825,
    // 终端底用 mantle，比窗口底深一档，与其余深色主题的层级一致。
    terminal: 0x181825,
    ink: 0xcdd6f4,
    muted: 0xbac2de,
    faint: 0xa6adc8,
    border: 0x313244,
    hairline: 0x181825,
    tint: 0x313244,
    accent: 0xcba6f7,
    accent_soft: 0x45475a,
    badge: 0x313244,
    success: 0xa6e3a1,
    prompt: 0xf5c2e7,
    command: 0xcdd6f4,
    output: 0xbac2de,
    system: 0xa6adc8,
    path: 0x89b4fa,
    ok: 0xa6e3a1,
    warn: 0xf9e2af,
    error: 0xf38ba8,
    link: 0x89dceb,
    faint_text: 0xa6adc8,
};

/// Tokyo Night（Night 变体）。色值取自上游色板（`docs/themes.md` 有来源）：
/// bg/bg_dark 作底色，fg/fg_dark 作文字，blue 作强调色（也是光标色），
/// bg_visual（#283457）是本主题官方的选区色。
pub const TOKYO_NIGHT: Palette = Palette {
    id: ThemeId::TokyoNight,
    dark: true,
    canvas: 0x16161e,
    window: 0x1a1b26,
    sidebar: 0x16161e,
    terminal: 0x16161e,
    ink: 0xc0caf5,
    muted: 0xa9b1d6,
    // 官方 dark5 #737aa2 在窗口底上只有 4.1:1，未达 4.5，往 fg 方向提亮一档；
    // 仍弱于 muted（8.1:1），保留“弱化文字”的梯度。
    faint: 0x7f8bb3,
    border: 0x292e42,
    // 本主题的光标行底色，比窗口底略深一档。
    hairline: 0x232433,
    tint: 0x283457,
    accent: 0x7aa2f7,
    accent_soft: 0x292e42,
    badge: 0x292e42,
    success: 0x9ece6a,
    prompt: 0xbb9af7,
    command: 0xc0caf5,
    output: 0xa9b1d6,
    system: 0x7f8bb3,
    path: 0x7aa2f7,
    ok: 0x9ece6a,
    warn: 0xe0af68,
    error: 0xf7768e,
    link: 0x7dcfff,
    faint_text: 0x7f8bb3,
};
