// @Time    : 2026/12/9 03:40
// @Author  : fzf
// @FileName: pty_kitty.rs
// @Software: Siskin

//! Kitty 图片集成测试：真实 PTY 输出 APC _G，读线程发出带锚点的 `VtEvent::Image`。

use std::time::{Duration, Instant};

use crate::domain::session::SessionSpec;
use crate::domain::shell_spec::ShellKind;
use crate::io::vt::VtEvent;

#[test]
fn kitty_image_from_pty_is_anchored_at_the_cursor() {
    let spec = SessionSpec::command(
        "test",
        std::path::PathBuf::from("/bin/sh"),
        vec![
            "-c".into(),
            "printf 'ab\\033_Ga=T,f=32,s=1,v=1;AQIDBA==\\033\\\\'; sleep 2".into(),
        ],
    );
    let mut session = crate::app::Session::starting(31, "Kitty 会话", ShellKind::Sh);
    let (sender, receiver) = async_channel::unbounded();
    session
        .spawn_spec(&spec, sender, 0)
        .expect("测试环境必须能派生 PTY");
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut found = None;
    while found.is_none() && Instant::now() < deadline {
        while let Ok((_, event)) = receiver.try_recv() {
            if let VtEvent::Image {
                line,
                column,
                image,
            } = event
            {
                found = Some((line, column, image));
            }
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let (line, column, image) = found.expect("应收到 Kitty 图片事件");
    assert_eq!((line, column), (0, 2));
    assert!(image.place);
    assert_eq!((image.width, image.height), (Some(1), Some(1)));
    assert_eq!(image.data, vec![1, 2, 3, 4]);
    drop(session);
}

#[test]
fn iterm_inline_png_from_pty_is_anchored_at_the_cursor() {
    let spec = SessionSpec::command(
        "test",
        std::path::PathBuf::from("/bin/sh"),
        vec![
            "-c".into(),
            "printf 'ab\\033]1337;File=inline=1:%s\\007' iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB; sleep 2"
                .into(),
        ],
    );
    let mut session = crate::app::Session::starting(32, "iTerm 会话", ShellKind::Sh);
    let (sender, receiver) = async_channel::unbounded();
    session
        .spawn_spec(&spec, sender, 0)
        .expect("测试环境必须能派生 PTY");
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut found = None;
    while found.is_none() && Instant::now() < deadline {
        while let Ok((_, event)) = receiver.try_recv() {
            if let VtEvent::Image {
                line,
                column,
                image,
            } = event
            {
                found = Some((line, column, image));
            }
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let (line, column, image) = found.expect("应收到 iTerm2 图片事件");
    assert_eq!((line, column), (0, 2));
    assert_eq!(image.format, crate::io::kitty_graphics::KittyFormat::Png);
    assert_eq!((image.width, image.height), (Some(1), Some(1)));
    drop(session);
}

#[test]
fn sixel_from_pty_is_anchored_at_the_cursor() {
    let spec = SessionSpec::command(
        "test",
        std::path::PathBuf::from("/bin/sh"),
        vec![
            "-c".into(),
            "printf 'ab\\033Pq#1;2;100;0;0#1~~\\033\\\\'; sleep 2".into(),
        ],
    );
    let mut session = crate::app::Session::starting(33, "Sixel 会话", ShellKind::Sh);
    let (sender, receiver) = async_channel::unbounded();
    session
        .spawn_spec(&spec, sender, 0)
        .expect("测试环境必须能派生 PTY");
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut found = None;
    while found.is_none() && Instant::now() < deadline {
        while let Ok((_, event)) = receiver.try_recv() {
            if let VtEvent::Image {
                line,
                column,
                image,
            } = event
            {
                found = Some((line, column, image));
            }
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let (line, column, image) = found.expect("应收到 Sixel 图片事件");
    assert_eq!((line, column), (0, 2));
    assert_eq!((image.width, image.height), (Some(2), Some(6)));
    assert_eq!(&image.data[..4], &[255, 0, 0, 255]);
    drop(session);
}
