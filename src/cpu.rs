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
            af: 0x0, bc: 0x0,
            de: 0x0, hl: 0x0,
            rom: rom,
            cycles: 0,
        }
    }

    pub fn fetch_byte(&mut self) -> u8 {
        self.rom.data[self.pc as usize]
    }

    pub fn step(&mut self) {
        // decode instruction
        let opcode = self.fetch_byte();
        // Handle operation
        
        if opcode != 0xCB {
            println!("OPCODE: PC={:#06X}, opcode={:#04X}", self.pc, opcode);
            self.handle_opcode(opcode, false);
        } else {
            println!("OPCODE_CB PC={:#06X}, opcode={:#04X}", self.pc, opcode);

        }
        self.pc +=1;
        println!("Step!");
    }

    pub fn handle_opcode(&mut self, opcode: u8, is_cb: bool) {
        let table = if is_cb {&OPCODES_CB} else {&OPCODES};
        let instr = &table[opcode as usize];

        if instr.name == "UNDEFINED" {
            println!("[!] Unimplemented opcode 0x{:02X}", opcode);
        }

        println!(
        "Executing {} (0x{:02X}) | size={} | cycles={}",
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

    fn execute_opcode(&mut self, opcode: u8, instr: &Instruction) {
        match opcode {
            0x00 => {},
            _ => {println!("Unimplemented opcode 0x{:02X}", opcode)}
        }

        self.pc += instr.bytes;
        self.cycles += instr.cycles;
    }

}