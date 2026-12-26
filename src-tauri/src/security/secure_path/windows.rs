use super::*;
use std::ffi::c_void;
use std::fs::File;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, IntoRawHandle, OwnedHandle, RawHandle};
use std::path::{Component, Path, Prefix};
use std::ptr;
use std::sync::Mutex;

// Win32 and NT constants are declared locally to keep the unsafe FFI surface
// narrow and to avoid exposing a broad Windows API dependency to callers.
type Handle = *mut c_void;
type Bool = i32;
type Dword = u32;
type NtStatus = i32;

const INVALID_HANDLE_VALUE: Handle = -1isize as Handle;
const FILE_LIST_DIRECTORY: u32 = 0x0001;
const FILE_READ_DATA: u32 = 0x0001;
const FILE_READ_ATTRIBUTES: u32 = 0x0080;
const FILE_TRAVERSE: u32 = 0x0020;
const FILE_ADD_FILE: u32 = 0x0002;
const FILE_ADD_SUBDIRECTORY: u32 = 0x0004;
const SYNCHRONIZE: u32 = 0x0010_0000;
const FILE_SHARE_READ: u32 = 0x0000_0001;
const FILE_SHARE_WRITE: u32 = 0x0000_0002;
const FILE_SHARE_DELETE: u32 = 0x0000_0004;
const OPEN_EXISTING: u32 = 3;
const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x0000_0010;
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0000_0400;
const FILE_OPEN: u32 = 1;
const FILE_CREATE: u32 = 2;
const FILE_DIRECTORY_FILE: u32 = 0x0000_0001;
const STATUS_OBJECT_NAME_NOT_FOUND: NtStatus = 0xC000_0034u32 as i32;
const STATUS_OBJECT_PATH_NOT_FOUND: NtStatus = 0xC000_003Au32 as i32;
const STATUS_OBJECT_NAME_COLLISION: NtStatus = 0xC000_0035u32 as i32;
const STATUS_ACCESS_DENIED: NtStatus = 0xC000_0022u32 as i32;
const STATUS_SHARING_VIOLATION: NtStatus = 0xC000_0043u32 as i32;
const STATUS_FILE_IS_A_DIRECTORY: NtStatus = 0xC000_00BAu32 as i32;
const OBJ_DONT_REPARSE: u32 = 0x0000_1000;
const FILE_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
const FILE_SYNCHRONOUS_IO_NONALERT: u32 = 0x0000_0020;
const ERROR_NO_MORE_FILES: u32 = 18;
const ERROR_HANDLE_EOF: u32 = 38;
const ERROR_MORE_DATA: u32 = 234;
const ERROR_INVALID_PARAMETER: u32 = 87;
const ERROR_NOT_SUPPORTED: u32 = 50;
const DRIVE_REMOVABLE: u32 = 2;
const DRIVE_FIXED: u32 = 3;
const DRIVE_REMOTE: u32 = 4;

// FILE_INFO_BY_HANDLE_CLASS values from winbase.h.
const FILE_BASIC_INFO_CLASS: i32 = 0;
const FILE_STANDARD_INFO_CLASS: i32 = 1;
const FILE_ATTRIBUTE_TAG_INFO_CLASS: i32 = 9;
const FILE_ID_INFO_CLASS: i32 = 18;
const FILE_ID_EXTD_DIRECTORY_INFO_CLASS: i32 = 19;
const FILE_ID_EXTD_DIRECTORY_RESTART_INFO_CLASS: i32 = 20;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateFileW(
        file_name: *const u16,
        desired_access: u32,
        share_mode: u32,
        security_attributes: *const c_void,
        creation_disposition: u32,
        flags_and_attributes: u32,
        template_file: Handle,
    ) -> Handle;
    fn CloseHandle(handle: Handle) -> Bool;
    fn GetFileInformationByHandleEx(
        file: Handle,
        information_class: i32,
        information: *mut c_void,
        buffer_size: Dword,
    ) -> Bool;
    fn GetLastError() -> Dword;
    fn GetDriveTypeW(root_path_name: *const u16) -> Dword;
    fn GetDiskFreeSpaceExW(
        directory_name: *const u16,
        free_bytes_available_to_caller: *mut u64,
        total_number_of_bytes: *mut u64,
        total_number_of_free_bytes: *mut u64,
    ) -> Bool;
}

#[link(name = "ntdll")]
unsafe extern "system" {
    fn NtCreateFile(
        file_handle: *mut Handle,
        desired_access: u32,
        object_attributes: *const ObjectAttributes,
        io_status_block: *mut IoStatusBlock,
        allocation_size: *const i64,
        file_attributes: u32,
        share_access: u32,
        create_disposition: u32,
        create_options: u32,
        ea_buffer: *const c_void,
        ea_length: u32,
    ) -> NtStatus;
}

#[repr(C)]
struct UnicodeString {
    length: u16,
    maximum_length: u16,
    buffer: *mut u16,
}

#[repr(C)]
struct ObjectAttributes {
    length: u32,
    root_directory: Handle,
    object_name: *mut UnicodeString,
    attributes: u32,
    security_descriptor: *mut c_void,
    security_quality_of_service: *mut c_void,
}

