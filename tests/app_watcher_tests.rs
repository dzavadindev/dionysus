use dionysus::core::watchers::app_watcher::affects_catalog;
use notify::{
    Event, EventKind, RecursiveMode, Watcher,
    event::{AccessKind, AccessMode, CreateKind, ModifyKind, RemoveKind, RenameMode},
};
use std::{fs, path::PathBuf, sync::mpsc, time::Duration};

#[test]
fn reading_a_desktop_file_does_not_trigger_a_rescan() {
    let path = PathBuf::from("/tmp/applications/example.desktop");
    for kind in [
        EventKind::Access(AccessKind::Open(AccessMode::Read)),
        EventKind::Access(AccessKind::Close(AccessMode::Read)),
        EventKind::Access(AccessKind::Read),
    ] {
        assert!(!affects_catalog(&Event::new(kind).add_path(path.clone())));
    }
}

#[test]
fn reading_a_watched_desktop_file_emits_only_access_events() {
    let dir = std::env::temp_dir().join(format!("dionysus-app-watcher-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let file = dir.join("example.desktop");
    fs::write(&file, "[Desktop Entry]\nName=Example\n").unwrap();

    let (tx, rx) = mpsc::channel();
    let mut watcher = notify::recommended_watcher(move |event| tx.send(event).unwrap()).unwrap();
    watcher.watch(&dir, RecursiveMode::NonRecursive).unwrap();
    fs::read_to_string(&file).unwrap();

    let event = rx.recv_timeout(Duration::from_secs(2)).unwrap().unwrap();
    assert!(matches!(event.kind, EventKind::Access(_)), "{event:?}");
    assert!(!affects_catalog(&event));

    drop(watcher);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn desktop_file_changes_trigger_a_rescan() {
    let path = PathBuf::from("/tmp/applications/example.desktop");
    for kind in [
        EventKind::Create(CreateKind::File),
        EventKind::Modify(ModifyKind::Data(notify::event::DataChange::Any)),
        EventKind::Remove(RemoveKind::File),
        EventKind::Modify(ModifyKind::Name(RenameMode::Both)),
    ] {
        assert!(affects_catalog(&Event::new(kind).add_path(path.clone())));
    }
}

#[test]
fn unrelated_paths_do_not_trigger_a_rescan() {
    let event = Event::new(EventKind::Modify(ModifyKind::Any))
        .add_path(PathBuf::from("/tmp/applications/notes.txt"));
    assert!(!affects_catalog(&event));
}
