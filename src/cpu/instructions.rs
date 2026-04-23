use super::CPU;
use crate::memory::MMU;

#[derive(Copy, Clone, Debug)]
pub enum Reg8 {A, B, C, D, E, H, L }
#[derive(Copy, Clone, Debug)]
#[allow(non_camel_case_types, dead_code)]
pub enum Reg16 { AF, BC, DE, HL, SP, SP_PLUS_S8, HL_ADD, HL_SUB}

#[derive(Copy, Clone, Debug)]
#[allow(non_camel_case_types)]
pub enum Operand {
    R8(Reg8),
    R16(Reg16),
    D8, S8, D16, 
    AddrHL, AddrHL_INC, AddrHL_DEC,
    RefA8, // LD (a8) // Direct valye
    RefA16, // LD (d16) // Direct value
    Ref8(Reg8),
    Ref16(Reg16), 
}
#[derive(Copy, Clone, Debug)]
#[allow(non_camel_case_types)]
pub enum JumpType {
    JR_S8, JR_Z_S8, JR_C_S8, JR_NZ_S8, JR_NC_S8,

    JP_HL, JP_A16, JP_Z_A16, JP_NZ_A16, JP_C_A16, JP_NC_A16,

    RET, RETI, RET_NZ, RET_NC, RET_Z, RET_C,

    CALL_A16, CALL_Z_A16, CALL_NZ_A16, CALL_C_A16, CALL_NC_A16,
}

use Reg8::*;
use Reg16::*;
use Operand::*;
use JumpType::*;



pub(super) struct Instruction {
    pub name: &'static str,
    pub bytes: u16,
    pub cycles: u16,
}



