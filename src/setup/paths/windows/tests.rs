use std::path::Path;

use windows_registry::{CURRENT_USER, Key, Type};

use super::{add_to, remove_from};

const INSTALL_DIR: &str = "C:\\milsi\\bin";

struct TestKey {
    path: String,
    key: Key,
}

impl TestKey {
    fn new(label: &str) -> Self {
        let path = format!("Software\\milsi-test-{}-{label}", std::process::id());
        let key = CURRENT_USER.create(&path).unwrap();
        Self { path, key }
    }

    fn add(&self) -> std::io::Result<bool> {
        add_to(&self.path, Path::new(INSTALL_DIR))
    }

    fn remove(&self) -> std::io::Result<bool> {
        remove_from(&self.path, Path::new(INSTALL_DIR))
    }

    fn path_value(&self) -> String {
        self.key.get_string("Path").unwrap()
    }
}

impl Drop for TestKey {
    fn drop(&mut self) {
        let _ = CURRENT_USER.remove_tree(&self.path);
    }
}

#[test]
fn add_keeps_entries_in_any_script() {
    let test = TestKey::new("add-unicode");
    let existing = "C:\\Users\\Иван\\bin;C:\\数据;C:\\😀";
    test.key.set_string("Path", existing).unwrap();

    assert!(test.add().unwrap());

    assert_eq!(test.path_value(), format!("{existing};{INSTALL_DIR}"));
}

#[test]
fn remove_keeps_entries_in_any_script() {
    let test = TestKey::new("remove-unicode");
    test.key
        .set_string(
            "Path",
            format!("C:\\Users\\Иван\\bin;{INSTALL_DIR};C:\\数据"),
        )
        .unwrap();

    assert!(test.remove().unwrap());

    assert_eq!(test.path_value(), "C:\\Users\\Иван\\bin;C:\\数据");
}

#[test]
fn add_keeps_the_expandable_type() {
    let test = TestKey::new("expandable");
    test.key.set_expand_string("Path", "C:\\tools").unwrap();

    assert!(test.add().unwrap());

    assert_eq!(test.key.get_type("Path").unwrap(), Type::ExpandString);
}

#[test]
fn add_does_not_overwrite_a_value_it_cannot_read() {
    let test = TestKey::new("unreadable");
    let unpaired_surrogate = [0x43, 0x00, 0x00, 0xD8, 0x00, 0x00];
    test.key
        .set_bytes("Path", Type::String, &unpaired_surrogate)
        .unwrap();

    assert!(test.add().is_err());

    let stored = test.key.get_value("Path").unwrap();
    assert_eq!(&stored[..], &unpaired_surrogate);
}

#[test]
fn add_creates_a_missing_value_once() {
    let test = TestKey::new("missing");

    assert!(test.add().unwrap());
    assert!(!test.add().unwrap());

    assert_eq!(test.path_value(), INSTALL_DIR);
}
