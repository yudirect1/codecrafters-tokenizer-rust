pub struct FileBytes {
    pub bytes: Vec<u8>,
}

impl FileBytes {
    pub fn from_bytes(bytes: Vec<u8>) -> FileBytes {
        FileBytes { bytes: bytes }
    }

    // pub fn from_text_to_utf8() {}
}
