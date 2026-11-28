#[path = "../src/core/watchers/config_watcher.rs"]
mod config_watcher;

use notify::{Event, EventKind, event::CreateKind};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_DIR: AtomicUsize = AtomicUsize::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "dionysus-config-watch-test-{}-{}",
            std::process::id(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn watches_nearest_existing_ancestor_then_target_and_parent_as_they_appear() {
    let root = TempDir::new();
    let parent = root.path().join("config-home");
    let target = parent.join("dionysus");
    assert_eq!(
        config_watcher::watch_paths(std::slice::from_ref(&target)),
        [root.path().to_path_buf()].into()
    );

    fs::create_dir(&parent).unwrap();
    assert_eq!(
        config_watcher::watch_paths(std::slice::from_ref(&target)),
        [parent.clone()].into()
    );

    fs::create_dir(&target).unwrap();
    assert_eq!(
        config_watcher::watch_paths(std::slice::from_ref(&target)),
        [parent, target].into()
    );
}

#[test]
fn accepts_ini_edits_and_directory_creation_but_ignores_unrelated_files() {
    let root = TempDir::new();
    let dir = root.path().join("config-home/dionysus");
    let event = |path| Event::new(EventKind::Create(CreateKind::Any)).add_path(path);
    assert!(config_watcher::affects_config(
        &event(dir.join("colors.ini")),
        std::slice::from_ref(&dir)
    ));
    let atomic_save = Event::new(EventKind::Create(CreateKind::Any))
        .add_path(dir.join("config.ini.tmp"))
        .add_path(dir.join("config.ini"));
    assert!(config_watcher::affects_config(
        &atomic_save,
        std::slice::from_ref(&dir)
    ));
    assert!(config_watcher::affects_config(
        &event(dir.clone()),
        std::slice::from_ref(&dir)
    ));
    assert!(config_watcher::affects_config(
        &event(root.path().join("config-home")),
        std::slice::from_ref(&dir)
    ));
    assert!(!config_watcher::affects_config(
        &event(root.path().join("other.ini")),
        std::slice::from_ref(&dir)
    ));
    assert!(!config_watcher::affects_config(
        &event(dir.join("notes.txt")),
        std::slice::from_ref(&dir)
    ));
}