pub(super) const OPCODES: [Instruction; 256] = [
    Instruction {name: "NOP", bytes: 1, cycles: 1},       // 0x0
    Instruction {name: "LD BC, d16", bytes: 3, cycles: 3}, // 0x01
    Instruction {name: "LD (BC), A", bytes: 1, cycles: 2}, // 0x02
    Instruction {name: "INC BC", bytes: 1, cycles: 2}, // 0x03
    Instruction {name: "INC B", bytes: 1, cycles: 1}, // 0x04
    Instruction {name: "DEC B", bytes: 1, cycles: 1}, // 0x05
    Instruction {name: "LD B, d8", bytes: 2, cycles: 2}, // 0x06
    Instruction {name: "RLCA", bytes: 1, cycles: 1}, // 0x07
    Instruction {name: "LD(a16), SP", bytes: 3, cycles: 5}, // 0x08
    Instruction {name: "ADD HL, BC", bytes: 1, cycles: 2}, // 0x09
    Instruction {name: "LD A, (BC)", bytes: 1, cycles: 2}, // 0x0A
    Instruction {name: "DEC BC", bytes: 1, cycles: 2}, // 0x0B
    Instruction {name: "INC C", bytes: 1, cycles: 1}, // 0x0C
    Instruction {name: "DEC C", bytes: 1, cycles: 1}, // 0x0D
    Instruction {name: "LD C, d8", bytes: 2, cycles: 2}, // 0x0E
    Instruction {name: "RRCA", bytes: 1, cycles: 1}, // 0x0F
    Instruction {name: "STOP", bytes: 2, cycles: 1}, // 0x10
    Instruction {name: "LD DE, d16", bytes: 3, cycles: 3}, // 0x11
    Instruction {name: "LD (DE), A", bytes: 1, cycles: 2}, // 0x12
    Instruction {name: "INC DE", bytes: 1, cycles: 2}, // 0x13
    Instruction {name: "INC D", bytes: 1, cycles: 1}, // 0x14
    Instruction {name: "DEC D", bytes: 1, cycles: 1}, // 0x15
    Instruction {name: "LD D, d8", bytes: 2, cycles: 2}, // 0x16
    Instruction {name: "RLA", bytes: 1, cycles: 1}, // 0x17
    Instruction {name: "JR s8", bytes: 2, cycles: 3}, // 0x18
    Instruction {name: "ADD HL, DE", bytes: 1, cycles: 2}, // 0x19
    Instruction {name: "LD A, (DE)", bytes: 1, cycles: 2}, // 0x1A
    Instruction {name: "DEC DE", bytes: 1, cycles: 2}, // 0x1B
    Instruction {name: "INC E", bytes: 1, cycles: 1}, // 0x1C
    Instruction {name: "DEC E", bytes: 1, cycles: 1}, // 0x1D
    Instruction {name: "LD E, d8", bytes: 2, cycles: 2}, // 0x1E
    Instruction {name: "RRA", bytes: 1, cycles: 1}, // 0x1F
    Instruction {name: "JR NZ, s8", bytes: 2, cycles: 3}, // 0x20
    Instruction {name: "LD HL, d16", bytes: 3, cycles: 3}, // 0x21
    Instruction {name: "LD (HL+), A", bytes: 1, cycles: 2}, // 0x22
    Instruction {name: "INC HL", bytes: 1, cycles: 2}, // 0x23
    Instruction {name: "INC H", bytes: 1, cycles: 1}, // 0x24
    Instruction {name: "DEC H", bytes: 1, cycles: 1}, // 0x25
    Instruction {name: "LD H, d8", bytes: 2, cycles: 2}, // 0x26
    Instruction {name: "DAA", bytes: 1, cycles: 1}, // 0x27
    Instruction {name: "JR Z, s8", bytes: 2, cycles: 3}, // 0x28
    Instruction {name: "ADD HL, HL", bytes: 1, cycles: 2}, // 0x29
    Instruction {name: "LD A, (HL+)", bytes: 1, cycles: 2}, // 0x2A
    Instruction {name: "DEC HL", bytes: 1, cycles: 2}, // 0x2B
    Instruction {name: "INC L", bytes: 1, cycles: 1}, // 0x2C
    Instruction {name: "DEC L", bytes: 1, cycles: 1}, // 0x2D
    Instruction {name: "LD L, d8", bytes: 2, cycles: 2}, // 0x2E
    Instruction {name: "CPL", bytes: 1, cycles: 1}, // 0x2F
    Instruction {name: "JR NC, s8", bytes: 2, cycles: 3}, // 0x30
    Instruction {name: "LD SP, d16", bytes: 3, cycles: 3}, // 0x31
    Instruction {name: "LD (HL-), A", bytes: 1, cycles: 2}, // 0x32
    Instruction {name: "INC SP", bytes: 1, cycles: 2}, // 0x33
    Instruction {name: "INC (HL)", bytes: 1, cycles: 3}, // 0x34
    Instruction {name: "DEC (HL)", bytes: 1, cycles: 3}, // 0x35
    Instruction {name: "LD (HL), d8", bytes: 2, cycles: 3}, // 0x36
    Instruction {name: "SCF", bytes: 1, cycles: 1}, // 0x37
    Instruction {name: "JR C, s8", bytes: 2, cycles: 3}, // 0x38
    Instruction {name: "ADD HL, SP", bytes: 1, cycles: 2}, // 0x39
    Instruction {name: "LD A, (HL-)", bytes: 1, cycles: 2}, // 0x3A
    Instruction {name: "DEC SP", bytes: 1, cycles: 2}, // 0x3B
    Instruction {name: "INC A", bytes: 1, cycles: 1}, // 0x3C
    Instruction {name: "DEC A", bytes: 1, cycles: 1}, // 0x3D
    Instruction {name: "LD A, d8", bytes: 2, cycles: 2}, // 0x3E
    Instruction {name: "CCF", bytes: 1, cycles: 1}, // 0x3F
    Instruction {name: "LD B, B", bytes: 1, cycles: 1}, // 0x40
    Instruction {name: "LD B, C", bytes: 1, cycles: 1}, // 0x41
    Instruction {name: "LD B, D", bytes: 1, cycles: 1}, // 0x42
    Instruction {name: "LD B, E", bytes: 1, cycles: 1}, // 0x43
    Instruction {name: "LD B, H", bytes: 1, cycles: 1}, // 0x44
    Instruction {name: "LD B, L", bytes: 1, cycles: 1}, // 0x45
    Instruction {name: "LD B, (HL)", bytes: 1, cycles: 2}, // 0x46
    Instruction {name: "LD B, A", bytes: 1, cycles: 1}, // 0x47
    Instruction {name: "LD C, B", bytes: 1, cycles: 1}, // 0x48
    Instruction {name: "LD C, C", bytes: 1, cycles: 1}, // 0x49
    Instruction {name: "LD C, D", bytes: 1, cycles: 1}, // 0x4A
    Instruction {name: "LD C, E", bytes: 1, cycles: 1}, // 0x4B
    Instruction {name: "LD C, H", bytes: 1, cycles: 1}, // 0x4C
    Instruction {name: "LD C, L", bytes: 1, cycles: 1}, // 0x4D
    Instruction {name: "LD C, (HL)", bytes: 1, cycles: 2}, // 0x4E
    Instruction {name: "LD C, A", bytes: 1, cycles: 1}, // 0x4F
    Instruction {name: "LD D, B", bytes: 1, cycles: 1}, // 0x50
    Instruction {name: "LD D, C", bytes: 1, cycles: 1}, // 0x51
    Instruction {name: "LD D, D", bytes: 1, cycles: 1}, // 0x52
    Instruction {name: "LD D, E", bytes: 1, cycles: 1}, // 0x53
    Instruction {name: "LD D, H", bytes: 1, cycles: 1}, // 0x54
    Instruction {name: "LD D, L", bytes: 1, cycles: 1}, // 0x55
    Instruction {name: "LD D, (HL)", bytes: 1, cycles: 2}, // 0x56
    Instruction {name: "LD D, A", bytes: 1, cycles: 1}, // 0x57
    Instruction {name: "LD E, B", bytes: 1, cycles: 1}, // 0x58
    Instruction {name: "LD E, C", bytes: 1, cycles: 1}, // 0x59
    Instruction {name: "LD E, D", bytes: 1, cycles: 1}, // 0x5A
    Instruction {name: "LD E, E", bytes: 1, cycles: 1}, // 0x5B
    Instruction {name: "LD E, H", bytes: 1, cycles: 1}, // 0x5C
    Instruction {name: "LD E, L", bytes: 1, cycles: 1}, // 0x5D
    Instruction {name: "LD E, (HL)", bytes: 1, cycles: 2}, // 0x5E
    Instruction {name: "LD E, A", bytes: 1, cycles: 1}, // 0x5F
    Instruction {name: "LD H, B", bytes: 1, cycles: 1}, // 0x60
    Instruction {name: "LD H, C", bytes: 1, cycles: 1}, // 0x61
    Instruction {name: "LD H, D", bytes: 1, cycles: 1}, // 0x62
    Instruction {name: "LD H, E", bytes: 1, cycles: 1}, // 0x63
    Instruction {name: "LD H, H", bytes: 1, cycles: 1}, // 0x64
    Instruction {name: "LD H, L", bytes: 1, cycles: 1}, // 0x65
    Instruction {name: "LD H, (HL)", bytes: 1, cycles: 2}, // 0x66
    Instruction {name: "LD H, A", bytes: 1, cycles: 1}, // 0x67
    Instruction {name: "LD L, B", bytes: 1, cycles: 1}, // 0x68
    Instruction {name: "LD L, C", bytes: 1, cycles: 1}, // 0x69
    Instruction {name: "LD L, D", bytes: 1, cycles: 1}, // 0x6A
    Instruction {name: "LD L, E", bytes: 1, cycles: 1}, // 0x6B
    Instruction {name: "LD L, H", bytes: 1, cycles: 1}, // 0x6C
    Instruction {name: "LD L, L", bytes: 1, cycles: 1}, // 0x6D
    Instruction {name: "LD L, (HL)", bytes: 1, cycles: 2}, // 0x6E
    Instruction {name: "LD L, A", bytes: 1, cycles: 1}, // 0x6F
    Instruction {name: "LD (HL), B", bytes: 1, cycles: 2}, // 0x70
    Instruction {name: "LD (HL), C", bytes: 1, cycles: 2}, // 0x71
    Instruction {name: "LD (HL), D", bytes: 1, cycles: 2}, // 0x72
    Instruction {name: "LD (HL), E", bytes: 1, cycles: 2}, // 0x73
    Instruction {name: "LD (HL), H", bytes: 1, cycles: 2}, // 0x74
    Instruction {name: "LD (HL), L", bytes: 1, cycles: 2}, // 0x75
    Instruction {name: "HALT", bytes: 1, cycles: 1}, // 0x76
    Instruction {name: "LD (HL), A", bytes: 1, cycles: 2}, // 0x77
    Instruction {name: "LD A, B", bytes: 1, cycles: 1}, // 0x78
    Instruction {name: "LD A, C", bytes: 1, cycles: 1}, // 0x79
    Instruction {name: "LD A, D", bytes: 1, cycles: 1}, // 0x7A
    Instruction {name: "LD A, E", bytes: 1, cycles: 1}, // 0x7B
    Instruction {name: "LD A, H", bytes: 1, cycles: 1}, // 0x7C
    Instruction {name: "LD A, L", bytes: 1, cycles: 1}, // 0x7D
    Instruction {name: "LD A, (HL)", bytes: 1, cycles: 2}, // 0x7E
    Instruction {name: "LD A, A", bytes: 1, cycles: 1}, // 0x7F
    Instruction {name: "ADD A, B", bytes: 1, cycles: 1}, // 0x80
    Instruction {name: "ADD A, C", bytes: 1, cycles: 1}, // 0x81
    Instruction {name: "ADD A, D", bytes: 1, cycles: 1}, // 0x82
    Instruction {name: "ADD A, E", bytes: 1, cycles: 1}, // 0x83
    Instruction {name: "ADD A, H", bytes: 1, cycles: 1}, // 0x84
    Instruction {name: "ADD A, L", bytes: 1, cycles: 1}, // 0x85
    Instruction {name: "ADD A, (HL)", bytes: 1, cycles: 2}, // 0x86
    Instruction {name: "ADD A, A", bytes: 1, cycles: 1}, // 0x87
    Instruction {name: "ADC A, B", bytes: 1, cycles: 1}, // 0x88
    Instruction {name: "ADC A, C", bytes: 1, cycles: 1}, // 0x89
    Instruction {name: "ADC A, D", bytes: 1, cycles: 1}, // 0x8A
    Instruction {name: "ADC A, E", bytes: 1, cycles: 1}, // 0x8B
    Instruction {name: "ADC A, H", bytes: 1, cycles: 1}, // 0x8C
    Instruction {name: "ADC A, L", bytes: 1, cycles: 1}, // 0x8D
    Instruction {name: "ADC A, (HL)", bytes: 1, cycles: 2}, // 0x8E
    Instruction {name: "ADC A, A", bytes: 1, cycles: 1}, // 0x8F
    Instruction {name: "SUB B", bytes: 1, cycles: 1}, // 0x90
    Instruction {name: "SUB C", bytes: 1, cycles: 1}, // 0x91
    Instruction {name: "SUB D", bytes: 1, cycles: 1}, // 0x92
    Instruction {name: "SUB E", bytes: 1, cycles: 1}, // 0x93
    Instruction {name: "SUB H", bytes: 1, cycles: 1}, // 0x94
    Instruction {name: "SUB L", bytes: 1, cycles: 1}, // 0x95
    Instruction {name: "SUB (HL)", bytes: 1, cycles: 2}, // 0x96
    Instruction {name: "SUB A", bytes: 1, cycles: 1}, // 0x97
    Instruction {name: "SBC A, B", bytes: 1, cycles: 1}, // 0x98
    Instruction {name: "SBC A, C", bytes: 1, cycles: 1}, // 0x99
    Instruction {name: "SBC A, D", bytes: 1, cycles: 1}, // 0x9A
    Instruction {name: "SBC A, E", bytes: 1, cycles: 1}, // 0x9B
    Instruction {name: "SBC A, H", bytes: 1, cycles: 1}, // 0x9C
    Instruction {name: "SBC A, L", bytes: 1, cycles: 1}, // 0x9D
    Instruction {name: "SBC A, (HL)", bytes: 1, cycles: 2}, // 0x9E
    Instruction {name: "SBC A, A", bytes: 1, cycles: 1}, // 0x9F
    Instruction {name: "AND B", bytes: 1, cycles: 1}, // 0xA0
    Instruction {name: "AND C", bytes: 1, cycles: 1}, // 0xA1
    Instruction {name: "AND D", bytes: 1, cycles: 1}, // 0xA2
    Instruction {name: "AND E", bytes: 1, cycles: 1}, // 0xA3
    Instruction {name: "AND H", bytes: 1, cycles: 1}, // 0xA4
    Instruction {name: "AND L", bytes: 1, cycles: 1}, // 0xA5
    Instruction {name: "AND (HL)", bytes: 1, cycles: 2}, // 0xA6
    Instruction {name: "AND A", bytes: 1, cycles: 1}, // 0xA7
    Instruction {name: "XOR B", bytes: 1, cycles: 1}, // 0xA8
    Instruction {name: "XOR C", bytes: 1, cycles: 1}, // 0xA9
    Instruction {name: "XOR D", bytes: 1, cycles: 1}, // 0xAA
    Instruction {name: "XOR E", bytes: 1, cycles: 1}, // 0xAB
    Instruction {name: "XOR H", bytes: 1, cycles: 1}, // 0xAC
    Instruction {name: "XOR L", bytes: 1, cycles: 1}, // 0xAD
    Instruction {name: "XOR (HL)", bytes: 1, cycles: 2}, // 0xAE
    Instruction {name: "XOR A", bytes: 1, cycles: 1}, // 0xAF
    Instruction {name: "OR B", bytes: 1, cycles: 1}, // 0xB0
    Instruction {name: "OR C", bytes: 1, cycles: 1}, // 0xB1
    Instruction {name: "OR D", bytes: 1, cycles: 1}, // 0xB2
    Instruction {name: "OR E", bytes: 1, cycles: 1}, // 0xB3
    Instruction {name: "OR H", bytes: 1, cycles: 1}, // 0xB4
    Instruction {name: "OR L", bytes: 1, cycles: 1}, // 0xB5
    Instruction {name: "OR (HL)", bytes: 1, cycles: 2}, // 0xB6
    Instruction {name: "OR A", bytes: 1, cycles: 1}, // 0xB7
    Instruction {name: "CP B", bytes: 1, cycles: 1}, // 0xB8
    Instruction {name: "CP C", bytes: 1, cycles: 1}, // 0xB9
    Instruction {name: "CP D", bytes: 1, cycles: 1}, // 0xBA
    Instruction {name: "CP E", bytes: 1, cycles: 1}, // 0xBB
    Instruction {name: "CP H", bytes: 1, cycles: 1}, // 0xBC
    Instruction {name: "CP L", bytes: 1, cycles: 1}, // 0xBD
    Instruction {name: "CP (HL)", bytes: 1, cycles: 2}, // 0xBE
    Instruction {name: "CP A", bytes: 1, cycles: 1}, // 0xBF
    Instruction {name: "RET NZ", bytes: 1, cycles: 5}, // 0xC0
    Instruction {name: "POP BC", bytes: 1, cycles: 3}, // 0xC1
    Instruction {name: "JP NZ, A16", bytes: 3, cycles: 4}, // 0xC2
    Instruction {name: "JP a16", bytes: 3, cycles: 4}, // 0xC3
    Instruction {name: "CALL NZ, a16", bytes: 3, cycles: 6}, // 0xC4
    Instruction {name: "PUSH BC", bytes: 1, cycles: 4}, // 0xC5
    Instruction {name: "ADD A, d8", bytes: 2, cycles: 2}, // 0xC6
    Instruction {name: "RST 0", bytes: 1, cycles: 4}, // 0xC7
    Instruction {name: "RET Z", bytes: 1, cycles: 5}, // 0xC8
    Instruction {name: "RET", bytes: 1, cycles: 4}, // 0xC9
    Instruction {name: "JP Z, a16", bytes: 3, cycles: 4}, // 0xCA
    Instruction {name: "CB", bytes: 0, cycles: 0}, // 0xCB
    Instruction {name: "CALL Z, a16", bytes: 3, cycles: 6}, // 0xCC
    Instruction {name: "CALL a16", bytes: 3, cycles: 6}, // 0xCD
    Instruction {name: "ADC A, d8", bytes: 2, cycles: 2}, // 0xCE
    Instruction {name: "RST 1", bytes: 1, cycles: 4}, // 0xCF
    Instruction {name: "RET NC", bytes: 1, cycles: 5}, // 0xD0
    Instruction {name: "POP DE", bytes: 1, cycles: 3}, // 0xD1
    Instruction {name: "JP NC, a16", bytes: 3, cycles: 4}, // 0xD2
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xD3
    Instruction {name: "CALL NC, a16", bytes: 3, cycles: 6}, // 0xD4
    Instruction {name: "PUSH DE", bytes: 1, cycles: 4}, // 0xD5
    Instruction {name: "SUB d8", bytes: 2, cycles: 2}, // 0xD6
    Instruction {name: "RST 2", bytes: 1, cycles: 4}, // 0xD7
    Instruction {name: "RET C", bytes: 1, cycles: 5}, // 0xD8
    Instruction {name: "RETI", bytes: 1, cycles: 4}, // 0xD9
    Instruction {name: "JP C, a16", bytes: 3, cycles: 4}, // 0xDA
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xDB
    Instruction {name: "CALL C, a16", bytes: 3, cycles: 6}, // 0xDC
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xDD
    Instruction {name: "SBC A, d8", bytes: 2, cycles: 2}, // 0xDE
    Instruction {name: "RST 3", bytes: 1, cycles: 4}, // 0xDF
    Instruction {name: "LD (a8), A", bytes: 2, cycles: 3}, // 0xE0
    Instruction {name: "POP HL", bytes: 1, cycles: 3}, // 0xE1
    Instruction {name: "LD (C), A", bytes: 1, cycles: 2}, // 0xE2
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xE3
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xE4
    Instruction {name: "PUSH HL", bytes: 1, cycles: 4}, // 0xE5
    Instruction {name: "AND d8", bytes: 2, cycles: 2}, // 0xE6
    Instruction {name: "RST 4", bytes: 1, cycles: 4}, // 0xE7
    Instruction {name: "ADD SP, s8", bytes: 2, cycles: 4}, // 0xE8
    Instruction {name: "JP HL", bytes: 1, cycles: 1}, // 0xE9
    Instruction {name: "LD (a16), A", bytes: 3, cycles: 4}, // 0xEA
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xEB
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xEC
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xED
    Instruction {name: "XOR d8", bytes: 2, cycles: 2}, // 0xEE
    Instruction {name: "RST 5", bytes: 1, cycles: 4}, // 0xEF
    Instruction {name: "LD A, (a8)", bytes: 2, cycles: 3}, // 0xF0
    Instruction {name: "POP AF", bytes: 1, cycles: 3}, // 0xF1
    Instruction {name: "LD A, (C)", bytes: 1, cycles: 2}, // 0xF2
    Instruction {name: "DI", bytes: 1, cycles: 1}, // 0xF3
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xF4
    Instruction {name: "PUSH AF", bytes: 1, cycles: 4}, // 0xF5
    Instruction {name: "OR d8", bytes: 2, cycles: 2}, // 0xF6
    Instruction {name: "RST 6", bytes: 1, cycles: 4}, // 0xF7
    Instruction {name: "LD HL, SP+s8", bytes: 2, cycles: 3}, // 0xF8
    Instruction {name: "LD SP, HL", bytes: 1, cycles: 2}, // 0xF9
    Instruction {name: "LD A, (a16)", bytes: 3, cycles: 4}, // 0xFA
    Instruction {name: "EI", bytes: 1, cycles: 1}, // 0xFB
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xFC
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xFD
    Instruction {name: "CP d8", bytes: 2, cycles: 2}, // 0xFE
    Instruction {name: "RST 7", bytes: 1, cycles: 4}, // 0xFF
];

