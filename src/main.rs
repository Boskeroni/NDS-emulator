mod cpu;
mod memory;

fn main() {
    // cpu::decode_arm(20);
    let i = cpu::decode_thumb(20);
    let mut cpu = cpu::Nds9::new();
    let mut mem = memory::Memory::new();

    cpu::execute_thumb(20, i, &mut cpu, &mut mem);
}
