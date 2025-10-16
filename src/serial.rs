#[derive(Default)]
pub struct Serial {
    sb: u8, // Serial transfer data
    sc: u8, // Serial transfer control
}

impl Serial {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn read(&self, addr: u16) -> u8 {
        match addr {
            0xFF01 => self.sb,
            0xFF02 => self.sc,
            _ => 0xFF,
        }
    }

    pub fn write(&mut self, addr: u16, value: u8) {
        match addr {
            0xFF01 => self.sb = value,
            0xFF02 => self.write_control(value),
            _ => {},
        }
    }

    fn write_control(&mut self, value: u8) {
        self.sc = value;
        if value & 0x80 != 0{
            // bit 7 = start transfer
            print!("{}", self.sb as char);
            self.sc &= 0x7F; // Clean bit 7 after transfer
        }
    }

}
