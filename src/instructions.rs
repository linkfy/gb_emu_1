pub struct Instruction {
    pub name: &'static str,
    pub bytes: u16,
    pub cycles: u16,
}

pub const OPCODES: [Instruction; 256] = [
    Instruction {name: "NOP", bytes: 1, cycles: 4},       // 0x0
    Instruction {name: "LD BC, d16", bytes: 3, cycles: 3}, // 0x01
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x02
    Instruction {name: "INC BC", bytes: 1, cycles: 2}, // 0x03
    Instruction {name: "INC B", bytes: 1, cycles: 1}, // 0x04
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x05
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x06
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x07
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x08
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x09
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x0A
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x0B
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x0C
    Instruction {name: "DEC C", bytes: 1, cycles: 1}, // 0x0D
    Instruction {name: "LD C, d8", bytes: 2, cycles: 2}, // 0x0E
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x0F
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x10
    Instruction {name: "LD DE, d16", bytes: 3, cycles: 3}, // 0x11
    Instruction {name: "LD (DE), A", bytes: 1, cycles: 2}, // 0x12
    Instruction {name: "INC DE", bytes: 1, cycles: 2}, // 0x13
    Instruction {name: "INC D", bytes: 1, cycles: 1}, // 0x14
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x15
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x16
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x17
    Instruction {name: "JR s8", bytes: 2, cycles: 3}, // 0x18
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x19
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x1A
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x1B
    Instruction {name: "INC E", bytes: 1, cycles: 1}, // 0x1C
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x1D
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x1E
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x1F
    Instruction {name: "JR NZ, s8", bytes: 2, cycles: 3}, // 0x20
    Instruction {name: "LD HL, d16", bytes: 3, cycles: 3}, // 0x21
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x22
    Instruction {name: "INC HL", bytes: 1, cycles: 2}, // 0x23
    Instruction {name: "INC H", bytes: 1, cycles: 1}, // 0x24
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x25
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x26
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x27
    Instruction {name: "JR Z, s8", bytes: 2, cycles: 3}, // 0x28
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x29
    Instruction {name: "LD A, (HL+)", bytes: 1, cycles: 2}, // 0x2A
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x2B
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x2C
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x2D
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x2E
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x2F
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x30
    Instruction {name: "LD SP, d16", bytes: 3, cycles: 3}, // 0x31
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x32
    Instruction {name: "INC SP", bytes: 1, cycles: 2}, // 0x33
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x34
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x35
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x36
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x37
    Instruction {name: "JR C, s8", bytes: 2, cycles: 3}, // 0x38
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x39
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x3A
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x3B
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x3C
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x3D
    Instruction {name: "LD A, d8", bytes: 2, cycles: 2}, // 0x3E
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x3F
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x40
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x41
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x42
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x43
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x44
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x45
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x46
    Instruction {name: "LD B, A", bytes: 1, cycles: 1}, // 0x47
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x48
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x49
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x4A
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x4B
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x4C
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x4D
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x4E
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x4F
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x50
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x51
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x52
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x53
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x54
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x55
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x56
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x57
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x58
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x59
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x5A
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x5B
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x5C
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x5D
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x5E
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x5F
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x60
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x61
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x62
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x63
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x64
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x65
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x66
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x67
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x68
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x69
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x6A
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x6B
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x6C
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x6D
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x6E
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x6F
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x70
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x71
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x72
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x73
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x74
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x75
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x76
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x77
    Instruction {name: "LD A, B", bytes: 1, cycles: 1}, // 0x78
    Instruction {name: "LD A, C", bytes: 1, cycles: 1}, // 0x79
    Instruction {name: "LD A, D", bytes: 1, cycles: 1}, // 0x7A
    Instruction {name: "LD A, E", bytes: 1, cycles: 1}, // 0x7B
    Instruction {name: "LD A, H", bytes: 1, cycles: 1}, // 0x7C
    Instruction {name: "LD A, L", bytes: 1, cycles: 1}, // 0x7D
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x7E
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x7F
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x80
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x81
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x82
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x83
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x84
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x85
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x86
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x87
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x88
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x89
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x8A
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x8B
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x8C
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x8D
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x8E
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x8F
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x90
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x91
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x92
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x93
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x94
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x95
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x96
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x97
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x98
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x99
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x9A
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x9B
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x9C
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x9D
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x9E
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x9F
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xA0
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xA1
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xA2
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xA3
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xA4
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xA5
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xA6
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xA7
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xA8
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xA9
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xAA
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xAB
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xAC
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xAD
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xAE
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xAF
    Instruction {name: "OR B", bytes: 1, cycles: 1}, // 0xB0
    Instruction {name: "OR C", bytes: 1, cycles: 1}, // 0xB1
    Instruction {name: "OR D", bytes: 1, cycles: 1}, // 0xB2
    Instruction {name: "OR E", bytes: 1, cycles: 1}, // 0xB3
    Instruction {name: "OR H", bytes: 1, cycles: 1}, // 0xB4
    Instruction {name: "OR L", bytes: 1, cycles: 1}, // 0xB5
    Instruction {name: "OR (HL)", bytes: 1, cycles: 2}, // 0xB6
    Instruction {name: "OR A", bytes: 1, cycles: 1}, // 0xB7
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xB8
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xB9
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xBA
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xBB
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xBC
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xBD
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xBE
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xBF
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xC0
    Instruction {name: "POP BC", bytes: 1, cycles: 3}, // 0xC1
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xC2
    Instruction {name: "JP a16", bytes: 3, cycles: 4}, // 0xC3
    Instruction {name: "CALL NZ, a16", bytes: 3, cycles: 6}, // 0xC4
    Instruction {name: "PUSH BC", bytes: 1, cycles: 4}, // 0xC5
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xC6
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xC7
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xC8
    Instruction {name: "RET", bytes: 1, cycles: 4}, // 0xC9
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xCA
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xCB
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xCC
    Instruction {name: "CALL a16", bytes: 3, cycles: 6}, // 0xCD
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xCE
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xCF
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xD0
    Instruction {name: "POP DE", bytes: 1, cycles: 3}, // 0xD1
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xD2
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xD3
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xD4
    Instruction {name: "PUSH DE", bytes: 1, cycles: 4}, // 0xD5
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xD6
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xD7
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xD8
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xD9
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xDA
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xDB
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xDC
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xDD
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xDE
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xDF
    Instruction {name: "LD (a8), A", bytes: 2, cycles: 3}, // 0xE0
    Instruction {name: "POP HL", bytes: 1, cycles: 3}, // 0xE1
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xE2
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xE3
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xE4
    Instruction {name: "PUSH HL", bytes: 1, cycles: 4}, // 0xE5
    Instruction {name: "AND d8", bytes: 2, cycles: 2}, // 0xE6
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xE7
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xE8
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xE9
    Instruction {name: "LD (a16), A", bytes: 3, cycles: 4}, // 0xEA
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xEB
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xEC
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xED
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xEE
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xEF
    Instruction {name: "LD A, (a8)", bytes: 2, cycles: 3}, // 0xF0
    Instruction {name: "POP AF", bytes: 1, cycles: 3}, // 0xF1
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xF2
    Instruction {name: "DI", bytes: 1, cycles: 1}, // 0xF3
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xF4
    Instruction {name: "PUSH AF", bytes: 1, cycles: 4}, // 0xF5
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xF6
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xF7
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xF8
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xF9
    Instruction {name: "LD A, (a16)", bytes: 3, cycles: 4}, // 0xFA
    Instruction {name: "EI", bytes: 1, cycles: 1}, // 0xFB
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xFC
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xFD
    Instruction {name: "CP d8", bytes: 2, cycles: 2}, // 0xFE
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xFF
];

