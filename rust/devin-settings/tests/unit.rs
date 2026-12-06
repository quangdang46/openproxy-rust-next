//! Expectations from `route.js:14-34` (candidate order preserved).

use devin_settings::candidate_devin_paths;
use std::path::{Path, PathBuf};

#[test]
fn posix_candidates() {
    let got = candidate_devin_paths(Path::new("/home/u"), false, None);
    assert_eq!(got[0], PathBuf::from("/home/u/.local/share/devin/bin/devin"));
    assert_eq!(got[1], PathBuf::from("/home/u/.devin/bin/devin"));
    assert_eq!(got[2], PathBuf::from("/home/u/.local/bin/devin"));
    assert_eq!(got[3], PathBuf::from("/opt/homebrew/bin/devin"));
    assert_eq!(got[4], PathBuf::from("/usr/local/bin/devin"));
    assert_eq!(got[5], PathBuf::from("/usr/bin/devin"));
}

#[test]
fn windows_candidates() {
    let got = candidate_devin_paths(Path::new("C:\\Users\\u"), true, Some(Path::new("C:\\Users\\u\\AppData\\Local")));
    assert_eq!(got.len(), 4);
    assert!(got[0].ends_with(Path::new("devin").join("cli").join("bin").join("devin.exe")));
    assert!(got[1].ends_with(Path::new(".local").join("bin").join("devin.exe")));
    assert!(got[2].ends_with(Path::new("scoop").join("shims").join("devin.exe")));
    assert!(got[3].ends_with(Path::new("Programs").join("devin").join("devin.exe")));
}
