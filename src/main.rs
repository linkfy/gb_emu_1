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

fn main() -> Result<(), Box<dyn std::error::Error>>{
    const KB_32: usize = 32 * 1024;
    //let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/01-special.gb");
    let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/02-interrupts.gb");
    //let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/03-op sp,hl.gb");
    //let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/tt.gb");
    let rom: ROM = ROM::open(rom_path)?;
    let mut mmu: MMU = MMU::new(&rom);
    let mut cpu = CPU::new(&mut mmu);
    while true {
        // Decode instruction
        cpu.step(false);
        // let mut _buf = String::new();
        // let _ = io::stdin().read_line(&mut _buf);
    };
    Ok(())

    //let result: u8 = mmu.read(KB_32 as u16);
    //println!("Read value: {}",result);
}