#[repr(C)]
struct IoStatusBlock {
    status_or_pointer: isize,
    information: usize,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct FileAttributeTagInfo {
    file_attributes: u32,
    reparse_tag: u32,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct FileStandardInfo {
    allocation_size: i64,
    end_of_file: i64,
    number_of_links: u32,
    delete_pending: u8,
    directory: u8,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct FileBasicInfo {
    creation_time: i64,
    last_access_time: i64,
    last_write_time: i64,
    change_time: i64,
    file_attributes: u32,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct FileIdInfoRaw {
    volume_serial_number: u64,
    file_id: [u8; 16],
}

// FILE_ID_EXTD_DIR_INFO has a fixed 88-byte header followed by UTF-16 name data.
// The field offsets match winbase.h and are decoded by the safe slice parser.
const DIRECTORY_HEADER_BYTES: usize = 88;
const DIRECTORY_BUFFER_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FileIdentity {
    pub volume_serial_number: u64,
    pub file_id: [u8; 16],
}

#[derive(Debug, Clone)]
pub struct OpenObjectMetadata {
    pub identity: FileIdentity,
    pub is_directory: bool,
    pub size_bytes: u64,
    pub creation_time_100ns: i64,
    pub last_write_time_100ns: i64,
    pub change_time_100ns: i64,
    pub attributes: u32,
}

pub struct VerifiedDirectory {
    // Keep every ancestor object handle alive so later operations can remain
    // rooted in the selected directory objects if their names are changed. The
    // share flags decide whether rename is allowed; retaining handles does not
    // itself lock names. This is O(path depth), not O(file count).
    _ancestors: Vec<OwnedHandle>,
    handle: OwnedHandle,
    metadata: OpenObjectMetadata,
    display_name: String,
}

impl std::fmt::Debug for VerifiedDirectory {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("VerifiedDirectory")
            .field("metadata", &self.metadata)
            .field("display_name", &self.display_name)
            .finish_non_exhaustive()
    }
}

impl VerifiedDirectory {
    pub fn identity(&self) -> FileIdentity { self.metadata.identity }
    pub fn metadata(&self) -> &OpenObjectMetadata { &self.metadata }
    pub fn display_name(&self) -> &str { &self.display_name }
    pub(crate) fn raw_handle(&self) -> *mut c_void { self.handle.as_raw_handle() as *mut c_void }
}

pub struct VerifiedFile {
    // Pin the complete parent chain until the operation finishes. The leaf
    // handle pins the file itself; ancestors pin its membership in the tree.
    _ancestors: Vec<OwnedHandle>,
    file: File,
    // `FileExt::seek_read` changes the shared Windows file pointer. Serialize
    // all explicit-offset reads through this handle so callers may safely share
    // `VerifiedFile` across workers without racing the seek/read pair.
    read_lock: Mutex<()>,
    metadata: OpenObjectMetadata,
    display_name: String,
}

impl std::fmt::Debug for VerifiedFile {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("VerifiedFile")
            .field("metadata", &self.metadata)
            .field("display_name", &self.display_name)
            .finish_non_exhaustive()
    }
}

impl VerifiedFile {
    pub fn identity(&self) -> FileIdentity { self.metadata.identity }
    pub fn metadata(&self) -> &OpenObjectMetadata { &self.metadata }
    pub fn size_bytes_at_open(&self) -> u64 { self.metadata.size_bytes }
    pub fn display_name(&self) -> &str { &self.display_name }
    pub fn refresh_metadata(&self) -> io::Result<OpenObjectMetadata> {
        query_metadata(self.file.as_raw_handle() as Handle)
    }

    /// Read from an explicit byte offset. Windows `seek_read` updates the
    /// handle cursor, so serialize the operation and do not expose cursor-based
    /// reads from this verified handle. The lock makes concurrent `read_at`
    /// calls safe with respect to the shared seek/read cursor.
    pub fn read_at(&self, buffer: &mut [u8], offset: u64) -> io::Result<usize> {
        use std::os::windows::fs::FileExt;
        let _read_guard = self
            .read_lock
            .lock()
            .map_err(|_| io::Error::other("Verified file read lock is poisoned"))?;
        self.file.seek_read(buffer, offset)
    }

    pub(crate) fn from_opened_with_ancestors(
        opened: OpenedObject,
        display_name: String,
        ancestors: Vec<OwnedHandle>,
    ) -> io::Result<Self> {
        if opened.metadata.is_directory {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "Expected a regular file"));
        }
        let raw = opened.handle.into_raw_handle();
        // SAFETY: `raw` is the unique owned handle returned by NtCreateFile;
        // ownership is transferred exactly once into std::fs::File.
        let file = unsafe { File::from_raw_handle(raw) };
        Ok(Self {
            _ancestors: ancestors,
            file,
            read_lock: Mutex::new(()),
            metadata: opened.metadata,
            display_name: sanitize_display_name(&display_name),
        })
    }
}

pub(crate) struct OpenedObject {
    pub handle: OwnedHandle,
    pub metadata: OpenObjectMetadata,
}

#[derive(Debug, Clone)]
pub struct EnumeratedName {
    pub name_utf16: Vec<u16>,
    pub file_id: [u8; 16],
    pub is_directory: bool,
    pub is_reparse_point: bool,
    pub attributes: u32,
    pub size_bytes: i64,
    pub creation_time_100ns: i64,
    pub last_write_time_100ns: i64,
    pub change_time_100ns: i64,
}

fn last_error() -> io::Error { io::Error::from_raw_os_error(unsafe { GetLastError() } as i32) }


