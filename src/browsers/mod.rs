pub mod chromium;
pub mod firefox;

use crate::config::CollectOpts;
use std::path::PathBuf;

pub fn collect_all(base: &PathBuf, opts: &CollectOpts) -> String {
    let mut out = String::new();
    out.push_str("\n\n=== CHROMIUM ===\n");
    out.push_str(&chromium::collect(base, opts));
    out.push_str("\n\n=== FIREFOX ===\n");
    out.push_str(&firefox::collect(base, opts));
    out
}