pub const OPCODES_CB: [Instruction; 256] = [
    Instruction {name: "UNDEFINED", bytes: 2, cycles: 2}, // 0x00
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x01
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x02
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x03
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x04
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x05
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x06
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x07
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x08
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x09
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x0A
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x0B
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x0C
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x0D
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x0E
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x0F
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x10
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x11
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x12
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x13
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x14
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x15
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x16
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x17
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x18
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x19
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x1A
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x1B
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x1C
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x1D
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x1E
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x1F
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x20
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x21
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x22
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x23
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x24
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x25
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x26
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x27
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x28
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x29
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x2A
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x2B
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x2C
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x2D
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x2E
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x2F
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x30
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x31
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x32
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x33
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x34
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x35
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x36
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x37
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x38
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x39
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x3A
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x3B
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x3C
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x3D
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x3E
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x3F
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x40
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x41
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x42
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x43
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x44
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x45
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x46
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x47
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x48
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x49
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x4A
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x4B
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x4C
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x4D
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x4E
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x4F
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x50
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x51
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x52
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x53
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x54
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x55
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x56
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x57
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x58
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x59
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x5A
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x5B
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x5C
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x5D
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x5E
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x5F
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x60
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x61
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x62
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x63
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x64
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x65
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x66
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x67
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x68
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x69
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x6A
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x6B
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x6C
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x6D
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x6E
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x6F
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x70
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x71
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x72
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x73
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x74
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x75
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x76
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x77
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x78
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x79
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x7A
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x7B
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x7C
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x7D
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x7E
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x7F
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x80
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x81
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x82
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x83
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x84
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x85
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x86
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x87
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x88
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x89
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x8A
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x8B
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x8C
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x8D
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x8E
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x8F
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x90
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x91
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x92
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x93
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x94
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x95
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x96
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x97
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x98
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x99
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x9A
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x9B
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x9C
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x9D
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x9E
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0x9F
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xA0
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xA1
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xA2
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xA3
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xA4
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xA5
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xA6
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xA7
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xA8
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xA9
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xAA
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xAB
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xAC
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xAD
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xAE
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xAF
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xB0
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xB1
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xB2
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xB3
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xB4
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xB5
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xB6
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xB7
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xB8
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xB9
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xBA
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xBB
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xBC
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xBD
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xBE
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xBF
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xC0
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xC1
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xC2
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xC3
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xC4
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xC5
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xC6
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xC7
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xC8
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xC9
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xCA
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xCB
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xCC
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xCD
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xCE
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xCF
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xD0
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xD1
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xD2
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xD3
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xD4
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xD5
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xD6
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xD7
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xD8
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xD9
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xDA
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xDB
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xDC
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xDD
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xDE
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xDF
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xE0
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xE1
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xE2
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xE3
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xE4
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xE5
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xE6
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xE7
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xE8
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xE9
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xEA
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xEB
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xEC
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xED
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xEE
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xEF
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xF0
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xF1
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xF2
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xF3
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xF4
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xF5
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xF6
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xF7
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xF8
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xF9
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xFA
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xFB
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xFC
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xFD
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xFE
    Instruction {name: "UNDEFINED", bytes: 0, cycles: 0}, // 0xFF
];

