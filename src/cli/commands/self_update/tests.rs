use super::version;

#[test]
fn release_tag_matches_the_package_version() {
    let tag = format!("v{}", version::CURRENT_VERSION);

    assert_eq!(version::from_tag(&tag), version::CURRENT_VERSION);
    assert_eq!(version::from_tag("0.2.0"), "0.2.0");
}

#[cfg(unix)]
#[test]
fn replaced_executable_keeps_its_permissions() {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    let directory = std::env::temp_dir().join(format!("milsi-self-update-{}", std::process::id()));
    fs::create_dir_all(&directory).unwrap();
    let current = directory.join("milsi");
    let downloaded = directory.join("milsi.new");
    fs::write(&current, "old").unwrap();
    fs::write(&downloaded, "new").unwrap();
    fs::set_permissions(&current, fs::Permissions::from_mode(0o755)).unwrap();
    fs::set_permissions(&downloaded, fs::Permissions::from_mode(0o644)).unwrap();

    super::replace::replace_executable(&current, &downloaded).unwrap();

    let mode = fs::metadata(&current).unwrap().permissions().mode() & 0o777;
    let content = fs::read_to_string(&current).unwrap();
    fs::remove_dir_all(&directory).unwrap();
    assert_eq!(content, "new");
    assert_eq!(mode, 0o755);
}
