//http://marc.rawer.de/Gameboy/Docs/GBCPUman.pdf
mod cpu;
mod memory;
mod rom;

use std::io::{self, Read};

use cpu::CPU;
use memory::MMU;

fn main() {
    const KB_32: usize = 32 * 1024;
    let mut cpu = CPU::new();
    let mmu: MMU = MMU::new();
    while true {

        cpu.step();
        let mut _buf = String::new();
        let _ = io::stdin().read_line(&mut _buf);
    }
    //let result: u8 = mmu.read(KB_32 as u16);
    //println!("Read value: {}",result);
}
