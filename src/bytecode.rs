use std::fs;

pub const MAGIC: [u8; 4] = [0x4D, 0x56, 0x4D, 0x00];
pub const VERSION: u8 = 0x01;

pub fn make_bytecode_file(code: &[u8]) -> Vec<u8> {
    let mut file_bytes: Vec<u8> = Vec::new();

    // 1. Add magic bytes: MVM\0
    file_bytes.extend_from_slice(&MAGIC);

    // 2. Add version byte
    file_bytes.push(VERSION);

    // 3. Add code length as u32 little-endian
    let code_length = code.len() as u32;
    file_bytes.extend_from_slice(&code_length.to_le_bytes());

    // 4. Add actual bytecode
    file_bytes.extend_from_slice(code);

    file_bytes
}

pub fn read_bytecode_file_bytes(file_bytes: &[u8]) -> Result<Vec<u8>, String> {
    // Minimum valid file size:
    // 4 bytes magic + 1 byte version + 4 bytes length = 9 bytes
    if file_bytes.len() < 9 {
        return Err("invalid bytecode file: file too small".to_string());
    }

    // Check magic
    if file_bytes[0..4] != MAGIC {
        return Err("invalid bytecode file: bad magic".to_string());
    }

    // Check version
    if file_bytes[4] != VERSION {
        return Err("invalid bytecode file: unsupported version".to_string());
    }

    // Read code length
    let mut length_bytes = [0u8; 4];
    length_bytes.copy_from_slice(&file_bytes[5..9]);

    let code_length = u32::from_le_bytes(length_bytes) as usize;

    // Actual code starts after 9 bytes
    let actual_code_length = file_bytes.len() - 9;

    if actual_code_length != code_length {
        return Err("invalid bytecode file: length does not match header".to_string());
    }

    let code = file_bytes[9..].to_vec();

    Ok(code)
}

pub fn write_bytecode_file(path: &str, code: &[u8]) -> Result<(), String> {
    let file_bytes = make_bytecode_file(code);

    match fs::write(path, file_bytes) {
        Ok(_) => Ok(()),
        Err(error) => Err(format!("could not write bytecode file: {}", error)),
    }
}

pub fn read_bytecode_file(path: &str) -> Result<Vec<u8>, String> {
    let file_bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => {
            return Err(format!("could not read bytecode file: {}", error));
        }
    };

    read_bytecode_file_bytes(&file_bytes)
}