pub(super) const OPCODES_CB: [Instruction; 256] = [
    Instruction {name: "RLC B", bytes: 2, cycles: 2}, // 0x00
    Instruction {name: "RLC C", bytes: 2, cycles: 2}, // 0x01
    Instruction {name: "RLC D", bytes: 2, cycles: 2}, // 0x02
    Instruction {name: "RLC E", bytes: 2, cycles: 2}, // 0x03
    Instruction {name: "RLC H", bytes: 2, cycles: 2}, // 0x04
    Instruction {name: "RLC L", bytes: 2, cycles: 2}, // 0x05
    Instruction {name: "RLC (HL)", bytes: 2, cycles: 4}, // 0x06
    Instruction {name: "RLC A", bytes: 2, cycles: 2}, // 0x07
    Instruction {name: "RRC B", bytes: 2, cycles: 2}, // 0x08
    Instruction {name: "RRC C", bytes: 2, cycles: 2}, // 0x09
    Instruction {name: "RRC D", bytes: 2, cycles: 2}, // 0x0A
    Instruction {name: "RRC E", bytes: 2, cycles: 2}, // 0x0B
    Instruction {name: "RRC H", bytes: 2, cycles: 2}, // 0x0C
    Instruction {name: "RRC L", bytes: 2, cycles: 2}, // 0x0D
    Instruction {name: "RRC (HL)", bytes: 2, cycles: 4}, // 0x0E
    Instruction {name: "RRC A", bytes: 2, cycles: 2}, // 0x0F
    Instruction {name: "RL B", bytes: 2, cycles: 2}, // 0x10
    Instruction {name: "RL C", bytes: 2, cycles: 2}, // 0x11
    Instruction {name: "RL D", bytes: 2, cycles: 2}, // 0x12
    Instruction {name: "RL E", bytes: 2, cycles: 2}, // 0x13
    Instruction {name: "RL H", bytes: 2, cycles: 2}, // 0x14
    Instruction {name: "RL L", bytes: 2, cycles: 2}, // 0x15
    Instruction {name: "RL (HL)", bytes: 2, cycles: 4}, // 0x16
    Instruction {name: "RL A", bytes: 2, cycles: 2}, // 0x17
    Instruction {name: "RR B", bytes: 2, cycles: 2}, // 0x18
    Instruction {name: "RR C", bytes: 2, cycles: 2}, // 0x19
    Instruction {name: "RR D", bytes: 2, cycles: 2}, // 0x1A
    Instruction {name: "RR E", bytes: 2, cycles: 2}, // 0x1B
    Instruction {name: "RR H", bytes: 2, cycles: 2}, // 0x1C
    Instruction {name: "RR L", bytes: 2, cycles: 2}, // 0x1D
    Instruction {name: "RR (HL)", bytes: 2, cycles: 4}, // 0x1E
    Instruction {name: "RR A", bytes: 2, cycles: 2}, // 0x1F
    Instruction {name: "SLA B", bytes: 2, cycles: 2}, // 0x20
    Instruction {name: "SLA C", bytes: 2, cycles: 2}, // 0x21
    Instruction {name: "SLA D", bytes: 2, cycles: 2}, // 0x22
    Instruction {name: "SLA E", bytes: 2, cycles: 2}, // 0x23
    Instruction {name: "SLA H", bytes: 2, cycles: 2}, // 0x24
    Instruction {name: "SLA L", bytes: 2, cycles: 2}, // 0x25
    Instruction {name: "SLA (HL)", bytes: 2, cycles: 4}, // 0x26
    Instruction {name: "SLA A", bytes: 2, cycles: 2}, // 0x27
    Instruction {name: "SRA B", bytes: 2, cycles: 2}, // 0x28
    Instruction {name: "SRA C", bytes: 2, cycles: 2}, // 0x29
    Instruction {name: "SRA D", bytes: 2, cycles: 2}, // 0x2A
    Instruction {name: "SRA E", bytes: 2, cycles: 2}, // 0x2B
    Instruction {name: "SRA H", bytes: 2, cycles: 2}, // 0x2C
    Instruction {name: "SRA L", bytes: 2, cycles: 2}, // 0x2D
    Instruction {name: "SRA (HL)", bytes: 2, cycles: 4}, // 0x2E
    Instruction {name: "SRA A", bytes: 2, cycles: 2}, // 0x2F
    Instruction {name: "SWAP B", bytes: 2, cycles: 2}, // 0x30
    Instruction {name: "SWAP C", bytes: 2, cycles: 2}, // 0x31
    Instruction {name: "SWAP D", bytes: 2, cycles: 2}, // 0x32
    Instruction {name: "SWAP E", bytes: 2, cycles: 2}, // 0x33
    Instruction {name: "SWAP H", bytes: 2, cycles: 2}, // 0x34
    Instruction {name: "SWAP L", bytes: 2, cycles: 2}, // 0x35
    Instruction {name: "SWAP (HL)", bytes: 2, cycles: 4}, // 0x36
    Instruction {name: "SWAP A", bytes: 2, cycles: 2}, // 0x37
    Instruction {name: "SRL B", bytes: 2, cycles: 2}, // 0x38
    Instruction {name: "SRL C", bytes: 2, cycles: 2}, // 0x39
    Instruction {name: "SRL D", bytes: 2, cycles: 2}, // 0x3A
    Instruction {name: "SRL E", bytes: 2, cycles: 2}, // 0x3B
    Instruction {name: "SRL H", bytes: 2, cycles: 2}, // 0x3C
    Instruction {name: "SRL L", bytes: 2, cycles: 2}, // 0x3D
    Instruction {name: "SRL (HL)", bytes: 2, cycles: 4}, // 0x3E
    Instruction {name: "SRL A", bytes: 2, cycles: 2}, // 0x3F
    Instruction {name: "BIT 0, B", bytes: 2, cycles: 2}, // 0x40
    Instruction {name: "BIT 0, C", bytes: 2, cycles: 2}, // 0x41
    Instruction {name: "BIT 0, D", bytes: 2, cycles: 2}, // 0x42
    Instruction {name: "BIT 0, E", bytes: 2, cycles: 2}, // 0x43
    Instruction {name: "BIT 0, H", bytes: 2, cycles: 2}, // 0x44
    Instruction {name: "BIT 0, L", bytes: 2, cycles: 2}, // 0x45
    Instruction {name: "BIT 0, (HL)", bytes: 2, cycles: 3}, // 0x46
    Instruction {name: "BIT 0, A", bytes: 2, cycles: 2}, // 0x47
    Instruction {name: "BIT 1, B", bytes: 2, cycles: 2}, // 0x48
    Instruction {name: "BIT 1, C", bytes: 2, cycles: 2}, // 0x49
    Instruction {name: "BIT 1, D", bytes: 2, cycles: 2}, // 0x4A
    Instruction {name: "BIT 1, E", bytes: 2, cycles: 2}, // 0x4B
    Instruction {name: "BIT 1, H", bytes: 2, cycles: 2}, // 0x4C
    Instruction {name: "BIT 1, L", bytes: 2, cycles: 2}, // 0x4D
    Instruction {name: "BIT 1, (HL)", bytes: 2, cycles: 3}, // 0x4E
    Instruction {name: "BIT 1, A", bytes: 2, cycles: 2}, // 0x4F
    Instruction {name: "BIT 2, B", bytes: 2, cycles: 2}, // 0x50
    Instruction {name: "BIT 2, C", bytes: 2, cycles: 2}, // 0x51
    Instruction {name: "BIT 2, D", bytes: 2, cycles: 2}, // 0x52
    Instruction {name: "BIT 2, E", bytes: 2, cycles: 2}, // 0x53
    Instruction {name: "BIT 2, H", bytes: 2, cycles: 2}, // 0x54
    Instruction {name: "BIT 2, L", bytes: 2, cycles: 2}, // 0x55
    Instruction {name: "BIT 2, (HL)", bytes: 2, cycles: 3}, // 0x56
    Instruction {name: "BIT 2, A", bytes: 2, cycles: 2}, // 0x57
    Instruction {name: "BIT 3, B", bytes: 2, cycles: 2}, // 0x58
    Instruction {name: "BIT 3, C", bytes: 2, cycles: 2}, // 0x59
    Instruction {name: "BIT 3, D", bytes: 2, cycles: 2}, // 0x5A
    Instruction {name: "BIT 3, E", bytes: 2, cycles: 2}, // 0x5B
    Instruction {name: "BIT 3, H", bytes: 2, cycles: 2}, // 0x5C
    Instruction {name: "BIT 3, L", bytes: 2, cycles: 2}, // 0x5D
    Instruction {name: "BIT 3, (HL)", bytes: 2, cycles: 3}, // 0x5E
    Instruction {name: "BIT 3, A", bytes: 2, cycles: 2}, // 0x5F
    Instruction {name: "BIT 4, B", bytes: 2, cycles: 2}, // 0x60
    Instruction {name: "BIT 4, C", bytes: 2, cycles: 2}, // 0x61
    Instruction {name: "BIT 4, D", bytes: 2, cycles: 2}, // 0x62
    Instruction {name: "BIT 4, E", bytes: 2, cycles: 2}, // 0x63
    Instruction {name: "BIT 4, H", bytes: 2, cycles: 2}, // 0x64
    Instruction {name: "BIT 4, L", bytes: 2, cycles: 2}, // 0x65
    Instruction {name: "BIT 4, (HL)", bytes: 2, cycles: 3}, // 0x66
    Instruction {name: "BIT 4, A", bytes: 2, cycles: 2}, // 0x67
    Instruction {name: "BIT 5, B", bytes: 2, cycles: 2}, // 0x68
    Instruction {name: "BIT 5, C", bytes: 2, cycles: 2}, // 0x69
    Instruction {name: "BIT 5, D", bytes: 2, cycles: 2}, // 0x6A
    Instruction {name: "BIT 5, E", bytes: 2, cycles: 2}, // 0x6B
    Instruction {name: "BIT 5, H", bytes: 2, cycles: 2}, // 0x6C
    Instruction {name: "BIT 5, L", bytes: 2, cycles: 2}, // 0x6D
    Instruction {name: "BIT 5, (HL)", bytes: 2, cycles: 3}, // 0x6E
    Instruction {name: "BIT 5, A", bytes: 2, cycles: 2}, // 0x6F
    Instruction {name: "BIT 6, B", bytes: 2, cycles: 2}, // 0x70
    Instruction {name: "BIT 6, C", bytes: 2, cycles: 2}, // 0x71
    Instruction {name: "BIT 6, D", bytes: 2, cycles: 2}, // 0x72
    Instruction {name: "BIT 6, E", bytes: 2, cycles: 2}, // 0x73
    Instruction {name: "BIT 6, H", bytes: 2, cycles: 2}, // 0x74
    Instruction {name: "BIT 6, L", bytes: 2, cycles: 2}, // 0x75
    Instruction {name: "BIT 6, (HL)", bytes: 2, cycles: 3}, // 0x76
    Instruction {name: "BIT 6, A", bytes: 2, cycles: 2}, // 0x77
    Instruction {name: "BIT 7, B", bytes: 2, cycles: 2}, // 0x78
    Instruction {name: "BIT 7, C", bytes: 2, cycles: 2}, // 0x79
    Instruction {name: "BIT 7, D", bytes: 2, cycles: 2}, // 0x7A
    Instruction {name: "BIT 7, E", bytes: 2, cycles: 2}, // 0x7B
    Instruction {name: "BIT 7, H", bytes: 2, cycles: 2}, // 0x7C
    Instruction {name: "BIT 7, L", bytes: 2, cycles: 2}, // 0x7D
    Instruction {name: "BIT 7, (HL)", bytes: 2, cycles: 3}, // 0x7E
    Instruction {name: "BIT 7, A", bytes: 2, cycles: 2}, // 0x7F
    Instruction {name: "RES 0, B", bytes: 2, cycles: 2}, // 0x80
    Instruction {name: "RES 0, C", bytes: 2, cycles: 2}, // 0x81
    Instruction {name: "RES 0, D", bytes: 2, cycles: 2}, // 0x82
    Instruction {name: "RES 0, E", bytes: 2, cycles: 2}, // 0x83
    Instruction {name: "RES 0, H", bytes: 2, cycles: 2}, // 0x84
    Instruction {name: "RES 0, L", bytes: 2, cycles: 2}, // 0x85
    Instruction {name: "RES 0, (HL)", bytes: 2, cycles: 4}, // 0x86
    Instruction {name: "RES 0, A", bytes: 2, cycles: 2}, // 0x87
    Instruction {name: "RES 1, B", bytes: 2, cycles: 2}, // 0x88
    Instruction {name: "RES 1, C", bytes: 2, cycles: 2}, // 0x89
    Instruction {name: "RES 1, D", bytes: 2, cycles: 2}, // 0x8A
    Instruction {name: "RES 1, E", bytes: 2, cycles: 2}, // 0x8B
    Instruction {name: "RES 1, H", bytes: 2, cycles: 2}, // 0x8C
    Instruction {name: "RES 1, L", bytes: 2, cycles: 2}, // 0x8D
    Instruction {name: "RES 1, (HL)", bytes: 2, cycles: 4}, // 0x8E
    Instruction {name: "RES 1, A", bytes: 2, cycles: 2}, // 0x8F
    Instruction {name: "RES 2, B", bytes: 2, cycles: 2}, // 0x90
    Instruction {name: "RES 2, C", bytes: 2, cycles: 2}, // 0x91
    Instruction {name: "RES 2, D", bytes: 2, cycles: 2}, // 0x92
    Instruction {name: "RES 2, E", bytes: 2, cycles: 2}, // 0x93
    Instruction {name: "RES 2, H", bytes: 2, cycles: 2}, // 0x94
    Instruction {name: "RES 2, L", bytes: 2, cycles: 2}, // 0x95
    Instruction {name: "RES 2, (HL)", bytes: 2, cycles: 4}, // 0x96
    Instruction {name: "RES 2, A", bytes: 2, cycles: 2}, // 0x97
    Instruction {name: "RES 3, B", bytes: 2, cycles: 2}, // 0x98
    Instruction {name: "RES 3, C", bytes: 2, cycles: 2}, // 0x99
    Instruction {name: "RES 3, D", bytes: 2, cycles: 2}, // 0x9A
    Instruction {name: "RES 3, E", bytes: 2, cycles: 2}, // 0x9B
    Instruction {name: "RES 3, H", bytes: 2, cycles: 2}, // 0x9C
    Instruction {name: "RES 3, L", bytes: 2, cycles: 2}, // 0x9D
    Instruction {name: "RES 3, (HL)", bytes: 2, cycles: 4}, // 0x9E
    Instruction {name: "RES 3, A", bytes: 2, cycles: 2}, // 0x9F
    Instruction {name: "RES 4, B", bytes: 2, cycles: 2}, // 0xA0
    Instruction {name: "RES 4, C", bytes: 2, cycles: 2}, // 0xA1
    Instruction {name: "RES 4, D", bytes: 2, cycles: 2}, // 0xA2
    Instruction {name: "RES 4, E", bytes: 2, cycles: 2}, // 0xA3
    Instruction {name: "RES 4, H", bytes: 2, cycles: 2}, // 0xA4
    Instruction {name: "RES 4, L", bytes: 2, cycles: 2}, // 0xA5
    Instruction {name: "RES 4, (HL)", bytes: 2, cycles: 4}, // 0xA6
    Instruction {name: "RES 4, A", bytes: 2, cycles: 2}, // 0xA7
    Instruction {name: "RES 5, B", bytes: 2, cycles: 2}, // 0xA8
    Instruction {name: "RES 5, C", bytes: 2, cycles: 2}, // 0xA9
    Instruction {name: "RES 5, D", bytes: 2, cycles: 2}, // 0xAA
    Instruction {name: "RES 5, E", bytes: 2, cycles: 2}, // 0xAB
    Instruction {name: "RES 5, H", bytes: 2, cycles: 2}, // 0xAC
    Instruction {name: "RES 5, L", bytes: 2, cycles: 2}, // 0xAD
    Instruction {name: "RES 5, (HL)", bytes: 2, cycles: 4}, // 0xAE
    Instruction {name: "RES 5, A", bytes: 2, cycles: 2}, // 0xAF
    Instruction {name: "RES 6, B", bytes: 2, cycles: 2}, // 0xB0
    Instruction {name: "RES 6, C", bytes: 2, cycles: 2}, // 0xB1
    Instruction {name: "RES 6, D", bytes: 2, cycles: 2}, // 0xB2
    Instruction {name: "RES 6, E", bytes: 2, cycles: 2}, // 0xB3
    Instruction {name: "RES 6, H", bytes: 2, cycles: 2}, // 0xB4
    Instruction {name: "RES 6, L", bytes: 2, cycles: 2}, // 0xB5
    Instruction {name: "RES 6, (HL)", bytes: 2, cycles: 4}, // 0xB6
    Instruction {name: "RES 6, A", bytes: 2, cycles: 2}, // 0xB7
    Instruction {name: "RES 7, B", bytes: 2, cycles: 2}, // 0xB8
    Instruction {name: "RES 7, C", bytes: 2, cycles: 2}, // 0xB9
    Instruction {name: "RES 7, D", bytes: 2, cycles: 2}, // 0xBA
    Instruction {name: "RES 7, E", bytes: 2, cycles: 2}, // 0xBB
    Instruction {name: "RES 7, H", bytes: 2, cycles: 2}, // 0xBC
    Instruction {name: "RES 7, L", bytes: 2, cycles: 2}, // 0xBD
    Instruction {name: "RES 7, (HL)", bytes: 2, cycles: 4}, // 0xBE
    Instruction {name: "RES 7, A", bytes: 2, cycles: 2}, // 0xBF
    Instruction {name: "SET 0, B", bytes: 2, cycles: 2}, // 0xC0
    Instruction {name: "SET 0, C", bytes: 2, cycles: 2}, // 0xC1
    Instruction {name: "SET 0, D", bytes: 2, cycles: 2}, // 0xC2
    Instruction {name: "SET 0, E", bytes: 2, cycles: 2}, // 0xC3
    Instruction {name: "SET 0, H", bytes: 2, cycles: 2}, // 0xC4
    Instruction {name: "SET 0, L", bytes: 2, cycles: 2}, // 0xC5
    Instruction {name: "SET 0, (HL)", bytes: 2, cycles: 4}, // 0xC6
    Instruction {name: "SET 0, A", bytes: 2, cycles: 2}, // 0xC7
    Instruction {name: "SET 1, B", bytes: 2, cycles: 2}, // 0xC8
    Instruction {name: "SET 1, C", bytes: 2, cycles: 2}, // 0xC9
    Instruction {name: "SET 1, D", bytes: 2, cycles: 2}, // 0xCA
    Instruction {name: "SET 1, E", bytes: 2, cycles: 2}, // 0xCB
    Instruction {name: "SET 1, H", bytes: 2, cycles: 2}, // 0xCC
    Instruction {name: "SET 1, L", bytes: 2, cycles: 2}, // 0xCD
    Instruction {name: "SET 1, (HL)", bytes: 2, cycles: 4}, // 0xCE
    Instruction {name: "SET 1, A", bytes: 2, cycles: 2}, // 0xCF
    Instruction {name: "SET 2, B", bytes: 2, cycles: 2}, // 0xD0
    Instruction {name: "SET 2, C", bytes: 2, cycles: 2}, // 0xD1
    Instruction {name: "SET 2, D", bytes: 2, cycles: 2}, // 0xD2
    Instruction {name: "SET 2, E", bytes: 2, cycles: 2}, // 0xD3
    Instruction {name: "SET 2, H", bytes: 2, cycles: 2}, // 0xD4
    Instruction {name: "SET 2, L", bytes: 2, cycles: 2}, // 0xD5
    Instruction {name: "SET 2, (HL)", bytes: 2, cycles: 4}, // 0xD6
    Instruction {name: "SET 2, A", bytes: 2, cycles: 2}, // 0xD7
    Instruction {name: "SET 3, B", bytes: 2, cycles: 2}, // 0xD8
    Instruction {name: "SET 3, C", bytes: 2, cycles: 2}, // 0xD9
    Instruction {name: "SET 3, D", bytes: 2, cycles: 2}, // 0xDA
    Instruction {name: "SET 3, E", bytes: 2, cycles: 2}, // 0xDB
    Instruction {name: "SET 3, H", bytes: 2, cycles: 2}, // 0xDC
    Instruction {name: "SET 3, L", bytes: 2, cycles: 2}, // 0xDD
    Instruction {name: "SET 3, (HL)", bytes: 2, cycles: 4}, // 0xDE
    Instruction {name: "SET 3, A", bytes: 2, cycles: 2}, // 0xDF
    Instruction {name: "SET 4, B", bytes: 2, cycles: 2}, // 0xE0
    Instruction {name: "SET 4, C", bytes: 2, cycles: 2}, // 0xE1
    Instruction {name: "SET 4, D", bytes: 2, cycles: 2}, // 0xE2
    Instruction {name: "SET 4, E", bytes: 2, cycles: 2}, // 0xE3
    Instruction {name: "SET 4, H", bytes: 2, cycles: 2}, // 0xE4
    Instruction {name: "SET 4, L", bytes: 2, cycles: 2}, // 0xE5
    Instruction {name: "SET 4, (HL)", bytes: 2, cycles: 4}, // 0xE6
    Instruction {name: "SET 4, A", bytes: 2, cycles: 2}, // 0xE7
    Instruction {name: "SET 5, B", bytes: 2, cycles: 2}, // 0xE8
    Instruction {name: "SET 5, C", bytes: 2, cycles: 2}, // 0xE9
    Instruction {name: "SET 5, D", bytes: 2, cycles: 2}, // 0xEA
    Instruction {name: "SET 5, E", bytes: 2, cycles: 2}, // 0xEB
    Instruction {name: "SET 5, H", bytes: 2, cycles: 2}, // 0xEC
    Instruction {name: "SET 5, L", bytes: 2, cycles: 2}, // 0xED
    Instruction {name: "SET 5, (HL)", bytes: 2, cycles: 4}, // 0xEE
    Instruction {name: "SET 5, A", bytes: 2, cycles: 2}, // 0xEF
    Instruction {name: "SET 6, B", bytes: 2, cycles: 2}, // 0xF0
    Instruction {name: "SET 6, C", bytes: 2, cycles: 2}, // 0xF1
    Instruction {name: "SET 6, D", bytes: 2, cycles: 2}, // 0xF2
    Instruction {name: "SET 6, E", bytes: 2, cycles: 2}, // 0xF3
    Instruction {name: "SET 6, H", bytes: 2, cycles: 2}, // 0xF4
    Instruction {name: "SET 6, L", bytes: 2, cycles: 2}, // 0xF5
    Instruction {name: "SET 6, (HL)", bytes: 2, cycles: 4}, // 0xF6
    Instruction {name: "SET 6, A", bytes: 2, cycles: 2}, // 0xF7
    Instruction {name: "SET 7, B", bytes: 2, cycles: 2}, // 0xF8
    Instruction {name: "SET 7, C", bytes: 2, cycles: 2}, // 0xF9
    Instruction {name: "SET 7, D", bytes: 2, cycles: 2}, // 0xFA
    Instruction {name: "SET 7, E", bytes: 2, cycles: 2}, // 0xFB
    Instruction {name: "SET 7, H", bytes: 2, cycles: 2}, // 0xFC
    Instruction {name: "SET 7, L", bytes: 2, cycles: 2}, // 0xFD
    Instruction {name: "SET 7, (HL)", bytes: 2, cycles: 4}, // 0xFE
    Instruction {name: "SET 7, A", bytes: 2, cycles: 2}, // 0xFF
];

