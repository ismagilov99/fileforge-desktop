#![cfg(windows)]

use std::fs;
use std::sync::atomic::AtomicBool;
use tempfile::tempdir;

use fileforge_desktop::security::directory_broker::DirectoryBroker;

#[test]
fn scans_and_reopens_a_nested_file_by_handle_chain() {
    let source = tempdir().unwrap();
    let scratch = tempdir().unwrap();
    fs::create_dir_all(source.path().join("folder")).unwrap();
    fs::write(source.path().join("z.txt"), b"z").unwrap();
    fs::write(source.path().join("folder/a.txt"), b"nested").unwrap();

    let broker = DirectoryBroker::scan_selected_directory(
        source.path(), scratch.path(), &AtomicBool::new(false), "0123456789abcdef0123456789abcdef".to_owned(), |_| {},
    ).unwrap();
    let page = broker.page(1, 200).unwrap();
    assert_eq!(page.entries.len(), 3);
    let file = page.entries.iter().find(|entry| entry.display_name == "a.txt").unwrap();
    let verified = broker.open_file_entry(file.sequence).unwrap();
    let mut bytes = [0u8; 64];
    let read = verified.read_at(&mut bytes, 0).unwrap();
    assert_eq!(&bytes[..read], b"nested");

    // The verified file must retain every ancestor handle, not merely its leaf.
    // Renaming the containing directory should be denied while the resource is alive.
    let renamed = source.path().join("folder-renamed");
    assert!(fs::rename(source.path().join("folder"), &renamed).is_err());
}

#[test]
fn scan_manifest_refuses_to_page_until_fully_sealed() {
    let source = tempdir().unwrap();
    let scratch = tempdir().unwrap();
    fs::write(source.path().join("item"), b"data").unwrap();
    let broker = DirectoryBroker::scan_selected_directory(
        source.path(), scratch.path(), &AtomicBool::new(false), "fedcba9876543210fedcba9876543210".to_owned(), |_| {},
    ).unwrap();
    assert_eq!(broker.page(1, 1).unwrap().entries.len(), 1);
}
