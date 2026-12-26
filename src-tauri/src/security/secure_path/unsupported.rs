use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

#[derive(Debug)]
pub struct VerifiedDirectory { identity: FileIdentity, display_name: String }
impl VerifiedDirectory {
    pub fn identity(&self) -> FileIdentity { self.identity }
    pub fn display_name(&self) -> &str { &self.display_name }
}
#[derive(Debug)]
pub struct VerifiedFile;
impl VerifiedFile {
    pub fn size_bytes_at_open(&self) -> u64 { 0 }
    pub fn read_at(&self, _buffer: &mut [u8], _offset: u64) -> io::Result<usize> {
        Err(io::Error::new(io::ErrorKind::Unsupported, "Secure positional file reads are available only on Windows"))
    }
}

pub fn open_selected_directory(_path: &Path) -> io::Result<VerifiedDirectory> {
    Err(io::Error::new(io::ErrorKind::Unsupported, "Secure path broker is currently Windows-only"))
}

pub fn open_selected_output_directory(_path: &Path) -> io::Result<VerifiedDirectory> {
    Err(io::Error::new(io::ErrorKind::Unsupported, "Secure output directory grants are available only on Windows"))
}

pub fn open_selected_file(_path: &Path) -> io::Result<VerifiedFile> {
    Err(io::Error::new(io::ErrorKind::Unsupported, "Secure path broker is currently Windows-only"))
}

pub fn ensure_local_directory(_path: &Path) -> io::Result<VerifiedDirectory> {
    Err(io::Error::new(io::ErrorKind::Unsupported, "Secure directory creation is available only on Windows"))
}

pub fn open_internal_writable_directory(_path: &Path) -> io::Result<VerifiedDirectory> {
    Err(io::Error::new(io::ErrorKind::Unsupported, "Secure directory handles are available only on Windows"))
}
