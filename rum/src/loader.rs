use std::fs::File;
use std::io::{ErrorKind, Read};
use std::path::Path;

pub fn read_program<R: Read>(mut input: R) -> Result<Vec<u32>, String> {
    let mut program = Vec::new();
    let mut bytes = [0u8; 4];

    loop {
        // EOF is fine here, but not halfway through a word.
        match input.read(&mut bytes[..1]) {
            Ok(0) => break,
            Ok(_) => (),
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(e.to_string()),
        }

        input.read_exact(&mut bytes[1..]).map_err(|e| e.to_string())?;
        program.try_reserve(1).map_err(|e| e.to_string())?;
        program.push(u32::from_be_bytes(bytes));
    }

    Ok(program)
}

pub fn load_file(path: impl AsRef<Path>) -> Result<Vec<u32>, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    read_program(file)
}