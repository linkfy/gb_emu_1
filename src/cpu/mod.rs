//use crate::instructions::Instruction;
mod instructions;
use crate::memory::MMU;
use self::instructions as op;
use op::{OPCODES, OPCODES_CB};
use op::{Reg8, Reg16, Operand, JumpType};
use Reg8::*;
use Reg16::*;
use Operand::*;
use JumpType::*;


pub struct CPU {
    pub pc: u16,
    pub sp: u16,
    pub af: u16,
    pub bc: u16,
    pub de: u16,
    pub hl: u16,
    pub ime: bool,
    pub ei_pending: bool,
    pub timer_counter: u16,
    pub halted: bool,
    pub halt_bug: bool,
    pub stopped: bool,
}

macro_rules! make_reg_accessors {
    ($get_high:ident, $set_high:ident, $get_low:ident, $set_low:ident, $pair:ident) => {
        impl CPU {
            #[allow(dead_code)]
            pub fn $get_high(&self) -> u8 {
                return (self.$pair >> 8) as u8
            }

            #[allow(dead_code)]
            pub fn $set_high(&mut self, value: u8) {
                //           Clean hi keep lo|  add value to hi
                self.$pair = (self.$pair & 0x00FF) | ((value as u16) << 8);
            }

            #[allow(dead_code)]
            pub fn $get_low(&self) -> u8 {
                (self.$pair & 0x00FF) as u8
            }

            #[allow(dead_code)]
            pub fn $set_low(&mut self, value: u8) {
                self.$pair = (self.$pair & 0xFF00)  | ((value as u16) & 0x00FF);
            }

        }
    }
}
make_reg_accessors!(get_a, set_a, get_f, set_f, af);
make_reg_accessors!(get_b, set_b, get_c, set_c, bc);
make_reg_accessors!(get_d, set_d, get_e, set_e, de);
make_reg_accessors!(get_h, set_h, get_l, set_l, hl);