pub(super) fn nop(_cpu: &mut CPU) {}

pub(super) fn ld(cpu: &mut CPU, mmu: &mut MMU, dst: Operand, src: Operand) {
    match(dst, src) {
        (R8(r), D8) => {
            let v = cpu.fetch_byte(mmu);
            cpu.set_r8(r, v);
        },
        (R8(r_dst), R8(r_src)) => {
            let value = cpu.get_r8(r_src);
            cpu.set_r8(r_dst, value);
        },
        (R8(r8), Ref16(r16_addr)) => {
            let r16_value = cpu.get_r16(r16_addr);
            let v = cpu.get_addr(mmu, r16_value);
            cpu.set_r8(r8, v);
        },
        (Ref8(r1), R8(r2)) => {
            let r_dst = cpu.get_r8(r1);
            let r_src = cpu.get_r8(r2);
            let addr = 0xFF00 + r_dst as u16;
            cpu.set_addr(mmu, addr, r_src);
        },
        (R8(r1), Ref8(r2)) => {
            let r_src = cpu.get_r8(r2);
            let addr = 0xFF00 + r_src as u16;
            let value = cpu.get_addr(mmu, addr);
            cpu.set_r8(r1, value);
        },
        (RefA8, R8(r)) => {
            let addr_lo = cpu.fetch_byte(mmu);
            let addr: u16 = 0xff00 + (addr_lo as u16);
            let reg = cpu.get_r8(r);
            cpu.set_addr(mmu, addr, reg);
            
        },
        (R8(r), RefA8) => {
            let addr_lo = cpu.fetch_byte(mmu);
            let addr: u16 = 0xff00 + (addr_lo as u16);
            let value = cpu.get_addr(mmu, addr);
            cpu.set_r8(r, value);
        },
        (R16(r), D16 )  => {
            let v = cpu.fetch_word(mmu);
            cpu.set_r16(r, v);
        },
        (R16(r), R16(l)) => { // LD SP, HL | LD HL, SP+8
            if matches!(r, HL) && matches!(l, SP_PLUS_S8){
                let sp = cpu.sp;
                let offset = cpu.fetch_byte(mmu) as i8;
                let result = sp.wrapping_add_signed(offset as i16);

                cpu.set_r16(r, result); 

                // Flags: Flags: 0 0 16-bit 16-bit
                cpu.set_flag_z(false);
                cpu.set_flag_n(false);

                cpu.set_flag_h( ((sp & 0x0F) + ((offset as u16) & 0x0F)) > 0x0F );
                cpu.set_flag_c( ((sp & 0xFF) + ((offset as u16) & 0xFF)) > 0xFF );

            } else {
                let value = cpu.get_r16(l);
                cpu.set_r16(r, value); 

            }
                        },
        (RefA16, R8(r)) => {
            let addr = cpu.fetch_word(mmu);
            let reg = cpu.get_r8(r);
            cpu.set_addr(mmu, addr, reg);
        },
        (R8(r), RefA16) => {
           let addr = cpu.fetch_word(mmu);
           let value = cpu.get_addr(mmu, addr);
           cpu.set_r8(r, value);
        },
        (RefA16, R16(r)) => {
            let addr = cpu.fetch_word(mmu);

            let reg = cpu.get_r16(r);
            let lo_sp: u8 = (reg & 0xFF) as u8;
            let hi_sp: u8 = ((reg >>8) & 0xFF) as u8;

            cpu.set_addr(mmu, addr, lo_sp);
            cpu.set_addr(mmu, addr+1, hi_sp);

        },
         (Ref16(r16), R8(r8)) => {
            let value = cpu.get_r8(r8);
            let addr = cpu.get_r16(r16);
            cpu.set_addr(mmu, addr, value);
        },
        (AddrHL, D8) => {
            let value = cpu.fetch_byte(mmu);
            let addr = cpu.hl;
            cpu.set_addr(mmu, addr, value);
        },
        (R8(r8), AddrHL_INC,) => {
            let addr = cpu.hl;
            let addr_val = cpu.get_addr(mmu, addr);
            cpu.set_r8(r8, addr_val);
            cpu.hl = cpu.hl.wrapping_add(1);
        },
        (R8(r8), AddrHL_DEC,) => {
            let addr = cpu.hl;
            let addr_val = cpu.get_addr(mmu, addr);
            cpu.set_r8(r8, addr_val);         
            cpu.hl = cpu.hl.wrapping_sub(1);
        },
        (AddrHL_INC, R8(r8)) => {
            let value = cpu.get_r8(r8);
            let addr = cpu.hl;
            cpu.set_addr(mmu, addr, value);
            cpu.hl = cpu.hl.wrapping_add(1);
        },
        (AddrHL_DEC, R8(r8)) => {
            let value = cpu.get_r8(r8);
            let addr = cpu.hl;
            cpu.set_addr(mmu, addr, value);
            cpu.hl = cpu.hl.wrapping_sub(1);
        },
        
        _=> panic!("Unimplemented LD case {:?} <- {:?}", dst, src)
    }
}


