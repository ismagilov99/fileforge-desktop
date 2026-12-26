#![cfg(windows)]

use std::fs::{self, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use tempfile::tempdir;

use fileforge_desktop::security::secure_file::open_picker_selected_file;
use fileforge_desktop::security::secure_path::{
    ensure_local_directory, open_selected_directory, open_selected_output_directory,
};

#[test]
fn opens_regular_file_and_returns_stable_identity() -> io::Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("normal.txt");
    fs::write(&path, b"fileforge")?;

    let verified = open_picker_selected_file(&path)?;
    assert_eq!(verified.size_bytes_at_open(), 9);
    assert_ne!(verified.identity().file_id, [0u8; 16]);

    let second = open_picker_selected_file(&path)?;
    assert_eq!(verified.identity(), second.identity());
    Ok(())
}

#[test]
fn cache_bootstrap_creates_nested_directories() -> io::Result<()> {
    // The Windows acceptance script points this test at a dedicated C: (NTFS)
    // or D: (ReFS) root so the same secure directory-creation path is exercised
    // on both filesystems. Local runs retain an isolated tempfile fallback.
    let fallback = tempdir()?;
    let root = std::env::var_os("FILEFORGE_ACL_TEST_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| fallback.path().join("fileforge-cache"));
    let target = root.join("nested");
    let _verified = ensure_local_directory(&target)?;
    assert!(target.is_dir());
    fs::write(target.join("probe.txt"), b"ok")?;
    Ok(())
}

#[test]
fn selected_directory_does_not_lock_concurrent_writes_or_rename() -> io::Result<()> {
    let dir = tempdir()?;
    let selected = dir.path().join("selected");
    fs::create_dir(&selected)?;
    let _verified = open_selected_directory(&selected)?;

    // Directory grants must not prevent ordinary applications from mutating
    // the selected folder while FileForge is only discovering its contents.
    fs::write(selected.join("concurrent.txt"), b"allowed")?;
    let renamed = dir.path().join("selected-renamed");
    fs::rename(&selected, &renamed)?;
    assert!(renamed.join("concurrent.txt").exists());
    Ok(())
}


#[test]
fn output_directory_grant_retains_identity_across_rename_and_allows_shared_access() -> io::Result<()> {
    let dir = tempdir()?;
    let selected = dir.path().join("output");
    fs::create_dir(&selected)?;

    let verified = open_selected_output_directory(&selected)?;
    let identity = verified.identity();

    // The share policy must not prevent ordinary applications from writing
    // to the selected folder while this authorization handle remains open.
    // This is a path-based interoperability check, not a handle-relative writer test.
    fs::write(selected.join("probe.txt"), b"allowed")?;
    assert_eq!(fs::read(selected.join("probe.txt"))?, b"allowed");

    // The directory may be renamed by the user while the grant is alive. The
    // retained native handle must continue to identify the originally selected
    // object; the future writer must never re-resolve the old path string.
    let renamed = dir.path().join("output-renamed");
    fs::rename(&selected, &renamed)?;
    assert_eq!(verified.identity(), identity);
    assert!(renamed.join("probe.txt").exists());
    Ok(())
}

#[test]
fn output_directory_grant_can_coexist_with_input_file_grants() -> io::Result<()> {
    let dir = tempdir()?;
    let selected = dir.path().join("shared-folder");
    fs::create_dir(&selected)?;
    let input_path = selected.join("source.txt");
    fs::write(&input_path, b"input")?;

    let output_grant = open_selected_output_directory(&selected)?;
    let input_grant = open_picker_selected_file(&input_path)?;
    assert_ne!(output_grant.identity().file_id, [0u8; 16]);
    assert_eq!(input_grant.size_bytes_at_open(), 5);
    Ok(())
}

#[test]
fn output_directory_grant_rejects_volume_root() -> io::Result<()> {
    let drive_root = std::env::current_dir()?;
    let root = drive_root.ancestors().last().expect("absolute path has a root");
    let error = open_selected_output_directory(root).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
    Ok(())
}

#[test]
fn rejects_directory_as_file() -> io::Result<()> {
    let dir = tempdir()?;
    let error = open_picker_selected_file(dir.path()).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    Ok(())
}

#[test]
fn open_handle_prevents_new_write_and_delete_sharing() -> io::Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("pinned.txt");
    fs::write(&path, b"pinned")?;

    let _verified = open_picker_selected_file(&path)?;

    // New write opens and rename/delete attempts must fail while the verified handle is alive.
    let writer = OpenOptions::new().write(true).open(&path);
    assert!(writer.is_err(), "write open unexpectedly succeeded while handle was pinned");
    let renamed = dir.path().join("renamed.txt");
    let result = fs::rename(&path, &renamed);
    assert!(result.is_err(), "rename unexpectedly succeeded while handle was pinned");
    Ok(())
}