fn split_local_drive_path(path: &Path) -> io::Result<(u8, Vec<Vec<u16>>, String)> {
    let mut components = path.components();
    let prefix = match components.next() {
        Some(Component::Prefix(prefix)) => prefix.kind(),
        _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, "An absolute local drive path is required")),
    };
    let drive = match prefix {
        Prefix::Disk(letter) | Prefix::VerbatimDisk(letter) => letter.to_ascii_uppercase(),
        _ => return Err(io::Error::new(io::ErrorKind::Unsupported, "UNC, device, volume-GUID and non-drive paths are not supported by this secure broker")),
    };
    if !matches!(components.next(), Some(Component::RootDir)) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Drive-relative paths are not accepted"));
    }
    let mut names = Vec::new();
    for component in components {
        match component {
            Component::Normal(name) => {
                let units: Vec<u16> = name.encode_wide().collect();
                validate_component(&units)?;
                names.push(units);
            }
            // Parent/cur-dir/prefix/root components are not accepted after the drive root.
            _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, "Non-normal path component is not accepted")),
        }
    }
    let display = path.file_name().map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| format!("{}:\\", drive as char));
    Ok((drive, names, sanitize_display_name(&display)))
}

fn validate_component(name: &[u16]) -> io::Result<()> {
    if name.is_empty() || name.len() > (u16::MAX as usize / 2) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Invalid path component length"));
    }
    if name == [b'.' as u16] || name == [b'.' as u16, b'.' as u16]
        || name.iter().any(|unit| *unit == 0 || *unit == b'/' as u16 || *unit == b'\\' as u16 || *unit == b':' as u16)
    {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Unsafe path component"));
    }
    Ok(())
}

fn open_volume_root(drive: u8) -> io::Result<OwnedHandle> {
    open_volume_root_with_access(drive, 0)
}

fn open_volume_root_with_access(drive: u8, extra_access: u32) -> io::Result<OwnedHandle> {
    // GetDriveTypeW receives the documented DOS drive root (C:\).
    // CreateFileW below uses the extended-length namespace (\\?\C:\).
    let dos_root = format!(r"{}:\", drive as char);
    let dos_root_wide: Vec<u16> = dos_root.encode_utf16().chain(std::iter::once(0)).collect();
    let drive_type = unsafe { GetDriveTypeW(dos_root_wide.as_ptr()) };
    if drive_type == DRIVE_REMOTE {
        return Err(io::Error::new(io::ErrorKind::Unsupported, "Network mapped drives are not supported by this broker"));
    }
    if drive_type != DRIVE_FIXED && drive_type != DRIVE_REMOVABLE {
        return Err(io::Error::new(io::ErrorKind::Unsupported, "Only fixed and removable local volumes are supported"));
    }
    let extended_root = format!(r"\\?\{}:\", drive as char);
    let extended_root_wide: Vec<u16> = extended_root.encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: `extended_root_wide` is NUL-terminated and remains alive for the call.
    let raw = unsafe {
        CreateFileW(
            extended_root_wide.as_ptr(),
            FILE_LIST_DIRECTORY | FILE_TRAVERSE | FILE_READ_ATTRIBUTES | SYNCHRONIZE | extra_access,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
            ptr::null_mut(),
        )
    };
    if raw == INVALID_HANDLE_VALUE { return Err(last_error()); }
    // SAFETY: CreateFileW returned a valid owned handle, not INVALID_HANDLE_VALUE.
    let handle = unsafe { OwnedHandle::from_raw_handle(raw as RawHandle) };
    let metadata = query_metadata(handle.as_raw_handle() as Handle)?;
    if !metadata.is_directory || metadata.attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(io::Error::new(io::ErrorKind::PermissionDenied, "Drive root is not a normal directory"));
    }
    Ok(handle)
}

fn query_info<T: Default>(handle: Handle, information_class: i32) -> io::Result<T> {
    let mut value = T::default();
    let size = u32::try_from(std::mem::size_of::<T>())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "Handle information structure is too large"))?;
    // SAFETY: `value` is initialized and writable for exactly `size` bytes; the
    // selected information class is paired with its exact C-compatible struct.
    let ok = unsafe {
        GetFileInformationByHandleEx(
            handle,
            information_class,
            (&mut value as *mut T).cast::<c_void>(),
            size,
        )
    };
    if ok == 0 { return Err(last_error()); }
    Ok(value)
}

pub(crate) fn query_metadata(handle: Handle) -> io::Result<OpenObjectMetadata> {
    let attributes: FileAttributeTagInfo = query_info(handle, FILE_ATTRIBUTE_TAG_INFO_CLASS)?;
    if attributes.file_attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(io::Error::new(io::ErrorKind::PermissionDenied, "Reparse points are not accepted"));
    }
    let standard: FileStandardInfo = query_info(handle, FILE_STANDARD_INFO_CLASS)?;
    if standard.delete_pending != 0 {
        return Err(io::Error::new(io::ErrorKind::NotFound, "Object is pending deletion"));
    }
    if standard.end_of_file < 0 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "Filesystem returned a negative file size"));
    }
    let identity_raw: FileIdInfoRaw = query_info(handle, FILE_ID_INFO_CLASS)?;
    let basic: FileBasicInfo = query_info(handle, FILE_BASIC_INFO_CLASS)?;
    Ok(OpenObjectMetadata {
        identity: FileIdentity {
            volume_serial_number: identity_raw.volume_serial_number,
            file_id: identity_raw.file_id,
        },
        is_directory: standard.directory != 0,
        size_bytes: standard.end_of_file as u64,
        creation_time_100ns: basic.creation_time,
        last_write_time_100ns: basic.last_write_time,
        change_time_100ns: basic.change_time,
        attributes: attributes.file_attributes,
    })
}