pub(super) fn stop(cpu: &mut CPU, mmu: &mut MMU) {
    // Takes 2 bytes: read one more byte 
    cpu.fetch_byte(mmu); // Just consume it
    cpu.stopped = false; // TODO: Activate stop, cpu.request_reset()
}

pub(super) fn jmp(cpu: &mut CPU, mmu: &mut MMU, jmp_t: JumpType) {
    match jmp_t {

        JP_HL | JP_A16 | JP_Z_A16 | JP_NZ_A16 | JP_C_A16 | JP_NC_A16 => {
            match jmp_t { // JP
                JP_HL => cpu.pc = cpu.hl, 
                _=> { // A16 Cases
                    let addr = cpu.fetch_word(mmu);
                    match jmp_t {
                        JP_A16 => cpu.pc = addr,
                        JP_Z_A16 => if cpu.get_flag_z() { cpu.pc = addr; }, 
                        JP_NZ_A16 => if !cpu.get_flag_z() { cpu.pc = addr; },
                        JP_C_A16 => if cpu.get_flag_c() { cpu.pc = addr; },
                        JP_NC_A16 => if !cpu.get_flag_c() { cpu.pc = addr; },
                        _ => panic!("JMP ERROR TYPE"),
                    }
                },
            }
        }
        JR_S8 | JR_Z_S8 | JR_C_S8 | JR_NZ_S8 | JR_NC_S8 => {
            let offset: i8 = cpu.fetch_byte(mmu) as i8; // Jump relative signed 8bits
            match jmp_t { // JR Case
                JR_S8 => cpu.pc = cpu.pc.wrapping_add_signed(offset as i16),
                JR_Z_S8 => if cpu.get_flag_z() == true { cpu.pc = cpu.pc.wrapping_add_signed(offset as i16); },
                JR_NZ_S8 => if !cpu.get_flag_z() { cpu.pc = ((cpu.pc as i16) + (offset as i16)) as u16; },
                JR_C_S8 => if cpu.get_flag_c() == true {  cpu.pc = cpu.pc.wrapping_add_signed(offset as i16); },
                JR_NC_S8 =>  if cpu.get_flag_c() == false { cpu.pc = cpu.pc.wrapping_add_signed(offset as i16); },
                _=> {panic!("JR ERROR TYPE")},
            }

        },
        RET_NZ | RET_Z => {
            let z = cpu.get_flag_z();
            if matches!(jmp_t, RET_Z) {
                if z {
                    let ret_addr  = cpu.pop_word_stack(mmu);
                    cpu.pc = ret_addr; 
                }
            } else {
                if !z {
                    let ret_addr  = cpu.pop_word_stack(mmu);
                    cpu.pc = ret_addr; 
                }
            }
        },
        RET_NC | RET_C => {
            let c = cpu.get_flag_c();
            if matches!(jmp_t, RET_C) {
                if c {
                    let ret_addr  = cpu.pop_word_stack(mmu);
                    cpu.pc = ret_addr;
                }
            } else {
                if !c {
                    let ret_addr  = cpu.pop_word_stack(mmu);
                    cpu.pc = ret_addr; 
                }
            }
        },
        RET | RETI => {
            let ret_addr  = cpu.pop_word_stack(mmu);
            cpu.pc = ret_addr;
            if matches!(jmp_t, RETI) {cpu.ime = true}; // Re-enable interrupts
        },
        CALL_A16 | CALL_C_A16 | CALL_Z_A16 | CALL_NC_A16 | CALL_NZ_A16 => {
            let addr = cpu.fetch_word(mmu);
            let ret_addr = cpu.pc;
            match jmp_t  {
                CALL_A16 => {
                    // Push PC+2 (return address) and jump to a16
                    cpu.push_word_stack(mmu, ret_addr);
                    cpu.pc = addr;

                }
                CALL_Z_A16 | CALL_NZ_A16 => {
                    let z = cpu.get_flag_z();
                    if matches!(jmp_t, CALL_Z_A16) {
                       if z {
                            cpu.push_word_stack(mmu, ret_addr);
                            cpu.pc = addr;
                       } 
                    } else {
                        if !z {
                            cpu.push_word_stack(mmu, ret_addr);
                            cpu.pc = addr;

                        }

                    }
                },
                CALL_C_A16 | CALL_NC_A16 => {
                    let c = cpu.get_flag_c();
                    if matches!(jmp_t, CALL_C_A16) {
                        if c {
                            cpu.push_word_stack(mmu, ret_addr);
                            cpu.pc = addr;
                        }
                    } else {
                        if !c {
                            cpu.push_word_stack(mmu, ret_addr);
                            cpu.pc = addr;

                        }
                    }
                }

               
                _=> {panic!("CALL TYPE {:?} not implemented", jmp_t)}
            }
        },
        //_=> {panic!("JUMP TYPE {:?} not implemented", jmp_t)}
    }
}
#[allow(unused)]
pub(super) fn daa(cpu: &mut CPU, mmu: &mut MMU) {
    let mut a = cpu.get_a();
    let mut adjust: u8 = 0;
    let mut new_carry = false;

    let n = cpu.get_flag_n();
    let h = cpu.get_flag_h();
    let c = cpu.get_flag_c();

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

    cpu.set_a(a);
    cpu.set_flag_z(a == 0);
    cpu.set_flag_h(false);
    cpu.set_flag_c(new_carry || c);
}


