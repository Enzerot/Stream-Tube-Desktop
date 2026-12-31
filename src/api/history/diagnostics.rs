use std::io::Write;
use std::sync::Mutex;

use crate::{incognito, store};

pub(crate) fn event(source: &'static str, action: &'static str, result: &'static str, count: Option<usize>) {
    static LOCK: Mutex<()> = Mutex::new(());
    if incognito::active() {
        return;
    }
    let Ok(_guard) = LOCK.lock() else { return };
    let path = store::data_dir().join("history-sync.log");
    let Ok(mut file) = std::fs::OpenOptions::new().append(true).open(&path) else { return };
    if file.metadata().is_ok_and(|m| m.len() >= 512 * 1024) {
        drop(file);
        if std::fs::rename(&path, path.with_extension("log.1")).is_err() {
            return;
        }
        let Ok(new) = std::fs::OpenOptions::new().create_new(true).append(true).open(&path) else { return };
        file = new;
    }
    let count = count.map(|n| format!(" items={n}")).unwrap_or_default();
    let _ = writeln!(file, "{} source={source} event={action} result={result}{count}", chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, false));
}
