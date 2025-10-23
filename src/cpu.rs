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
    cycles: u64,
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

    fn get_flag_c(&self) -> bool {
        (self.af & 0b0001_0000) != 0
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

        self.cycles += instr.cycles as u64;
        

    }

    fn show_registers(&self) {
        // println!(
        //     "PC 0x{:04X}, SP: 0x{:04X}, AF: 0x{:04X}, BC: 0x{:04X}, DE: 0x{:04X}, HL: 0x{:04X}",
        //     self.pc, self.sp, self.af, self.bc, self.de, self.hl
        // );
        println!("
af = {:04X}\t lcdc = {:04X}
bc = {:04X}\t stat = {:04X}
de = {:04X}\t ly = {:04X}
hl = {:04X}\t cnt = {:04X}
sp = {:04X}\t ie = {:04X}
ime = {:04X}\t spd = {:04X}
ima = {:04X}\t rom = {:04X}
        ", 
        self.af, 0x0,
        self.bc, 0x0,
        self.de, 0x0,
        self.hl, 0x0,
        self.sp, 0x0,
        0x0, 0x0,
        0x0, 0x0)
    }

    fn push_word_stack(&mut self, value: u16) {
        self.sp = self.sp.wrapping_sub(1);
        self.set_addr(self.sp, (value >> 8) as u8);
        self.sp = self.sp.wrapping_sub(1);
        self.set_addr(self.sp, (value & 0xFF) as u8);
    }

    fn pop_word_stack(&mut self) -> u16 {
        let lo = self.get_addr(self.sp) as u16;
        self.sp = self.sp.wrapping_add(1);
        let hi = self.get_addr(self.sp) as u16;
        self.sp = self.sp.wrapping_add(1);
        (hi << 8) | lo
    }


    fn execute_opcode(&mut self, opcode: u8) {
        match opcode {
            0x00 => {}, // NOP
            0x01 => { // LD BC, d16
                self.bc = self.fetch_word();
            },
            0x03 => { //INC BC
                self.bc = self.bc.wrapping_add(1);
            },
            0x04 => { // INC B
                // Z 0 8-bit -
                let old = self.get_b();
                let new_val = old.wrapping_add(1);
                self.set_b(new_val);
                self.set_flag_z(new_val == 0);
                self.set_flag_n(false);
                self.set_flag_h((old & 0x0F) + 1 > 0x0F);

            },
            0x05 => { // DEC B
                //Flags: Z 1 8-bit -
                let old:u8 = self.get_b();
                let new_val = old.wrapping_sub(1);
                self.set_b(new_val);
                self.set_flag_z(new_val == 0);
                self.set_flag_n(true);
                self.set_flag_h((old & 0x0F) == 0x0);

            },
            0x06 => { // LD B, d8
                let value = self.fetch_byte();
                self.set_b(value);
            },
            0x0A => { // LD A, (BC)
                let value = self.get_addr(self.bc);
                self.set_a(value);
            },
            0x0C => { // INC C
                // Z 0 8-bit -
                let old = self.get_c();
                let new_val = old.wrapping_add(1);
                self.set_c(new_val);
                self.set_flag_z(new_val == 0);
                self.set_flag_n(false);
                self.set_flag_h((old & 0x0F) + 1 > 0x0F);

            },
            0x0D => { // DEC C
               //              Z N H     C
                // Doing flags Z 1 8-bit -
                let old = self.get_c();
                let new_val = old.wrapping_sub(1);
                self.set_c(new_val);
                self.set_flag_z(new_val == 0);
                self.set_flag_n(true);
                self.set_flag_h((old & 0x0F) == 0x00);  // Was zero before substract? then is half carry

            },
            0x0E => { // LD c, d8
                let val = self.fetch_byte();
                self.set_c(val);
            },
            0x11 => { //LD DE,d16
                self.de = self.fetch_word();
            }, 
            0x12 => { // LD (DE), A
                self.set_addr(self.de, self.get_a());
            },
            0x13 => { //INC DE
                self.de = self.de.wrapping_add(1);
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
            0x15 => { // DEC D
                //Flags: Z 1 8-bit -
                let old:u8 = self.get_d();
                let new_val = old.wrapping_sub(1);
                self.set_d(new_val);
                self.set_flag_z(new_val == 0);
                self.set_flag_n(true);
                self.set_flag_h((old & 0x0F) == 0x0);

            },
            0x16 => { // LD D, d8
                let value = self.fetch_byte();
                self.set_d(value);
            },
            0x18 => { // JR s8
                // Jump relative signed 8bits
                let offset: i8 = self.fetch_byte() as i8;
                // u16 to avoid overflow
                self.pc = self.pc.wrapping_add(offset as i16 as u16);

            },
            0x1A => { // LD A, (DE)
                let value = self.get_addr(self.de);
                self.set_a(value);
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
            0x22 => { //LD (HL+), A
                let value = self.get_a();
                self.set_addr(self.hl, value);
                self.hl = self.hl.wrapping_add(1);
            },
            0x23 => { //INC HL
                self.hl = self.hl.wrapping_add(1);
            },
            0x24 => { //INC H
                //             Z N H     C
                // Doing flags Z 0 8-bit -
                let old = self.get_h();
                let new_val = old.wrapping_add(1);
                self.set_h(new_val);
                self.set_flag_z(new_val == 0);
                self.set_flag_n(false);
                self.set_flag_h((old & 0x0F) + 1 > 0x0F); 
            },
            0x25 => { // DEC H
                //Flags: Z 1 8-bit -
                let old:u8 = self.get_h();
                let new_val = old.wrapping_sub(1);
                self.set_h(new_val);
                self.set_flag_z(new_val == 0);
                self.set_flag_n(true);
                self.set_flag_h((old & 0x0F) == 0x0);

            },
            0x26 => { // LD H, d8
                let value = self.fetch_byte();
                self.set_h(value);
            },
            0x28 => { // JR Z, s8
                let offset: i8 = self.fetch_byte() as i8;
                if self.get_flag_z() == true {
                    self.pc = self.pc.wrapping_add_signed(offset as i16);
                }

            },
            0x2A => { // LD A, (HL+)
                let val = self.get_addr(self.hl);
                self.hl+=1;
                self.set_a(val);
            },
            0x2C => { // INC L
                // Z 0 8-bit -
                let old = self.get_l();
                let new_val = old.wrapping_add(1);
                self.set_l(new_val);
                self.set_flag_z(new_val == 0);
                self.set_flag_n(false);
                self.set_flag_h((old & 0x0F) + 1 > 0x0F);
                
            },
            0x31 => { // LD SP, d16
                let val = self.fetch_word(); // Get 2 inmediate data
                self.sp = val;
            },
            0x32 => { //LD (HL-), A
                let value = self.get_a();
                self.set_addr(self.hl, value);
                self.hl = self.hl.wrapping_sub(1);
            },
            0x33 => { //INC SP
                self.sp = self.sp.wrapping_add(1);
            },
            0x34 => { //INC (HL)
                //             Z N H     C
                // Doing flags Z 0 8-bit -
                let old: u8 = self.get_addr(self.hl);
                let new_val = old.wrapping_add(1);
                self.set_addr(self.hl, new_val);
                self.set_flag_z(new_val == 0);
                self.set_flag_n(false);
                self.set_flag_h((old & 0x0F) + 1 > 0x0F); 
            },
            0x35 => { // DEC (HL)
                //Flags: Z 1 8-bit -
                let old: u8 = self.get_addr(self.hl);
                let new_val = old.wrapping_sub(1);
                self.set_addr(self.hl, new_val);
                self.set_flag_z(new_val == 0);
                self.set_flag_n(true);
                self.set_flag_h((old & 0x0F) == 0x0);
            },
            0x38 => { // JR C, s8
                let offset: i8 = self.fetch_byte() as i8;
                if self.get_flag_c() == true {
                    self.pc = self.pc.wrapping_add_signed(offset as i16);
                }
            },
            0x3C => { // INC A
                // Z 0 8-bit -
                let old = self.get_a();
                let new_val = old.wrapping_add(1);
                self.set_a(new_val);
                self.set_flag_z(new_val == 0);
                self.set_flag_n(false);
                self.set_flag_h((old & 0x0F) + 1 > 0x0F);

            },
            0x3E => { // LD a, d8
                let val = self.fetch_byte();
                self.set_a(val);

            },
            0x47 => { // LD b, A
                self.set_b(self.get_a());
            },
            0x70 => { // LD (HL), B
                let value = self.get_b();
                self.set_addr(self.hl, value);
            },
            0x71 => { // LD (HL), C
                let value = self.get_c();
                self.set_addr(self.hl, value);
            },
            0x72 => { // LD (HL), D
                let value = self.get_d();
                self.set_addr(self.hl, value);
            },
            0x73 => { // LD (HL), E
                let value = self.get_e();
                self.set_addr(self.hl, value);
            },
            0x74 => { // LD (HL), H
                let value = self.get_h();
                self.set_addr(self.hl, value);
            },
            0x75 => { // LD (HL), L
                let value = self.get_l();
                self.set_addr(self.hl, value);
            },
            0x77 => { // LD (HL), A
                let value = self.get_a();
                self.set_addr(self.hl, value);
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
            0xA8 => { // XOR B
                // Flags: Z 0 0 0
                let result = self.get_a() ^ self.get_b();
                self.set_a(result);
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(false);       
            },
            0xA9 => { // XOR C
                // Flags: Z 0 0 0
                let result = self.get_a() ^ self.get_c();
                self.set_a(result);
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(false);       
            },
            0xAA => { // XOR D
                // Flags: Z 0 0 0
                let result = self.get_a() ^ self.get_d();
                self.set_a(result);
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(false);       
            },
            0xAB => { // XOR E
                // Flags: Z 0 0 0
                let result = self.get_a() ^ self.get_e();
                self.set_a(result);
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(false);       
            },
            0xAC => { // XOR H
                // Flags: Z 0 0 0
                let result = self.get_a() ^ self.get_h();
                self.set_a(result);
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(false);       
            },
            0xAD => { // XOR L
                // Flags: Z 0 0 0
                let result = self.get_a() ^ self.get_l();
                self.set_a(result);
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(false);       
            },
            0xB0 => { // OR B
                self.set_a(self.get_a() | self.get_b());
                self.set_flag_z(self.get_a() == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(false);
            },
            0xB1 => { // OR C
                self.set_a(self.get_a() | self.get_c());
                self.set_flag_z(self.get_a() == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(false);
            },
            0xB2 => { // OR D
                self.set_a(self.get_a() | self.get_d());
                self.set_flag_z(self.get_a() == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(false);
            },
            0xB3 => { // OR E
                self.set_a(self.get_a() | self.get_e());
                self.set_flag_z(self.get_a() == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(false);
            },
            0xB4 => { // OR H
                self.set_a(self.get_a() | self.get_h());
                self.set_flag_z(self.get_a() == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(false);
            },
            0xB5 => { // OR L
                self.set_a(self.get_a() | self.get_l());
                self.set_flag_z(self.get_a() == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(false);
            },
            0xB6 => { // OR (HL)
                self.set_a(self.get_a() | self.get_addr(self.hl));
                self.set_flag_z(self.get_a() == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(false);
            },
            0xB7 => { // OR A
                self.set_a(self.get_a() | self.get_a());
                self.set_flag_z(self.get_a() == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(false);
            },
            0xC1 => { // POP BC
                self.bc = self.pop_word_stack();
            },
            0xC3 => { // JP a16
                let addr = self.fetch_word();
                self.pc = addr;
            },
            0xC4 => { // CALL NZ, a16
                let addr = self.fetch_word();
                if self.get_flag_z() == false {
                    let ret_addr = self.pc;
                    self.push_word_stack(ret_addr);
                    self.pc = addr;
                }
            },
            0xC5 => { // PUSH BC
                self.push_word_stack(self.bc);
            },
            0xC6 => { //ADD A, d8
                
                //Flags: Z 0 8-bit 8-bit
                let value = self.fetch_byte();
                let a = self.get_a();
                let result = a.wrapping_add(value);
                self.set_a(result);

                // Flags
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(((a & 0xF) + (value & 0xF)) > 0xF);
                self.set_flag_c((a as u16 + value as u16) > 0xFF);

            }
            0xC9 => { // RET
                // Pop from stack
                let ret_addr  = self.pop_word_stack();
                self.pc = ret_addr;
            },
            0xCD => { // CALL a16
                let addr = self.fetch_word();
                let ret_addr = self.pc;
                // Push PC+2 (return address) and jump to a16
                self.push_word_stack(ret_addr);
                self.pc = addr;
            },
            0xD1 => { // POP DE
                self.de = self.pop_word_stack();
            },
            0xD5 => { // PUSH DE
                self.push_word_stack(self.de);

            }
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
            0xE1 => { // POP HL
                self.hl = self.pop_word_stack();
            },
            0xE5 => { // PUSH HL
                self.push_word_stack(self.hl);
            },
            0xE6 => { // AND d8
                let value = self.fetch_byte();
                self.set_a(self.get_a() & value);
                // Flags: Z 0 1 0
                self.set_flag_z(self.get_a() == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
                self.set_flag_c(false);

            },
            0xEA => { // LD (a16), A
                let value = self.fetch_word();
                self.set_addr(value, self.get_a());
            },
            0xF1 => { // POP AF
                // Flags are only hi bits
                self.af = self.pop_word_stack() & 0xFFF0;
            },
            0xF3 => { // DI
                self.ime = false;

            },
            0xF5 => { // PUSH AF
                //  Flags only bits 4-7 ZNHC
                self.push_word_stack(self.af & 0xFFF0);
            }
            0xFB => { // EI
                self.ime = true;

            },
            0xF0 => { // LD A, (a8)
                let addr = 0xFF00 + self.fetch_byte() as u16;
                let val = self.get_addr(addr);
                self.set_a(val);

            },
            0xFA => { // LD A, (a16)
                let addr = self.fetch_word();
                let value = self.get_addr(addr);
                self.set_a(value);

            },
            0xFE => { // CP d8
                let value = self.fetch_byte();
                let a = self.get_a();
                let result = a.wrapping_sub(value);
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                self.set_flag_h( (a & 0x0F) < (value & 0x0F) );
                self.set_flag_c(a < value);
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