pub(crate) fn available_space_bytes(path: &Path) -> io::Result<u64> {
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let mut available = 0u64;
    let mut total = 0u64;
    let mut total_free = 0u64;
    // SAFETY: `wide` is NUL-terminated and all output pointers reference live
    // writable u64 values for the duration of the Win32 call.
    let ok = unsafe {
        GetDiskFreeSpaceExW(wide.as_ptr(), &mut available, &mut total, &mut total_free)
    };
    if ok == 0 { return Err(last_error()); }
    Ok(available)
}

fn ntstatus_to_io_error(status: NtStatus) -> io::Error {
    let kind = match status {
        STATUS_OBJECT_NAME_NOT_FOUND | STATUS_OBJECT_PATH_NOT_FOUND => io::ErrorKind::NotFound,
        STATUS_ACCESS_DENIED => io::ErrorKind::PermissionDenied,
        STATUS_SHARING_VIOLATION => io::ErrorKind::WouldBlock,
        STATUS_FILE_IS_A_DIRECTORY => io::ErrorKind::InvalidInput,
        _ => io::ErrorKind::Other,
    };
    io::Error::new(kind, format!("Native filesystem operation failed with NTSTATUS 0x{:08X}", status as u32))
}

pub(crate) fn open_relative_component(
    parent: Handle,
    component: &[u16],
    expected_is_directory: bool,
    expected_volume_serial: u64,
) -> io::Result<OpenedObject> {
    open_relative_component_with_access(
        parent,
        component,
        expected_is_directory,
        expected_volume_serial,
        0,
        if expected_is_directory {
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE
        } else {
            FILE_SHARE_READ
        },
    )
}

fn open_relative_component_with_access(
    parent: Handle,
    component: &[u16],
    expected_is_directory: bool,
    expected_volume_serial: u64,
    extra_access: u32,
    directory_share_access: u32,
) -> io::Result<OpenedObject> {
    validate_component(component)?;
    let mut name = component.to_vec();
    let byte_len = name.len().checked_mul(2)
        .and_then(|length| u16::try_from(length).ok())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Path component cannot fit UNICODE_STRING"))?;
    let mut unicode = UnicodeString {
        length: byte_len,
        maximum_length: byte_len,
        buffer: name.as_mut_ptr(),
    };
    let object_attributes = ObjectAttributes {
        length: std::mem::size_of::<ObjectAttributes>() as u32,
        root_directory: parent,
        object_name: &mut unicode,
        // Exact-case matching is intentional: component spelling comes from the
        // picker or directory enumeration, and case-sensitive directories exist.
        // Fail closed if the object manager encounters a reparse point.
        attributes: OBJ_DONT_REPARSE,
        security_descriptor: ptr::null_mut(),
        security_quality_of_service: ptr::null_mut(),
    };
    let mut io_status = IoStatusBlock { status_or_pointer: 0, information: 0 };
    let mut raw: Handle = ptr::null_mut();
    let (desired_access, share_access) = if expected_is_directory {
        (FILE_LIST_DIRECTORY | FILE_TRAVERSE | FILE_READ_ATTRIBUTES | SYNCHRONIZE | extra_access, directory_share_access)
    } else {
        (FILE_READ_DATA | FILE_READ_ATTRIBUTES | SYNCHRONIZE, FILE_SHARE_READ)
    };

    // SAFETY: all pointer arguments reference live, correctly sized structures
    // for the duration of NtCreateFile. RootDirectory is a live directory handle.
    // ObjectName contains exactly one validated component (no separators or NUL).
    // FILE_OPEN_REPARSE_POINT opens the final component itself; OBJ_DONT_REPARSE
    // refuses reparse traversal while parsing. The returned handle is rejected
    // if it is a reparse point. No FILE_DIRECTORY_FILE / FILE_NON_DIRECTORY_FILE
    // option is combined with FILE_OPEN_REPARSE_POINT: the documented user-mode
    // compatibility list for FILE_DIRECTORY_FILE does not include that flag.
    // Object type is instead checked from FileStandardInfo on this same handle.
    let status = unsafe {
        NtCreateFile(
            &mut raw,
            desired_access,
            &object_attributes,
            &mut io_status,
            ptr::null(),
            0,
            share_access,
            FILE_OPEN,
            FILE_OPEN_REPARSE_POINT | FILE_SYNCHRONOUS_IO_NONALERT,
            ptr::null(),
            0,
        )
    };
    if status < 0 {
        if !raw.is_null() {
            // SAFETY: defensive cleanup for an unexpected non-null handle on NT failure.
            unsafe { let _ = CloseHandle(raw); }
        }
        return Err(ntstatus_to_io_error(status));
    }
    if raw.is_null() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "NtCreateFile succeeded without returning a handle"));
    }
    // SAFETY: NtCreateFile returned a unique owned handle on NT_SUCCESS.
    let handle = unsafe { OwnedHandle::from_raw_handle(raw as RawHandle) };
    let metadata = query_metadata(handle.as_raw_handle() as Handle)?;
    if metadata.identity.volume_serial_number != expected_volume_serial {
        return Err(io::Error::new(io::ErrorKind::PermissionDenied, "A child resolved on a different volume"));
    }
    if metadata.is_directory != expected_is_directory {
        return Err(if metadata.is_directory && !expected_is_directory {
            io::Error::new(io::ErrorKind::InvalidInput, "Selected object is a directory, not a regular file")
        } else {
            io::Error::new(io::ErrorKind::InvalidData, "Object type changed during relative open")
        });
    }
    Ok(OpenedObject { handle, metadata })
}

