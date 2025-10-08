//http://marc.rawer.de/Gameboy/Docs/GBCPUman.pdf
mod cpu;

fn main() {
    let mut cpu = cpu::CPU::new();
    cpu.step();
}
