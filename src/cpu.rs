use crate::instructions::Instruction;
use crate::memory::MMU;
use crate::rom::ROM;
use crate::instructions::OPCODES;
use crate::instructions::OPCODES_CB;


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

#[derive(Copy, Clone, Debug)]
enum Reg8 {A, B, C, D, E, H, L }
#[derive(Copy, Clone, Debug)]
enum Reg16 { AF, BC, DE, HL, SP, SP_PLUS_S8, HL_ADD, HL_SUB}
#[derive(Copy, Clone, Debug)]
enum Operand {
    R8(Reg8),
    R16(Reg16),
    D8, D16, 
    AddrHL, AddrHL_INC, AddrHL_DEC,
    RefA8, // LD (a8) // Direct valye
    RefA16, // LD (d16) // Direct value
    Ref8(Reg8),
    Ref16(Reg16), 
}
use Reg8::*;
use Reg16::*;
use Operand::*;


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

    fn get_flag_h(&self) -> bool {
        (self.af & 0b0010_0000) != 0
    }
    fn get_flag_n(&self) -> bool {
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

    pub fn serve_interrupts_if_any(&mut self, mmu: &mut MMU<'a>) {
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
            }
        }
    }

    pub fn step(&mut self, mmu: &mut MMU<'a>, debug: bool) -> u16 {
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
                self.serve_interrupts_if_any(mmu);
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
        if(debug) {

            self.show_registers(mmu);
        }
        let pc_before_fetch = self.pc; // fetch_advances pc, so maintain current here
        let opcode = self.fetch_byte(mmu);

        // Handle operation
        let mut cycles = 0; 
        if opcode != 0xCB {
            if debug {
                println!("OPCODE: PC={:04X}, opcode={:04X}", pc_before_fetch, opcode);
            }
            cycles = self.handle_opcode(mmu, opcode, false, debug);
        } else {
            if debug {
                println!("OPCODE_CB PC={:04X}, opcode={:04X}", pc_before_fetch, opcode);
            }
            cycles = self.handle_opcode(mmu, opcode, true, debug);

        }
        self.update_timer(mmu, cycles as i16);

        self.serve_interrupts_if_any(mmu);
        

        if debug {
            println!("Step!");
        }
        
        cycles
        
    }

    pub fn handle_opcode(&mut self, mmu: &mut MMU<'a>, opcode: u8, is_cb: bool, debug: bool) -> u16 { // Returns cycles
        
        let table = if is_cb {&OPCODES_CB} else {&OPCODES};
        let instr = &table[opcode as usize];

        if instr.name == "UNDEFINED" && !is_cb{
            self.show_registers(mmu);
            println!("PC: 0x{:04X} ", self.pc-1);
            println!("[!] Unimplemented opcode 0x{:02X}", opcode);
            while(true) {}
        }
        if debug {
            println!(
            "Executing {} (0x{:02X}) | bytes={} | cycles={}",
            instr.name, opcode, instr.bytes, instr.cycles
            );
        }

        
        self.execute_opcode(mmu, opcode);
            
        return instr.cycles

        
        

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

    fn push_word_stack(&mut self, mmu:&mut MMU<'a>, value: u16) {
        self.sp = self.sp.wrapping_sub(1);
        self.set_addr(mmu, self.sp, (value >> 8) as u8);
        self.sp = self.sp.wrapping_sub(1);
        self.set_addr(mmu, self.sp, (value & 0xFF) as u8);
    }

    fn pop_word_stack(&mut self, mmu:&mut MMU<'a>) -> u16 {
        let lo = self.get_addr(mmu, self.sp) as u16;
        self.sp = self.sp.wrapping_add(1);
        let hi = self.get_addr(mmu, self.sp) as u16;
        self.sp = self.sp.wrapping_add(1);
        (hi << 8) | lo
    }

    fn push_byte_stack(&mut self, mmu:&mut MMU<'a>, value: u8) {
        self.sp = self.sp.wrapping_sub(1);
        self.set_addr(mmu, self.sp, value as u8);
    }

    fn pop_byte_stack(&mut self, mmu:&mut MMU<'a>) -> u8 {
        let value = self.get_addr(mmu, self.sp);
        self.sp = self.sp.wrapping_add(1);
        value
    }

    fn set_r8(&mut self, r: Reg8, value: u8) {
       match r { 
           A => self.set_a(value),
           B => self.set_b(value), 
           C => self.set_c(value), 
           D => self.set_d(value), 
           E => self.set_e(value), 
           H => self.set_h(value), 
           L => self.set_l(value),  
           _=> { panic!("get_r18 failed for {:?}", r); }
       } 
    }   
    
    fn set_r16(&mut self, r: Reg16, value: u16) {
       match r {
           AF => self.af = value,
           BC => self.bc = value,
           DE => self.de = value,
           HL => self.hl = value,
           SP => self.sp = value,
           _=> { panic!("set_r16 failed for {:?} <- {:?}", r, value); }
       }
    } 

    fn get_r8(&mut self, r: Reg8) -> u8 {
       match r { 
           A => self.get_a(),
           B => self.get_b(), 
           C => self.get_c(), 
           D => self.get_d(), 
           E => self.get_e(), 
           H => self.get_h(), 
           L => self.get_l(),  
           _=> { panic!("get_r18 failed for {:?}", r); }
       } 
    }


     fn get_r16(&mut self, r: Reg16) -> u16 {
       match r {
           AF => self.af,
           BC => self.bc,
           DE => self.de,
           HL => self.hl,
           SP => self.sp,
           _=> { panic!("get_r16 failed for {:?}", r); }
       } 
    }



    fn nop(&mut self) {}

    fn ld(&mut self, mmu: &mut MMU<'a>, dst: Operand, src: Operand) {
        match(dst, src) {
            (R8(r), D8) => {
                let v = self.fetch_byte(mmu);
                self.set_r8(r, v);
            },
            (R8(r_dst), R8(r_src)) => {
                let value = self.get_r8(r_src);
                self.set_r8(r_dst, value);
            },
            (R8(r8), Ref16(r16_addr)) => {
                let r16_value = self.get_r16(r16_addr);
                let v = self.get_addr(mmu, r16_value);
                self.set_r8(r8, v);
            },
            (Ref8(r1), R8(r2)) => {
                let r_dst = self.get_r8(r1);
                let r_src = self.get_r8(r2);
                let addr = 0xFF00 + r_dst as u16;
                self.set_addr(mmu, addr, r_src);
            },
            (R8(r1), Ref8(r2)) => {
                let r_src = self.get_r8(r2);
                let addr = 0xFF00 + r_src as u16;
                let value = self.get_addr(mmu, addr);
                self.set_r8(r1, value);
            },
            (RefA8, R8(r)) => {
                let addr_lo = self.fetch_byte(mmu);
                let addr: u16 = 0xff00 + (addr_lo as u16);
                let reg = self.get_r8(r);
                self.set_addr(mmu, addr, reg);
                
            },
            (R8(r), RefA8) => {
                let addr_lo = self.fetch_byte(mmu);
                let addr: u16 = 0xff00 + (addr_lo as u16);
                let value = self.get_addr(mmu, addr);
                self.set_r8(r, value);
            },
            (R16(r), D16 )  => {
                let v = self.fetch_word(mmu);
                self.set_r16(r, v);
            },
            (R16(r), R16(l)) => { // LD SP, HL | LD HL, SP+8
                if matches!(r, HL) && matches!(l, SP_PLUS_S8){
                    let sp = self.sp;
                    let offset = self.fetch_byte(mmu) as i8;
                    let result = sp.wrapping_add_signed(offset as i16);

                    self.set_r16(r, result); 

                    // Flags: Flags: 0 0 16-bit 16-bit
                    self.set_flag_z(false);
                    self.set_flag_n(false);

                    self.set_flag_h( ((sp & 0x0F) + ((offset as u16) & 0x0F)) > 0x0F );
                    self.set_flag_c( ((sp & 0xFF) + ((offset as u16) & 0xFF)) > 0xFF );

                } else {
                    let value = self.get_r16(l);
                    self.set_r16(r, value); 

                }
                            },
            (RefA16, R8(r)) => {
                let addr = self.fetch_word(mmu);
                let reg = self.get_r8(r);
                self.set_addr(mmu, addr, reg);
            },
            (R8(r), RefA16) => {
               let addr = self.fetch_word(mmu);
               let value = self.get_addr(mmu, addr);
               self.set_r8(r, value);
            },
            (RefA16, R16(r)) => {
                let addr = self.fetch_word(mmu);

                let reg = self.get_r16(r);
                let lo_sp: u8 = (reg & 0xFF) as u8;
                let hi_sp: u8 = ((reg >>8) & 0xFF) as u8;

                self.set_addr(mmu, addr, lo_sp);
                self.set_addr(mmu, addr+1, hi_sp);

            },
             (Ref16(r16), R8(r8)) => {
                let value = self.get_r8(r8);
                let addr = self.get_r16(r16);
                self.set_addr(mmu, addr, value);
            },
            (AddrHL, D8) => {
                let value = self.fetch_byte(mmu);
                let addr = self.hl;
                self.set_addr(mmu, addr, value);
            },
            (R8(r8), AddrHL_INC,) => {
                let addr = self.hl;
                let addr_val = self.get_addr(mmu, addr);
                self.set_r8(r8, addr_val);
                self.hl = self.hl.wrapping_add(1);
            },
            (R8(r8), AddrHL_DEC,) => {
                let addr = self.hl;
                let addr_val = self.get_addr(mmu, addr);
                self.set_r8(r8, addr_val);         
                self.hl = self.hl.wrapping_sub(1);
            },
            (AddrHL_INC, R8(r8)) => {
                let value = self.get_r8(r8);
                let addr = self.hl;
                self.set_addr(mmu, addr, value);
                self.hl = self.hl.wrapping_add(1);
            },
            (AddrHL_DEC, R8(r8)) => {
                let value = self.get_r8(r8);
                let addr = self.hl;
                self.set_addr(mmu, addr, value);
                self.hl = self.hl.wrapping_sub(1);
            },
            
            _=> panic!("Unimplemented LD case {:?} <- {:?}", dst, src)
        }
    }
    
    fn execute_opcode(&mut self, mmu:&mut MMU<'a>, opcode: u8) {
        match opcode {
            0x00 => { self.nop() }, // NOP
            0x01 => { // LD BC, d16
                self.ld(mmu, R16(BC), D16);
            },
            0x02 => {// LD (BC), A
                self.ld(mmu, Ref16(BC), R8(A));

            }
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
                self.ld(mmu,R8(B), D8);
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
                self.ld(mmu, RefA16, R16(SP));
            },
            0x09 => { // ADD HL, BC
                let hl = self.hl;
                let bc = self.bc;
                let result= self.hl.wrapping_add(bc);
                
                //Flags: - 0 16-bit 16-bit
                self.set_flag_n(false);
                self.set_flag_h( ((hl & 0x0FFF) + (bc & 0x0FFF)) > 0x0FFF);
                self.set_flag_c( (hl as u32) + (bc as u32) > 0xFFFF);
                
                self.hl = result;                
            },
            0x0A => { // LD A, (BC)
                self.ld(mmu, R8(A), Ref16(BC));
            },
            0x0B => { //DEC BC
                self.bc = self.bc.wrapping_sub(1);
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
                self.ld(mmu, R8(C), D8);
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
                // Takes 2 bytes: read one more byte 
                self.fetch_byte(mmu); // Just consume it
                self.stopped = false; // TODO: Activate stop, cpu.request_reset()

            }
            0x11 => { //LD DE,d16
                self.ld(mmu, R16(DE), D16);
            }, 
            0x12 => { // LD (DE), A
                self.ld(mmu, Ref16(DE), R8(A));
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
                self.ld(mmu,R8(D), D8);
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
                // Jump relative signed 8bits
                let offset: i8 = self.fetch_byte(mmu) as i8;
                // u16 to avoid overflow
                //self.pc = self.pc.wrapping_add(offset as i16 as u16);
                self.pc = self.pc.wrapping_add_signed(offset as i16);

            },
            0x19 => { // ADD HL, DE
                let hl = self.hl;
                let de = self.de;
                let result= self.hl.wrapping_add(de);
                
                //Flags: - 0 16-bit 16-bit
                self.set_flag_n(false);
                self.set_flag_h( ((hl & 0x0FFF) + (de & 0x0FFF)) > 0x0FFF);
                self.set_flag_c( (hl as u32) + (de as u32) > 0xFFFF);
                
                self.hl = result;                
            },
            0x1A => { // LD A, (DE)
                self.ld(mmu, R8(A), Ref16(DE));
            },
            0x1B => { //DEC DE
                self.de = self.de.wrapping_sub(1);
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
            0x1D => { // DEC E
               //              Z N H     C
                // Doing flags Z 1 8-bit -
                let old = self.get_e();
                let new_val = old.wrapping_sub(1);
                self.set_e(new_val);
                self.set_flag_z(new_val == 0);
                self.set_flag_n(true);
                self.set_flag_h((old & 0x0F) == 0x00);  // Was zero before substract? then is half carry

            },
            0x1E => { // LD E, d8
                self.ld(mmu, R8(E), D8);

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
                let val:i8 = self.fetch_byte(mmu) as i8;
                if !self.get_flag_z() {
                    // Use i16 to avoid overflow in sum
                    self.pc = ((self.pc as i16) + (val as i16)) as u16;
                } else {
                    //self.update_timer(mmu, -1);
                }
            },
            0x21 => {   //LD HL, d16
                self.ld(mmu, R16(HL), D16);

            },
            0x22 => { //LD (HL+), A
                self.ld(mmu, AddrHL_INC, R8(A));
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
                self.ld(mmu,R8(H), D8);
            },
            0x27 => { // DAA
                let mut a = self.get_a();
                let mut adjust: u8 = 0;
                let mut new_carry = false;

                let n = self.get_flag_n();
                let h = self.get_flag_h();
                let c = self.get_flag_c();

                if !n {
                    if h || ((a & 0x0F) > 0x09) {
                        adjust |= 0x06;
                    }
                    if c || (a > 0x99) {
                        adjust |= 0x60;
                        new_carry = true;
                    }
                    a = a.wrapping_add(adjust);
                } else {
                    if h {
                        adjust |= 0x06;
                    }
                    if c {
                        adjust |= 0x60;
                    }
                    a = a.wrapping_sub(adjust);
                }

                self.set_a(a);
                self.set_flag_z(a == 0);
                self.set_flag_h(false);
                self.set_flag_c(new_carry || c);
            },
            0x28 => { // JR Z, s8
                let offset: i8 = self.fetch_byte(mmu) as i8;
                if self.get_flag_z() == true {
                    self.pc = self.pc.wrapping_add_signed(offset as i16);
                } else {
                    //self.update_timer(mmu, -1);
                }
            },
            0x29 => { // ADD HL, HL
                let hl = self.hl;
                let result= self.hl.wrapping_add(hl);
                
                //Flags: - 0 16-bit 16-bit
                self.set_flag_n(false);
                self.set_flag_h( ((hl & 0x0FFF) + (hl & 0x0FFF)) > 0x0FFF);
                self.set_flag_c( (hl as u32) + (hl as u32) > 0xFFFF);
                
                self.hl = result;                
            },
            0x2A => { // LD A, (HL+)
                self.ld(mmu, R8(A), AddrHL_INC);
            },
            0x2B => { //DEC HL
                self.hl = self.hl.wrapping_sub(1);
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
            0x2D => { // DEC L
               //              Z N H     C
                // Doing flags Z 1 8-bit -
                let old = self.get_l();
                let new_val = old.wrapping_sub(1);
                self.set_l(new_val);
                self.set_flag_z(new_val == 0);
                self.set_flag_n(true);
                self.set_flag_h((old & 0x0F) == 0x00);  // Was zero before substract? then is half carry

            },
            0x2E => { // LD L, d8
                self.ld(mmu, R8(L), D8);
            },
            0x2F => { // CPL
                // Flags: - 1 1 -
                let value =  !self.get_a();
                self.set_a(value);
                self.set_flag_n(true);
                self.set_flag_h(true);
            },
            0x30 => { // JR NC, s8
                let offset: i8 = self.fetch_byte(mmu) as i8;
                if self.get_flag_c() == false {
                    self.pc = self.pc.wrapping_add_signed(offset as i16);
                } else {
                    //self.update_timer(mmu, -1);
                }
            }
            0x31 => { // LD SP, d16
                self.ld(mmu, R16(SP), D16);

            },
            0x32 => { //LD (HL-), A
                self.ld(mmu, AddrHL_DEC, R8(A));

            },
            0x33 => { //INC SP
                self.sp = self.sp.wrapping_add(1);
            },
            0x34 => { //INC (HL)
                //             Z N H     C
                // Doing flags Z 0 8-bit -
                let old: u8 = self.get_addr(mmu, self.hl);
                let new_val = old.wrapping_add(1);
                self.set_addr(mmu, self.hl, new_val);
                self.set_flag_z(new_val == 0);
                self.set_flag_n(false);
                self.set_flag_h((old & 0x0F) + 1 > 0x0F); 
            },
            0x35 => { // DEC (HL)
                //Flags: Z 1 8-bit -
                let old: u8 = self.get_addr(mmu, self.hl);
                let new_val = old.wrapping_sub(1);
                self.set_addr(mmu, self.hl, new_val);
                self.set_flag_z(new_val == 0);
                self.set_flag_n(true);
                self.set_flag_h((old & 0x0F) == 0x0);
            },
            0x36 => { // LD (HL), d8
                self.ld(mmu, AddrHL, D8);
            },
            0x37 => { // SCF
                //Flags: - 0 0 1
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(true);

            },
            0x38 => { // JR C, s8
                let offset: i8 = self.fetch_byte(mmu) as i8;
                if self.get_flag_c() == true {
                    self.pc = self.pc.wrapping_add_signed(offset as i16);
                } else {
                    //self.update_timer(mmu, -1);
                }

            },
            0x39 => { // ADD HL, SP
                let hl = self.hl;
                let sp: u16 = self.sp;
                let result= self.hl.wrapping_add(sp);
                
                //Flags: - 0 16-bit 16-bit
                self.set_flag_n(false);
                self.set_flag_h( ((hl & 0x0FFF) + (sp & 0x0FFF)) > 0x0FFF);
                self.set_flag_c( (hl as u32) + (sp as u32) > 0xFFFF);
                
                self.hl = result;                
            },
            0x3A => {// LD A, (HL-)
                self.ld(mmu, R8(A), AddrHL_DEC);
            },
            0x3B => { //DEC SP
                self.sp = self.sp.wrapping_sub(1);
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
            0x3D => { // DEC A
               //              Z N H     C
                // Doing flags Z 1 8-bit -
                let old = self.get_a();
                let new_val = old.wrapping_sub(1);
                self.set_a(new_val);
                self.set_flag_z(new_val == 0);
                self.set_flag_n(true);
                self.set_flag_h((old & 0x0F) == 0x00);  // Was zero before substract? then is half carry

            },
            0x3E => { // LD a, d8
                self.ld(mmu, R8(A), D8);
            },
            0x3F => { // CCF
                //Flags: - 0 0 !CY
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(!self.get_flag_c());

            },
            0x40 => { // LD B, B
                self.ld(mmu, R8(B), R8(B));
            },
            0x41 => { // LD B, C
                self.ld(mmu, R8(B), R8(C));
            },
            0x42 => { // LD B, D
                self.ld(mmu, R8(B), R8(D));
            },
            0x43 => { // LD B, E
                self.ld(mmu, R8(B), R8(E));
            },
            0x44 => { // LD B, H
                self.ld(mmu, R8(B), R8(H));
            },
            0x45 => { // LD B, L
                self.ld(mmu, R8(B), R8(L));
            },
            0x46 => { // LD B, (HL)
                self.ld(mmu, R8(B), Ref16(HL));
            },
            0x47 => { // LD B, A
                self.ld(mmu, R8(B), R8(A));
            },
            0x48 => { // LD C, B
                self.ld(mmu, R8(C), R8(B));
            },
            0x49 => { // LD C, C
                self.ld(mmu, R8(C), R8(C));
            },
            0x4A => { // LD C, D
                self.ld(mmu, R8(C), R8(D));
            },
            0x4B => { // LD C, E
                self.ld(mmu, R8(C), R8(E));
            },
            0x4C => { // LD C, H
                self.ld(mmu, R8(C), R8(H));
            },
            0x4D => { // LD C, L
                self.ld(mmu, R8(C), R8(L));
            },
            0x4E => { // LD C, (HL)
                self.ld(mmu, R8(C), Ref16(HL));
            },
            0x4F => { // LD C, A
                self.ld(mmu, R8(C), R8(A));
            },
            0x50 => { // LD D, B
                self.ld(mmu, R8(D), R8(B));
            },
            0x51 => { // LD D, C
                self.ld(mmu, R8(D), R8(C));
            },
            0x52 => { // LD D, D
                self.ld(mmu, R8(D), R8(D));
            },
            0x53 => { // LD D, E
                self.ld(mmu, R8(D), R8(E));
            },
            0x54 => { // LD D, H
                self.ld(mmu, R8(D), R8(H));
            },
            0x55 => { // LD D, L
                self.ld(mmu, R8(D), R8(L));
            },
            0x56 => { // LD D, (HL)
                self.ld(mmu, R8(D), Ref16(HL));
            },
            0x57 => { // LD D, A
                self.ld(mmu, R8(D), R8(A));
            },
            0x58 => { // LD E, B
                self.ld(mmu, R8(E), R8(B));
            },
            0x59 => { // LD E, C
                self.ld(mmu, R8(E), R8(C));
            },
            0x5A => { // LD E, D
                self.ld(mmu, R8(E), R8(D));
            },
            0x5B => { // LD E, E
                self.ld(mmu, R8(E), R8(E));
            },
            0x5C => { // LD E, H
                self.ld(mmu, R8(E), R8(H));
            },
            0x5D => { // LD E, L
                self.ld(mmu, R8(E), R8(L));
            },
            0x5E => { // LD E, (HL)
                self.ld(mmu, R8(E), Ref16(HL));
            },
            0x5F => { // LD E, A
                self.ld(mmu, R8(E), R8(A));
            },
            0x60 => { // LD H, B
                self.ld(mmu, R8(H), R8(B));
            },
            0x61 => { // LD H, C
                self.ld(mmu, R8(H), R8(C));
            },
            0x62 => { // LD H, D
                self.ld(mmu, R8(H), R8(D));
            },
            0x63 => { // LD H, E
                self.ld(mmu, R8(H), R8(E));
            },
            0x64 => { // LD H, H
                self.ld(mmu, R8(H), R8(H));
            },
            0x65 => { // LD H, L
                self.ld(mmu, R8(H), R8(L));
            },
            0x66 => { // LD H, (HL)
                self.ld(mmu, R8(H), Ref16(HL));
            },
            0x67 => { // LD H, A
                self.ld(mmu, R8(H), R8(A));
            },

            0x68 => { // LD L, B
                self.ld(mmu, R8(L), R8(B));
            },
            0x69 => { // LD L, C
                self.ld(mmu, R8(L), R8(C));
            },
            0x6A => { // LD L, D
                self.ld(mmu, R8(L), R8(D));
            },
            0x6B => { // LD L, E
                self.ld(mmu, R8(L), R8(E));
            },
            0x6C => { // LD L, H
                self.ld(mmu, R8(L), R8(H));
            },
            0x6D => { // LD L, L
                self.ld(mmu, R8(L), R8(L));
            },
            0x6E => { // LD L, (HL)
                self.ld(mmu, R8(L), Ref16(HL));
            },
            0x6F => { // LD L, A
                self.ld(mmu, R8(L), R8(A));
            },
            0x70 => { // LD (HL), B
                self.ld(mmu, Ref16(HL), R8(B));
            },
            0x71 => { // LD (HL), C
                self.ld(mmu, Ref16(HL), R8(C));
            },
            0x72 => { // LD (HL), D
                self.ld(mmu, Ref16(HL), R8(D));
            },
            0x73 => { // LD (HL), E
                self.ld(mmu, Ref16(HL), R8(E));
            },
            0x74 => { // LD (HL), H
                self.ld(mmu, Ref16(HL), R8(H));
            },
            0x75 => { // LD (HL), L
                self.ld(mmu, Ref16(HL), R8(L));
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
                self.ld(mmu, Ref16(HL), R8(A));
            },
            0x78 => { // LD A, B
                self.ld(mmu, R8(A), R8(B));
            },
            0x79 => { // LD A, C
                self.ld(mmu, R8(A), R8(C));
            },
            0x7A => { // LD A, D
                self.ld(mmu, R8(A), R8(D));
            },
            0x7B => { // LD A, E
                self.ld(mmu, R8(A), R8(E));
            },
            0x7C => { // LD A, H
                self.ld(mmu, R8(A), R8(H));
            },
            0x7D => { // LD A, L
                self.ld(mmu, R8(A), R8(L));
            },
            0x7E => { // LD A, (HL)
                self.ld(mmu, R8(A), Ref16(HL));
            },
            0x7F => { // LD A, A
                self.ld(mmu, R8(A), R8(A));
            },
            0x80 => { // ADD A, B
                let a = self.get_a();
                let value = self.get_b();
                let result = a.wrapping_add(value);
                self.set_a(result);

                // Flags: Z 0 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(((a & 0x0F) + (value & 0x0F)) > 0xF);
                self.set_flag_c((a as u16 + value as u16) > 0xFF);
            },
            0x81 => { // ADD A, C
                let a = self.get_a();
                let value = self.get_c();
                let result = a.wrapping_add(value);
                self.set_a(result);

                // Flags: Z 0 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(((a & 0x0F) + (value & 0x0F)) > 0xF);
                self.set_flag_c((a as u16 + value as u16) > 0xFF);
            },
            0x82 => { // ADD A, D
                let a = self.get_a();
                let value = self.get_d();
                let result = a.wrapping_add(value);
                self.set_a(result);

                // Flags: Z 0 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(((a & 0x0F) + (value & 0x0F)) > 0xF);
                self.set_flag_c((a as u16 + value as u16) > 0xFF);
            },
            0x83 => { // ADD A, E
                let a = self.get_a();
                let value = self.get_e();
                let result = a.wrapping_add(value);
                self.set_a(result);

                // Flags: Z 0 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(((a & 0x0F) + (value & 0x0F)) > 0xF);
                self.set_flag_c((a as u16 + value as u16) > 0xFF);
            },
            0x84 => { // ADD A, H
                let a = self.get_a();
                let value = self.get_h();
                let result = a.wrapping_add(value);
                self.set_a(result);

                // Flags: Z 0 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(((a & 0x0F) + (value & 0x0F)) > 0xF);
                self.set_flag_c((a as u16 + value as u16) > 0xFF);
            },
            0x85 => { // ADD A, L
                let a = self.get_a();
                let value = self.get_l();
                let result = a.wrapping_add(value);
                self.set_a(result);

                // Flags: Z 0 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(((a & 0x0F) + (value & 0x0F)) > 0xF);
                self.set_flag_c((a as u16 + value as u16) > 0xFF);
            },
            0x86 => { // ADD A, (HL)
                let a = self.get_a();
                let value = self.get_addr(mmu, self.hl);
                let result = a.wrapping_add(value);
                self.set_a(result);

                // Flags: Z 0 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(((a & 0x0F) + (value & 0x0F)) > 0xF);
                self.set_flag_c((a as u16 + value as u16) > 0xFF);
            },
            0x87 => { // ADD A, A
                let a = self.get_a();
                let value = self.get_a();
                let result = a.wrapping_add(value);
                self.set_a(result);

                // Flags: Z 0 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(((a & 0x0F) + (value & 0x0F)) > 0xF);
                self.set_flag_c((a as u16 + value as u16) > 0xFF);
            },
            0x88 => { // ADC A, B
                let a = self.get_a();
                let value = self.get_b();
                let carry = if self.get_flag_c() {1u8} else {0u8};

                let sum = a as u16 + value as u16 + carry as u16;
                let result = sum as u8;
                self.set_a(result);

                // Flags: Z 0 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(((a & 0x0F) + (value & 0x0F) + carry) > 0x0F);
                self.set_flag_c(sum > 0xFF);
            },
            0x89 => { // ADC A, C
                let a = self.get_a();
                let value = self.get_c();
                let carry = if self.get_flag_c() {1u8} else {0u8};

                let sum = a as u16 + value as u16 + carry as u16;
                let result = sum as u8;
                self.set_a(result);

                // Flags: Z 0 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(((a & 0x0F) + (value & 0x0F) + carry) > 0x0F);
                self.set_flag_c(sum > 0xFF);
            },
            0x8A => { // ADC A, D
                let a = self.get_a();
                let value = self.get_d();
                let carry = if self.get_flag_c() {1u8} else {0u8};

                let sum = a as u16 + value as u16 + carry as u16;
                let result = sum as u8;
                self.set_a(result);

                // Flags: Z 0 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(((a & 0x0F) + (value & 0x0F) + carry) > 0x0F);
                self.set_flag_c(sum > 0xFF);
            },
            0x8B => { // ADC A, E
                let a = self.get_a();
                let value = self.get_e();
                let carry = if self.get_flag_c() {1u8} else {0u8};

                let sum = a as u16 + value as u16 + carry as u16;
                let result = sum as u8;
                self.set_a(result);

                // Flags: Z 0 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(((a & 0x0F) + (value & 0x0F) + carry) > 0x0F);
                self.set_flag_c(sum > 0xFF);
            },
            0x8C => { // ADC A, H
                let a = self.get_a();
                let value = self.get_h();
                let carry = if self.get_flag_c() {1u8} else {0u8};

                let sum = a as u16 + value as u16 + carry as u16;
                let result = sum as u8;
                self.set_a(result);

                // Flags: Z 0 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(((a & 0x0F) + (value & 0x0F) + carry) > 0x0F);
                self.set_flag_c(sum > 0xFF);
            },
            0x8D => { // ADC A, L
                let a = self.get_a();
                let value = self.get_l();
                let carry = if self.get_flag_c() {1u8} else {0u8};

                let sum = a as u16 + value as u16 + carry as u16;
                let result = sum as u8;
                self.set_a(result);

                // Flags: Z 0 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(((a & 0x0F) + (value & 0x0F) + carry) > 0x0F);
                self.set_flag_c(sum > 0xFF);
            },
            0x8E => { // ADC A, (HL)
                let a = self.get_a();
                let value = self.get_addr(mmu, self.hl);
                let carry = if self.get_flag_c() {1u8} else {0u8};

                let sum = a as u16 + value as u16 + carry as u16;
                let result = sum as u8;
                self.set_a(result);

                // Flags: Z 0 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(((a & 0x0F) + (value & 0x0F) + carry) > 0x0F);
                self.set_flag_c(sum > 0xFF);
            },
            0x8F => { // ADC A, A
                let a = self.get_a();
                let value = self.get_a();
                let carry = if self.get_flag_c() {1u8} else {0u8};

                let sum = a as u16 + value as u16 + carry as u16;
                let result = sum as u8;
                self.set_a(result);

                // Flags: Z 0 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(((a & 0x0F) + (value & 0x0F) + carry) > 0x0F);
                self.set_flag_c(sum > 0xFF);
            },
            0x90 => { // SUB B
                let a = self.get_a();
                let value = self.get_b();
                let result = a.wrapping_sub(value);
                self.set_a(result);

                // Flags: Z 1 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                self.set_flag_h((a & 0x0F) < (value & 0x0F));
                self.set_flag_c(a < value);
            },
            0x91 => { // SUB C
                let a = self.get_a();
                let value = self.get_c();
                let result = a.wrapping_sub(value);
                self.set_a(result);

                // Flags: Z 1 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                self.set_flag_h((a & 0x0F) < (value & 0x0F));
                self.set_flag_c(a < value);
            },
            0x92 => { // SUB D
                let a = self.get_a();
                let value = self.get_d();
                let result = a.wrapping_sub(value);
                self.set_a(result);

                // Flags: Z 1 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                self.set_flag_h((a & 0x0F) < (value & 0x0F));
                self.set_flag_c(a < value);
            },
            0x93 => { // SUB E
                let a = self.get_a();
                let value = self.get_e();
                let result = a.wrapping_sub(value);
                self.set_a(result);

                // Flags: Z 1 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                self.set_flag_h((a & 0x0F) < (value & 0x0F));
                self.set_flag_c(a < value);
            },
            0x94 => { // SUB H
                let a = self.get_a();
                let value = self.get_h();
                let result = a.wrapping_sub(value);
                self.set_a(result);

                // Flags: Z 1 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                self.set_flag_h((a & 0x0F) < (value & 0x0F));
                self.set_flag_c(a < value);
            },
            0x95 => { // SUB L
                let a = self.get_a();
                let value = self.get_l();
                let result = a.wrapping_sub(value);
                self.set_a(result);

                // Flags: Z 1 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                self.set_flag_h((a & 0x0F) < (value & 0x0F));
                self.set_flag_c(a < value);
            },
            0x96 => { // SUB (HL)
                let a = self.get_a();
                let value = self.get_addr(mmu, self.hl);
                let result = a.wrapping_sub(value);
                self.set_a(result);

                // Flags: Z 1 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                self.set_flag_h((a & 0x0F) < (value & 0x0F));
                self.set_flag_c(a < value);
            },
            0x97 => { // SUB A
                let a = self.get_a();
                let value = self.get_a();
                let result = a.wrapping_sub(value);
                self.set_a(result);

                // Flags: Z 1 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                self.set_flag_h((a & 0x0F) < (value & 0x0F));
                self.set_flag_c(a < value);
            },
            0x98 => { // SBC A, B
                let a = self.get_a();
                let value = self.get_b();
                let carry = if self.get_flag_c() {1u8} else {0u8};

                let sub = (a as u16).wrapping_sub(value as u16 + carry as u16);
                let result = sub as u8;
                self.set_a(result);

                // Flags: Z 1 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                // Half-borrow: niibble low of A < nibble low of value + carry
                self.set_flag_h((a & 0x0F) < ((value & 0x0F) + carry));
                // Global Borrow A < value + carry
                self.set_flag_c((a as u16) < (value as u16 + carry as u16));
            },
            0x99 => { // SBC A, C
                let a = self.get_a();
                let value = self.get_c();
                let carry = if self.get_flag_c() {1u8} else {0u8};

                let sub = (a as u16).wrapping_sub(value as u16 + carry as u16);
                let result = sub as u8;
                self.set_a(result);

                // Flags: Z 1 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                // Half-borrow: niibble low of A < nibble low of value + carry
                self.set_flag_h((a & 0x0F) < ((value & 0x0F) + carry));
                // Global Borrow A < value + carry
                self.set_flag_c((a as u16) < (value as u16 + carry as u16));
            },
            0x9A => { // SBC A, D
                let a = self.get_a();
                let value = self.get_d();
                let carry = if self.get_flag_c() {1u8} else {0u8};

                let sub = (a as u16).wrapping_sub(value as u16 + carry as u16);
                let result = sub as u8;
                self.set_a(result);

                // Flags: Z 1 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                // Half-borrow: niibble low of A < nibble low of value + carry
                self.set_flag_h((a & 0x0F) < ((value & 0x0F) + carry));
                // Global Borrow A < value + carry
                self.set_flag_c((a as u16) < (value as u16 + carry as u16));
            },
            0x9B => { // SBC A, E
                let a = self.get_a();
                let value = self.get_e();
                let carry = if self.get_flag_c() {1u8} else {0u8};

                let sub = (a as u16).wrapping_sub(value as u16 + carry as u16);
                let result = sub as u8;
                self.set_a(result);

                // Flags: Z 1 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                // Half-borrow: niibble low of A < nibble low of value + carry
                self.set_flag_h((a & 0x0F) < ((value & 0x0F) + carry));
                // Global Borrow A < value + carry
                self.set_flag_c((a as u16) < (value as u16 + carry as u16));
            },
            0x9C => { // SBC A, H
                let a = self.get_a();
                let value = self.get_h();
                let carry = if self.get_flag_c() {1u8} else {0u8};

                let sub = (a as u16).wrapping_sub(value as u16 + carry as u16);
                let result = sub as u8;
                self.set_a(result);

                // Flags: Z 1 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                // Half-borrow: niibble low of A < nibble low of value + carry
                self.set_flag_h((a & 0x0F) < ((value & 0x0F) + carry));
                // Global Borrow A < value + carry
                self.set_flag_c((a as u16) < (value as u16 + carry as u16));
            },
            0x9D => { // SBC A, L
                let a = self.get_a();
                let value = self.get_l();
                let carry = if self.get_flag_c() {1u8} else {0u8};

                let sub = (a as u16).wrapping_sub(value as u16 + carry as u16);
                let result = sub as u8;
                self.set_a(result);

                // Flags: Z 1 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                // Half-borrow: niibble low of A < nibble low of value + carry
                self.set_flag_h((a & 0x0F) < ((value & 0x0F) + carry));
                // Global Borrow A < value + carry
                self.set_flag_c((a as u16) < (value as u16 + carry as u16));
            },
            0x9E => { // SBC A, (HL)
                let a = self.get_a();
                let value = self.get_addr(mmu, self.hl);
                let carry = if self.get_flag_c() {1u8} else {0u8};

                let sub = (a as u16).wrapping_sub(value as u16 + carry as u16);
                let result = sub as u8;
                self.set_a(result);

                // Flags: Z 1 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                // Half-borrow: niibble low of A < nibble low of value + carry
                self.set_flag_h((a & 0x0F) < ((value & 0x0F) + carry));
                // Global Borrow A < value + carry
                self.set_flag_c((a as u16) < (value as u16 + carry as u16));
            },
            0x9F => { // SBC A, A
                let a = self.get_a();
                let value = self.get_a();
                let carry = if self.get_flag_c() {1u8} else {0u8};

                let sub = (a as u16).wrapping_sub(value as u16 + carry as u16);
                let result = sub as u8;
                self.set_a(result);

                // Flags: Z 1 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                // Half-borrow: niibble low of A < nibble low of value + carry
                self.set_flag_h((a & 0x0F) < ((value & 0x0F) + carry));
                // Global Borrow A < value + carry
                self.set_flag_c((a as u16) < (value as u16 + carry as u16));
            },
            0xA0 => { // AND B
                let a = self.get_a();
                let result = a & self.get_b();
                self.set_a(result);

                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
                self.set_flag_c(false);
            },
            0xA1 => { // AND C
                let a = self.get_a();
                let result = a & self.get_c();
                self.set_a(result);

                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
                self.set_flag_c(false);
            },
            0xA2 => { // AND D
                let a = self.get_a();
                let result = a & self.get_d();
                self.set_a(result);
                
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
                self.set_flag_c(false);
            },
            0xA3 => { // AND E
                let a = self.get_a();
                let result = a & self.get_e();
                self.set_a(result);
                
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
                self.set_flag_c(false);
            },
            0xA4 => { // AND H
                let a = self.get_a();
                let result = a & self.get_h();
                self.set_a(result);
                
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
                self.set_flag_c(false);
            },
            0xA5 => { // AND L
                let a = self.get_a();
                let result = a & self.get_l();
                self.set_a(result);
                
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
                self.set_flag_c(false);
            },
            0xA6 => { // AND (HL)
                let a = self.get_a();
                let result = a & self.get_addr(mmu, self.hl);
                self.set_a(result);
                
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
                self.set_flag_c(false);
            },
            0xA7 => { // AND A
                let a = self.get_a();
                let result = a & self.get_a();
                self.set_a(result);
                
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
                self.set_flag_c(false);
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
            0xAE => { // XOR (HL)
                let value = self.get_addr(mmu, self.hl);
                let result = self.get_a() ^ value;
                self.set_a(result);
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(false);       
            },
            0xAF => { // XOR A
                // Flags: Z 0 0 0
                let result = self.get_a() ^ self.get_a();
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
                self.set_a(self.get_a() | self.get_addr(mmu, self.hl));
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
            0xB8 => { // CP B
                let a = self.get_a();
                let value = self.get_b();
                let result = a.wrapping_sub(value);

                // Flags: Z 1 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                self.set_flag_h((a & 0x0F) < (value & 0x0F));
                self.set_flag_c(a < value);

            },
            0xB9 => { // CP C
                let a = self.get_a();
                let value = self.get_c();
                let result = a.wrapping_sub(value);

                // Flags: Z 1 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                self.set_flag_h((a & 0x0F) < (value & 0x0F));
                self.set_flag_c(a < value);

            },
            0xBA => { // CP D
                let a = self.get_a();
                let value = self.get_d();
                let result = a.wrapping_sub(value);

                // Flags: Z 1 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                self.set_flag_h((a & 0x0F) < (value & 0x0F));
                self.set_flag_c(a < value);

            },
            0xBB => { // CP E
                let a = self.get_a();
                let value = self.get_e();
                let result = a.wrapping_sub(value);

                // Flags: Z 1 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                self.set_flag_h((a & 0x0F) < (value & 0x0F));
                self.set_flag_c(a < value);

            },
            0xBC => { // CP H
                let a = self.get_a();
                let value = self.get_h();
                let result = a.wrapping_sub(value);

                // Flags: Z 1 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                self.set_flag_h((a & 0x0F) < (value & 0x0F));
                self.set_flag_c(a < value);

            },
            0xBD => { // CP L
                let a = self.get_a();
                let value = self.get_l();
                let result = a.wrapping_sub(value);

                // Flags: Z 1 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                self.set_flag_h((a & 0x0F) < (value & 0x0F));
                self.set_flag_c(a < value);

            },
            0xBE => { // CP (HL)
                let a = self.get_a();
                let value = self.get_addr(mmu, self.hl);
                let result = a.wrapping_sub(value);

                // Flags: Z 1 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                self.set_flag_h((a & 0x0F) < (value & 0x0F));
                self.set_flag_c(a < value);

            },
            0xBF => { // CP A
                let a = self.get_a();
                let value = self.get_a();
                let result = a.wrapping_sub(value);

                // Flags: Z 1 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                self.set_flag_h((a & 0x0F) < (value & 0x0F));
                self.set_flag_c(a < value);

            },
            0xC0=> { // RET NZ
                let z = self.get_flag_z();
                if !z {
                    let ret_addr  = self.pop_word_stack(mmu);
                    self.pc = ret_addr; 
                } else {
                    //self.update_timer(mmu, -3);
                }

            },
            0xC1 => { // POP BC
                self.bc = self.pop_word_stack(mmu);
            },
            0xC2 => { // JP NZ, a16
                let addr: u16 = self.fetch_word(mmu);
                if !self.get_flag_z() {
                    self.pc = addr;
                } else {
                    //self.update_timer(mmu, -1);
                }
            },
            0xC3 => { // JP a16
                let addr = self.fetch_word(mmu);
                self.pc = addr;
            },
            0xC4 => { // CALL NZ, a16
                let addr = self.fetch_word(mmu);
                if self.get_flag_z() == false {
                    let ret_addr = self.pc;
                    self.push_word_stack(mmu, ret_addr);
                    self.pc = addr;
                } else {
                    //self.update_timer(mmu, -3);
                }
            },
            0xC5 => { // PUSH BC
                self.push_word_stack(mmu, self.bc);
            },
            0xC6 => { //ADD A, d8
                
                //Flags: Z 0 8-bit 8-bit
                let value = self.fetch_byte(mmu);
                let a = self.get_a();
                let result = a.wrapping_add(value);
                self.set_a(result);

                // Flags
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(((a & 0xF) + (value & 0xF)) > 0xF);
                self.set_flag_c((a as u16 + value as u16) > 0xFF);

            },
            0xC7 => { // RST 0
                self.push_word_stack(mmu, self.pc);
                self.pc = 0x0000; 
            },
            0xC8=> { // RET Z
                let z = self.get_flag_z();
                if z {
                    let ret_addr  = self.pop_word_stack(mmu);
                    self.pc = ret_addr; 
                } else {
                    //self.update_timer(mmu, -3);
                }
            },
            0xC9 => { // RET
                // Pop from stack
                let ret_addr  = self.pop_word_stack(mmu);
                self.pc = ret_addr;
            },
            0xCA => { // JP Z, a16
                let addr: u16 = self.fetch_word(mmu);
                if self.get_flag_z() {
                    self.pc = addr;
                } else {
                    //self.update_timer(mmu, -1);
                }
            },
            0xCB => {
                self.execute_opcode_cb(mmu);
            },
            0xCC => { // CALL Z, a16
                let addr = self.fetch_word(mmu);
                let ret_addr = self.pc;
                if self.get_flag_z() {
                    // Push PC+2 (return address) and jump to a16
                    self.push_word_stack(mmu, ret_addr);
                    self.pc = addr;
                } else {
                    //self.update_timer(mmu, -3);
                }
            },
            0xCD => { // CALL a16
                let addr = self.fetch_word(mmu);
                let ret_addr = self.pc;
                // Push PC+2 (return address) and jump to a16
                self.push_word_stack(mmu, ret_addr);
                self.pc = addr;
            },
            0xCE => { // ADC A, d8
                let value = self.fetch_byte(mmu);
                let a = self.get_a();
                let carry = self.get_flag_c() as u8;
                let result = a.wrapping_add(value).wrapping_add(carry);
                self.set_a(result);
                
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h((( a & 0x0F) + (value & 0x0F) + carry) > 0x0F);
                self.set_flag_c((a as u16) + (value as u16) + (carry as u16) > 0xFF);
            },
            0xCF => { // RST 1
                self.push_word_stack(mmu, self.pc);
                self.pc = 0x0008; 
            },
            0xD0 => { // RET NC
                let carry = self.get_flag_c();
                if !carry {
                    let ret_addr  = self.pop_word_stack(mmu);
                    self.pc = ret_addr; 
                } else {
                    //self.update_timer(mmu, -3);
                }
            },
            0xD1 => { // POP DE
                self.de = self.pop_word_stack(mmu);
            },
            0xD2 => { // JP NC, a16
                let addr: u16 = self.fetch_word(mmu);
                if !self.get_flag_c() {
                    self.pc = addr;
                } else {
                    //self.update_timer(mmu, -1);
                }
            },
            0xD4 => { // CALL NC, a16
                let addr = self.fetch_word(mmu);
                let ret_addr = self.pc;
                if !self.get_flag_c() {
                    // Push PC+2 (return address) and jump to a16
                    self.push_word_stack(mmu, ret_addr);
                    self.pc = addr;
                } else {
                    //self.update_timer(mmu, -3);
                }
            },
            0xD5 => { // PUSH DE
                self.push_word_stack(mmu, self.de);

            }
            0xD6 => { // SUB d8
                // Flags: Z 1 8-bit 8-bit
                let value = self.fetch_byte(mmu);
                let a = self.get_a();
                let result = a.wrapping_sub(value);
                self.set_a(result);
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                self.set_flag_h((a & 0x0F) < (value & 0x0F));
                self.set_flag_c(a < value);

            },
            0xD7 => { // RST 2
                self.push_word_stack(mmu, self.pc);
                self.pc = 0x0010; 
            },
            0xD8 => { // RET C
                let c = self.get_flag_c();
                if c {
                    let ret_addr  = self.pop_word_stack(mmu);
                    self.pc = ret_addr; 
                }else {
                    //self.update_timer(mmu, -3);
                }
            },
            0xD9 => { // RETI
                // Pop from stack
                let ret_addr  = self.pop_word_stack(mmu);
                self.pc = ret_addr;
                // Re-enable interrupts
                self.ime = true;
            },
            0xDA => { // JP C, a16
                let addr: u16 = self.fetch_word(mmu);
                if self.get_flag_c() {
                    self.pc = addr;
                } else {
                    //self.update_timer(mmu, -1);
                }
            },
            0xDC => { // CALL C, a16
                let addr = self.fetch_word(mmu);
                let ret_addr = self.pc;
                if self.get_flag_c() {
                    // Push PC+2 (return address) and jump to a16
                    self.push_word_stack(mmu, ret_addr);
                    self.pc = addr;
                } else {
                    //self.update_timer(mmu, -3);
                }
            },
            0xDE => { // SBC a, d8
                let value = self.fetch_byte(mmu);
                let a = self.get_a();
                let carry = if self.get_flag_c() { 1 } else { 0 };
                let result = a
                                .wrapping_sub(value)
                                .wrapping_sub(carry);
                

                //flags Z 1 8-bit 8-bit
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                self.set_flag_h(((a ^ value ^ result) & 0x10) != 0);
                self.set_flag_c((a as u16) < (value as u16 + carry as u16));

                self.set_a(result);

                
            },
            0xDF => { // RST 3
                self.push_word_stack(mmu, self.pc);
                self.pc = 0x0018; 
            },
            0xE0 => { // LD (a8), A 
               self.ld(mmu, RefA8, R8(A)); 
            },
            0xE1 => { // POP H              L
                self.hl = self.pop_word_stack(mmu);
            },
            0xE2 => { // LD (C), A
                self.ld(mmu, Ref8(C), R8(A));
            },
            0xE5 => { // PUSH HL
                self.push_word_stack(mmu, self.hl);
            },
            0xE6 => { // AND d8
                let value = self.fetch_byte(mmu);
                self.set_a(self.get_a() & value);
                // Flags: Z 0 1 0
                self.set_flag_z(self.get_a() == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
                self.set_flag_c(false);

            },
            0xE7 => { // RST 4
                self.push_word_stack(mmu, self.pc);
                self.pc = 0x0020; 
            },
            0xE8 => { // ADD SP, s8
                let sp: u16 = self.sp;
                let value: i8 = self.fetch_byte(mmu) as i8;
                let result = self.sp.wrapping_add_signed(value as i16);
                
                //Flags: 0 0 16-bit 16-bit
                self.set_flag_z(false);
                self.set_flag_n(false);
                let val_16 = (value as i16) as u16;
                self.set_flag_h(((sp & 0x000F) + (val_16 & 0x000F)) > 0x000F);
                self.set_flag_c(((sp & 0x00FF) + (val_16 & 0x00FF)) > 0x00FF);
                
                self.sp = result;                
            },
            0xE9 => { // JP HL
                self.pc = self.hl;
            },
            0xEA => { // LD (a16), A
                self.ld(mmu, RefA16, R8(A));
            },
            0xEE => { // XOR d8
                let value = self.fetch_byte(mmu);
                self.set_a(self.get_a() ^ value);
                // Flags: Z 0 0 0
                self.set_flag_z(self.get_a() == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(false); 

            },
            0xEF => { // RST 5
                self.push_word_stack(mmu, self.pc);
                self.pc = 0x0028; 
            },
            0xF0 => { // LD A, (a8)
                self.ld(mmu, R8(A), RefA8);

            },
            0xF1 => { // POP AF
                // Flags are only hi bits
                self.af = self.pop_word_stack(mmu) & 0xFFF0;
            },
            0xF2 => { // LD A, (C)
                self.ld(mmu, R8(A), Ref8(C));
            },
            0xF3 => { // DI
                self.ime = false;
            },
            0xF5 => { // PUSH AF
                //  Flags only bits 4-7 ZNHC
                self.push_word_stack(mmu, self.af & 0xFFF0);
            },
            0xF6 => { // OR d8
                let value = self.fetch_byte(mmu);
                let result = self.get_a() | value;

                self.set_a(result);

                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(false);
            
            },
            0xF7 => { // RST 6
                self.push_word_stack(mmu, self.pc);
                self.pc = 0x0030; 
            }, 
            0xF8 => { // LD HL, SP+s8
                self.ld(mmu, R16(HL), R16(SP_PLUS_S8));
            },
            0xF9 => { // LD SP, HL
                self.ld(mmu, R16(SP), R16(HL));
            }
            0xFA => { // LD A, (a16)
                self.ld(mmu, R8(A), RefA16);
            },
            0xFB => { // EI
                self.ei_pending = true;
            },
            0xFE => { // CP d8
                let value = self.fetch_byte(mmu);
                let a = self.get_a();
                let result = a.wrapping_sub(value);
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                self.set_flag_h( (a & 0x0F) < (value & 0x0F) );
                self.set_flag_c(a < value);
            },
            0xFF => { // RST 7
                self.push_word_stack(mmu, self.pc);
                self.pc = 0x0038; 
            },
            _ => {panic!("Unimplemented opcode 0x{:02X}", opcode)}
        }

        //self.show_registers();
        //if debug { println!("---------------------------"); }
        
    }

    fn execute_opcode_cb(&mut self, mmu: &mut MMU<'a>) {
        let opcode = self.fetch_byte(mmu);
        let table = &OPCODES_CB;
        let instr = &table[opcode as usize];

        self.update_timer(mmu, instr.cycles as i16 - 2); // Delete the 2 Steps took again by 0xCB
        match opcode {
            0x00 => { // RLC B 
                let value = self.get_b();
                let bit7 = (value & 0x80) >> 7;
                let result = value << 1 | bit7;
                self.set_b(result);
                // Flags Z 0 0 B7
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(bit7 == 1);

            },
            0x01 => { // RLC C
                let value = self.get_c();
                let bit7 = (value & 0x80) >> 7;
                let result = value << 1 | bit7;
                self.set_c(result);
                // Flags Z 0 0 B7
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(bit7 == 1);

            },
            0x02 => { // RLC D
                let value = self.get_d();
                let bit7 = (value & 0x80) >> 7;
                let result = value << 1 | bit7;
                self.set_d(result);
                // Flags Z 0 0 B7
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(bit7 == 1);

            },
            0x03 => { // RLC E
                let value = self.get_e();
                let bit7 = (value & 0x80) >> 7;
                let result = value << 1 | bit7;
                self.set_e(result);
                // Flags Z 0 0 B7
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(bit7 == 1);

            },
            0x04 => { // RLC H
                let value = self.get_h();
                let bit7 = (value & 0x80) >> 7;
                let result = value << 1 | bit7;
                self.set_h(result);
                // Flags Z 0 0 B7
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(bit7 == 1);

            },
            0x05 => { // RLC L
                let value = self.get_l();
                let bit7 = (value & 0x80) >> 7;
                let result = value << 1 | bit7;
                self.set_l(result);
                // Flags Z 0 0 B7
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(bit7 == 1);

            },
            0x06 => { // RLC (HL)
                let value = self.get_addr(mmu, self.hl);
                let bit7 = (value & 0x80) >> 7;
                let result = value << 1 | bit7;
                self.set_addr(mmu, self.hl, result);
                // Flags Z 0 0 B7
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(bit7 == 1);

            },
            0x07 => { // RLC A
                let value = self.get_a();
                let bit7 = (value & 0x80) >> 7;
                let result = value << 1 | bit7;
                self.set_a(result);
                // Flags Z 0 0 B7
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(bit7 == 1);

            },
            0x08 => { // RRC B
                let value = self.get_b();
                let bit0 = value & 0x01;
                let result = value >> 1 | (bit0 << 7);
                self.set_b(result); 
                // Flags Z 0 0 B0
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(bit0 == 1);
            },
            0x09 => { // RRC C
                let value = self.get_c();
                let bit0 = value & 0x01;
                let result = value >> 1 | (bit0 << 7);
                self.set_c(result); 
                // Flags Z 0 0 B0
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(bit0 == 1);
            },
            0x0A => { // RRC D
                let value = self.get_d();
                let bit0 = value & 0x01;
                let result = value >> 1 | (bit0 << 7);
                self.set_d(result); 
                // Flags Z 0 0 B0
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(bit0 == 1);
            },
            0x0B => { // RRC E
                let value = self.get_e();
                let bit0 = value & 0x01;
                let result = value >> 1 | (bit0 << 7);
                self.set_e(result); 
                // Flags Z 0 0 B0
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(bit0 == 1);
            },
            0x0C => { // RRC H
                let value = self.get_h();
                let bit0 = value & 0x01;
                let result = value >> 1 | (bit0 << 7);
                self.set_h(result); 
                // Flags Z 0 0 B0
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(bit0 == 1);
            },
            0x0D => { // RRC L
                let value = self.get_l();
                let bit0 = value & 0x01;
                let result = value >> 1 | (bit0 << 7);
                self.set_l(result); 
                // Flags Z 0 0 B0
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(bit0 == 1);
            },
            0x0E => { // RRC (HL)
                let value = self.get_addr(mmu, self.hl);
                let bit0 = value & 0x01;
                let result = value >> 1 | (bit0 << 7);
                self.set_addr(mmu, self.hl, result);
                // Flags Z 0 0 B0
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(bit0 == 1);
            },
            0x0F => { // RRC A
                let value = self.get_a();
                let bit0 = value & 0x01;
                let result = value >> 1 | (bit0 << 7);
                self.set_a(result); 
                // Flags Z 0 0 B0
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(bit0 == 1);
            },
            0x10 => { // RL B
                let old = self.get_b();
                let carry_in = if self.get_flag_c() {1} else {0};
                let carry = (old & 0x80) != 0; // 0x80 = bit7
                let value = (old << 1) | (carry_in);

                self.set_b(value);
                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x11 => { // RL C
                let old = self.get_c();
                let carry_in = if self.get_flag_c() {1} else {0};
                let carry = (old & 0x80) != 0; // 0x80 = bit7
                let value = (old << 1) | (carry_in);

                self.set_c(value);
                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x12 => { // RL D
                let old = self.get_d();
                let carry_in = if self.get_flag_c() {1} else {0};
                let carry = (old & 0x80) != 0; // 0x80 = bit7
                let value = (old << 1) | (carry_in);

                self.set_d(value);
                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x13 => { // RL E
                let old = self.get_e();
                let carry_in = if self.get_flag_c() {1} else {0};
                let carry = (old & 0x80) != 0; // 0x80 = bit7
                let value = (old << 1) | (carry_in);

                self.set_e(value);
                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x14 => { // RL H
                let old = self.get_h();
                let carry_in = if self.get_flag_c() {1} else {0};
                let carry = (old & 0x80) != 0; // 0x80 = bit7
                let value = (old << 1) | (carry_in);

                self.set_h(value);
                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x15 => { // RL L
                let old = self.get_l();
                let carry_in = if self.get_flag_c() {1} else {0};
                let carry = (old & 0x80) != 0; // 0x80 = bit7
                let value = (old << 1) | (carry_in);

                self.set_l(value);
                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x16 => { // RL (HL)
                let old = self.get_addr(mmu, self.hl);
                let carry_in = if self.get_flag_c() {1} else {0};
                let carry = (old & 0x80) != 0; // 0x80 = bit7
                let value = (old << 1) | (carry_in);

                self.set_addr(mmu, self.hl, value);
                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x17 => { // RL A
                let old = self.get_a();
                let carry_in = if self.get_flag_c() {1} else {0};
                let carry = (old & 0x80) != 0; // 0x80 = bit7
                let value = (old << 1) | (carry_in);

                self.set_a(value);
                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x18 => { // RR B 
                let old = self.get_b();
                let carry_in = if self.get_flag_c() {1} else {0};
                let carry = (old & 0x01) != 0;
                let value = (old >> 1) | (carry_in << 7);

                self.set_b(value);
                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x19 => { // RR C
                let old = self.get_c();
                let carry_in = if self.get_flag_c() {1} else {0};
                let carry = (old & 0x01) != 0;
                let value = (old >> 1) | (carry_in << 7);
                self.set_c(value);
                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x1A => { // RR D
                let old = self.get_d();
                let carry_in = if self.get_flag_c() {1} else {0};
                let carry = (old & 0x01) != 0;
                let value = (old >> 1) | (carry_in << 7);
                self.set_d(value);
                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x1B => { // RR E
                let old = self.get_e();
                let carry_in = if self.get_flag_c() {1} else {0};
                let carry = (old & 0x01) != 0;
                let value = (old >> 1) | (carry_in << 7);
                self.set_e(value);
                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x1C => { // RR H
                let old = self.get_h();
                let carry_in = if self.get_flag_c() {1} else {0};
                let carry = (old & 0x01) != 0;
                let value = (old >> 1) | (carry_in << 7);
                self.set_h(value);
                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x1D => { // RR L
                let old = self.get_l();
                let carry_in = if self.get_flag_c() {1} else {0};
                let carry = (old & 0x01) != 0;
                let value = (old >> 1) | (carry_in << 7);
                self.set_l(value);
                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x1E => { // RR (HL)
                let old = self.get_addr(mmu, self.hl);
                let carry_in = if self.get_flag_c() {1} else {0};
                let carry = (old & 0x01) != 0;
                let value = (old >> 1) | (carry_in << 7);
                self.set_addr(mmu, self.hl, value);
                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x1F => { // RR A
                let old = self.get_a();
                let carry_in = if self.get_flag_c() {1} else {0};
                let carry = (old & 0x01) != 0;
                let value = (old >> 1) | (carry_in << 7);
                self.set_a(value);
                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x20 => { // SLA B 
                let old = self.get_b();
                let carry = (old & 0x80) != 0;
                let value = old << 1;

                self.set_b(value);

                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x21 => { // SLA C
                let old = self.get_c();
                let carry = (old & 0x80) != 0;
                let value = old << 1;
                
                self.set_c(value);

                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x22 => { // SLA D
                let old = self.get_d();
                let carry = (old & 0x80) != 0;
                let value = old << 1;
                
                self.set_d(value);

                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x23 => { // SLA E 
                let old = self.get_e();
                let carry = (old & 0x80) != 0;
                let value = old << 1;
                
                self.set_e(value);

                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x24 => { // SLA H
                let old = self.get_h();
                let carry = (old & 0x80) != 0;
                let value = old << 1;
                
                self.set_h(value);

                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x25 => { // SLA L 
                let old = self.get_l();
                let carry = (old & 0x80) != 0;
                let value = old << 1;
                
                self.set_l(value);

                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x26 => { // SLA (HL)
                let old = self.get_addr(mmu, self.hl);
                let carry = (old & 0x80) != 0;
                let value = old << 1;
                
                self.set_addr(mmu, self.hl, value);

                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x27 => { // SLA A
                let old = self.get_a();
                let carry = (old & 0x80) != 0;
                let value = old << 1;
                
                self.set_a(value);

                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x28 => { // SRA B
                let old = self.get_b();
                let carry = (old & 0x1) != 0;
                let unchanged_bit = old & 0x80;
                let value = (old >> 1) | unchanged_bit;
                
                self.set_b(value);

                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            }, 
            0x29 => { // SRA C
                let old = self.get_c();
                let carry = (old & 0x1) != 0;
                let unchanged_bit = old & 0x80;
                let value = (old >> 1) | unchanged_bit;
                
                self.set_c(value);

                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            }, 
            0x2A => { // SRA D
                let old = self.get_d();
                let carry = (old & 0x1) != 0;
                let unchanged_bit = old & 0x80;
                let value = (old >> 1) | unchanged_bit;
                
                self.set_d(value);

                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            }, 
            0x2B => { // SRA E
                let old = self.get_e();
                let carry = (old & 0x1) != 0;
                let unchanged_bit = old & 0x80;
                let value = (old >> 1) | unchanged_bit;
                
                self.set_e(value);

                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            }, 
            0x2C => { // SRA H
                let old = self.get_h();
                let carry = (old & 0x1) != 0;
                let unchanged_bit = old & 0x80;
                let value = (old >> 1) | unchanged_bit;
                
                self.set_h(value);

                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            }, 
            0x2D => { // SRA L
                let old = self.get_l();
                let carry = (old & 0x1) != 0;
                let unchanged_bit = old & 0x80;
                let value = (old >> 1) | unchanged_bit;
                
                self.set_l(value);

                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            }, 
            0x2E => { // SRA (HL)
                let old = self.get_addr(mmu, self.hl);
                let carry = (old & 0x1) != 0;
                let unchanged_bit = old & 0x80;
                let value = (old >> 1) | unchanged_bit;
                
                self.set_addr(mmu, self.hl, value);

                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            }, 
            0x2F => { // SRA A
                let old = self.get_a();
                let carry = (old & 0x1) != 0;
                let unchanged_bit = old & 0x80;
                let value = (old >> 1) | unchanged_bit;
                
                self.set_a(value);

                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            }, 
            0x30 => { // SWAP B
                let b = self.get_b();
                let result = (b >> 4) | (b << 4);
                self.set_b(result);
                //Flags: Z 0 0 0
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(false);
            },
            0x31 => { // SWAP C
                let c = self.get_c();
                let result = (c >> 4) | (c << 4);
                self.set_c(result);
                //Flags: Z 0 0 0
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(false);
            },
            0x32 => { // SWAP D
                let d = self.get_d();
                let result = (d >> 4) | (d << 4);
                self.set_d(result);
                //Flags: Z 0 0 0
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(false);
            },
            0x33 => { // SWAP E
                let e = self.get_e();
                let result = (e >> 4) | (e << 4);
                self.set_e(result);
                //Flags: Z 0 0 0
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(false);
            },
            0x34 => { // SWAP H
                let h = self.get_h();
                let result = (h >> 4) | (h << 4);
                self.set_h(result);
                //Flags: Z 0 0 0
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(false);
            },
            0x35 => { // SWAP L
                let l = self.get_l();
                let result = (l >> 4) | (l << 4);
                self.set_l(result);
                //Flags: Z 0 0 0
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(false);
            },
            0x36 => { // SWAP (HL)
                let hl = self.get_addr(mmu, self.hl);
                let result = (hl >> 4) | (hl << 4);
                self.set_addr(mmu, self.hl, result);
                //Flags: Z 0 0 0
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(false);
            },
            0x37 => { // SWAP A
                let a = self.get_a();
                let result = (a >> 4) | (a << 4);
                self.set_a(result);
                //Flags: Z 0 0 0
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(false);
            },
            0x38 => { // SRL B 
                let old = self.get_b();
                let carry = (old & 0x01) != 0;
                let value = old >> 1;
                self.set_b(value);
                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x39 => { // SRL C
                let old = self.get_c();
                let carry = (old & 0x01) != 0;
                let value = old >> 1;
                self.set_c(value);
                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x3A => { // SRL D
                let old = self.get_d();
                let carry = (old & 0x01) != 0;
                let value = old >> 1;
                self.set_d(value);
                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x3B => { // SRL E
                let old = self.get_e();
                let carry = (old & 0x01) != 0;
                let value = old >> 1;
                self.set_e(value);
                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x3C => { // SRL H
                let old = self.get_h();
                let carry = (old & 0x01) != 0;
                let value = old >> 1;
                self.set_h(value);
                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x3D => { // SRL L
                let old = self.get_l();
                let carry = (old & 0x01) != 0;
                let value = old >> 1;
                self.set_l(value);
                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x3E => { // SRL (HL)
                let old = self.get_addr(mmu, self.hl);
                let carry = (old & 0x01) != 0;
                let value = old >> 1;
                self.set_addr(mmu, self.hl, value);
                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x3F => { // SRL A
                let old = self.get_a();
                let carry = (old & 0x01) != 0;
                let value = old >> 1;
                self.set_a(value);
                self.set_flag_z(value == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
            },
            0x40 => { // Bit 0
                // flags  !rbit 0 1 -
                let value = self.get_b();
                self.set_flag_z((value & (1 << 0)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x41 => { 
                // flags  !rbit 0 1 -
                let value = self.get_c();
                self.set_flag_z((value & (1 << 0)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x42 => { 
                // flags  !rbit 0 1 -
                let value = self.get_d();
                self.set_flag_z((value & (1 << 0)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x43 => { 
                // flags  !rbit 0 1 -
                let value = self.get_e();
                self.set_flag_z((value & (1 << 0)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x44 => { 
                // flags  !rbit 0 1 -
                let value = self.get_h();
                self.set_flag_z((value & (1 << 0)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x45 => { 
                // flags  !rbit 0 1 -
                let value = self.get_l();
                self.set_flag_z((value & (1 << 0)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x46 => { 
                // flags  !rbit 0 1 -
                let value = self.get_addr(mmu, self.hl);
                self.set_flag_z((value & (1 << 0)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x47 => { 
                // flags  !rbit 0 1 -
                let value = self.get_a();
                self.set_flag_z((value & (1 << 0)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x48 => { // Bit 1
                // flags  !rbit 0 1 -
                let value = self.get_b();
                self.set_flag_z((value & (1 << 1)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x49 => { 
                // flags  !rbit 0 1 -
                let value = self.get_c();
                self.set_flag_z((value & (1 << 1)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x4A => { 
                // flags  !rbit 0 1 -
                let value = self.get_d();
                self.set_flag_z((value & (1 << 1)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x4B => { 
                // flags  !rbit 0 1 -
                let value = self.get_e();
                self.set_flag_z((value & (1 << 1)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x4C => { 
                // flags  !rbit 0 1 -
                let value = self.get_h();
                self.set_flag_z((value & (1 << 1)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x4D => { 
                // flags  !rbit 0 1 -
                let value = self.get_l();
                self.set_flag_z((value & (1 << 1)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x4E => { 
                // flags  !rbit 0 1 -
                let value = self.get_addr(mmu, self.hl);
                self.set_flag_z((value & (1 << 1)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x4F => { 
                // flags  !rbit 0 1 -
                let value = self.get_a();
                self.set_flag_z((value & (1 << 1)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x50 => { // Bit 2
                // flags  !rbit 0 1 -
                let value = self.get_b();
                self.set_flag_z((value & (1 << 2)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x51 => { 
                // flags  !rbit 0 1 -
                let value = self.get_c();
                self.set_flag_z((value & (1 << 2)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x52 => { 
                // flags  !rbit 0 1 -
                let value = self.get_d();
                self.set_flag_z((value & (1 << 2)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x53 => { 
                // flags  !rbit 0 1 -
                let value = self.get_e();
                self.set_flag_z((value & (1 << 2)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x54 => { 
                // flags  !rbit 0 1 -
                let value = self.get_h();
                self.set_flag_z((value & (1 << 2)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x55 => { 
                // flags  !rbit 0 1 -
                let value = self.get_l();
                self.set_flag_z((value & (1 << 2)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x56 => { 
                // flags  !rbit 0 1 -
                let value = self.get_addr(mmu, self.hl);
                self.set_flag_z((value & (1 << 2)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x57 => { 
                // flags  !rbit 0 1 -
                let value = self.get_a();
                self.set_flag_z((value & (1 << 2)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x58 => { // Bit 3
                // flags  !rbit 0 1 -
                let value = self.get_b();
                self.set_flag_z((value & (1 << 3)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x59 => { 
                // flags  !rbit 0 1 -
                let value = self.get_c();
                self.set_flag_z((value & (1 << 3)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x5A => { 
                // flags  !rbit 0 1 -
                let value = self.get_d();
                self.set_flag_z((value & (1 << 3)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x5B => { 
                // flags  !rbit 0 1 -
                let value = self.get_e();
                self.set_flag_z((value & (1 << 3)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x5C => { 
                // flags  !rbit 0 1 -
                let value = self.get_h();
                self.set_flag_z((value & (1 << 3)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x5D => { 
                // flags  !rbit 0 1 -
                let value = self.get_l();
                self.set_flag_z((value & (1 << 3)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x5E => { 
                // flags  !rbit 0 1 -
                let value = self.get_addr(mmu, self.hl);
                self.set_flag_z((value & (1 << 3)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x5F => { 
                // flags  !rbit 0 1 -
                let value = self.get_a();
                self.set_flag_z((value & (1 << 3)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x60 => { // Bit 4
                // flags  !rbit 0 1 -
                let value = self.get_b();
                self.set_flag_z((value & (1 << 4)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x61 => { 
                // flags  !rbit 0 1 -
                let value = self.get_c();
                self.set_flag_z((value & (1 << 4)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x62 => { 
                // flags  !rbit 0 1 -
                let value = self.get_d();
                self.set_flag_z((value & (1 << 4)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x63 => { 
                // flags  !rbit 0 1 -
                let value = self.get_e();
                self.set_flag_z((value & (1 << 4)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x64 => { 
                // flags  !rbit 0 1 -
                let value = self.get_h();
                self.set_flag_z((value & (1 << 4)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x65 => { 
                // flags  !rbit 0 1 -
                let value = self.get_l();
                self.set_flag_z((value & (1 << 4)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x66 => { 
                // flags  !rbit 0 1 -
                let value = self.get_addr(mmu, self.hl);
                self.set_flag_z((value & (1 << 4)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x67 => { 
                // flags  !rbit 0 1 -
                let value = self.get_a();
                self.set_flag_z((value & (1 << 4)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x68 => { // Bit 5
                // flags  !rbit 0 1 -
                let value = self.get_b();
                self.set_flag_z((value & (1 << 5)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x69 => { 
                // flags  !rbit 0 1 -
                let value = self.get_c();
                self.set_flag_z((value & (1 << 5)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x6A => { 
                // flags  !rbit 0 1 -
                let value = self.get_d();
                self.set_flag_z((value & (1 << 5)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x6B => { 
                // flags  !rbit 0 1 -
                let value = self.get_e();
                self.set_flag_z((value & (1 << 5)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x6C => { 
                // flags  !rbit 0 1 -
                let value = self.get_h();
                self.set_flag_z((value & (1 << 5)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x6D => { 
                // flags  !rbit 0 1 -
                let value = self.get_l();
                self.set_flag_z((value & (1 << 5)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x6E => { 
                // flags  !rbit 0 1 -
                let value = self.get_addr(mmu, self.hl);
                self.set_flag_z((value & (1 << 5)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x6F => { 
                // flags  !rbit 0 1 -
                let value = self.get_a();
                self.set_flag_z((value & (1 << 5)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
             0x70 => { // Bit 6
                // flags  !rbit 0 1 -
                let value = self.get_b();
                self.set_flag_z((value & (1 << 6)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x71 => { 
                // flags  !rbit 0 1 -
                let value = self.get_c();
                self.set_flag_z((value & (1 << 6)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x72 => { 
                // flags  !rbit 0 1 -
                let value = self.get_d();
                self.set_flag_z((value & (1 << 6)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x73 => { 
                // flags  !rbit 0 1 -
                let value = self.get_e();
                self.set_flag_z((value & (1 << 6)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x74 => { 
                // flags  !rbit 0 1 -
                let value = self.get_h();
                self.set_flag_z((value & (1 << 6)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x75 => { 
                // flags  !rbit 0 1 -
                let value = self.get_l();
                self.set_flag_z((value & (1 << 6)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x76 => { 
                // flags  !rbit 0 1 -
                let value = self.get_addr(mmu, self.hl);
                self.set_flag_z((value & (1 << 6)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x77 => { 
                // flags  !rbit 0 1 -
                let value = self.get_a();
                self.set_flag_z((value & (1 << 6)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x78 => { // Bit 7
                // flags  !rbit 0 1 -
                let value = self.get_b();
                self.set_flag_z((value & (1 << 7)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x79 => { 
                // flags  !rbit 0 1 -
                let value = self.get_c();
                self.set_flag_z((value & (1 << 7)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x7A => { 
                // flags  !rbit 0 1 -
                let value = self.get_d();
                self.set_flag_z((value & (1 << 7)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x7B => { 
                // flags  !rbit 0 1 -
                let value = self.get_e();
                self.set_flag_z((value & (1 << 7)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x7C => { 
                // flags  !rbit 0 1 -
                let value = self.get_h();
                self.set_flag_z((value & (1 << 7)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x7D => { 
                // flags  !rbit 0 1 -
                let value = self.get_l();
                self.set_flag_z((value & (1 << 7)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x7E => { 
                // flags  !rbit 0 1 -
                let value = self.get_addr(mmu, self.hl);
                self.set_flag_z((value & (1 << 7)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x7F => { 
                // flags  !rbit 0 1 -
                let value = self.get_a();
                self.set_flag_z((value & (1 << 7)) == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
            },
            0x80 => { // RES 0
                let value = self.get_b() & !(1 << 0);
                self.set_b(value);
            },
            0x81 => { 
                let value = self.get_c() & !(1 << 0);
                self.set_c(value);
            },
            0x82 => { 
                let value = self.get_d() & !(1 << 0);
                self.set_d(value);
            },
            0x83 => { 
                let value = self.get_e() & !(1 << 0);
                self.set_e(value);
            },
            0x84 => { 
                let value = self.get_h() & !(1 << 0);
                self.set_h(value);
            },
            0x85 => { 
                let value = self.get_l() & !(1 << 0);
                self.set_l(value);
            },
            0x86 => { 
                let value = self.get_addr(mmu, self.hl) & !(1 << 0);
                self.set_addr(mmu, self.hl, value);
            },
            0x87 => { 
                let value = self.get_a() & !(1 << 0);
                self.set_a(value);
            },
            0x88 => { // RES 1
                let value = self.get_b() & !(1 << 1);
                self.set_b(value);
            },
            0x89 => { 
                let value = self.get_c() & !(1 << 1);
                self.set_c(value);
            },
            0x8A => { 
                let value = self.get_d() & !(1 << 1);
                self.set_d(value);
            },
            0x8B => { 
                let value = self.get_e() & !(1 << 1);
                self.set_e(value);
            },
            0x8C => { 
                let value = self.get_h() & !(1 << 1);
                self.set_h(value);
            },
            0x8D => { 
                let value = self.get_l() & !(1 << 1);
                self.set_l(value);
            },
            0x8E => { 
                let value = self.get_addr(mmu, self.hl) & !(1 << 1);
                self.set_addr(mmu, self.hl, value);
            },
            0x8F => { 
                let value = self.get_a() & !(1 << 1);
                self.set_a(value);
            },
            0x90 => { // RES 2
                let value = self.get_b() & !(1 << 2);
                self.set_b(value);
            },
            0x91 => { 
                let value = self.get_c() & !(1 << 2);
                self.set_c(value);
            },
            0x92 => { 
                let value = self.get_d() & !(1 << 2);
                self.set_d(value);
            },
            0x93 => { 
                let value = self.get_e() & !(1 << 2);
                self.set_e(value);
            },
            0x94 => { 
                let value = self.get_h() & !(1 << 2);
                self.set_h(value);
            },
            0x95 => { 
                let value = self.get_l() & !(1 << 2);
                self.set_l(value);
            },
            0x96 => { 
                let value = self.get_addr(mmu, self.hl) & !(1 << 2);
                self.set_addr(mmu, self.hl, value);
            },
            0x97 => { 
                let value = self.get_a() & !(1 << 2);
                self.set_a(value);
            },
            0x98 => { // RES 3
                let value = self.get_b() & !(1 << 3);
                self.set_b(value);
            },
            0x99 => { 
                let value = self.get_c() & !(1 << 3);
                self.set_c(value);
            },
            0x9A => { 
                let value = self.get_d() & !(1 << 3);
                self.set_d(value);
            },
            0x9B => { 
                let value = self.get_e() & !(1 << 3);
                self.set_e(value);
            },
            0x9C => { 
                let value = self.get_h() & !(1 << 3);
                self.set_h(value);
            },
            0x9D => { 
                let value = self.get_l() & !(1 << 3);
                self.set_l(value);
            },
            0x9E => { 
                let value = self.get_addr(mmu, self.hl) & !(1 << 3);
                self.set_addr(mmu, self.hl, value);
            },
            0x9F => { 
                let value = self.get_a() & !(1 << 3);
                self.set_a(value);
            },
            0xA0 => { // RES 4
                let value = self.get_b() & !(1 << 4);
                self.set_b(value);
            },
            0xA1 => { 
                let value = self.get_c() & !(1 << 4);
                self.set_c(value);
            },
            0xA2 => { 
                let value = self.get_d() & !(1 << 4);
                self.set_d(value);
            },
            0xA3 => { 
                let value = self.get_e() & !(1 << 4);
                self.set_e(value);
            },
            0xA4 => { 
                let value = self.get_h() & !(1 << 4);
                self.set_h(value);
            },
            0xA5 => { 
                let value = self.get_l() & !(1 << 4);
                self.set_l(value);
            },
            0xA6 => { 
                let value = self.get_addr(mmu, self.hl) & !(1 << 4);
                self.set_addr(mmu, self.hl, value);
            },
            0xA7 => { 
                let value = self.get_a() & !(1 << 4);
                self.set_a(value);
            },
            0xA8 => { // RES 5
                let value = self.get_b() & !(1 << 5);
                self.set_b(value);
            },
            0xA9 => { 
                let value = self.get_c() & !(1 << 5);
                self.set_c(value);
            },
            0xAA => { 
                let value = self.get_d() & !(1 << 5);
                self.set_d(value);
            },
            0xAB => { 
                let value = self.get_e() & !(1 << 5);
                self.set_e(value);
            },
            0xAC => { 
                let value = self.get_h() & !(1 << 5);
                self.set_h(value);
            },
            0xAD => { 
                let value = self.get_l() & !(1 << 5);
                self.set_l(value);
            },
            0xAE => { 
                let value = self.get_addr(mmu, self.hl) & !(1 << 5);
                self.set_addr(mmu, self.hl, value);
            },
            0xAF => { 
                let value = self.get_a() & !(1 << 5);
                self.set_a(value);
            },
            0xB0 => { // RES 6
                let value = self.get_b() & !(1 << 6);
                self.set_b(value);
            },
            0xB1 => { 
                let value = self.get_c() & !(1 << 6);
                self.set_c(value);
            },
            0xB2 => { 
                let value = self.get_d() & !(1 << 6);
                self.set_d(value);
            },
            0xB3 => { 
                let value = self.get_e() & !(1 << 6);
                self.set_e(value);
            },
            0xB4 => { 
                let value = self.get_h() & !(1 << 6);
                self.set_h(value);
            },
            0xB5 => { 
                let value = self.get_l() & !(1 << 6);
                self.set_l(value);
            },
            0xB6 => { 
                let value = self.get_addr(mmu, self.hl) & !(1 << 6);
                self.set_addr(mmu, self.hl, value);
            },
            0xB7 => { 
                let value = self.get_a() & !(1 << 6);
                self.set_a(value);
            },
            0xB8 => { // RES 7
                let value = self.get_b() & !(1 << 7);
                self.set_b(value);
            },
            0xB9 => { 
                let value = self.get_c() & !(1 << 7);
                self.set_c(value);
            },
            0xBA => { 
                let value = self.get_d() & !(1 << 7);
                self.set_d(value);
            },
            0xBB => { 
                let value = self.get_e() & !(1 << 7);
                self.set_e(value);
            },
            0xBC => { 
                let value = self.get_h() & !(1 << 7);
                self.set_h(value);
            },
            0xBD => { 
                let value = self.get_l() & !(1 << 7);
                self.set_l(value);
            },
            0xBE => { 
                let value = self.get_addr(mmu, self.hl) & !(1 << 7);
                self.set_addr(mmu, self.hl, value);
            },
            0xBF => { 
                let value = self.get_a() & !(1 << 7);
                self.set_a(value);
            },
            0xC0 => { // SET 0
                let value = self.get_b() | (1 << 0);
                self.set_b(value);
            },
            0xC1 => { 
                let value = self.get_c() | (1 << 0);
                self.set_c(value);
            },
            0xC2 => { 
                let value = self.get_d() | (1 << 0);
                self.set_d(value);
            },
            0xC3 => { 
                let value = self.get_e() | (1 << 0);
                self.set_e(value);
            },
            0xC4 => { 
                let value = self.get_h() | (1 << 0);
                self.set_h(value);
            },
            0xC5 => { 
                let value = self.get_l() | (1 << 0);
                self.set_l(value);
            },
            0xC6 => { 
                let value = self.get_addr(mmu, self.hl) | (1 << 0);
                self.set_addr(mmu, self.hl, value);
            },
            0xC7 => { 
                let value = self.get_a() | (1 << 0);
                self.set_a(value);
            },
            0xC8 => { // SET 1
                let value = self.get_b() | (1 << 1);
                self.set_b(value);
            },
            0xC9 => { 
                let value = self.get_c() | (1 << 1);
                self.set_c(value);
            },
            0xCA => { 
                let value = self.get_d() | (1 << 1);
                self.set_d(value);
            },
            0xCB => { 
                let value = self.get_e() | (1 << 1);
                self.set_e(value);
            },
            0xCC => { 
                let value = self.get_h() | (1 << 1);
                self.set_h(value);
            },
            0xCD => { 
                let value = self.get_l() | (1 << 1);
                self.set_l(value);
            },
            0xCE => { 
                let value = self.get_addr(mmu, self.hl) | (1 << 1);
                self.set_addr(mmu, self.hl, value);
            },
            0xCF => { 
                let value = self.get_a() | (1 << 1);
                self.set_a(value);
            },
            0xD0 => { // SET 2
                let value = self.get_b() | (1 << 2);
                self.set_b(value);
            },
            0xD1 => { 
                let value = self.get_c() | (1 << 2);
                self.set_c(value);
            },
            0xD2 => { 
                let value = self.get_d() | (1 << 2);
                self.set_d(value);
            },
            0xD3 => { 
                let value = self.get_e() | (1 << 2);
                self.set_e(value);
            },
            0xD4 => { 
                let value = self.get_h() | (1 << 2);
                self.set_h(value);
            },
            0xD5 => { 
                let value = self.get_l() | (1 << 2);
                self.set_l(value);
            },
            0xD6 => { 
                let value = self.get_addr(mmu, self.hl) | (1 << 2);
                self.set_addr(mmu, self.hl, value);
            },
            0xD7 => { 
                let value = self.get_a() | (1 << 2);
                self.set_a(value);
            },
            0xD8 => { // SET 3
                let value = self.get_b() | (1 << 3);
                self.set_b(value);
            },
            0xD9 => { 
                let value = self.get_c() | (1 << 3);
                self.set_c(value);
            },
            0xDA => { 
                let value = self.get_d() | (1 << 3);
                self.set_d(value);
            },
            0xDB => { 
                let value = self.get_e() | (1 << 3);
                self.set_e(value);
            },
            0xDC => { 
                let value = self.get_h() | (1 << 3);
                self.set_h(value);
            },
            0xDD => { 
                let value = self.get_l() | (1 << 3);
                self.set_l(value);
            },
            0xDE => { 
                let value = self.get_addr(mmu, self.hl) | (1 << 3);
                self.set_addr(mmu, self.hl, value);
            },
            0xDF => { 
                let value = self.get_a() | (1 << 3);
                self.set_a(value);
            },
            0xE0 => { // SET 4
                let value = self.get_b() | (1 << 4);
                self.set_b(value);
            },
            0xE1 => { 
                let value = self.get_c() | (1 << 4);
                self.set_c(value);
            },
            0xE2 => { 
                let value = self.get_d() | (1 << 4);
                self.set_d(value);
            },
            0xE3 => { 
                let value = self.get_e() | (1 << 4);
                self.set_e(value);
            },
            0xE4 => { 
                let value = self.get_h() | (1 << 4);
                self.set_h(value);
            },
            0xE5 => { 
                let value = self.get_l() | (1 << 4);
                self.set_l(value);
            },
            0xE6 => { 
                let value = self.get_addr(mmu, self.hl) | (1 << 4);
                self.set_addr(mmu, self.hl, value);
            },
            0xE7 => { 
                let value = self.get_a() | (1 << 4);
                self.set_a(value);
            },
            0xE8 => { // SET 5
                let value = self.get_b() | (1 << 5);
                self.set_b(value);
            },
            0xE9 => { 
                let value = self.get_c() | (1 << 5);
                self.set_c(value);
            },
            0xEA => { 
                let value = self.get_d() | (1 << 5);
                self.set_d(value);
            },
            0xEB => { 
                let value = self.get_e() | (1 << 5);
                self.set_e(value);
            },
            0xEC => { 
                let value = self.get_h() | (1 << 5);
                self.set_h(value);
            },
            0xED => { 
                let value = self.get_l() | (1 << 5);
                self.set_l(value);
            },
            0xEE => { 
                let value = self.get_addr(mmu, self.hl) | (1 << 5);
                self.set_addr(mmu, self.hl, value);
            },
            0xEF => { 
                let value = self.get_a() | (1 << 5);
                self.set_a(value);
            },
            0xF0 => { // SET 6
                let value = self.get_b() | (1 << 6);
                self.set_b(value);
            },
            0xF1 => { 
                let value = self.get_c() | (1 << 6);
                self.set_c(value);
            },
            0xF2 => { 
                let value = self.get_d() | (1 << 6);
                self.set_d(value);
            },
            0xF3 => { 
                let value = self.get_e() | (1 << 6);
                self.set_e(value);
            },
            0xF4 => { 
                let value = self.get_h() | (1 << 6);
                self.set_h(value);
            },
            0xF5 => { 
                let value = self.get_l() | (1 << 6);
                self.set_l(value);
            },
            0xF6 => { 
                let value = self.get_addr(mmu, self.hl) | (1 << 6);
                self.set_addr(mmu, self.hl, value);
            },
            0xF7 => { 
                let value = self.get_a() | (1 << 6);
                self.set_a(value);
            },
            0xF8 => { // SET 7
                let value = self.get_b() | (1 << 7);
                self.set_b(value);
            },
            0xF9 => { 
                let value = self.get_c() | (1 << 7);
                self.set_c(value);
            },
            0xFA => { 
                let value = self.get_d() | (1 << 7);
                self.set_d(value);
            },
            0xFB => { 
                let value = self.get_e() | (1 << 7);
                self.set_e(value);
            },
            0xFC => { 
                let value = self.get_h() | (1 << 7);
                self.set_h(value);
            },
            0xFD => { 
                let value = self.get_l() | (1 << 7);
                self.set_l(value);
            },
            0xFE => { 
                let value = self.get_addr(mmu, self.hl) | (1 << 7);
                self.set_addr(mmu, self.hl, value);
            },
            0xFF => { 
                let value = self.get_a() | (1 << 7);
                self.set_a(value);
            },

            
           _ => {panic!("Unimplemented opcode_cb 0x{:02X}", opcode);} 
            
        }

    }

}
