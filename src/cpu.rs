use crate::instructions::Instruction;
use crate::memory::MMU;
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
    pub ime: bool,
    mmu: &'a mut MMU<'a>,
    cycles: u16,
}

macro_rules! make_reg_accessors {
    ($get_high:ident, $set_high:ident, $get_low:ident, $set_low:ident, $pair:ident) => {
        impl<'a> CPU<'a> {
            fn $get_high(&self) -> u8 {
                return (self.$pair >> 8) as u8
            }

            fn $set_high(&mut self, value: u8) {
                //           Clean hi keep lo|  add value to hi
                self.$pair = (self.$pair & 0x00FF) | ((value as u16) << 8);
            }

            fn $get_low(&self) -> u8 {
                (self.$pair & 0x00FF) as u8
            }

            fn $set_low(&mut self, value: u8) {
                self.$pair = (self.$pair & 0xFF00)  | ((value as u16) & 0x00FF);
            }

        }
    }
}

make_reg_accessors!(get_a, set_a, get_f, set_f, af);
make_reg_accessors!(get_b, set_b, get_c, set_c, bc);
make_reg_accessors!(get_d, set_d, get_e, set_e, de);
make_reg_accessors!(get_h, set_h, get_l, set_l, hl);

impl<'a> CPU<'a> {
    pub fn new(mmu: &'a mut MMU<'a> ) -> Self {
        // Initial values after booting
        CPU {
            pc: 0x0100, 
            sp: 0xFFFE, 
            af: 0x01B0, bc: 0x0013,
            de: 0x00D8, hl: 0x014D,
            ime: false,
            mmu: mmu,
            cycles: 0,
        }
    }

    pub fn fetch_byte(&mut self) -> u8 {
        let data = self.mmu.fetch_byte(self.pc);
        self.pc += 1;
        data
    }

    pub fn get_addr(&self, addr: u16) -> u8 {
        let data = self.mmu.fetch_byte(addr);
        data
    }

    pub fn set_addr(&mut self, addr: u16, value: u8) {
        self.mmu.set_byte(addr, value);
    }

    fn set_flag_z(&mut self, value: bool) {
        if value {
            self.af |= 0b1000_0000; // Set bit 7
        } else {
            self.af &= !0b1000_0000; // Clean bit 7

        }
    }

    fn set_flag_n(&mut self, value: bool) {
        if value {
            self.af |= 0b0100_0000;
        } else {
            self.af &= !0b0100_0000;
        }
    }

    fn set_flag_h(&mut self, value: bool) {
        if value {
            self.af |= 0b0010_0000;
        } else {
            self.af &= !0b0010_0000;
        }
    }

    fn set_flag_c(&mut self, value: bool) {
        if value {
            self.af |= 0b0001_0000;
        } else {
            self.af &= !0b0001_0000;
        }
    }

    fn get_flag_z(&self) -> bool {
        (self.af & 0b1000_0000) != 0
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
            while(true) {}
        }

        println!(
        "Executing {} (0x{:02X}) | bytes={} | cycles={}",
        instr.name, opcode, instr.bytes, instr.cycles
        );

        if !is_cb {
            self.execute_opcode(opcode);
            
        } else {
            self.execute_opcode_cb();
        }