fn open_selected_components(
    path: &Path,
    expect_directory: bool,
    directory_share_access: u32,
    directory_extra_access: u32,
) -> io::Result<(OpenedObject, Vec<OwnedHandle>, String)> {
    let (drive, mut components, display_name) = split_local_drive_path(path)?;
    if !expect_directory && components.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "A drive root is not a regular file"));
    }
    if expect_directory && directory_extra_access != 0 && components.is_empty() {
        return Err(io::Error::new(io::ErrorKind::PermissionDenied, "A volume root cannot be granted as an output directory"));
    }
    let mut current = open_volume_root_with_access(
        drive,
        if expect_directory && components.is_empty() { directory_extra_access } else { 0 },
    )?;
    let root_metadata = query_metadata(current.as_raw_handle() as Handle)?;
    let volume_serial = root_metadata.identity.volume_serial_number;
    let mut ancestors: Vec<OwnedHandle> = Vec::new();

    let final_component = if expect_directory { None } else { components.pop() };
    let directory_component_count = components.len();
    for (index, component) in components.into_iter().enumerate() {
        // Only the selected destination leaf receives child-creation rights.
        // Every opened ancestor handle is retained so future operations remain
        // rooted in the selected directory object even if names are renamed.
        let extra_access = if expect_directory && index + 1 == directory_component_count {
            directory_extra_access
        } else {
            0
        };
        let opened = open_relative_component_with_access(
            current.as_raw_handle() as Handle,
            &component,
            true,
            volume_serial,
            extra_access,
            directory_share_access,
        )?;
        ancestors.push(current);
        current = opened.handle;
    }

    if let Some(component) = final_component {
        let opened = open_relative_component(
            current.as_raw_handle() as Handle,
            &component,
            false,
            volume_serial,
        )?;
        ancestors.push(current);
        Ok((opened, ancestors, display_name))
    } else {
        let metadata = query_metadata(current.as_raw_handle() as Handle)?;
        if !metadata.is_directory {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "Selected object is not a directory"));
        }
        Ok((OpenedObject { handle: current, metadata }, ancestors, display_name))
    }
}


/// Securely create or open a local directory by walking from the volume root.
/// Every component is opened relative to its pinned parent handle. Missing
/// components are created with FILE_CREATE + FILE_DIRECTORY_FILE + OBJ_DONT_REPARSE.
/// Newly created directories inherit the verified parent DACL; deployment tests
/// must confirm the LocalAppData ACL remains owner/SYSTEM/admin scoped.
pub fn ensure_local_directory(path: &Path) -> io::Result<VerifiedDirectory> {
    let (drive, components, display_name) = split_local_drive_path(path)?;
    // Open the volume root with traversal/read rights only. Create-child access
    // is acquired lazily and only on the exact parent that needs a new child.
    let mut current = open_volume_root(drive)?;
    let mut ancestors: Vec<OwnedHandle> = Vec::new();
    let mut opened_components: Vec<Vec<u16>> = Vec::new();
    let root_metadata = query_metadata(current.as_raw_handle() as Handle)?;
    let volume_serial = root_metadata.identity.volume_serial_number;

    for component in components {
        let parent_raw = current.as_raw_handle() as Handle;
        let opened = match open_relative_component_with_access(
            parent_raw,
            &component,
            true,
            volume_serial,
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
        ) {
            Ok(opened) => opened,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                // Reopen only this immediate parent with FILE_ADD_SUBDIRECTORY.
                // Ancestors such as C:\Users are never asked for write access.
                let writable_parent = if let Some(parent_of_parent) = ancestors.last() {
                    let parent_name = opened_components.last().ok_or_else(|| {
                        io::Error::new(io::ErrorKind::InvalidData, "Missing parent component for secure create")
                    })?;
                    open_relative_component_with_access(
                        parent_of_parent.as_raw_handle() as Handle,
                        parent_name,
                        true,
                        volume_serial,
                        FILE_ADD_SUBDIRECTORY,
                        FILE_SHARE_READ | FILE_SHARE_WRITE,
                    )?
                } else {
                    let root = open_volume_root_with_access(drive, FILE_ADD_SUBDIRECTORY)?;
                    OpenedObject {
                        metadata: query_metadata(root.as_raw_handle() as Handle)?,
                        handle: root,
                    }
                };
                let current_metadata = query_metadata(parent_raw)?;
                if writable_parent.metadata.identity != current_metadata.identity {
                    return Err(io::Error::new(io::ErrorKind::PermissionDenied, "Cache parent identity changed while acquiring create access"));
                }
                create_relative_directory(
                    writable_parent.handle.as_raw_handle() as Handle,
                    &component,
                    volume_serial,
                )?
            }
            Err(error) => return Err(error),
        };
        ancestors.push(current);
        current = opened.handle;
        opened_components.push(component);
    }

    let metadata = query_metadata(current.as_raw_handle() as Handle)?;
    if !metadata.is_directory {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Cache path is not a directory"));
    }
    Ok(VerifiedDirectory {
        _ancestors: ancestors,
        handle: current,
        metadata,
        display_name,
    })
}

