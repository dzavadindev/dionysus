//! Watches XDG config directories, including creation of previously absent ones.

use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::path::PathBuf;

/// Owns the filesystem watcher; a config-directory rename or replacement
/// requires rearming it because backends may track the old directory inode.
#[derive(Debug)]
pub struct ConfigWatcher {
    dirs: Vec<PathBuf>,
    watched: Vec<PathBuf>,
    watcher: RecommendedWatcher,
}

impl ConfigWatcher {
    /// Starts listening for relevant config changes. Notify calls `on_change`
    /// from a watcher thread; UI consumers must forward work to their main thread.
    pub fn new<F>(dirs: Vec<PathBuf>, mut on_change: F) -> notify::Result<Self>
    where
        F: FnMut() + Send + 'static,
    {
        let watched_dirs = dirs.clone();
        let watcher = notify::recommended_watcher(move |event| match event {
            Ok(event) if affects_config(&event, &watched_dirs) => on_change(),
            Err(error) => eprintln!("Config watcher error: {error}"),
            _ => {}
        })?;
        let mut watch = Self {
            dirs,
            watched: Vec::new(),
            watcher,
        };
        watch.refresh();
        Ok(watch)
    }

    /// Replaces watches after a config event to follow newly created/replaced
    /// directories. Watching parents also detects removal and later recreation.
    pub fn refresh(&mut self) {
        // TODO: What the fuck is happening here
        for path in self.watched.drain(..) {
            let _ = self.watcher.unwatch(&path);
        }
        for path in watch_paths(&self.dirs) {
            match self.watcher.watch(&path, RecursiveMode::NonRecursive) {
                Ok(()) => self.watched.push(path),
                Err(error) => eprintln!("Could not watch {}: {error}", path.display()),
            }
        }
    }
}

/// Selects the target directory and its nearest existing parent. If part of
/// the path is missing, watching its nearest ancestor catches its creation.
pub(crate) fn watch_paths(dirs: &[PathBuf]) -> BTreeSet<PathBuf> {
    let mut paths = BTreeSet::new();
    for dir in dirs {
        if let Some(parent) = dir
            .parent()
            .and_then(|parent| parent.ancestors().find(|p| p.is_dir()))
        {
            paths.insert(parent.to_path_buf());
        }
        if dir.is_dir() {
            paths.insert(dir.clone());
        }
    }
    paths
}

/// Ignores unrelated events from parent directories while accepting .ini
/// changes (including atomic renames) and config-directory creation/removal.
pub(crate) fn affects_config(event: &Event, dirs: &[PathBuf]) -> bool {
    event.paths.iter().any(|path| {
        dirs.iter().any(|dir| {
            (path.extension() == Some(OsStr::new("ini")) && path.parent() == Some(dir))
                || path == dir
                || dir.starts_with(path)
        })
    })
}
