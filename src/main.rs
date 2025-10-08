//http://marc.rawer.de/Gameboy/Docs/GBCPUman.pdf
mod cpu;
mod memory;
mod rom;

use cpu::CPU;
use memory::MMU;

fn main() {
    const KB_32: usize = 32 * 1024;
    let mut cpu = CPU::new();
    let mmu: MMU = MMU::new();
    cpu.step();
    let result: u8 = mmu.read(KB_32 as u16);
    println!("Read value: {}",result);
}