fn create_relative_directory(
    parent: Handle,
    component: &[u16],
    expected_volume_serial: u64,
) -> io::Result<OpenedObject> {
    validate_component(component)?;
    let mut name = component.to_vec();
    let byte_len = name.len().checked_mul(2)
        .and_then(|length| u16::try_from(length).ok())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Path component cannot fit UNICODE_STRING"))?;
    let mut unicode = UnicodeString {
        length: byte_len,
        maximum_length: byte_len,
        buffer: name.as_mut_ptr(),
    };
    let object_attributes = ObjectAttributes {
        length: std::mem::size_of::<ObjectAttributes>() as u32,
        root_directory: parent,
        object_name: &mut unicode,
        attributes: OBJ_DONT_REPARSE,
        security_descriptor: ptr::null_mut(),
        security_quality_of_service: ptr::null_mut(),
    };
    let mut io_status = IoStatusBlock { status_or_pointer: 0, information: 0 };
    let mut raw: Handle = ptr::null_mut();
    // The parent handle, not the new child, carries FILE_ADD_SUBDIRECTORY.
    // The child is opened with traversal/read rights only.
    let status = unsafe {
        NtCreateFile(
            &mut raw,
            FILE_LIST_DIRECTORY | FILE_TRAVERSE | FILE_READ_ATTRIBUTES | SYNCHRONIZE,
            &object_attributes,
            &mut io_status,
            ptr::null(),
            FILE_ATTRIBUTE_DIRECTORY,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            FILE_CREATE,
            FILE_DIRECTORY_FILE | FILE_SYNCHRONOUS_IO_NONALERT,
            ptr::null(),
            0,
        )
    };
    if status == STATUS_OBJECT_NAME_COLLISION {
        if !raw.is_null() { unsafe { let _ = CloseHandle(raw); } }
        return open_relative_component_with_access(
            parent, component, true, expected_volume_serial, 0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
        );
    }
    if status < 0 {
        if !raw.is_null() { unsafe { let _ = CloseHandle(raw); } }
        return Err(ntstatus_to_io_error(status));
    }
    if raw.is_null() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "NtCreateFile succeeded without returning a directory handle"));
    }
    // SAFETY: NtCreateFile returned a unique owned handle on NT_SUCCESS.
    let handle = unsafe { OwnedHandle::from_raw_handle(raw as RawHandle) };
    let metadata = query_metadata(handle.as_raw_handle() as Handle)?;
    if !metadata.is_directory || metadata.identity.volume_serial_number != expected_volume_serial {
        return Err(io::Error::new(io::ErrorKind::PermissionDenied, "Created cache component has an unexpected type or volume"));
    }
    Ok(OpenedObject { handle, metadata })
}

pub fn open_selected_directory(path: &Path) -> io::Result<VerifiedDirectory> {
    let (opened, ancestors, display_name) = open_selected_components(
        path,
        true,
        FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
        0,
    )?;
    Ok(VerifiedDirectory { _ancestors: ancestors, handle: opened.handle, metadata: opened.metadata, display_name })
}

pub fn open_selected_file(path: &Path) -> io::Result<VerifiedFile> {
    let (opened, ancestors, display_name) = open_selected_components(
        path, false, FILE_SHARE_READ | FILE_SHARE_WRITE, 0,
    )?;
    VerifiedFile::from_opened_with_ancestors(opened, display_name, ancestors)
}

/// Open a user-selected output directory with only the rights required by the
/// future handle-relative Output Broker. The selected folder and every ancestor
/// handle are retained, but normal rename sharing remains enabled so FileForge
/// does not lock the user's directory tree. Future writes must use the retained
/// handle rather than re-resolving a path; a rename therefore cannot redirect
/// the grant to a replacement object. This function performs no file writes.
pub fn open_selected_output_directory(path: &Path) -> io::Result<VerifiedDirectory> {
    let (opened, ancestors, display_name) = open_selected_components(
        path,
        true,
        FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
        FILE_ADD_FILE | FILE_ADD_SUBDIRECTORY,
    )?;
    Ok(VerifiedDirectory {
        _ancestors: ancestors,
        handle: opened.handle,
        metadata: opened.metadata,
        display_name,
    })
}

/// Open an application-controlled directory while allowing child creation.
/// Use only for an already resolved, private app-cache directory, never for a
/// user-selected input tree. Ancestors are retained and reparse points fail.
pub fn open_internal_writable_directory(path: &Path) -> io::Result<VerifiedDirectory> {
    let (opened, ancestors, display_name) = open_selected_components(
        path,
        true,
        FILE_SHARE_READ | FILE_SHARE_WRITE,
        FILE_ADD_FILE | FILE_ADD_SUBDIRECTORY,
    )?;
    Ok(VerifiedDirectory {
        _ancestors: ancestors,
        handle: opened.handle,
        metadata: opened.metadata,
        display_name,
    })
}

