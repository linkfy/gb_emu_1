pub struct CPU {
    pub pc: u16,
    pub sp: u16,
    pub af: u16,
    pub bc: u16,
    pub de: u16,
    pub hl: u16,
}

impl CPU {
    pub fn new() -> Self {
        // Initial values after booting
        CPU {
            pc: 0x0100, 
            sp: 0xFFFE, 
            af: 0x0, bc: 0x0,
            de: 0x0, hl: 0x0,
        }
    }

    pub fn step(&mut self) {
        println!("CPU is ready!");
    }
}