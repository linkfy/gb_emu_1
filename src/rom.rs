use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

#[derive(Debug)]
pub struct ROM {
    pub data: Vec<u8>
}

impl ROM {
    pub fn open(file_path: &Path) -> Result<Self, io::Error> {
        let mut file= File::open(file_path)?; 
        let mut buffer: Vec<u8> = Vec::new();
        file.read_to_end(&mut buffer)?;
        Ok(
            Self { data: buffer}
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex::decode;
    #[test]
    fn load_rom() {
        // Load the rom
        let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/cpu_instrs.gb");
        let rom_result = ROM::open(rom_path);
        // Verify function returns OK
        assert!(
            rom_result.is_ok(), 
            "ROM:: should be loaded: cpu_instrs.gb, but failed: {:?}", 
            rom_result.unwrap_err()
        );

        // Unpack the ok and get rom
        let rom = rom_result.unwrap();

        // Verify expected len
        assert_eq!(
            rom.data.len(),
            65536, // Bytes
            "The length of loaded ROM is not the expected one"
        );

        // Verify content data with expected
        let expected_head = decode("3cc90000000000003cc9").unwrap();
        let expected_tail = decode("00000000000000000000").unwrap();
        const LENGTH: usize = 10;
        let actual_head = &rom.data[0..LENGTH];
        let actual_tail =  &rom.data[(rom.data.len() - LENGTH)..rom.data.len()];
        assert_eq!(actual_head, expected_head);
        assert_eq!(actual_tail, expected_tail);
        
    }
}