pub(super) fn inc(cpu: &mut CPU, mmu: &mut MMU, dst: Operand) {
        match dst  {
            R8(r) => { // INC R8 
                let old = cpu.get_r8(r);
                let new_val = old.wrapping_add(1);
                cpu.set_r8(r, new_val);

                // Z 0 8-bit -
                cpu.set_flag_z(new_val == 0);
                cpu.set_flag_n(false);
                cpu.set_flag_h((old & 0x0F) + 1 > 0x0F);
            },
            Ref16(r) => { // INC (HL)
                let addr = cpu.get_r16(r);
                let old = cpu.get_addr(mmu, addr);
                let new_val = old.wrapping_add(1);
                cpu.set_addr(mmu, addr, new_val);

                // Doing flags Z 0 8-bit -
                cpu.set_flag_z(new_val == 0);
                cpu.set_flag_n(false);
                cpu.set_flag_h((old & 0x0F) + 1 > 0x0F); 
            }
            R16(r) => { // INC R16
                let reg_value = cpu.get_r16(r).wrapping_add(1);
                cpu.set_r16(r, reg_value);
            },
            _=> panic!("Unimplemented INC case {:?}", dst)
        }
 }

pub(super) fn dec(cpu: &mut CPU, mmu: &mut MMU, dst: Operand) {
        match dst  {
            R8(r) => { // DEC R8 
                let old = cpu.get_r8(r);
                let new_val = old.wrapping_sub(1);
                cpu.set_r8(r, new_val);
              
                //Flags: Z 1 8-bit -
                cpu.set_r8(r, new_val);
                cpu.set_flag_z(new_val == 0);
                cpu.set_flag_n(true);
                cpu.set_flag_h((old & 0x0F) == 0x0);
            },
            Ref16(r) => { // DEC (HL)
                let addr = cpu.get_r16(r);
                let old = cpu.get_addr(mmu, addr);
                let new_val = old.wrapping_sub(1);
     
                //Flags: Z 1 8-bit -
                cpu.set_addr(mmu, cpu.hl, new_val);
                cpu.set_flag_z(new_val == 0);
                cpu.set_flag_n(true);
                cpu.set_flag_h((old & 0x0F) == 0x0);

            },
            R16(r) => { // DEC R16
                let reg_value = cpu.get_r16(r).wrapping_sub(1);
                cpu.set_r16(r, reg_value);
            },               
            _=> panic!("Unimplemented INC case {:?}", dst)
        }
 }

pub(super) fn add(cpu: &mut CPU, mmu: &mut MMU, dst: Operand, src: Operand) {
     match (dst, src){
        (R16(dst), R16(src)) => { // ADD HL, BC -> (destination, source)
            let d = cpu.get_r16(dst);
            let s = cpu.get_r16(src);
            let result = d.wrapping_add(s);
            
            //Flags: - 0 16-bit 16-bit
            cpu.set_flag_n(false);
            cpu.set_flag_h( ((d & 0x0FFF) + (s & 0x0FFF)) > 0x0FFF);
            cpu.set_flag_c( (d as u32) + (s as u32) > 0xFFFF);
            
            // Add after setting flags
            cpu.set_r16(dst, result);
        }, 
        (R16(dst), S8) => {
            let d = cpu.get_r16(dst);
            let value: i8 = cpu.fetch_byte(mmu) as i8;
            let result = d.wrapping_add_signed(value as i16); 

            //Flags: 0 0 16-bit 16-bit
            cpu.set_flag_z(false);
            cpu.set_flag_n(false);
            let val_16 = (value as i16) as u16;
            cpu.set_flag_h(((d & 0x000F) + (val_16 & 0x000F)) > 0x000F);
            cpu.set_flag_c(((d & 0x00FF) + (val_16 & 0x00FF)) > 0x00FF);


            cpu.set_r16(dst, result);
        }, 
        (R8(dst), R8(src)) => {
            let d = cpu.get_r8(dst);
            let value = cpu.get_r8(src);
            let result = d.wrapping_add(value);
            cpu.set_r8(dst, result);

            // Flags: Z 0 8-bit 8-bit
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(((d & 0x0F) + (value & 0x0F)) > 0xF);
            cpu.set_flag_c((d as u16 + value as u16) > 0xFF);

        },
        (R8(dst), Ref16(src)) => { // ADD A, (HL)
            let d = cpu.get_r8(dst);
            let s = cpu.get_r16(src);
            let src_value = cpu.get_addr(mmu, s);
            let result = d.wrapping_add(src_value);
            cpu.set_r8(dst, result);
            
            // Flags: Z 0 8-bit 8-bit
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(((d & 0x0F) + (src_value & 0x0F)) > 0xF);
            cpu.set_flag_c((d as u16 + src_value as u16) > 0xFF);

        },
        (R8(dst), D8) => {
            //Flags: Z 0 8-bit 8-bit
            let d = cpu.get_r8(dst);
            let value = cpu.fetch_byte(mmu);
            let result = d.wrapping_add(value);
            cpu.set_r8(dst, result);

            // Flags: Z 0 8-bit 8-bit
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(((d & 0xF) + (value & 0xF)) > 0xF);
            cpu.set_flag_c((d as u16 + value as u16) > 0xFF);

        },
        _=> panic!("Unimplemented ADD case {:?}, {:?}", dst, src),
     }
 }

