use crate::models::{AppSettings, DockMode, WindowGeometry};
use tauri::{LogicalPosition, LogicalSize, Position, Size, WebviewWindow};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MonitorRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// Clamp floating window bounds into visible monitor rects without treating `(0, 0)` as unset.
pub fn clamp_position(
    x: i32,
    y: i32,
    win_w: i32,
    win_h: i32,
    monitors: &[MonitorRect],
) -> (i32, i32) {
    if monitors.is_empty() {
        return (x, y);
    }

    // Check if the window center already lands inside a monitor
    let cx = x + win_w / 2;
    let cy = y + win_h / 2;
    if let Some(m) = monitors
        .iter()
        .find(|m| cx >= m.x && cx < m.x + m.width && cy >= m.y && cy < m.y + m.height)
    {
        let max_x = (m.x + m.width - win_w).max(m.x);
        let max_y = (m.y + m.height - win_h).max(m.y);
        return (x.clamp(m.x, max_x), y.clamp(m.y, max_y));
    }

    let primary = monitors[0];
    let centered_x = primary.x + ((primary.width - win_w) / 2).max(0);
    let centered_y = primary.y + ((primary.height - win_h) / 2).max(0);
    (centered_x, centered_y)
}

pub fn apply_dock_mode(window: &WebviewWindow, settings: &AppSettings, mode: DockMode) {
    let monitors: Vec<MonitorRect> = window
        .available_monitors()
        .unwrap_or_default()
        .into_iter()
        .map(|m| {
            let scale = m.scale_factor();
            let pos = m.position().to_logical::<f64>(scale);
            let sz = m.size().to_logical::<f64>(scale);
            MonitorRect {
                x: pos.x.round() as i32,
                y: pos.y.round() as i32,
                width: sz.width.round() as i32,
                height: sz.height.round() as i32,
            }
        })
        .collect();

    let active = window
        .current_monitor()
        .ok()
        .flatten()
        .map(|m| {
            let scale = m.scale_factor();
            let pos = m.position().to_logical::<f64>(scale);
            let sz = m.size().to_logical::<f64>(scale);
            MonitorRect {
                x: pos.x.round() as i32,
                y: pos.y.round() as i32,
                width: sz.width.round() as i32,
                height: sz.height.round() as i32,
            }
        })
        .or_else(|| monitors.first().copied())
        .unwrap_or(MonitorRect {
            x: 0,
            y: 0,
            width: 1440,
            height: 900,
        });

    match mode {
        DockMode::Floating => {
            let w = settings.window_geometry.width.max(620) as i32;
            let h = settings.window_geometry.height.max(420) as i32;
            let _ = window.set_size(Size::Logical(LogicalSize::new(w as f64, h as f64)));
            if let (Some(rx), Some(ry)) = (settings.window_geometry.x, settings.window_geometry.y) {
                let (cx, cy) = clamp_position(rx, ry, w, h, &monitors);
                let _ = window.set_position(Position::Logical(LogicalPosition::new(cx as f64, cy as f64)));
            } else {
                let cx = active.x + ((active.width - w) / 2).max(0);
                let cy = active.y + ((active.height - h) / 2).max(0);
                let _ = window.set_position(Position::Logical(LogicalPosition::new(cx as f64, cy as f64)));
            }
        }
        DockMode::BottomDock => {
            let margin_x = ((active.width as f64) * 0.04).round().max(18.0) as i32;
            let margin_bottom = 18;
            let w = (active.width - margin_x * 2).max(760);
            let h = 320;
            let x = active.x + (active.width - w) / 2;
            let y = active.y + active.height - h - margin_bottom;
            let _ = window.set_size(Size::Logical(LogicalSize::new(w as f64, h as f64)));
            let _ = window.set_position(Position::Logical(LogicalPosition::new(x as f64, y as f64)));
        }
        DockMode::SideDrawer => {
            let margin = 16;
            let w = 420.min((active.width - margin * 2).max(360));
            let h = (active.height - margin * 2 - 28).max(480);
            let x = active.x + active.width - w - margin;
            let y = active.y + 36;
            let _ = window.set_size(Size::Logical(LogicalSize::new(w as f64, h as f64)));
            let _ = window.set_position(Position::Logical(LogicalPosition::new(x as f64, y as f64)));
        }
    }
}

pub fn read_window_geometry(window: &WebviewWindow, mode: DockMode) -> Option<WindowGeometry> {
    let scale = window.scale_factor().ok()?;
    let pos = window.outer_position().ok()?.to_logical::<f64>(scale);
    let size = window.outer_size().ok()?.to_logical::<f64>(scale);
    Some(WindowGeometry {
        x: Some(pos.x.round() as i32),
        y: Some(pos.y.round() as i32),
        width: size.width.round().max(620.0) as u32,
        height: size.height.round().max(300.0) as u32,
        dock_mode: mode,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_origin_zero_zero_and_clamps_disconnected_monitor() {
        let monitors = vec![MonitorRect {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        }];
        assert_eq!(clamp_position(0, 0, 900, 600, &monitors), (0, 0));
        // Off-screen secondary monitor gets recentered cleanly on primary
        assert_eq!(clamp_position(3000, 200, 900, 600, &monitors), (510, 240));
    }
}
