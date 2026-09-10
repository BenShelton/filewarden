use filetime::{set_file_mtime, FileTime};
use filewarden::{config::Policy, engine::scan_policy};
use std::{
    fs,
    time::{Duration, SystemTime},
};
use tempfile::tempdir;

fn policy(path: &std::path::Path) -> Policy {
    Policy {
        name: "test".to_string(),
        path: path.to_path_buf(),
        retain: Duration::from_secs(30 * 24 * 60 * 60),
        recursive: true,
        exclude: vec![],
        follow_symlinks: false,
    }
}

#[test]
fn reports_only_files_older_than_retention() {
    let dir = tempdir().unwrap();
    let old = dir.path().join("old.txt");
    let fresh = dir.path().join("fresh.txt");
    fs::write(&old, "old").unwrap();
    fs::write(&fresh, "fresh").unwrap();

    let now = SystemTime::UNIX_EPOCH + Duration::from_secs(2_000_000_000);
    set_file_mtime(
        &old,
        FileTime::from_system_time(now - Duration::from_secs(31 * 24 * 60 * 60)),
    )
    .unwrap();
    set_file_mtime(
        &fresh,
        FileTime::from_system_time(now - Duration::from_secs(29 * 24 * 60 * 60)),
    )
    .unwrap();

    let violations = scan_policy(&policy(dir.path()), now).unwrap();
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].path, old);
}

#[test]
fn exclusions_are_relative_to_policy_root() {
    let dir = tempdir().unwrap();
    fs::create_dir(dir.path().join("cache")).unwrap();
    let excluded = dir.path().join("cache/keep.txt");
    let included = dir.path().join("delete.txt");
    fs::write(&excluded, "x").unwrap();
    fs::write(&included, "x").unwrap();

    let now = SystemTime::UNIX_EPOCH + Duration::from_secs(2_000_000_000);
    let old_time = FileTime::from_system_time(now - Duration::from_secs(40 * 24 * 60 * 60));
    set_file_mtime(&excluded, old_time).unwrap();
    set_file_mtime(&included, old_time).unwrap();

    let mut p = policy(dir.path());
    p.exclude = vec!["cache/**".to_string()];
    let violations = scan_policy(&p, now).unwrap();
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].path, included);
}

#[test]
fn non_recursive_policy_only_scans_direct_children() {
    let dir = tempdir().unwrap();
    fs::create_dir(dir.path().join("nested")).unwrap();
    let direct = dir.path().join("direct.txt");
    let nested = dir.path().join("nested/deep.txt");
    fs::write(&direct, "x").unwrap();
    fs::write(&nested, "x").unwrap();

    let now = SystemTime::UNIX_EPOCH + Duration::from_secs(2_000_000_000);
    let old_time = FileTime::from_system_time(now - Duration::from_secs(40 * 24 * 60 * 60));
    set_file_mtime(&direct, old_time).unwrap();
    set_file_mtime(&nested, old_time).unwrap();

    let mut p = policy(dir.path());
    p.recursive = false;
    let violations = scan_policy(&p, now).unwrap();
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].path, direct);
}