pub(crate) fn enumerate_directory<F>(directory: Handle, mut visit: F) -> io::Result<()>
where
    F: FnMut(EnumeratedName) -> io::Result<()>,
{
    let words = DIRECTORY_BUFFER_BYTES / std::mem::size_of::<u64>();
    let mut buffer = vec![0u64; words]; // u64 backing guarantees 8-byte alignment.
    let mut first = true;

    loop {
        let information_class = if first {
            FILE_ID_EXTD_DIRECTORY_RESTART_INFO_CLASS
        } else {
            FILE_ID_EXTD_DIRECTORY_INFO_CLASS
        };
        first = false;
        // Clear bytes from the previous batch. GetFileInformationByHandleEx
        // does not return a byte count; clearing prevents stale tail bytes from
        // a prior call from being mistaken for a valid filename record.
        buffer.fill(0);
        // Reacquire the raw pointer only after mutating the Vec. Keeping a raw
        // pointer across `fill()` would invalidate the provenance/aliasing model
        // used by Miri and strict-provenance interpreters.
        let buffer_ptr = buffer.as_mut_ptr().cast::<u8>();
        // SAFETY: `buffer_ptr` was derived from the live Vec after its last
        // mutation and addresses a 64 KiB aligned/writable buffer. The
        // handle is a verified directory enumeration lease; class selects the
        // documented FILE_ID_EXTD_DIR_INFO variable-length record layout.
        let ok = unsafe {
            GetFileInformationByHandleEx(
                directory,
                information_class,
                buffer_ptr.cast::<c_void>(),
                DIRECTORY_BUFFER_BYTES as u32,
            )
        };
        if ok == 0 {
            let error = unsafe { GetLastError() };
            if error == ERROR_NO_MORE_FILES || error == ERROR_HANDLE_EOF { return Ok(()); }
            if error == ERROR_MORE_DATA || error == ERROR_NOT_SUPPORTED {
                return Err(io::Error::new(io::ErrorKind::Unsupported, format!("Safe 128-bit directory enumeration is not supported by this filesystem/API path (Win32 {error})")));
            }
            if error == ERROR_INVALID_PARAMETER {
                return Err(io::Error::new(io::ErrorKind::InvalidInput, "Windows rejected the directory enumeration information class or buffer size (Win32 87); this is not classified as filesystem non-support"));
            }
            return Err(io::Error::from_raw_os_error(error as i32));
        }

        // The FFI writes into this fixed-size, u64-aligned allocation. Convert
        // it to a byte slice once, then keep all record parsing in safe Rust.
        // SAFETY: `buffer` owns exactly DIRECTORY_BUFFER_BYTES bytes; the OS call
        // above completed synchronously and the allocation remains live here.
        let bytes = unsafe {
            std::slice::from_raw_parts(buffer.as_ptr().cast::<u8>(), DIRECTORY_BUFFER_BYTES)
        };
        for entry in parse_dir_records(bytes)? {
            visit(entry)?;
        }
    }
}

/// Parse FILE_ID_EXTD_DIR_INFO records without FFI or raw pointers.
/// The OS buffer is cleared before each query; record offsets and lengths are
/// validated against the fixed allocation before any slice is taken.
fn parse_dir_records(bytes: &[u8]) -> io::Result<Vec<EnumeratedName>> {
    fn u32_at(bytes: &[u8], offset: usize) -> io::Result<u32> {
        let end = offset.checked_add(4)
            .filter(|end| *end <= bytes.len())
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Directory record field is out of bounds"))?;
        Ok(u32::from_le_bytes(bytes[offset..end].try_into().map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidData, "Invalid directory record field")
        })?))
    }
    fn i64_at(bytes: &[u8], offset: usize) -> io::Result<i64> {
        let end = offset.checked_add(8)
            .filter(|end| *end <= bytes.len())
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Directory record field is out of bounds"))?;
        Ok(i64::from_le_bytes(bytes[offset..end].try_into().map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidData, "Invalid directory record field")
        })?))
    }

    let mut entries = Vec::new();
    let mut offset = 0usize;
    loop {
        if offset.checked_add(DIRECTORY_HEADER_BYTES).filter(|end| *end <= bytes.len()).is_none() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Malformed directory record header bounds"));
        }
        let next_entry_offset = u32_at(bytes, offset)? as usize;
        let creation_time = i64_at(bytes, offset + 8)?;
        let last_write_time = i64_at(bytes, offset + 24)?;
        let change_time = i64_at(bytes, offset + 32)?;
        let end_of_file = i64_at(bytes, offset + 40)?;
        let attributes = u32_at(bytes, offset + 56)?;
        let name_bytes = u32_at(bytes, offset + 60)? as usize;
        if name_bytes == 0 || name_bytes % 2 != 0 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Malformed UTF-16 filename length"));
        }
        let name_start = offset.checked_add(DIRECTORY_HEADER_BYTES)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Filename offset overflow"))?;
        let name_end = name_start.checked_add(name_bytes)
            .filter(|end| *end <= bytes.len())
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Filename exceeds directory buffer"))?;
        let mut name_utf16 = Vec::with_capacity(name_bytes / 2);
        for pair in bytes[name_start..name_end].chunks_exact(2) {
            name_utf16.push(u16::from_le_bytes([pair[0], pair[1]]));
        }
        let mut file_id = [0u8; 16];
        file_id.copy_from_slice(&bytes[offset + 72..offset + 88]);
        let dot = name_utf16 == [b'.' as u16];
        let dotdot = name_utf16 == [b'.' as u16, b'.' as u16];
        if !dot && !dotdot {
            validate_component(&name_utf16)?;
            entries.push(EnumeratedName {
                name_utf16,
                file_id,
                is_directory: attributes & FILE_ATTRIBUTE_DIRECTORY != 0,
                is_reparse_point: attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0,
                attributes,
                size_bytes: end_of_file,
                creation_time_100ns: creation_time,
                last_write_time_100ns: last_write_time,
                change_time_100ns: change_time,
            });
        }
        if next_entry_offset == 0 { break; }
        let minimum_next_offset = DIRECTORY_HEADER_BYTES.checked_add(name_bytes)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Directory record length overflow"))?;
        if next_entry_offset < minimum_next_offset
            || next_entry_offset % 8 != 0
        {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Malformed NextEntryOffset in directory record"));
        }
        offset = offset.checked_add(next_entry_offset)
            .filter(|next| *next <= bytes.len())
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "NextEntryOffset exceeds directory buffer"))?;
    }
    Ok(entries)
}