        self.cycles += instr.cycles;
        

    }

    fn show_registers(&self) {
        println!(
            "PC 0x{:04X}, SP: 0x{:04X}, AF: 0x{:04X}, BC: 0x{:04X}, DE: 0x{:04X}, HL: 0x{:04X}",
            self.pc, self.sp, self.af, self.bc, self.de, self.hl
        );
    }

    fn push_word_stack(&mut self, value: u16) {
        self.sp = self.sp.wrapping_sub(1);
        self.set_addr(self.sp, (value >> 8) as u8);
        self.sp = self.sp.wrapping_sub(1);
        self.set_addr(self.sp, (value & 0xFF) as u8);
    }


    fn execute_opcode(&mut self, opcode: u8) {
        match opcode {
            0x00 => {}, // NOP
            0x0D => { // DEC C
               //              Z N H     C
                // Doing flags Z 1 8-bit -
                let old = self.get_c();
                let new_val = old.wrapping_sub(1);
                self.set_c(new_val);
                self.set_flag_z(new_val == 0);
                self.set_flag_n(true);
                self.set_flag_h((old & 0x0F) == 0x00);  // Was zero before substract? then is half carry

            }
            0x0E => { // LD c, d8
                let val = self.fetch_byte();
                self.set_c(val);
            }
            0x11 => { //LD DE,d16
                self.de = self.fetch_word();
            }, 
            0x12 => { // LD (DE), A
                self.set_addr(self.de, self.get_a());
            },
            0x14 => { //INC D
                //             Z N H     C
                // Doing flags Z 0 8-bit -
                let old = self.get_d();
                let new_val = old.wrapping_add(1);
                self.set_d(new_val);
                self.set_flag_z(new_val == 0);
                self.set_flag_n(false);
                self.set_flag_h((old & 0x0F) + 1 > 0x0F); 
            },
            0x1C => { // INC E
                //                   Z N H     C
                // Doing flags Z 0 8-bit -
                let old = self.get_e();
                let new_val = old.wrapping_add(1);
                self.set_e(new_val);
                self.set_flag_z(new_val == 0);
                self.set_flag_n(false);
                self.set_flag_h((old & 0x0F) + 1 > 0x0F);
                

            },
            0x20 => { //JR NZ, s8
                let val:i8 = self.fetch_byte() as i8;
                if !self.get_flag_z() {
                    // Use i16 to avoid overflow in sum
                    self.pc = ((self.pc as i16) + (val as i16)) as u16;
                }
            },
            0x21 => {   //LD HL, d16
                self.hl = self.fetch_word();
            },
            0x2A => { // LD A, (HL+)
                let val = self.get_addr(self.hl);
                self.hl+=1;
                self.set_a(val);
            },
            0x31 => { // LD SP, d16
                let val = self.fetch_word(); // Get 2 inmediate data
                self.sp = val;
            },
            0x3E => { // LD a, d8
                let val = self.fetch_byte();
                self.set_a(val);

            },
            0x47 => { // LD b, A
                self.set_b(self.get_a());
            },
            0x78 => { // LD a, B
                self.set_a(self.get_b());
            },
            0x79 => { // LD a, C
                self.set_a(self.get_c());
            },
            0x7A => { // LD a, D
                self.set_a(self.get_d());
            },
            0x7B => { // LD a, E
                self.set_a(self.get_e());
            },
            0x7C => { // LD a, H
                self.set_a(self.get_h());
            },
            0x7D => { // LD a, L
                self.set_a(self.get_l());
            },
            0xC3 => { // JP a16
                let addr = self.fetch_word();
                self.pc = addr;
            },
            0xCD => { // CALL a16
                let addr = self.fetch_word();
                let ret_addr = self.pc;
                // Push PC+2 (return address) and jump to a16
                self.push_word_stack(ret_addr);
                self.pc = addr;
            },
            0xE0 => { // LD (a8), A 
                // Store the contents of register A in the internal RAM, port register, 
                // or mode register at the address in the range 0xFF00-0xFFFF 
                // specified by the 8-bit immediate operand a8.

                //Note: Should specify a 16-bit address in the mnemonic portion for a8, 
                // although the immediate operand only has the lower-order 8 bits.
                let addr_lo = self.fetch_byte();
                let addr: u16 = 0xff00 + (addr_lo as u16);
                self.set_addr(addr, self.get_a());

            },
            0xEA => { // LD (a16), A
                let value = self.fetch_word();
                self.set_addr(value, self.get_a());
            },
            0xF3 => { // DI
                self.ime = false;

            },
            0xFB => { // EI
                self.ime = true;

            },
            _ => {panic!("Unimplemented opcode 0x{:02X}", opcode)}
        }

        self.show_registers();
        println!("---------------------------");
        
    }

    fn execute_opcode_cb(&mut self) {
        let opcode = self.fetch_byte();
        match opcode {
           _ => {println!("Unimplemented opcode_cb 0x{:02X}", opcode)} 
        }

    }

}