pub(super) fn adc(cpu: &mut CPU, mmu: &mut MMU, dst: Operand, src: Operand) {
     match (dst, src) {
        (R8(dst), R8(src)) => {
            let d = cpu.get_r8(dst);
            let value = cpu.get_r8(src);
            let carry = if cpu.get_flag_c() {1u8} else {0u8};
            
            let sum = d as u16 + value as u16 + carry as u16;
            let result = sum as u8;
            cpu.set_r8(dst, result);

            // Flags: Z 0 8-bit 8-bit
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(((d & 0x0F) + (value & 0x0F) + carry) > 0x0F);
            cpu.set_flag_c(sum > 0xFF);

        },
        (R8(dst), Ref16(src)) => { // ADC A, (HL)
            let d = cpu.get_r8(dst);
            let s = cpu.get_r16(src);
            let src_value = cpu.get_addr(mmu, s);
            let carry = if cpu.get_flag_c() {1u8} else {0u8};
            
            let sum = d as u16 + src_value as u16 + carry as u16;
            let result = sum as u8;
            cpu.set_r8(dst, result);

            // Flags: Z 0 8-bit 8-bit
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(((d & 0x0F) + (src_value & 0x0F) + carry) > 0x0F);
            cpu.set_flag_c(sum > 0xFF);

        },
        (R8(dst), D8) => {

            let value = cpu.fetch_byte(mmu);
            let d = cpu.get_r8(dst);
            let carry = if cpu.get_flag_c() {1u8} else {0u8};
            
            let sum = d as u16 + value as u16 + carry as u16;
            let result = sum as u8;
            cpu.set_r8(dst, result);

            // Flags: Z 0 8-bit 8-bit
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(((d & 0x0F) + (value & 0x0F) + carry) > 0x0F);
            cpu.set_flag_c(sum > 0xFF);
        },
        _=> panic!("Unimplemented ADC case {:?}, {:?}", dst, src),
     }
 }

pub(super) fn sub(cpu: &mut CPU, mmu: &mut MMU, src: Operand) {
    match src {
        R8(src) => {
            let a = cpu.get_r8(A);               
            let value = cpu.get_r8(src);
            let result = a.wrapping_sub(value);
            cpu.set_r8(A, result);

            // Flags: Z 1 8-bit 8-bit
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(true);
            cpu.set_flag_h((a & 0x0F) < (value & 0x0F));
            cpu.set_flag_c(a < value);
 
        },

        Ref16(src) => {
            let a = cpu.get_r8(A);               
            let addr = cpu.get_r16(src);
            let value = cpu.get_addr(mmu, addr);
            let result = a.wrapping_sub(value);
            cpu.set_r8(A, result);

            // Flags: Z 1 8-bit 8-bit
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(true);
            cpu.set_flag_h((a & 0x0F) < (value & 0x0F));
            cpu.set_flag_c(a < value);

        },
        D8 => {
            let value = cpu.fetch_byte(mmu);
            let a = cpu.get_r8(A);               
            let result = a.wrapping_sub(value);
            cpu.set_r8(A, result);

            // Flags: Z 1 8-bit 8-bit
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(true);
            cpu.set_flag_h((a & 0x0F) < (value & 0x0F));
            cpu.set_flag_c(a < value);
            
        },
        _ => panic!("Unimplemented SUB case {:?}", src),
    }
}

pub(super) fn sbc(cpu: &mut CPU, mmu: &mut MMU, dst: Operand, src: Operand) {
    match (dst, src) {

        (R8(dst), R8(src)) => { // SBC A, B
            let a = cpu.get_r8(dst);               
            let value = cpu.get_r8(src);
            let carry = if cpu.get_flag_c() {1u8} else {0u8};

            let sub = (a as u16).wrapping_sub(value as u16 + carry as u16);
            let result = sub as u8;
            cpu.set_r8(dst, result);
            
            // Flags: Z 1 8-bit 8-bit
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(true);
            // Half-borrow: niibble low of A < nibble low of value + carry
            cpu.set_flag_h((a & 0x0F) < ((value & 0x0F) + carry));
            // Global Borrow A < value + carry
            cpu.set_flag_c((a as u16) < (value as u16 + carry as u16));
        },
        (R8(dst), Ref16(src)) => { // SBC A, (HL)
            let a = cpu.get_r8(dst);               
            let addr = cpu.get_r16(src);
            let value = cpu.get_addr(mmu, addr);
            let carry = if cpu.get_flag_c() {1u8} else {0u8};

            let sub = (a as u16).wrapping_sub(value as u16 + carry as u16);
            let result = sub as u8;
            cpu.set_r8(dst, result);

            // Flags: Z 1 8-bit 8-bit
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(true);
            // Half-borrow: niibble low of A < nibble low of value + carry
            cpu.set_flag_h((a & 0x0F) < ((value & 0x0F) + carry));
            // Global Borrow A < value + carry
            cpu.set_flag_c((a as u16) < (value as u16 + carry as u16));

        },
        (R8(dst), D8) => {

            let value = cpu.fetch_byte(mmu);
            let a = cpu.get_r8(dst);               
            let carry = if cpu.get_flag_c() {1u8} else {0u8};

            let sub = (a as u16).wrapping_sub(value as u16 + carry as u16);
            let result = sub as u8;
            cpu.set_r8(dst, result);

             // Flags: Z 1 8-bit 8-bit
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(true);
            // Half-borrow: niibble low of A < nibble low of value + carry
            cpu.set_flag_h((a & 0x0F) < ((value & 0x0F) + carry));
            // Global Borrow A < value + carry
            cpu.set_flag_c((a as u16) < (value as u16 + carry as u16));
        },
        _=> panic!("Unimplemented SBC case {:?}, {:?}", dst, src),
    }
}

pub(super) fn and(cpu: &mut CPU, mmu: &mut MMU, src: Operand) {
    match src {
        R8(src) => {
            let a = cpu.get_r8(A);               
            let value = cpu.get_r8(src);
            let result = a & value;
            cpu.set_r8(A, result);

            // Flags: Z 0 1 0
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(true);
            cpu.set_flag_c(false);
 
        },

        Ref16(src) => { // AND (HL)
            let a = cpu.get_r8(A);               
            let addr = cpu.get_r16(src);
            let value = cpu.get_addr(mmu, addr);
            let result = a & value;
            cpu.set_r8(A, result);

            // Flags: Z 0 1 0
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(true);
            cpu.set_flag_c(false);

        },
        D8 => {
            let value = cpu.fetch_byte(mmu);
            let a = cpu.get_r8(A);               
            let result = a & value;
            cpu.set_r8(A, result);

            // Flags: Z 0 1 0
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(true);
            cpu.set_flag_c(false); 
        },
        _ => panic!("Unimplemented AND case {:?}", src),
    }
}


pub(super) fn xor(cpu: &mut CPU, mmu: &mut MMU, src: Operand) {
    match src {
        R8(src) => {
            let a = cpu.get_r8(A);               
            let value = cpu.get_r8(src);
            let result = a ^ value;
            cpu.set_r8(A, result);

            // Flags: Z 0 0 0
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(false);
            cpu.set_flag_c(false);  
 
        },

        Ref16(src) => { // XOR (HL)
            let a = cpu.get_r8(A);               
            let addr = cpu.get_r16(src);
            let value = cpu.get_addr(mmu, addr);
            let result = a ^ value;
            cpu.set_r8(A, result);

            // Flags: Z 0 0 0
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(false);
            cpu.set_flag_c(false);  

        },
        D8 => {
            let value = cpu.fetch_byte(mmu);
            let a = cpu.get_r8(A);               
            let result = a ^ value;
            cpu.set_r8(A, result);

            // Flags: Z 0 0 0
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(false);
            cpu.set_flag_c(false);  
        },
        _ => panic!("Unimplemented XOR case {:?}", src),
    }
}

pub(super) fn or(cpu: &mut CPU, mmu: &mut MMU, src: Operand) {
    match src {
        R8(src) => {
            let a = cpu.get_r8(A);               
            let value = cpu.get_r8(src);
            let result = a | value;
            cpu.set_r8(A, result);

            // Flags: Z 0 0 0
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(false);
            cpu.set_flag_c(false);  
 
        },

        Ref16(src) => { // OR (HL)
            let a = cpu.get_r8(A);               
            let addr = cpu.get_r16(src);
            let value = cpu.get_addr(mmu, addr);
            let result = a | value;
            cpu.set_r8(A, result);

            // Flags: Z 0 0 0
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(false);
            cpu.set_flag_c(false);  

        },
        D8 => {
            let value = cpu.fetch_byte(mmu);
            let a = cpu.get_r8(A);               
            let result = a | value;
            cpu.set_r8(A, result);

            // Flags: Z 0 0 0
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(false);
            cpu.set_flag_c(false);  
        },
        _ => panic!("Unimplemented OR case {:?}", src),
    }
} 

pub(super) fn cp(cpu: &mut CPU, mmu: &mut MMU, src: Operand) {
    match src {
        R8(src) => {
            let a = cpu.get_r8(A);               
            let value = cpu.get_r8(src);
            let result = a.wrapping_sub(value);

            // Flags: Z 1 8-bit 8-bit
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(true);
            cpu.set_flag_h((a & 0x0F) < (value & 0x0F));
            cpu.set_flag_c(a < value);
 
        },

        Ref16(src) => { // CP (HL)
            let a = cpu.get_r8(A);               
            let addr = cpu.get_r16(src);
            let value = cpu.get_addr(mmu, addr);
            let result = a.wrapping_sub(value);

            // Flags: Z 1 8-bit 8-bit
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(true);
            cpu.set_flag_h((a & 0x0F) < (value & 0x0F));
            cpu.set_flag_c(a < value);

        },
        D8 => {
            let value = cpu.fetch_byte(mmu);
            let a = cpu.get_r8(A);               
            let result = a.wrapping_sub(value);

            // Flags: Z 1 8-bit 8-bit
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(true);
            cpu.set_flag_h((a & 0x0F) < (value & 0x0F));
            cpu.set_flag_c(a < value);
        },
        _ => panic!("Unimplemented CP case {:?}", src),
    }
}

pub(super) fn pop(cpu: &mut CPU, mmu: &mut MMU, dst: Operand) {
    match dst {
        R16(dst) => {
            let mut value = cpu.pop_word_stack(mmu);
            // Flags are only hi bits
            if matches!(dst, Reg16::AF) {
                value &= 0xFFF0;
            }
            cpu.set_r16(dst, value);
        },
        _ => panic!("Unimplemented POP case {:?}", dst),
    }
}

