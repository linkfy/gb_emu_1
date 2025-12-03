//http://marc.rawer.de/Gameboy/Docs/GBCPUman.pdf
mod cpu;
mod memory;
mod rom;
mod instructions;

use std::io::{self, Read};
use std::path::{Path};

use cpu::CPU;
use memory::MMU;
use rom::ROM;

fn print_vram_ascii(cpu:&CPU) {
    for y in 0..18 { // 32 tiles x row
        for x in 0..20 {
            let tile = cpu.mmu.vram[0x1800 + y * 32 + x];
            let c = match tile {
                0x00 => ' ',
                0xFF => '#',
                0x80..=0xCF => '.',
                _=> '*',
            };
            print!("{}", c);
        }
        println!();

    }
}

fn main() -> Result<(), Box<dyn std::error::Error>>{
    const KB_32: usize = 32 * 1024;
    //let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/01-special.gb");
    //let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/02-interrupts.gb");
    //let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/03-op sp,hl.gb");
    //let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/04-op r,imm.gb");
    //let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/05-op rp.gb");
    //let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/06-ld r,r.gb");
    //let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/07-jr,jp,call,ret,rst.gb");
    //let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/08-misc instrs.gb");
    //let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/09-op r,r.gb");
    //let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/10-bit ops.gb");
    let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/11-op a,(hl).gb");
    //let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/tt.gb");
    let rom: ROM = ROM::open(rom_path)?;
    let mut mmu: MMU = MMU::new(&rom);
    let mut cpu = CPU::new(&mut mmu);
    
    while true {
        // Decode instruction
        cpu.step(false);
        // if cpu.mmu.lcdc & 0x80 != 0 && counter % 200000 == 0 {
        //     println!("Render!");
        //     print_vram_ascii(&cpu);
        // }
        
        
        // let mut _buf = String::new();
        // let _ = io::stdin().read_line(&mut _buf);
    };
    Ok(())

    //let result: u8 = mmu.read(KB_32 as u16);
    //println!("Read value: {}",result);
}
