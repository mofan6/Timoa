use super::{AboutWindow, AlertWindow, MainWindow, Theme, apply_native_theme, native, show_popup};
use slint::{ComponentHandle, winit_030::winit::{event_loop::EventLoop, platform::windows::EventLoopBuilderExtWindows}};
use std::{cell::Cell, ptr::null_mut, rc::Rc, time::{Duration, Instant}};
use windows_sys::Win32::{
    Foundation::{HWND, RECT},
    Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromWindow},
    UI::WindowsAndMessaging::{GW_OWNER, GetWindow, GetWindowRect, IsIconic, IsWindowVisible, SW_SHOWMINNOACTIVE, ShowWindow},
};

fn is_centered_on_primary(hwnd: HWND) -> bool {
    let mut rect = RECT::default();
    let mut monitor = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe {
        if GetWindowRect(hwnd, &mut rect) == 0
            || GetMonitorInfoW(MonitorFromWindow(null_mut(), MONITOR_DEFAULTTOPRIMARY), &mut monitor) == 0 {
            return false;
        }
    }
    let work = monitor.rcWork;
    let width = rect.right - rect.left;
    let height = rect.bottom - rect.top;
    width >= 300 && height >= 100
        && rect.left == (work.left + (work.right - work.left - width) / 2).max(work.left)
        && rect.top == (work.top + (work.bottom - work.top - height) / 2).max(work.top)
}

#[test]
#[ignore = "opens temporary windows on an interactive Windows desktop"]
fn popup_placement_and_ownership() -> Result<(), Box<dyn std::error::Error>> {
    let mut builder = EventLoop::with_user_event();
    builder.with_any_thread(true);
    slint::BackendSelector::new().backend_name("winit-software".into())
        .with_winit_event_loop_builder(builder)
        .with_winit_window_attributes_hook(|attributes| attributes.with_active(false))
        .select()?;

    let parent = MainWindow::new()?;
    let tray_alert = AlertWindow::new()?;
    tray_alert.set_label("Tray reminder".into());
    show_popup(&tray_alert, Some(&parent), false)?;

    let about = AboutWindow::new()?;
    let visible_alert = AlertWindow::new()?;
    let minimized_alert = AlertWindow::new()?;
    minimized_alert.set_label("Long reminder name ".repeat(500).into());
    let step = Rc::new(Cell::new(0));
    let progress = step.clone();
    let start = Instant::now();
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, Duration::from_millis(30), move || {
        if start.elapsed() > Duration::from_secs(8) {
            slint::quit_event_loop().unwrap();
            return;
        }
        match progress.get() {
            0 if native::hwnd(tray_alert.window()).is_some_and(is_centered_on_primary) => {
                tray_alert.hide().unwrap();
                parent.show().unwrap();
                progress.set(1);
            }
            1 if native::hwnd(parent.window()).is_some_and(|hwnd| unsafe { IsWindowVisible(hwnd) != 0 }) => {
                show_popup(&about, Some(&parent), true).unwrap();
                show_popup(&visible_alert, Some(&parent), false).unwrap();
                progress.set(2);
            }
            2 => {
                let (Some(owner), Some(dialog), Some(reminder)) = (native::hwnd(parent.window()),
                    native::hwnd(about.window()), native::hwnd(visible_alert.window())) else { return; };
                if unsafe { GetWindow(dialog, GW_OWNER) } != owner { return; }
                about.global::<Theme>().set_dark(false);
                apply_native_theme(&about);
                assert_eq!(unsafe { GetWindow(dialog, GW_OWNER) }, owner);
                assert!(unsafe { GetWindow(reminder, GW_OWNER) }.is_null());
                unsafe { ShowWindow(owner, SW_SHOWMINNOACTIVE); }
                progress.set(3);
            }
            3 if native::hwnd(parent.window()).is_some_and(|hwnd| unsafe { IsIconic(hwnd) != 0 }) => {
                let reminder = native::hwnd(visible_alert.window()).unwrap();
                assert_ne!(unsafe { IsWindowVisible(reminder) }, 0);
                visible_alert.hide().unwrap();
                show_popup(&minimized_alert, Some(&parent), false).unwrap();
                progress.set(4);
            }
            4 if native::hwnd(minimized_alert.window()).is_some_and(is_centered_on_primary) => {
                let window = minimized_alert.window();
                assert!((window.size().height as f32) / window.scale_factor() <= 284.);
                minimized_alert.hide().unwrap();
                about.hide().unwrap();
                parent.hide().unwrap();
                progress.set(5);
                slint::quit_event_loop().unwrap();
            }
            _ => {}
        }
    });
    slint::run_event_loop_until_quit()?;
    assert_eq!(step.get(), 5, "popup check did not finish at step {}", step.get());
    Ok(())
}