#[test]
#[ignore = "requires Windows Developer Mode or symlink privilege; run in privileged Windows lane"]
fn rejects_final_component_symlink_when_supported() -> io::Result<()> {
    use std::os::windows::fs::symlink_file;

    let dir = tempdir()?;
    let target = dir.path().join("target.txt");
    let link = dir.path().join("link.txt");
    fs::write(&target, b"target")?;

    symlink_file(&target, &link)
        .expect("privileged Windows lane must be able to create a file symlink");

    let error = open_picker_selected_file(&link).unwrap_err();
    assert!(
        error.kind() == io::ErrorKind::PermissionDenied
            || error.kind() == io::ErrorKind::InvalidInput
    );
    Ok(())
}

#[test]
fn concurrent_positional_reads_are_serialized() -> io::Result<()> {
    use std::sync::Arc;
    use std::thread;

    const FILE_BYTES: usize = 8192;
    const READ_BYTES: usize = 32;
    let dir = tempdir()?;
    let path = dir.path().join("concurrent-positional.txt");
    let contents: Vec<u8> = (0..FILE_BYTES).map(|index| (index % 251) as u8).collect();
    fs::write(&path, &contents)?;

    let verified = Arc::new(open_picker_selected_file(&path)?);
    let mut workers = Vec::new();
    for worker in 0..12usize {
        let file = Arc::clone(&verified);
        workers.push(thread::spawn(move || -> io::Result<()> {
            for iteration in 0..96usize {
                let offset = ((worker * 173 + iteration * 37) % (FILE_BYTES - READ_BYTES)) as u64;
                let mut actual = [0u8; READ_BYTES];
                let read = file.read_at(&mut actual, offset)?;
                let expected: [u8; READ_BYTES] =
                    std::array::from_fn(|index| ((offset as usize + index) % 251) as u8);
                if read != READ_BYTES || actual != expected {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "Concurrent explicit-offset read returned bytes from the wrong file position",
                    ));
                }
            }
            Ok(())
        }));
    }

    for worker in workers {
        worker
            .join()
            .map_err(|_| io::Error::other("Concurrent positional-read test worker panicked"))??;
    }
    Ok(())
}

#[test]
fn positional_reads_use_explicit_offsets() -> io::Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("positional.txt");
    fs::write(&path, b"0123456789")?;

    let verified = open_picker_selected_file(&path)?;
    let mut first = [0u8; 4];
    let mut second = [0u8; 4];
    let mut first_again = [0u8; 4];

    assert_eq!(verified.read_at(&mut first, 0)?, 4);
    assert_eq!(verified.read_at(&mut second, 4)?, 4);
    // The explicit offset zero must be honored after a read at offset four.
    assert_eq!(verified.read_at(&mut first_again, 0)?, 4);

    assert_eq!(&first, b"0123");
    assert_eq!(&second, b"4567");
    assert_eq!(first_again, first);
    Ok(())
}


fn create_directory_junction(link: &Path, target: &Path) -> io::Result<()> {
    let output = Command::new("cmd.exe")
        .args(["/C", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .output()?;
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "mklink /J failed ({}): {}{}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        )));
    }
    Ok(())
}

#[test]
fn rejects_directory_junction_as_selected_root_and_path_ancestor() -> io::Result<()> {
    let temp = tempdir()?;
    let target = temp.path().join("target");
    let selected = temp.path().join("selected");
    let junction = selected.join("redirected");
    fs::create_dir(&target)?;
    fs::create_dir(&selected)?;
    fs::write(target.join("secret.txt"), b"not through a junction")?;
    create_directory_junction(&junction, &target)?;

    assert!(
        open_selected_directory(&junction).is_err(),
        "a directory junction must not be accepted as a selected root"
    );
    assert!(
        open_picker_selected_file(&junction.join("secret.txt")).is_err(),
        "a path containing a directory junction must be rejected"
    );
    Ok(())
}

#[test]
fn rejects_alternate_data_stream_components_before_open() -> io::Result<()> {
    let temp = tempdir()?;
    let ordinary_file = temp.path().join("ordinary.txt");
    fs::write(&ordinary_file, b"ordinary data")?;
    let alternate_stream = Path::new(&format!("{}:fileforge-test-stream", ordinary_file.display())).to_path_buf();

    let error = open_picker_selected_file(&alternate_stream).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    Ok(())
}

#[test]
fn rejects_parent_traversal_components_before_open() -> io::Result<()> {
    let temp = tempdir()?;
    let target = temp.path().join("target.txt");
    fs::write(&target, b"target")?;
    let traversal = temp.path().join("child").join("..").join("target.txt");

    let error = open_picker_selected_file(&traversal).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    Ok(())
}

#[test]
fn rejects_unc_namespace_paths() {
    let path = Path::new(r"\\server\share\secret.txt");
    let error = open_picker_selected_file(path).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::Unsupported);
}