fn sanitize_display_name(value: &str) -> String {
    let filtered: String = value.chars().filter(|ch| {
        !ch.is_control() && !matches!(*ch, '/' | '\\' | ':') && !matches!(*ch as u32,
            0x061C | 0x200E | 0x200F | 0x202A..=0x202E | 0x2066..=0x2069)
    }).take(128).collect();
    if filtered.trim().is_empty() { "(unnamed)".to_owned() } else { filtered.trim().to_owned() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn component_validator_rejects_parent_and_separators() {
        assert!(validate_component(&[b'.' as u16, b'.' as u16]).is_err());
        assert!(validate_component(&[b'a' as u16, b'/' as u16, b'b' as u16]).is_err());
        assert!(validate_component(&[b'a' as u16, b':' as u16]).is_err());
        assert!(validate_component(&[b'a' as u16]).is_ok());
    }

    #[test]
    fn rejects_empty_component() { assert!(validate_component(&[]).is_err()); }

    #[test]
    fn ntstatus_error_mapping_is_typed() {
        assert_eq!(ntstatus_to_io_error(STATUS_OBJECT_NAME_NOT_FOUND).kind(), io::ErrorKind::NotFound);
        assert_eq!(ntstatus_to_io_error(STATUS_ACCESS_DENIED).kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(ntstatus_to_io_error(STATUS_SHARING_VIOLATION).kind(), io::ErrorKind::WouldBlock);
        assert_eq!(ntstatus_to_io_error(STATUS_FILE_IS_A_DIRECTORY).kind(), io::ErrorKind::InvalidInput);
    }
}

#[cfg(test)]
mod directory_record_parser_tests {
    use super::*;

    fn record(name: &[u16], next: u32) -> Vec<u8> {
        let mut bytes = vec![0u8; DIRECTORY_HEADER_BYTES + name.len() * 2];
        bytes[0..4].copy_from_slice(&next.to_le_bytes());
        bytes[8..16].copy_from_slice(&11i64.to_le_bytes());
        bytes[24..32].copy_from_slice(&22i64.to_le_bytes());
        bytes[32..40].copy_from_slice(&33i64.to_le_bytes());
        bytes[40..48].copy_from_slice(&44i64.to_le_bytes());
        bytes[56..60].copy_from_slice(&0u32.to_le_bytes());
        bytes[60..64].copy_from_slice(&((name.len() * 2) as u32).to_le_bytes());
        bytes[72..88].copy_from_slice(&[7u8; 16]);
        for (index, unit) in name.iter().enumerate() {
            let start = DIRECTORY_HEADER_BYTES + index * 2;
            bytes[start..start + 2].copy_from_slice(&unit.to_le_bytes());
        }
        bytes
    }

    #[test]
    fn parses_a_valid_single_record() {
        let bytes = record(&"file.txt".encode_utf16().collect::<Vec<_>>(), 0);
        let parsed = parse_dir_records(&bytes).expect("valid record");
        assert_eq!(parsed.len(), 1);
        assert_eq!(String::from_utf16(&parsed[0].name_utf16).unwrap(), "file.txt");
        assert_eq!(parsed[0].file_id, [7u8; 16]);
    }

    #[test]
    fn rejects_empty_odd_and_out_of_bounds_names() {
        let mut empty = record(&[b'a' as u16], 0);
        empty[60..64].copy_from_slice(&0u32.to_le_bytes());
        assert!(parse_dir_records(&empty).is_err());
        let mut odd = record(&[b'a' as u16], 0);
        odd[60..64].copy_from_slice(&3u32.to_le_bytes());
        assert!(parse_dir_records(&odd).is_err());
        let mut outside = record(&[b'a' as u16], 0);
        outside[60..64].copy_from_slice(&4096u32.to_le_bytes());
        assert!(parse_dir_records(&outside).is_err());
    }

    #[test]
    fn rejects_non_progressing_and_unaligned_next_offsets() {
        let mut short = record(&[b'a' as u16], 0);
        short[0..4].copy_from_slice(&8u32.to_le_bytes());
        assert!(parse_dir_records(&short).is_err());
        let mut unaligned = record(&[b'a' as u16], 0);
        unaligned[0..4].copy_from_slice(&97u32.to_le_bytes());
        assert!(parse_dir_records(&unaligned).is_err());
    }
}
