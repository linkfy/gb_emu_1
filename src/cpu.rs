use crate::instructions::Instruction;
use crate::rom::ROM;
use crate::instructions::OPCODES;
use crate::instructions::OPCODES_CB;

pub struct CPU<'a> {
    pub pc: u16,
    pub sp: u16,
    pub af: u16,
    pub bc: u16,
    pub de: u16,
    pub hl: u16,

    rom: &'a ROM,
    cycles: u16,
}

impl<'a> CPU<'a> {
    pub fn new(rom: &'a ROM) -> Self {
        // Initial values after booting
        CPU {
            pc: 0x0100, 
            sp: 0xFFFE, 
            af: 0x01B0, bc: 0x0013,
            de: 0x00D8, hl: 0x014D,
            rom: rom,
            cycles: 0,
        }
    }

    pub fn fetch_byte(&mut self) -> u8 {
        let data = self.rom.data[self.pc as usize];
        self.pc += 1;
        data
    }

    pub fn fetch_word(&mut self) -> u16 {
        let lo = self.fetch_byte() as u16;
        let hi = self.fetch_byte() as u16;
        (hi << 8) | lo
    }

    pub fn step(&mut self) {
        // decode instruction
        self.show_registers();
        let pc_before_fetch = self.pc; // fetch_advances pc, so maintain current here
        let opcode = self.fetch_byte();
        // Handle operation
        
        if opcode != 0xCB {
            println!("OPCODE: PC={:04X}, opcode={:04X}", pc_before_fetch, opcode);
            self.handle_opcode(opcode, false);
        } else {
            println!("OPCODE_CB PC={:04X}, opcode={:04X}", pc_before_fetch, opcode);

        }
        println!("Step!");
    }

    pub fn handle_opcode(&mut self, opcode: u8, is_cb: bool) {
        
        let table = if is_cb {&OPCODES_CB} else {&OPCODES};
        let instr = &table[opcode as usize];

        if instr.name == "UNDEFINED" {
            println!("[!] Unimplemented opcode 0x{:02X}", opcode);
        }

        println!(
        "Executing {} (0x{:02X}) | bytes={} | cycles={}",
        instr.name, opcode, instr.bytes, instr.cycles
        );

        if !is_cb {
            self.execute_opcode(opcode, instr);
            
        } else {
            match opcode {
                _ => {println!("Unimplemented CB opcode 0x{:02X}", opcode)}
            }
        }
        

    }

    fn show_registers(&self) {
        println!(
            "PC 0x{:04X}, SP: 0x{:04X}, AF: 0x{:04X}, BC: 0x{:04X}, DE: 0x{:04X}, HL: 0x{:04X}",
            self.pc, self.sp, self.af, self.bc, self.de, self.hl
        );
    }

    fn execute_opcode(&mut self, opcode: u8, instr: &Instruction) {
        match opcode {
            0x00 => {}, // NOP
            0x21 => {   //LD HL, d16
                self.hl = self.fetch_word();
            },
            0xC3 => { // JP a16
                let addr = self.fetch_word();
                self.pc = addr;
            },
            _ => {println!("Unimplemented opcode 0x{:02X}", opcode)}
        }

        //self.pc += instr.bytes;// Done by fetch bytes
        self.cycles += instr.cycles;
    }

}