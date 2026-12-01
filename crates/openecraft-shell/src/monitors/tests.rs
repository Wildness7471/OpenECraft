use super::*;
use std::collections::HashMap;

#[derive(Default)]
struct Mem(HashMap<String, String>);

impl Files for Mem {
    fn read(&self, name: &str) -> Option<String> {
        self.0.get(name).cloned()
    }
    fn write(&mut self, name: &str, text: &str) {
        self.0.insert(name.into(), text.into());
    }
}

const LEFT: Monitor = Monitor { x: 0, y: 0, w: 1920, h: 1080 };
const RIGHT: Monitor = Monitor { x: 1920, y: 0, w: 2560, h: 1440 };

fn layout(dock: &str) -> Layout {
    Layout { workspace: "panel".into(), dock: dock.into(), pane_windows: format!("{{\"at\":\"{dock}\"}}"), ..Layout::default() }
}

#[test]
fn the_key_does_not_depend_on_the_order_and_tells_setups_apart() {
    assert_eq!(setup_key(&[LEFT, RIGHT]), setup_key(&[RIGHT, LEFT]));
    assert_ne!(setup_key(&[LEFT, RIGHT]), setup_key(&[LEFT]));
    assert_ne!(setup_key(&[LEFT]), setup_key(&[Monitor { x: -1920, ..LEFT }]));
    assert_eq!(setup_key(&[]), "");
    assert!(file_name(&setup_key(&[LEFT, RIGHT])).chars().all(|c| c.is_ascii_alphanumeric() || "-_+.".contains(c)));
}

#[test]
fn unplugging_and_plugging_a_monitor_brings_back_the_file_of_the_setup() {
    let mut files = Mem::default();
    let mut f = Follower::default();
    let mut now = layout("two monitors");
    // Started with two monitors: nothing to restore, the arrangement is kept in a file.
    assert!(f.update(&[LEFT, RIGHT], &mut files, &mut || now.clone()).is_none());
    assert!(f.update(&[LEFT, RIGHT], &mut files, &mut || now.clone()).is_none());
    assert_eq!(files.0.len(), 1);
    // The user moves a window: the file follows.
    now = layout("two monitors, moved");
    assert!(f.update(&[RIGHT, LEFT], &mut files, &mut || now.clone()).is_none());
    // The monitor is unplugged: the system moves the windows, the file of one monitor
    // does not exist yet, the arrangement stays.
    now = layout("gathered on one monitor");
    assert!(f.update(&[LEFT], &mut files, &mut || now.clone()).is_none());
    // Kept for the setup of one monitor from now on.
    now = layout("one monitor, arranged");
    assert!(f.update(&[LEFT], &mut files, &mut || now.clone()).is_none());
    assert_eq!(files.0.len(), 2);
    // Plugged in again: the file of two monitors comes back, as the user left it.
    let back = f.update(&[LEFT, RIGHT], &mut files, &mut || now.clone()).expect("the saved workspace");
    assert_eq!(back.dock, "two monitors, moved");
    assert_eq!(back.pane_windows, "{\"at\":\"two monitors, moved\"}");
    // And unplugged once more: the file of one monitor.
    let back = f.update(&[LEFT], &mut files, &mut || back.clone()).expect("the saved workspace");
    assert_eq!(back.dock, "one monitor, arranged");
}

#[test]
fn the_file_of_a_setup_is_not_changed_by_what_the_system_does_when_the_setup_changes() {
    let mut files = Mem::default();
    let mut f = Follower::default();
    f.update(&[LEFT, RIGHT], &mut files, &mut || layout("good"));
    f.update(&[LEFT, RIGHT], &mut files, &mut || layout("good"));
    // The setup changes; the windows seen in the same call are the moved ones.
    f.update(&[LEFT], &mut files, &mut || layout("moved by the system"));
    let name = file_name(&setup_key(&[LEFT, RIGHT]));
    assert!(files.0[&name].contains("good"));
}

#[test]
fn no_monitors_and_unreadable_files_change_nothing() {
    let mut files = Mem::default();
    let mut f = Follower::default();
    assert!(f.update(&[], &mut files, &mut || layout("x")).is_none());
    assert!(files.0.is_empty());
    f.update(&[LEFT], &mut files, &mut || layout("x"));
    files.write(&file_name(&setup_key(&[RIGHT])), "not json");
    assert!(f.update(&[RIGHT], &mut files, &mut || layout("x")).is_none());
}

#[test]
fn a_point_is_on_a_monitor_by_its_pixels() {
    assert!(RIGHT.holds([1920.0, 0.0]));
    assert!(!LEFT.holds([1920.0, 0.0]));
    assert!(!LEFT.holds([-1.0, 5.0]));
}
