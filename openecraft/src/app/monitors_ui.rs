//! Workspaces per monitor setup (see `crate::monitors`): the arrangement of the editor is
//! kept in one JSON file per setup of the monitors, and the file of a setup comes back
//! when a monitor is unplugged or plugged in again. The logic is in the library; this
//! feeds it the monitors of the system and the files of the data folder.

use super::*;
use crate::monitors::{Files, Follower, Monitor};

/// The files of the setups in a folder of the data of the app.
struct Folder(String);

impl Files for Folder {
    fn read(&self, name: &str) -> Option<String> {
        let bytes = openecraft_ui::io::read_file(&format!("{}/{name}", self.0)).ok()?;
        String::from_utf8(bytes).ok()
    }

    fn write(&mut self, name: &str, text: &str) {
        let _ = openecraft_ui::io::write_file(&format!("{}/{name}", self.0), text.as_bytes());
    }
}

/// Follows the monitors of the system (desktop; the browser has one setup).
#[derive(Debug, Default)]
pub(super) struct MonitorSetups {
    follower: Follower,
    /// Frames until the monitors are asked again.
    wait: u8,
}

/// Frames between two questions to the system for its monitors.
const EVERY: u8 = 15;

impl App {
    /// Every frame: keeps the places of the windows in the file of the setup and
    /// restores the file of a setup that comes back.
    pub(super) fn follow_monitors(&mut self, ctx: &egui::Context) {
        if !self.own_windows {
            return;
        }
        if self.monitor_setups.wait > 0 {
            self.monitor_setups.wait -= 1;
            return;
        }
        self.monitor_setups.wait = EVERY;
        let Some(folder) = openecraft_ui::io::data_folder("workspaces") else { return };
        let mut monitors: Vec<Monitor> = openecraft_ui::io::monitors().into_iter().map(|[x, y, w, h]| Monitor { x, y, w: w.max(0) as u32, h: h.max(0) as u32 }).collect();
        if monitors.is_empty() {
            // Where the system lists none, the monitor of the main window is the setup.
            let (size, ppp) = ctx.input(|i| (i.viewport().monitor_size, i.pixels_per_point));
            monitors = size.map(|s| Monitor { x: 0, y: 0, w: (s.x * ppp) as u32, h: (s.y * ppp) as u32 }).into_iter().collect();
        }
        let mut files = Folder(folder);
        let mut follower = std::mem::take(&mut self.monitor_setups.follower);
        let restored = follower.update(&monitors, &mut files, &mut || self.current_layout(""));
        self.monitor_setups.follower = follower;
        if let Some(layout) = restored {
            self.apply_layout(&layout);
            self.shell.windows.clamp(&monitors);
        }
    }
}