impl<'a> CPU {
    pub fn new() -> Self {
        // Initial values after booting
        CPU {
            pc: 0x0100, 
            sp: 0xFFFE, 
            af: 0x01B0, bc: 0x0013,
            de: 0x00D8, hl: 0x014D,
            ime: false,
            ei_pending: false,
            timer_counter: 0x0,
            halted: false,
            halt_bug: false,
            stopped: false,
        }
    }

    pub fn fetch_byte(&mut self, mmu: &mut MMU<'a>) -> u8 {
        let data = mmu.fetch_byte(self.pc);
        if self.halt_bug {
            // Not increment in this cycle
            self.halt_bug = false;
        } else {
            self.pc += 1;
        }
        data
    }

    pub fn get_addr(&self, mmu: &mut MMU<'a>, addr: u16) -> u8 {
        let data = mmu.fetch_byte(addr);
        data
    }

    pub fn set_addr(&mut self, mmu: &mut MMU<'a>, addr: u16, value: u8) {
        mmu.set_byte(addr, value);
    }

    pub fn set_flag_z(&mut self, value: bool) {
        if value {
            self.af |= 0b1000_0000; // Set bit 7
        } else {
            self.af &= !0b1000_0000; // Clean bit 7

        }
    }

    pub fn set_flag_n(&mut self, value: bool) {
        if value {
            self.af |= 0b0100_0000;
        } else {
            self.af &= !0b0100_0000;
        }
    }

    pub fn set_flag_h(&mut self, value: bool) {
        if value {
            self.af |= 0b0010_0000;
        } else {
            self.af &= !0b0010_0000;
        }
    }

    pub fn set_flag_c(&mut self, value: bool) {
        if value {
            self.af |= 0b0001_0000;
        } else {
            self.af &= !0b0001_0000;
        }
    }

    pub fn get_flag_z(&self) -> bool {
        (self.af & 0b1000_0000) != 0
    }

    pub fn get_flag_c(&self) -> bool {
        (self.af & 0b0001_0000) != 0
    }

    pub fn get_flag_h(&self) -> bool {
        (self.af & 0b0010_0000) != 0
    }
    pub fn get_flag_n(&self) -> bool {
        (self.af & 0b0100_0000) != 0
    }
    

    fn update_timer(&mut self, mmu: &mut MMU<'a>, cycles: i16) {
        let tcycles = cycles * 4;
        // We increment it without "get_addr/set_addr" because trying to write as a 'program' set it to 0
        mmu.div = mmu.div.wrapping_add(tcycles as u16); 

        // TAC: Timer control
        let tac = self.get_addr(mmu, 0xFF07);
        if (tac & 0x04) == 0 { 
            return;
        } // Time disabled
        
        self.timer_counter = self.timer_counter.wrapping_add(tcycles as u16);

        // Freq readed in TAC bits 1-0 in T-Cycles
        // 00: 4096 Hz  -> 1024 T 4194304 (Clock rate) /1024
        // 01: 262144 Hz->   16 T
        // 10: 65536 Hz ->   64 T
        // 11: 16384 Hz ->  256 T
        let period = match tac & 0x03 {
            0x00 => 1024,
            0x01 => 16,
            0x02 => 64,
            0x03 => 256,
            _ => panic!("Invalid timer calculation!"),
        };
        
        //if self.timer_counter >= period {
        while self.timer_counter >= period {
            self.timer_counter -= period;
            // The internal timer counter
            let tima = mmu.fetch_byte(0xFF05);
            let next = tima.wrapping_add(1);
            if next == 0x00 {
                // Overflow!
                // Get time Modulo value
                let tma = self.get_addr(mmu, 0xFF06);
                // Set time modulo value to internal timer
                self.set_addr(mmu, 0xFF05, tma);
                // set interrupt flag bit timer 0x04
                let interrupt_flag = self.get_addr(mmu, 0xFF0F) | 0x04;
                self.set_addr(mmu, 0xFF0F, interrupt_flag);
            } else {
                self.set_addr(mmu, 0xFF05, next);
            }

        }
    }


    pub fn fetch_word(&mut self, mmu: &mut MMU<'a>) -> u16 {
        let lo = self.fetch_byte(mmu) as u16;
        let hi = self.fetch_byte(mmu) as u16;
        (hi << 8) | lo
    }

    pub fn serve_interrupts_if_any(&mut self, mmu: &mut MMU<'a>) -> u16{
        if self.ime {
            let ie = self.get_addr(mmu, 0xFFFF); // Interrupt enabled indicator
            let mut interrupt_flag = self.get_addr(mmu, 0xFF0F); // Interrupt Status
            let fired = (ie & interrupt_flag) & 0x1F; // Get only valid bits
            

            if fired != 0 {
                // Disable all interrupts
                self.ime = false;

                // Determine interrupt with priority (lower bit)
                let addr = match fired.trailing_zeros() { // Get zeros at the right
                    0 => 0x40, // VBLANK -> Goto 0x40
                    1 => 0x48, // LCDC Status -> Goto 0x48
                    2 => 0x50, // Timer Overflow -> Goto 0x50
                    3 => 0x58, // Serial Transfer -> Goto 0x58
                    4 => 0x60, // Joypad -> Goto 0x60
                    _ => { panic!("Unreachable ime status")},
                };

                // Clean bit in interrupt flag
                interrupt_flag &= !(1 << fired.trailing_zeros());
                self.set_addr(mmu, 0xFF0F, interrupt_flag);

                // Save on stack pc, and jump to vector
                self.push_word_stack(mmu, self.pc);
                self.pc = addr;
                return 5// 5 cycles to be consumed
            }
        }
        return 0 // No interrupt? No cycles
    }

    pub fn step(&mut self, mmu: &mut MMU<'a>, debug: bool) -> u16 {

        let mut cycles = 0; 
        if self.ei_pending {
            self.ime = true;
            self.ei_pending = false;
        }
        if self.halted {
            let ie = self.get_addr(mmu, 0xFFFF);
            let interrupt_flag = self.get_addr(mmu, 0xFF0F);
            
            // Interrupt pending? Get out of halt
            if (ie & interrupt_flag & 0x1F) != 0 {
                self.halted = false;
                let interrupt_cycles = self.serve_interrupts_if_any(mmu);
                if interrupt_cycles != 0 {
                    self.update_timer(mmu, interrupt_cycles as i16);
                    return interrupt_cycles;
                }
                
            } else {
                self.update_timer(mmu, 1);
                if debug {println!("halted step!");} 
                return 1;
            }
        }
        if self.stopped {
            return 1;
        }
        // decode instruction
        if debug {

            self.show_registers(mmu);
        }
        let pc_before_fetch = self.pc; // fetch_advances pc, so maintain current here
        let opcode = self.fetch_byte(mmu);

        // Handle operation
        if opcode != 0xCB {
            if debug {
                println!("OPCODE: PC={:04X}, opcode={:04X}", pc_before_fetch, opcode);
            }
            cycles += self.handle_opcode(mmu, opcode, false, debug);
        } else {
            if debug {
                println!("OPCODE_CB PC={:04X}, opcode={:04X}", pc_before_fetch, opcode);
            }
            cycles += self.handle_opcode(mmu, opcode, true, debug);

        }
        self.update_timer(mmu, cycles as i16);

        let interrupt_cycles = self.serve_interrupts_if_any(mmu);
        if interrupt_cycles != 0 {
            self.update_timer(mmu, interrupt_cycles as i16);
            cycles += interrupt_cycles;
        }
        

        if debug {
            println!("Step!");
        }
        
        cycles
        
    }

    pub fn handle_opcode(&mut self, mmu: &mut MMU<'a>, opcode: u8, is_cb: bool, debug: bool) -> u16 { // Returns cycles
        
        if is_cb {
            let cb_opcode = self.fetch_byte(mmu);
            let instr = &OPCODES_CB[cb_opcode as usize];

            if debug {
                println!(
                    "Executing CB {} (0x{:02X}) | bytes={} | cycles={}",
                    instr.name, cb_opcode, instr.bytes, instr.cycles
                );
            }   
            self.execute_opcode_cb(mmu, cb_opcode);
            return instr.cycles;
        }
        let instr = &OPCODES[opcode as usize];
        if debug {
            println!(
                "Executing {} (0x{:02X}) | bytes={} | cycles={}",
                instr.name, opcode, instr.bytes, instr.cycles
            );
        }
        self.execute_opcode(mmu, opcode);
        instr.cycles
        

    }

    fn show_registers(&self, mmu: &MMU) {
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
        self.af, mmu.lcdc,
        self.bc, mmu.stat,
        self.de, mmu.ly,
        self.hl, 0x0,
        self.sp, mmu.ie,
        self.ime as u8, 0x0,
        0x0, 0x0)
    }

    pub fn push_word_stack(&mut self, mmu:&mut MMU<'a>, value: u16) {
        self.sp = self.sp.wrapping_sub(1);
        self.set_addr(mmu, self.sp, (value >> 8) as u8);
        self.sp = self.sp.wrapping_sub(1);
        self.set_addr(mmu, self.sp, (value & 0xFF) as u8);
    }

    pub fn pop_word_stack(&mut self, mmu:&mut MMU<'a>) -> u16 {
        let lo = self.get_addr(mmu, self.sp) as u16;
        self.sp = self.sp.wrapping_add(1);
        let hi = self.get_addr(mmu, self.sp) as u16;
        self.sp = self.sp.wrapping_add(1);
        (hi << 8) | lo
    }

    // pub fn push_byte_stack(&mut self, mmu:&mut MMU<'a>, value: u8) {
    //     self.sp = self.sp.wrapping_sub(1);
    //     self.set_addr(mmu, self.sp, value as u8);
    // }
    //
    // pub fn pop_byte_stack(&mut self, mmu:&mut MMU<'a>) -> u8 {
    //     let value = self.get_addr(mmu, self.sp);
    //     self.sp = self.sp.wrapping_add(1);
    //     value
    // }

    pub fn set_r8(&mut self, r: Reg8, value: u8) {
       match r { 
           A => self.set_a(value),
           B => self.set_b(value), 
           C => self.set_c(value), 
           D => self.set_d(value), 
           E => self.set_e(value), 
           H => self.set_h(value), 
           L => self.set_l(value),  
           //_=> { panic!("get_r18 failed for {:?}", r); }
       } 
    }   
    
    pub fn set_r16(&mut self, r: Reg16, value: u16) {
       match r {
           AF => self.af = value,
           BC => self.bc = value,
           DE => self.de = value,
           HL => self.hl = value,
           SP => self.sp = value,
           _=> { panic!("set_r16 failed for {:?} <- {:?}", r, value); }
       }
    } 

    pub fn get_r8(&mut self, r: Reg8) -> u8 {
       match r { 
           A => self.get_a(),
           B => self.get_b(), 
           C => self.get_c(), 
           D => self.get_d(), 
           E => self.get_e(), 
           H => self.get_h(), 
           L => self.get_l(),  
           //_=> { panic!("get_r18 failed for {:?}", r); }
       } 
    }


     pub fn get_r16(&mut self, r: Reg16) -> u16 {
       match r {
           AF => self.af,
           BC => self.bc,
           DE => self.de,
           HL => self.hl,
           SP => self.sp,
           _=> { panic!("get_r16 failed for {:?}", r); }
       } 
    }

    // Unique Implementation Opcodes Go First Here:


    fn execute_opcode(&mut self, mmu:&mut MMU<'a>, opcode: u8) {
        match opcode {
            0x00 => { op::nop(self) }, // NOP
            0x01 => { // LD BC, d16
                op::ld(self, mmu, R16(BC), D16);
            },
            0x02 => {// LD (BC), A
                op::ld(self, mmu, Ref16(BC), R8(A));

            }
            0x03 => { //INC BC
                op::inc(self, mmu, R16(BC));
            },
            0x04 => { // INC B
                op::inc(self, mmu, R8(B));
            },
            0x05 => { // DEC B
                op::dec(self, mmu, R8(B));
            },
            0x06 => { // LD B, d8
                op::ld(self, mmu,R8(B), D8);
            },
            0x07 => { // RLCA
                let a = self.get_a();
                let bit7 = (a >> 7) & 0x01; // The out bit
                let result = (a << 1) | bit7; // Circular rotation
                self.set_a(result);

                self.set_flag_z(false);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(bit7 == 1);
            },
            0x08 => { // LD(d16), SP
                op::ld(self, mmu, RefA16, R16(SP));
            },
            0x09 => { // ADD HL, BC
                op::add(self, mmu, R16(HL), R16(BC));
            },
            0x0A => { // LD A, (BC)
                op::ld(self, mmu, R8(A), Ref16(BC));
            },
            0x0B => { //DEC BC
                op::dec(self, mmu, R16(BC));
            },
            0x0C => { // INC C
                op::inc(self, mmu, R8(C)); 
            },
            0x0D => { // DEC C 
                op::dec(self, mmu, R8(C));
            },
            0x0E => { // LD c, d8
                op::ld(self, mmu, R8(C), D8);
            },
            0x0F => { // RRCA
                let a = self.get_a();
                let bit0 = a  & 0x01; // The out bit
                let result = (a >> 1) | (bit0 << 7); // Circular rotation
                self.set_a(result);

                self.set_flag_z(false);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(bit0 == 1);
            },
            0x10 => { // STOP
                op::stop(self, mmu);
            },
            0x11 => { //LD DE,d16
                op::ld(self, mmu, R16(DE), D16);
            }, 
            0x12 => { // LD (DE), A
                op::ld(self, mmu, Ref16(DE), R8(A));
            },
            0x13 => { //INC DE
                op::inc(self, mmu, R16(DE));
            },
            0x14 => { //INC D
                op::inc(self, mmu, R8(D));
            },
            0x15 => { // DEC D
                op::dec(self, mmu, R8(D));
            },
            0x16 => { // LD D, d8
                op::ld(self, mmu,R8(D), D8);
            },
            0x17 => { // RLA
                let old_carry = if self.get_flag_c() == true {1u8} else {0u8};

                let a = self.get_a();
                let bit7 = (a >> 7) & 0x01; // The out bit
                let result = (a << 1) | old_carry; // Circular rotation
                self.set_a(result);

                self.set_flag_z(false);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(bit7 == 1);
            },
            0x18 => { // JR s8
                op::jmp(self, mmu, JR_S8);
            },
            0x19 => { // ADD HL, DE
                op::add(self, mmu, R16(HL), R16(DE));
            },
            0x1A => { // LD A, (DE)
                op::ld(self, mmu, R8(A), Ref16(DE));
            },
            0x1B => { //DEC DE
                op::dec(self, mmu, R16(DE));
            },
            0x1C => { // INC E
                op::inc(self, mmu, R8(E)); 
            },
            0x1D => { // DEC E
                op::dec(self, mmu, R8(E));
            },
            0x1E => { // LD E, d8
                op::ld(self, mmu, R8(E), D8);

            },
            0x1F => { // RRA
                let old_a = self.get_a();
                let carry_in = if self.get_flag_c() {1} else {0};
                let carry_out = (old_a & 0x01) != 0;
                let value = (old_a >> 1) | (carry_in << 7);
                self.set_a(value);
                self.set_flag_z(false);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry_out);
            },
            0x20 => { //JR NZ, s8
               op::jmp(self, mmu, JR_NZ_S8);
            },
            0x21 => {   //LD HL, d16
                op::ld(self, mmu, R16(HL), D16);
            },
            0x22 => { //LD (HL+), A
                op::ld(self, mmu, AddrHL_INC, R8(A));
            },
            0x23 => { //INC HL
                op::inc(self, mmu, R16(HL));
            },
            0x24 => { //INC H
                op::inc(self, mmu, R8(H));
                            },
            0x25 => { // DEC H 
                op::dec(self, mmu, R8(H));
            },
            0x26 => { // LD H, d8
                op::ld(self, mmu,R8(H), D8);
            },
            0x27 => { // DAA
               op::daa(self, mmu);
            },
            0x28 => { // JR Z, s8
               op::jmp(self, mmu, JR_Z_S8); 
            },
            0x29 => { // ADD HL, HL
                op::add(self, mmu, R16(HL), R16(HL));
            },
            0x2A => { // LD A, (HL+)
                op::ld(self, mmu, R8(A), AddrHL_INC);
            },
            0x2B => { //DEC HL
                op::dec(self, mmu, R16(HL));
            },
            0x2C => { // INC L 
                op::inc(self, mmu, R8(L)); 
            },
            0x2D => { // DEC L
                op::dec(self, mmu, R8(L));
            },
            0x2E => { // LD L, d8
                op::ld(self, mmu, R8(L), D8);
            },
            0x2F => { // CPL
                // Flags: - 1 1 -
                let value =  !self.get_a();
                self.set_a(value);
                self.set_flag_n(true);
                self.set_flag_h(true);
            },
            0x30 => { // JR NC, s8
                op::jmp(self, mmu, JR_NC_S8); 
            }
            0x31 => { // LD SP, d16
                op::ld(self, mmu, R16(SP), D16);
            },
            0x32 => { //LD (HL-), A
                op::ld(self, mmu, AddrHL_DEC, R8(A));
            },
            0x33 => { //INC SP
                op::inc(self, mmu, R16(SP));
            },
            0x34 => { //INC (HL)
                op::inc(self, mmu, Ref16(HL));
            },
            0x35 => { // DEC (HL)
                op::dec(self, mmu, Ref16(HL));
            },
            0x36 => { // LD (HL), d8
                op::ld(self, mmu, AddrHL, D8);
            },
            0x37 => { // SCF
                //Flags: - 0 0 1
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(true);
            },
            0x38 => { // JR C, s8
                op::jmp(self, mmu, JR_C_S8);
            },
            0x39 => { // ADD HL, SP
                op::add(self, mmu, R16(HL), R16(SP));
            },
            0x3A => {// LD A, (HL-)
                op::ld(self, mmu, R8(A), AddrHL_DEC);
            },
            0x3B => { //DEC SP
                op::dec(self, mmu, R16(SP));
            },
            0x3C => { // INC A
                op::inc(self, mmu, R8(A)); 
            },
            0x3D => { // DEC A
                op::dec(self, mmu, R8(A));
            },
            0x3E => { // LD a, d8
                op::ld(self, mmu, R8(A), D8);
            },
            0x3F => { // CCF
                //Flags: - 0 0 !CY
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(!self.get_flag_c());

            },
            0x40 => { // LD B, B
                op::ld(self, mmu, R8(B), R8(B));
            },
            0x41 => { // LD B, C
                op::ld(self, mmu, R8(B), R8(C));
            },
            0x42 => { // LD B, D
                op::ld(self, mmu, R8(B), R8(D));
            },
            0x43 => { // LD B, E
                op::ld(self, mmu, R8(B), R8(E));
            },
            0x44 => { // LD B, H
                op::ld(self, mmu, R8(B), R8(H));
            },
            0x45 => { // LD B, L
                op::ld(self, mmu, R8(B), R8(L));
            },
            0x46 => { // LD B, (HL)
                op::ld(self, mmu, R8(B), Ref16(HL));
            },
            0x47 => { // LD B, A
                op::ld(self, mmu, R8(B), R8(A));
            },
            0x48 => { // LD C, B
                op::ld(self, mmu, R8(C), R8(B));
            },
            0x49 => { // LD C, C
                op::ld(self, mmu, R8(C), R8(C));
            },
            0x4A => { // LD C, D
                op::ld(self, mmu, R8(C), R8(D));
            },
            0x4B => { // LD C, E
                op::ld(self, mmu, R8(C), R8(E));
            },
            0x4C => { // LD C, H
                op::ld(self, mmu, R8(C), R8(H));
            },
            0x4D => { // LD C, L
                op::ld(self, mmu, R8(C), R8(L));
            },
            0x4E => { // LD C, (HL)
                op::ld(self, mmu, R8(C), Ref16(HL));
            },
            0x4F => { // LD C, A
                op::ld(self, mmu, R8(C), R8(A));
            },
            0x50 => { // LD D, B
                op::ld(self, mmu, R8(D), R8(B));
            },
            0x51 => { // LD D, C
                op::ld(self, mmu, R8(D), R8(C));
            },
            0x52 => { // LD D, D
                op::ld(self, mmu, R8(D), R8(D));
            },
            0x53 => { // LD D, E
                op::ld(self, mmu, R8(D), R8(E));
            },
            0x54 => { // LD D, H
                op::ld(self, mmu, R8(D), R8(H));
            },
            0x55 => { // LD D, L
                op::ld(self, mmu, R8(D), R8(L));
            },
            0x56 => { // LD D, (HL)
                op::ld(self, mmu, R8(D), Ref16(HL));
            },
            0x57 => { // LD D, A
                op::ld(self, mmu, R8(D), R8(A));
            },
            0x58 => { // LD E, B
                op::ld(self, mmu, R8(E), R8(B));
            },
            0x59 => { // LD E, C
                op::ld(self, mmu, R8(E), R8(C));
            },
            0x5A => { // LD E, D
                op::ld(self, mmu, R8(E), R8(D));
            },
            0x5B => { // LD E, E
                op::ld(self, mmu, R8(E), R8(E));
            },
            0x5C => { // LD E, H
                op::ld(self, mmu, R8(E), R8(H));
            },
            0x5D => { // LD E, L
                op::ld(self, mmu, R8(E), R8(L));
            },
            0x5E => { // LD E, (HL)
                op::ld(self, mmu, R8(E), Ref16(HL));
            },
            0x5F => { // LD E, A
                op::ld(self, mmu, R8(E), R8(A));
            },
            0x60 => { // LD H, B
                op::ld(self, mmu, R8(H), R8(B));
            },
            0x61 => { // LD H, C
                op::ld(self, mmu, R8(H), R8(C));
            },
            0x62 => { // LD H, D
                op::ld(self, mmu, R8(H), R8(D));
            },
            0x63 => { // LD H, E
                op::ld(self, mmu, R8(H), R8(E));
            },
            0x64 => { // LD H, H
                op::ld(self, mmu, R8(H), R8(H));
            },
            0x65 => { // LD H, L
                op::ld(self, mmu, R8(H), R8(L));
            },
            0x66 => { // LD H, (HL)
                op::ld(self, mmu, R8(H), Ref16(HL));
            },
            0x67 => { // LD H, A
                op::ld(self, mmu, R8(H), R8(A));
            },

            0x68 => { // LD L, B
                op::ld(self, mmu, R8(L), R8(B));
            },
            0x69 => { // LD L, C
                op::ld(self, mmu, R8(L), R8(C));
            },
            0x6A => { // LD L, D
                op::ld(self, mmu, R8(L), R8(D));
            },
            0x6B => { // LD L, E
                op::ld(self, mmu, R8(L), R8(E));
            },
            0x6C => { // LD L, H
                op::ld(self, mmu, R8(L), R8(H));
            },
            0x6D => { // LD L, L
                op::ld(self, mmu, R8(L), R8(L));
            },
            0x6E => { // LD L, (HL)
                op::ld(self, mmu, R8(L), Ref16(HL));
            },
            0x6F => { // LD L, A
                op::ld(self, mmu, R8(L), R8(A));
            },
            0x70 => { // LD (HL), B
                op::ld(self, mmu, Ref16(HL), R8(B));
            },
            0x71 => { // LD (HL), C
                op::ld(self, mmu, Ref16(HL), R8(C));
            },
            0x72 => { // LD (HL), D
                op::ld(self, mmu, Ref16(HL), R8(D));
            },
            0x73 => { // LD (HL), E
                op::ld(self, mmu, Ref16(HL), R8(E));
            },
            0x74 => { // LD (HL), H
                op::ld(self, mmu, Ref16(HL), R8(H));
            },
            0x75 => { // LD (HL), L
                op::ld(self, mmu, Ref16(HL), R8(L));
            },
            0x76 => { // HALT
                if self.ime {
                    self.halted = true;
                } else {
                    // Pending interrupts? do not stop but maybe halt bug
                    let ie = self.get_addr(mmu, 0xFFFF);
                    let interrupt_flag = self.get_addr(mmu, 0xFF0F);
                    if(ie & interrupt_flag & 0x1F) != 0 {
                        // Halt bug dont stopm but PC increments incorrectly
                        self.halt_bug = true;
                    }  else {
                        self.halted = true;
                    }
                }

            },
            0x77 => { // LD (HL), A
                op::ld(self, mmu, Ref16(HL), R8(A));
            },
            0x78 => { // LD A, B
                op::ld(self, mmu, R8(A), R8(B));
            },
            0x79 => { // LD A, C
                op::ld(self, mmu, R8(A), R8(C));
            },
            0x7A => { // LD A, D
                op::ld(self, mmu, R8(A), R8(D));
            },
            0x7B => { // LD A, E
                op::ld(self, mmu, R8(A), R8(E));
            },
            0x7C => { // LD A, H
                op::ld(self, mmu, R8(A), R8(H));
            },
            0x7D => { // LD A, L
                op::ld(self, mmu, R8(A), R8(L));
            },
            0x7E => { // LD A, (HL)
                op::ld(self, mmu, R8(A), Ref16(HL));
            },
            0x7F => { // LD A, A
                op::ld(self, mmu, R8(A), R8(A));
            },
            0x80 => { // ADD A, B
                op::add(self, mmu, R8(A), R8(B));
            },
            0x81 => { // ADD A, C
                op::add(self, mmu, R8(A), R8(C));
            },
            0x82 => { // ADD A, D
                op::add(self, mmu, R8(A), R8(D));
            },
            0x83 => { // ADD A, E
                op::add(self, mmu, R8(A), R8(E));
            },
            0x84 => { // ADD A, H 
                op::add(self, mmu, R8(A), R8(H));
            },
            0x85 => { // ADD A, L
                op::add(self, mmu, R8(A), R8(L));
            },
            0x86 => { // ADD A, (HL)
                op::add(self, mmu, R8(A), Ref16(HL));
            },
            0x87 => { // ADD A, A
                op::add(self, mmu, R8(A), R8(A));
            },
            0x88 => { // ADC A, B
                op::adc(self, mmu, R8(A), R8(B));
            },
            0x89 => { // ADC A, C
                op::adc(self, mmu, R8(A), R8(C));
            },
            0x8A => { // ADC A, D
                op::adc(self, mmu, R8(A), R8(D));
            },
            0x8B => { // ADC A, E
                op::adc(self, mmu, R8(A), R8(E));
            },
            0x8C => { // ADC A, H
                op::adc(self, mmu, R8(A), R8(H));
            },
            0x8D => { // ADC A, L
                op::adc(self, mmu, R8(A), R8(L));
            },
            0x8E => { // ADC A, (HL)
                op::adc(self, mmu, R8(A), Ref16(HL)); 
            },
            0x8F => { // ADC A, A
                op::adc(self, mmu, R8(A), R8(A));
            },
            0x90 => { // SUB B
                op::sub(self, mmu, R8(B));
            },
            0x91 => { // SUB C
                op::sub(self, mmu, R8(C));
            },
            0x92 => { // SUB D
                op::sub(self, mmu, R8(D));
            },
            0x93 => { // SUB E
                op::sub(self, mmu, R8(E));
            },
            0x94 => { // SUB H
                op::sub(self, mmu, R8(H));
            },
            0x95 => { // SUB L
                op::sub(self, mmu, R8(L));
            },
            0x96 => { // SUB (HL)
                op::sub(self, mmu, Ref16(HL));
            },
            0x97 => { // SUB A
                op::sub(self, mmu, R8(A));
            },
            0x98 => { // SBC A, B
                op::sbc(self, mmu, R8(A), R8(B));
            },
            0x99 => { // SBC A, C
                op::sbc(self, mmu, R8(A), R8(C));
            },
            0x9A => { // SBC A, D
                op::sbc(self, mmu, R8(A), R8(D));
            },
            0x9B => { // SBC A, E
                op::sbc(self, mmu, R8(A), R8(E));
            },
            0x9C => { // SBC A, H
                op::sbc(self, mmu, R8(A), R8(H));
            },
            0x9D => { // SBC A, L
                op::sbc(self, mmu, R8(A), R8(L));
            },
            0x9E => { // SBC A, (HL)
                op::sbc(self, mmu, R8(A), Ref16(HL)); 
            },
            0x9F => { // SBC A, A
                op::sbc(self, mmu, R8(A), R8(A));
            },
            0xA0 => { // AND B
                op::and(self, mmu, R8(B));
            },
            0xA1 => { // AND C
                op::and(self, mmu, R8(C));
            },
            0xA2 => { // AND D
                op::and(self, mmu, R8(D));
            },
            0xA3 => { // AND E
                op::and(self, mmu, R8(E));
            },
            0xA4 => { // AND H
                op::and(self, mmu, R8(H));
            },
            0xA5 => { // AND L
                op::and(self, mmu, R8(L));
            },
            0xA6 => { // AND (HL)
               op::and(self, mmu, Ref16(HL)); 
            },
            0xA7 => { // AND A 
                op::and(self, mmu, R8(A));
            },
            0xA8 => { // XOR B
                op::xor(self, mmu, R8(B));
            },
            0xA9 => { // XOR C
                op::xor(self, mmu, R8(C));
            },
            0xAA => { // XOR D
                op::xor(self, mmu, R8(D));
            },
            0xAB => { // XOR E
                op::xor(self, mmu, R8(E));
            },
            0xAC => { // XOR H
                op::xor(self, mmu, R8(H));
            },
            0xAD => { // XOR L
                op::xor(self, mmu, R8(L));
            },
            0xAE => { // XOR (HL)
                op::xor(self, mmu, Ref16(HL));  
            },
            0xAF => { // XOR A
                op::xor(self, mmu, R8(A));
            },
            0xB0 => { // OR B
                op::or(self, mmu, R8(B));
            },
            0xB1 => { // OR C
                op::or(self, mmu, R8(C));
            },
            0xB2 => { // OR D
                op::or(self, mmu, R8(D));
            },
            0xB3 => { // OR E
                op::or(self, mmu, R8(E));
            },
            0xB4 => { // OR H
                op::or(self, mmu, R8(H));
            },
            0xB5 => { // OR L
                op::or(self, mmu, R8(L));
            },
            0xB6 => { // OR (HL)
                op::or(self, mmu, Ref16(HL));
            },
            0xB7 => { // OR A
                op::or(self, mmu, R8(A));
            },
            0xB8 => { // CP B
                op::cp(self, mmu, R8(B));
            },
            0xB9 => { // CP C
                op::cp(self, mmu, R8(C));
            },
            0xBA => { // CP D
                op::cp(self, mmu, R8(D));
            },
            0xBB => { // CP E
                op::cp(self, mmu, R8(E));
            },
            0xBC => { // CP H
                op::cp(self, mmu, R8(H));
            },
            0xBD => { // CP L
                op::cp(self, mmu, R8(L));
            },
            0xBE => { // CP (HL)
                op::cp(self, mmu, Ref16(HL)); 
            },
            0xBF => { // CP A
                op::cp(self, mmu, R8(A));
            },
            0xC0=> { // RET NZ
               op::jmp(self, mmu, RET_NZ); 

            },
            0xC1 => { // POP BC
                op::pop(self, mmu, R16(BC));
            },
            0xC2 => { // JP NZ, a16
                op::jmp(self, mmu, JP_NZ_A16);
            },
            0xC3 => { // JP a16
                op::jmp(self, mmu, JP_A16);
            },
            0xC4 => { // CALL NZ, a16
                op::jmp(self, mmu, CALL_NZ_A16);
            },
            0xC5 => { // PUSH BC
                op::push(self, mmu, R16(BC));
            },
            0xC6 => { //ADD A, d8
                op::add(self, mmu, R8(A), D8); 

            },
            0xC7 => { // RST 0
                op::rst(self, mmu, 0);
            },
            0xC8=> { // RET Z
                op::jmp(self, mmu, RET_Z);
            },
            0xC9 => { // RET
                op::jmp(self, mmu, RET);
            },
            0xCA => { // JP Z, a16
                op::jmp(self, mmu, JP_Z_A16);
            },
            0xCB => {
                unreachable!("0xCB should be managed with is_cb=true");
            },
            0xCC => { // CALL Z, a16
                op::jmp(self, mmu, CALL_Z_A16);
            },
            0xCD => { // CALL a16
                op::jmp(self, mmu, CALL_A16); 
            },
            0xCE => { // ADC A, d8
                op::adc(self, mmu, R8(A), D8);
            },
            0xCF => { // RST 1
                op::rst(self, mmu, 1);
            },
            0xD0 => { // RET NC
                op::jmp(self, mmu, RET_NC);
            },
            0xD1 => { // POP DE
                op::pop(self, mmu, R16(DE));
            },
            0xD2 => { // JP NC, a16
                op::jmp(self, mmu, JP_NC_A16); 
            },
            0xD4 => { // CALL NC, a16
                op::jmp(self, mmu, CALL_NC_A16); 
            },
            0xD5 => { // PUSH DE
                op::push(self, mmu, R16(DE));

            }
            0xD6 => { // SUB d8
               op::sub(self, mmu, D8); 
            },
            0xD7 => { // RST 2
                op::rst(self, mmu, 2);
            },
            0xD8 => { // RET C
                op::jmp(self, mmu, RET_C);
            },
            0xD9 => { // RETI
                op::jmp(self, mmu, RETI);
            },
            0xDA => { // JP C, a16
                op::jmp(self, mmu, JP_C_A16);
            },
            0xDC => { // CALL C, a16
                op::jmp(self, mmu, CALL_C_A16); 
            },
            0xDE => { // SBC a, d8
                op::sbc(self, mmu,R8(A), D8);                
            },
            0xDF => { // RST 3
                op::rst(self, mmu, 3);
            },
            0xE0 => { // LD (a8), A 
               op::ld(self, mmu, RefA8, R8(A)); 
            },
            0xE1 => { // POP HL
                op::pop(self, mmu, R16(HL));
            },
            0xE2 => { // LD (C), A
                op::ld(self, mmu, Ref8(C), R8(A));
            },
            0xE5 => { // PUSH HL
                op::push(self, mmu, R16(HL));
            },
            0xE6 => { // AND d8
               op::and(self, mmu, D8); 
            },
            0xE7 => { // RST 4
                op::rst(self, mmu, 4);
            },
            0xE8 => { // ADD SP, s8
                op::add(self, mmu, R16(SP), S8);           
            },
            0xE9 => { // JP HL
                op::jmp(self, mmu, JP_HL);
            },
            0xEA => { // LD (a16), A
                op::ld(self, mmu, RefA16, R8(A));
            },
            0xEE => { // XOR d8
                op::xor(self, mmu, D8);
            },
            0xEF => { // RST 5
                op::rst(self, mmu, 5);
            },
            0xF0 => { // LD A, (a8)
                op::ld(self, mmu, R8(A), RefA8);
            },
            0xF1 => { // POP AF
                op::pop(self, mmu, R16(AF));
            },
            0xF2 => { // LD A, (C)
                op::ld(self, mmu, R8(A), Ref8(C));
            },
            0xF3 => { // DI
                self.ime = false;
            },
            0xF5 => { // PUSH AF
                op::push(self, mmu, R16(AF));
            },
            0xF6 => { // OR d8
                op::or(self, mmu, D8); 
            },
            0xF7 => { // RST 6
                op::rst(self, mmu, 6);
            }, 
            0xF8 => { // LD HL, SP+s8
                op::ld(self, mmu, R16(HL), R16(SP_PLUS_S8));
            },
            0xF9 => { // LD SP, HL
                op::ld(self, mmu, R16(SP), R16(HL));
            }
            0xFA => { // LD A, (a16)
                op::ld(self, mmu, R8(A), RefA16);
            },
            0xFB => { // EI
                self.ei_pending = true;
            },
            0xFE => { // CP d8
                op::cp(self, mmu, D8); 
            },
            0xFF => { // RST 7
                op::rst(self, mmu, 7);
            },
            _ => {panic!("Unimplemented opcode 0x{:02X}", opcode)}
        }

        //self.show_registers();
        //if debug { println!("---------------------------"); }
        
    }

    fn execute_opcode_cb(&mut self, mmu: &mut MMU<'a>, opcode: u8) {
        match opcode {
            0x00 => { // RLC B 
                op::rlc(self, mmu, R8(B));
            },
            0x01 => { // RLC C
                op::rlc(self, mmu, R8(C));
            },
            0x02 => { // RLC D
                op::rlc(self, mmu, R8(D));
            },
            0x03 => { // RLC E
                op::rlc(self, mmu, R8(E));
            },
            0x04 => { // RLC H
                op::rlc(self, mmu, R8(H));
            },
            0x05 => { // RLC L
                op::rlc(self, mmu, R8(L));
            },
            0x06 => { // RLC (HL)
                op::rlc(self, mmu, Ref16(HL));
            },
            0x07 => { // RLC A
                op::rlc(self, mmu, R8(A));
            },
            0x08 => { // RRC B
                op::rrc(self, mmu, R8(B));
            },
            0x09 => { // RRC C
                op::rrc(self, mmu, R8(C));
            },
            0x0A => { // RRC D
                op::rrc(self, mmu, R8(D));
            },
            0x0B => { // RRC E
                op::rrc(self, mmu, R8(E));
            },
            0x0C => { // RRC H
                op::rrc(self, mmu, R8(H));
            },
            0x0D => { // RRC L
                op::rrc(self, mmu, R8(L));
            },
            0x0E => { // RRC (HL)
                op::rrc(self, mmu, Ref16(HL));
            },
            0x0F => { // RRC A
                op::rrc(self, mmu, R8(A));
            },
            0x10 => { // RL B
                op::rl(self, mmu, R8(B));
            },
            0x11 => { // RL C
                op::rl(self, mmu, R8(C));
            },
            0x12 => { // RL D
                op::rl(self, mmu, R8(D));
            },
            0x13 => { // RL E
                op::rl(self, mmu, R8(E));
            },
            0x14 => { // RL H
                op::rl(self, mmu, R8(H));
            },
            0x15 => { // RL L
                op::rl(self, mmu, R8(L));
            },
            0x16 => { // RL (HL)
                op::rl(self, mmu, Ref16(HL)); 
            },
            0x17 => { // RL A
                op::rl(self, mmu, R8(A));
            },
            0x18 => { // RR B 
                op::rr(self, mmu, R8(B));
            },
            0x19 => { // RR C
                op::rr(self, mmu, R8(C));
            },
            0x1A => { // RR D
                op::rr(self, mmu, R8(D));
            },
            0x1B => { // RR E
                op::rr(self, mmu, R8(E));
            },
            0x1C => { // RR H
                op::rr(self, mmu, R8(H));
            },
            0x1D => { // RR L
                op::rr(self, mmu, R8(L));
            },
            0x1E => { // RR (HL)
                op::rr(self, mmu, Ref16(HL));
            },
            0x1F => { // RR A
                op::rr(self, mmu, R8(A));
            },
            0x20 => { // SLA B 
                op::sla(self, mmu, R8(B));
            },
            0x21 => { // SLA C
                op::sla(self, mmu, R8(C));
            },
            0x22 => { // SLA D
                op::sla(self, mmu, R8(D));
            },
            0x23 => { // SLA E 
                op::sla(self, mmu, R8(E));
            },
            0x24 => { // SLA H
                op::sla(self, mmu, R8(H));
            },
            0x25 => { // SLA L 
                op::sla(self, mmu, R8(L));
            },
            0x26 => { // SLA (HL)
                op::sla(self, mmu, Ref16(HL));
            },
            0x27 => { // SLA A
                op::sla(self, mmu, R8(A));
            },
            0x28 => { // SRA B
                op::sra(self, mmu, R8(B));
            }, 
            0x29 => { // SRA C
                op::sra(self, mmu, R8(C));
            }, 
            0x2A => { // SRA D
                op::sra(self, mmu, R8(D));
            }, 
            0x2B => { // SRA E
                op::sra(self, mmu, R8(E));
            }, 
            0x2C => { // SRA H
                op::sra(self, mmu, R8(H));
            }, 
            0x2D => { // SRA L
                op::sra(self, mmu, R8(L));
            }, 
            0x2E => { // SRA (HL)
                op::sra(self, mmu, Ref16(HL));
            }, 
            0x2F => { // SRA A
                op::sra(self, mmu, R8(A));
            }, 
            0x30 => { // SWAP B
                op::swap(self, mmu, R8(B));
            },
            0x31 => { // SWAP C
                op::swap(self, mmu, R8(C));
            },
            0x32 => { // SWAP D
                op::swap(self, mmu, R8(D));
            },
            0x33 => { // SWAP E
                op::swap(self, mmu, R8(E));
            },
            0x34 => { // SWAP H
                op::swap(self, mmu, R8(H));
            },
            0x35 => { // SWAP L
                op::swap(self, mmu, R8(L));
            },
            0x36 => { // SWAP (HL)
                op::swap(self, mmu, Ref16(HL));
            },
            0x37 => { // SWAP A
                op::swap(self, mmu, R8(A));
            },
            0x38 => { // SRL B 
                op::srl(self, mmu, R8(B));
            },
            0x39 => { // SRL C
                op::srl(self, mmu, R8(C));
            },
            0x3A => { // SRL D
                op::srl(self, mmu, R8(D));
            },
            0x3B => { // SRL E
                op::srl(self, mmu, R8(E));
            },
            0x3C => { // SRL H
                op::srl(self, mmu, R8(H));
            },
            0x3D => { // SRL L
                op::srl(self, mmu, R8(L));
            },
            0x3E => { // SRL (HL)
                op::srl(self, mmu, Ref16(HL));
            },
            0x3F => { // SRL A
                op::srl(self, mmu, R8(A));
            },
            0x40 => { // Bit 0
                op::bit(self, mmu, 0, R8(B));
            },
            0x41 => { 
                op::bit(self, mmu, 0, R8(C));
            },
            0x42 => { 
                op::bit(self, mmu, 0, R8(D));
            },
            0x43 => { 
                op::bit(self, mmu, 0, R8(E));
            },
            0x44 => { 
                op::bit(self, mmu, 0, R8(H));
            },
            0x45 => { 
                op::bit(self, mmu, 0, R8(L));
            },
            0x46 => { 
                op::bit(self, mmu, 0, Ref16(HL));
            },
            0x47 => { 
                op::bit(self, mmu, 0, R8(A));
            },
            0x48 => { // Bit 1
                op::bit(self, mmu, 1, R8(B));
            },
            0x49 => { 
                op::bit(self, mmu, 1, R8(C));
            },
            0x4A => { 
                op::bit(self, mmu, 1, R8(D));
            },
            0x4B => { 
                op::bit(self, mmu, 1, R8(E));
            },
            0x4C => { 
                op::bit(self, mmu, 1, R8(H));
            },
            0x4D => { 
                op::bit(self, mmu, 1, R8(L));
            },
            0x4E => { 
                op::bit(self, mmu, 1, Ref16(HL));
            },
            0x4F => { 
                op::bit(self, mmu, 1, R8(A));
            },
            0x50 => { // Bit 2
                op::bit(self, mmu, 2, R8(B));
            },
            0x51 => { 
                op::bit(self, mmu, 2, R8(C));
            },
            0x52 => { 
                op::bit(self, mmu, 2, R8(D));
            },
            0x53 => { 
                op::bit(self, mmu, 2, R8(E));
            },
            0x54 => { 
                op::bit(self, mmu, 2, R8(H));
            },
            0x55 => { 
                op::bit(self, mmu, 2, R8(L));
            },
            0x56 => { 
                op::bit(self, mmu, 2, Ref16(HL));
            },
            0x57 => { 
                op::bit(self, mmu, 2, R8(A));
            },
            0x58 => { // Bit 3
                op::bit(self, mmu, 3, R8(B));
            },
            0x59 => { 
                op::bit(self, mmu, 3, R8(C));
            },
            0x5A => { 
                op::bit(self, mmu, 3, R8(D));
            },
            0x5B => { 
                op::bit(self, mmu, 3, R8(E));
            },
            0x5C => { 
                op::bit(self, mmu, 3, R8(H));
            },
            0x5D => { 
                op::bit(self, mmu, 3, R8(L));
            },
            0x5E => { 
                op::bit(self, mmu, 3, Ref16(HL));
            },
            0x5F => { 
                op::bit(self, mmu, 3, R8(A));
            },
            0x60 => { // Bit 4
                op::bit(self, mmu, 4, R8(B));
            },
            0x61 => { 
                op::bit(self, mmu, 4, R8(C));
            },
            0x62 => { 
                op::bit(self, mmu, 4, R8(D));
            },
            0x63 => { 
                op::bit(self, mmu, 4, R8(E));
            },
            0x64 => { 
                op::bit(self, mmu, 4, R8(H));
            },
            0x65 => { 
                op::bit(self, mmu, 4, R8(L));
            },
            0x66 => { 
                op::bit(self, mmu, 4, Ref16(HL));
            },
            0x67 => { 
                op::bit(self, mmu, 4, R8(A));
            },
            0x68 => { // Bit 5
               op::bit(self, mmu, 5, R8(B)); 
            },
            0x69 => { 
               op::bit(self, mmu, 5, R8(C)); 
            },
            0x6A => { 
               op::bit(self, mmu, 5, R8(D)); 
            },
            0x6B => { 
               op::bit(self, mmu, 5, R8(E)); 
            },
            0x6C => { 
               op::bit(self, mmu, 5, R8(H)); 
            },
            0x6D => { 
               op::bit(self, mmu, 5, R8(L)); 
            },
            0x6E => { 
               op::bit(self, mmu, 5, Ref16(HL)); 
            },
            0x6F => { 
               op::bit(self, mmu, 5, R8(A)); 
            },
             0x70 => { // Bit 6
                
                op::bit(self, mmu, 6, R8(B));
            },
            0x71 => { 
                
                op::bit(self, mmu, 6, R8(C));
            },
            0x72 => { 
                
                op::bit(self, mmu, 6, R8(D));
            },
            0x73 => { 
                
                op::bit(self, mmu, 6, R8(E));
            },
            0x74 => { 
                
                op::bit(self, mmu, 6, R8(H));
            },
            0x75 => { 
                
                op::bit(self, mmu, 6, R8(L));
            },
            0x76 => { 
                
                op::bit(self, mmu, 6, Ref16(HL));
            },
            0x77 => { 
                
                op::bit(self, mmu, 6, R8(A));
            },
            0x78 => { // Bit 7
                op::bit(self, mmu, 7, R8(B));
            },
            0x79 => { 
                op::bit(self, mmu, 7, R8(C));
            },
            0x7A => { 
                op::bit(self, mmu, 7, R8(D));
            },
            0x7B => { 
                op::bit(self, mmu, 7, R8(E));
            },
            0x7C => { 
                op::bit(self, mmu, 7, R8(H));
            },
            0x7D => { 
                op::bit(self, mmu, 7, R8(L));
            },
            0x7E => { 
                op::bit(self, mmu, 7, Ref16(HL));
            },
            0x7F => { 
                op::bit(self, mmu, 7, R8(A));
            },
            0x80 => { // RES 0
                op::res(self, mmu, 0, R8(B));
            },
            0x81 => { 
               op::res(self, mmu, 0, R8(C)); 
            },
            0x82 => { 
               op::res(self, mmu, 0, R8(D)); 
            },
            0x83 => { 
               op::res(self, mmu, 0, R8(E)); 
            },
            0x84 => { 
               op::res(self, mmu, 0, R8(H)); 
            },
            0x85 => { 
               op::res(self, mmu, 0, R8(L)); 
            },
            0x86 => { 
                op::res(self, mmu, 0, Ref16(HL));
            },
            0x87 => { 
               op::res(self, mmu, 0, R8(A)); 
            },
            0x88 => { // RES 1
               op::res(self, mmu, 1, R8(B)); 
            },
            0x89 => { 
               op::res(self, mmu, 1, R8(C)); 
            },
            0x8A => { 
               op::res(self, mmu, 1, R8(D)); 
            },
            0x8B => { 
               op::res(self, mmu, 1, R8(E)); 
            },
            0x8C => { 
               op::res(self, mmu, 1, R8(H)); 
            },
            0x8D => { 
               op::res(self, mmu, 1, R8(L)); 
            },
            0x8E => { 
               op::res(self, mmu, 1, Ref16(HL)); 
            },
            0x8F => { 
               op::res(self, mmu, 1, R8(A)); 
            },
            0x90 => { // RES 2
               op::res(self, mmu, 2, R8(B));
            },
            0x91 => { 
               op::res(self, mmu, 2, R8(C));
            },
            0x92 => { 
               op::res(self, mmu, 2, R8(D));
            },
            0x93 => { 
               op::res(self, mmu, 2, R8(E));
            },
            0x94 => { 
               op::res(self, mmu, 2, R8(H));
            },
            0x95 => { 
               op::res(self, mmu, 2, R8(L));
            },
            0x96 => { 
               op::res(self, mmu, 2, Ref16(HL));
            },
            0x97 => { 
               op::res(self, mmu, 2, R8(A));
            },
            0x98 => { // RES 3
               op::res(self, mmu, 3, R8(B)); 
            },
            0x99 => { 
               op::res(self, mmu, 3, R8(C)); 
            },
            0x9A => { 
               op::res(self, mmu, 3, R8(D)); 
            },
            0x9B => { 
               op::res(self, mmu, 3, R8(E)); 
            },
            0x9C => { 
               op::res(self, mmu, 3, R8(H)); 
            },
            0x9D => { 
               op::res(self, mmu, 3, R8(L)); 
            },
            0x9E => { 
               op::res(self, mmu, 3, Ref16(HL)); 
            },
            0x9F => { 
               op::res(self, mmu, 3, R8(A)); 
            },
            0xA0 => { // RES 4
               op::res(self, mmu, 4, R8(B)); 
            },
            0xA1 => { 
               op::res(self, mmu, 4, R8(C)); 
            },
            0xA2 => { 
               op::res(self, mmu, 4, R8(D)); 
            },
            0xA3 => { 
               op::res(self, mmu, 4, R8(E)); 
            },
            0xA4 => { 
               op::res(self, mmu, 4, R8(H)); 
            },
            0xA5 => { 
               op::res(self, mmu, 4, R8(L)); 
            },
            0xA6 => { 
               op::res(self, mmu, 4, Ref16(HL)); 
            },
            0xA7 => { 
               op::res(self, mmu, 4, R8(A)); 
            },
            0xA8 => { // RES 5
               op::res(self, mmu, 5, R8(B));
            },
            0xA9 => { 
               op::res(self, mmu, 5, R8(C));
            },
            0xAA => { 
               op::res(self, mmu, 5, R8(D));
            },
            0xAB => { 
               op::res(self, mmu, 5, R8(E));
            },
            0xAC => { 
               op::res(self, mmu, 5, R8(H));
            },
            0xAD => { 
               op::res(self, mmu, 5, R8(L));
            },
            0xAE => { 
               op::res(self, mmu, 5, Ref16(HL));
            },
            0xAF => { 
               op::res(self, mmu, 5, R8(A));
            },
            0xB0 => { // RES 6
               op::res(self, mmu, 6, R8(B)); 
            },
            0xB1 => { 
               op::res(self, mmu, 6, R8(C)); 
            },
            0xB2 => { 
               op::res(self, mmu, 6, R8(D)); 
            },
            0xB3 => { 
               op::res(self, mmu, 6, R8(E)); 
            },
            0xB4 => { 
               op::res(self, mmu, 6, R8(H)); 
            },
            0xB5 => { 
               op::res(self, mmu, 6, R8(L)); 
            },
            0xB6 => { 
               op::res(self, mmu, 6, Ref16(HL)); 
            },
            0xB7 => { 
               op::res(self, mmu, 6, R8(A)); 
            },
            0xB8 => { // RES 7
               op::res(self, mmu, 7, R8(B)); 
            },
            0xB9 => { 
               op::res(self, mmu, 7, R8(C)); 
            },
            0xBA => { 
               op::res(self, mmu, 7, R8(D)); 
            },
            0xBB => { 
               op::res(self, mmu, 7, R8(E)); 
            },
            0xBC => { 
               op::res(self, mmu, 7, R8(H)); 
            },
            0xBD => { 
               op::res(self, mmu, 7, R8(L)); 
            },
            0xBE => { 
               op::res(self, mmu, 7, Ref16(HL)); 
            },
            0xBF => { 
               op::res(self, mmu, 7, R8(A)); 
            },
            0xC0 => { // SET 0
                op::set(self, mmu, 0, R8(B));
            },
            0xC1 => { 
               op::set(self, mmu, 0, R8(C)); 
            },
            0xC2 => { 
               op::set(self, mmu, 0, R8(D)); 
            },
            0xC3 => { 
               op::set(self, mmu, 0, R8(E)); 
            },
            0xC4 => { 
               op::set(self, mmu, 0, R8(H)); 
            },
            0xC5 => { 
               op::set(self, mmu, 0, R8(L)); 
            },
            0xC6 => { 
                op::set(self, mmu, 0, Ref16(HL));
            },
            0xC7 => { 
               op::set(self, mmu, 0, R8(A)); 
            },
            0xC8 => { // SET 1
                op::set(self, mmu, 1, R8(B)); 
            },
            0xC9 => { 
                op::set(self, mmu, 1, R8(C)); 
            },
            0xCA => { 
                op::set(self, mmu, 1, R8(D)); 
            },
            0xCB => { 
                op::set(self, mmu, 1, R8(E)); 
            },
            0xCC => { 
                op::set(self, mmu, 1, R8(H)); 
            },
            0xCD => { 
                op::set(self, mmu, 1, R8(L)); 
            },
            0xCE => { 
                op::set(self, mmu, 1, Ref16(HL));
            },
            0xCF => { 
                op::set(self, mmu, 1, R8(A)); 
            },
            0xD0 => { // SET 2
                op::set(self, mmu, 2, R8(B));
            },
            0xD1 => { 
                op::set(self, mmu, 2, R8(C));
            },
            0xD2 => { 
                op::set(self, mmu, 2, R8(D));
            },
            0xD3 => { 
                op::set(self, mmu, 2, R8(E));
            },
            0xD4 => { 
                op::set(self, mmu, 2, R8(H));
            },
            0xD5 => { 
                op::set(self, mmu, 2, R8(L));
            },
            0xD6 => { 
                op::set(self, mmu, 2, Ref16(HL));
            },
            0xD7 => { 
                op::set(self, mmu, 2, R8(A));
            },
            0xD8 => { // SET 3
                op::set(self, mmu, 3, R8(B)); 
            },
            0xD9 => { 
                op::set(self, mmu, 3, R8(C)); 
            },
            0xDA => { 
                op::set(self, mmu, 3, R8(D)); 
            },
            0xDB => { 
                op::set(self, mmu, 3, R8(E)); 
            },
            0xDC => { 
                op::set(self, mmu, 3, R8(H)); 
            },
            0xDD => { 
                op::set(self, mmu, 3, R8(L)); 
            },
            0xDE => { 
                op::set(self, mmu, 3, Ref16(HL)); 
            },
            0xDF => { 
                op::set(self, mmu, 3, R8(A)); 
            },
            0xE0 => { // SET 4
                op::set(self, mmu, 4, R8(B));
            },
            0xE1 => { 
                op::set(self, mmu, 4, R8(C));
            },
            0xE2 => { 
                op::set(self, mmu, 4, R8(D));
            },
            0xE3 => { 
                op::set(self, mmu, 4, R8(E));
            },
            0xE4 => { 
                op::set(self, mmu, 4, R8(H));
            },
            0xE5 => { 
                op::set(self, mmu, 4, R8(L));
            },
            0xE6 => { 
                op::set(self, mmu, 4, Ref16(HL)); 
            },
            0xE7 => { 
                op::set(self, mmu, 4, R8(A));
            },
            0xE8 => { // SET 5
                op::set(self, mmu, 5, R8(B));
            },
            0xE9 => { 
                op::set(self, mmu, 5, R8(C));
            },
            0xEA => { 
                op::set(self, mmu, 5, R8(D));
            },
            0xEB => { 
                op::set(self, mmu, 5, R8(E));
            },
            0xEC => { 
                op::set(self, mmu, 5, R8(H));
            },
            0xED => { 
                op::set(self, mmu, 5, R8(L));
            },
            0xEE => { 
                op::set(self, mmu, 5, Ref16(HL)); 
            },
            0xEF => { 
                op::set(self, mmu, 5, R8(A));
            },
            0xF0 => { // SET 6
                op::set(self, mmu, 6, R8(B)); 
            },
            0xF1 => { 
                op::set(self, mmu, 6, R8(C)); 
            },
            0xF2 => { 
                op::set(self, mmu, 6, R8(D)); 
            },
            0xF3 => { 
                op::set(self, mmu, 6, R8(E)); 
            },
            0xF4 => { 
                op::set(self, mmu, 6, R8(H)); 
            },
            0xF5 => { 
                op::set(self, mmu, 6, R8(L)); 
            },
            0xF6 => { 
                op::set(self, mmu, 6, Ref16(HL)); 
            },
            0xF7 => { 
                op::set(self, mmu, 6, R8(A)); 
            },
            0xF8 => { // SET 7
                op::set(self, mmu, 7, R8(B)); 
            },
            0xF9 => { 
                op::set(self, mmu, 7, R8(C)); 
            },
            0xFA => { 
                op::set(self, mmu, 7, R8(D)); 
            },
            0xFB => { 
                op::set(self, mmu, 7, R8(E)); 
            },
            0xFC => { 
                op::set(self, mmu, 7, R8(H)); 
            },
            0xFD => { 
                op::set(self, mmu, 7, R8(L)); 
            },
            0xFE => { 
                op::set(self, mmu, 7, Ref16(HL)); 
            },
            0xFF => { 
                op::set(self, mmu, 7, R8(A)); 
            },
           //_ => {panic!("Unimplemented opcode_cb 0x{:02X}", opcode);} 
            
        }

    }

}