pub(super) fn push(cpu: &mut CPU, mmu: &mut MMU, src: Operand) {
    match src {
        R16(src) => {
            let mut value = cpu.get_r16(src);
            if matches!(src, Reg16::AF) {
                //  Flags only bits 4-7 ZNHC
                value &= 0xFFF0;
            }
            cpu.push_word_stack(mmu, value);
        },
        _ => panic!("Unimplemented PUSH case {:?}", src),
    }
} 

pub(super) fn rst(cpu: &mut CPU, mmu: &mut MMU, value: u8) {
    cpu.push_word_stack(mmu, cpu.pc);
    match value {
        0 => cpu.pc = 0x0000,
        1 => cpu.pc = 0x0008,
        2 => cpu.pc = 0x0010,
        3 => cpu.pc = 0x0018,
        4 => cpu.pc = 0x0020,
        5 => cpu.pc = 0x0028,
        6 => cpu.pc = 0x0030,
        7 => cpu.pc = 0x0038,
        _ => panic!("Unimplemented RST case {:?}", value),
    }
}

pub(super) fn rlc(cpu: &mut CPU, mmu: &mut MMU, src: Operand) {
    match src {
        R8(src) => {
            let value = cpu.get_r8(src);
            let bit7 = (value & 0x80) >> 7;
            let result = value << 1 | bit7;
            cpu.set_r8(src, result);
            // Flags Z 0 0 B7
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(false);
            cpu.set_flag_c(bit7 == 1);
        },
        Ref16(src) => {
            let addr = cpu.get_r16(src);
            let value = cpu.get_addr(mmu, addr);
            let bit7 = (value & 0x80) >> 7;
            let result = value << 1 | bit7;
            cpu.set_addr(mmu, addr, result);

            // Flags Z 0 0 B7
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(false);
            cpu.set_flag_c(bit7 == 1);
        }
        _ => panic!("Unimplemented RLC case {:?}", src),
    }
}


pub(super) fn rrc(cpu: &mut CPU, mmu: &mut MMU, src: Operand) {
    match src {
        R8(src) => {
            let value = cpu.get_r8(src);
            let bit0 = value & 0x01;
            let result = value >> 1 | (bit0 << 7);
            cpu.set_r8(src, result);
            // Flags Z 0 0 B0
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(false);
            cpu.set_flag_c(bit0 == 1);
        },
        Ref16(src) => {
            let addr = cpu.get_r16(src);
            let value = cpu.get_addr(mmu, addr);
            let bit0 = value & 0x01;
            let result = value >> 1 | (bit0 << 7);
            cpu.set_addr(mmu, addr, result);

            // Flags Z 0 0 B0
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(false);
            cpu.set_flag_c(bit0 == 1);
        }
        _ => panic!("Unimplemented RRC case {:?}", src),
    }
}


pub(super) fn rl(cpu: &mut CPU, mmu: &mut MMU, src: Operand) {
    match src {
        R8(src) => {
            let old = cpu.get_r8(src);
            let carry_in = if cpu.get_flag_c() {1} else {0};
            let carry = (old & 0x80) != 0; // 0x80 = bit7
            let value = (old << 1) | (carry_in);
            cpu.set_r8(src, value);
            
            // Flags Z 0 0 R7
            cpu.set_flag_z(value == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(false);
            cpu.set_flag_c(carry);

        },
        Ref16(src) => {
            let addr = cpu.get_r16(src);
            let old = cpu.get_addr(mmu, addr);
            let carry_in = if cpu.get_flag_c() {1} else {0};
            let carry = (old & 0x80) != 0; // 0x80 = bit7
            let value = (old << 1) | (carry_in);
            cpu.set_addr(mmu, addr, value);
            
            // Flags Z 0 0 R7
            cpu.set_flag_z(value == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(false);
            cpu.set_flag_c(carry);
        }
        _ => panic!("Unimplemented RL case {:?}", src),
    }
}

pub(super) fn rr(cpu: &mut CPU, mmu: &mut MMU, src: Operand) {
    match src {
        R8(src) => {
            let old = cpu.get_r8(src);
            let carry_in = if cpu.get_flag_c() {1} else {0};
            let carry = (old & 0x01) != 0;
            let value = (old >> 1) | (carry_in << 7);
            cpu.set_r8(src, value);
            
            // Flags Z 0 0 R0
            cpu.set_flag_z(value == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(false);
            cpu.set_flag_c(carry);

        },
        Ref16(src) => {
            let addr = cpu.get_r16(src);
            let old = cpu.get_addr(mmu, addr);
            let carry_in = if cpu.get_flag_c() {1} else {0};
            let carry = (old & 0x01) != 0;
            let value = (old >> 1) | (carry_in << 7);
            cpu.set_addr(mmu, addr, value);
            
            // Flags Z 0 0 R0
            cpu.set_flag_z(value == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(false);
            cpu.set_flag_c(carry);
        }
        _ => panic!("Unimplemented RR case {:?}", src),
    }
}



pub(super) fn sla(cpu: &mut CPU, mmu: &mut MMU, src: Operand) {
    match src {
        R8(src) => {
            let old = cpu.get_r8(src);
            let carry = (old & 0x80) != 0;
            let value = old << 1;
            cpu.set_r8(src, value);
            
            // Flags Z 0 0 R7
            cpu.set_flag_z(value == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(false);
            cpu.set_flag_c(carry);

        },
        Ref16(src) => {
            let addr = cpu.get_r16(src);
            let old = cpu.get_addr(mmu, addr);
            let carry = (old & 0x80) != 0;
            let value = old << 1;
            cpu.set_addr(mmu, addr, value);
            
            // Flags Z 0 0 R7
            cpu.set_flag_z(value == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(false);
            cpu.set_flag_c(carry);
        }
        _ => panic!("Unimplemented SLA case {:?}", src),
    }
}

pub(super) fn sra(cpu: &mut CPU, mmu: &mut MMU, src: Operand) {
    match src {
        R8(src) => {
            let old = cpu.get_r8(src);
            let carry = (old & 0x1) != 0;
            let unchanged_bit = old & 0x80;
            let value = (old >> 1) | unchanged_bit;
            cpu.set_r8(src, value);
            
            // Flags Z 0 0 R0
            cpu.set_flag_z(value == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(false);
            cpu.set_flag_c(carry);

        },
        Ref16(src) => {
            let addr = cpu.get_r16(src);
            let old = cpu.get_addr(mmu, addr);
            let carry = (old & 0x1) != 0;
            let unchanged_bit = old & 0x80;
            let value = (old >> 1) | unchanged_bit;
            cpu.set_addr(mmu, addr, value);
            
            // Flags Z 0 0 R0
            cpu.set_flag_z(value == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(false);
            cpu.set_flag_c(carry);
        }
        _ => panic!("Unimplemented SRA case {:?}", src),
    }
}

pub(super) fn swap(cpu: &mut CPU, mmu: &mut MMU, src: Operand) {
    match src {
        R8(src) => {
            let value = cpu.get_r8(src);
            let result = (value >> 4) | (value << 4);
            cpu.set_r8(src, result);
            
            // Flags Z 0 0 0 
            cpu.set_flag_z(result == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(false);
            cpu.set_flag_c(false);

        },
        Ref16(src) => {
            let addr = cpu.get_r16(src);
            let value = cpu.get_addr(mmu, addr);
            let result = (value >> 4) | (value << 4);
            cpu.set_addr(mmu, addr, result);
            
            // Flags Z 0 0 0
            cpu.set_flag_z(value == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(false);
            cpu.set_flag_c(false);
        }
        _ => panic!("Unimplemented SWAP case {:?}", src),
    }
}

pub(super) fn srl(cpu: &mut CPU, mmu: &mut MMU, src: Operand) {
    match src {
        R8(src) => {
            let old = cpu.get_r8(src);
            let carry = (old & 0x1) != 0;
            let value = old >> 1;
            cpu.set_r8(src, value);
            
            // Flags Z 0 0 R0 
            cpu.set_flag_z(value == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(false);
            cpu.set_flag_c(carry);

        },
        Ref16(src) => {
            let addr = cpu.get_r16(src);
            let old = cpu.get_addr(mmu, addr);
            let carry = (old & 0x1) != 0;
            let value = old >> 1;
            cpu.set_addr(mmu, addr, value);
            
            // Flags Z 0 0 R0 
            cpu.set_flag_z(value == 0);
            cpu.set_flag_n(false);
            cpu.set_flag_h(false);
            cpu.set_flag_c(carry);            
        }
        _ => panic!("Unimplemented SRL case {:?}", src),
    }
}

pub(super) fn bit(cpu: &mut CPU, mmu: &mut MMU, bt: u8, reg: Operand) {
        match reg {
            R8(reg) => {
                let value = cpu.get_r8(reg);
                cpu.set_flag_z((value & (1 << bt)) == 0);
                cpu.set_flag_n(false);
                cpu.set_flag_h(true);

            },
            Ref16(reg) => {
                let addr = cpu.get_r16(reg);
                // flags  !rbit 0 1 -
                let value = cpu.get_addr(mmu, addr);
                cpu.set_flag_z((value & (1 << bt)) == 0);
                cpu.set_flag_n(false);
                cpu.set_flag_h(true);

            }
            _ => panic!("Unimplemented BIT case {:?}, {:?}", bt, reg),
        }
}

pub(super) fn res(cpu: &mut CPU, mmu: &mut MMU, n: u8, reg: Operand) {
        match reg {
            R8(reg) => {
                let r = cpu.get_r8(reg);
                let value = r & !(1 << n);
                cpu.set_r8(reg, value);
            },
            Ref16(reg) => {
                let addr = cpu.get_r16(reg);
                let r = cpu.get_addr(mmu, addr);
                let value = r & !(1 << n);
                cpu.set_addr(mmu, addr, value);
            }
            _ => panic!("Unimplemented RES case {:?}, {:?}", n, reg),
        }
} 

pub(super) fn set(cpu: &mut CPU, mmu: &mut MMU, n: u8, reg: Operand) {
        match reg {
            R8(reg) => {
                let r = cpu.get_r8(reg);
                let value = r | (1 << n);
                cpu.set_r8(reg, value);
            },
            Ref16(reg) => {
                let addr = cpu.get_r16(reg);
                let r = cpu.get_addr(mmu, addr);
                let value = r | (1 << n);
                cpu.set_addr(mmu, addr, value);
            }
            _ => panic!("Unimplemented RES case {:?}, {:?}", n, reg),
        }
}


