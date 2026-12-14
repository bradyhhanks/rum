use rum::instruction::{decode, Instruction};
use rum::loader::{load_file, read_program};
use rum::machine::Machine;
use rum::memory::Memory;
use std::io::{self, Cursor, Read, Write};

fn op(code: u32, a: u32, b: u32, c: u32) -> u32 {
    (code << 28) | (a << 6) | (b << 3) | c
}

fn value(a: u32, n: u32) -> u32 {
    (13 << 28) | (a << 25) | n
}

fn run(program: Vec<u32>, bytes: &[u8]) -> (Machine, Vec<u8>) {
    let mut machine = Machine::new(program).unwrap();
    let mut out = Vec::new();
    machine.run(&mut Cursor::new(bytes), &mut out).unwrap();
    (machine, out)
}

#[test]
fn loader() {
    let bytes = [0x12, 0x34, 0x56, 0x78, 0x70, 0, 0, 0];
    assert_eq!(read_program(&bytes[..]).unwrap(), vec![0x12345678, 0x70000000]);
    assert!(read_program(&bytes[..7]).is_err());
    assert!(load_file("nonexistent-test-file.um").is_err());
}

#[test]
fn decoding() {
    assert_eq!(decode(0x300001D5).unwrap(), Instruction::ThreeReg { opcode: 3, a: 7, b: 2, c: 5 });
    for opcode in 0..13 {
        for a in 0..8 {
            for b in 0..8 {
                for c in 0..8 {
                    assert_eq!(decode(op(opcode, a, b, c)).unwrap(), Instruction::ThreeReg {
                        opcode, a: a as usize, b: b as usize, c: c as usize,
                    });
                }
            }
        }
    }
    assert_eq!(decode(0xDFFFFFFF).unwrap(), Instruction::LoadValue { a: 7, value: 0x1FFFFFF });
    assert_eq!(decode(value(0, 0)).unwrap(), Instruction::LoadValue { a: 0, value: 0 });
    assert!(decode(0xE0000000).is_err());
    assert!(decode(0xF0000000).is_err());
}

#[test]
fn memory_mapping() {
    let mut memory = Memory::new(vec![7]).unwrap();
    assert_eq!(memory.load(0, 0).unwrap(), 7);
    let id = memory.map(3).unwrap();
    assert_ne!(id, 0);
    for i in 0..3 {
        assert_eq!(memory.load(id, i).unwrap(), 0);
    }
    memory.store(id, 1, 200).unwrap();
    assert_eq!(memory.load(id, 1).unwrap(), 200);
    let other = memory.map(0).unwrap();
    assert_ne!(id, other);
    assert!(memory.load(other, 0).is_err());
    assert!(memory.store(id, 3, 1).is_err());
    assert!(memory.load(u32::MAX, 0).is_err());
    memory.unmap(id).unwrap();
    assert!(memory.load(id, 0).is_err());
    assert!(memory.unmap(id).is_err());
    for _ in 0..100 {
        assert_eq!(memory.map(3).unwrap(), id);
        assert_eq!(memory.load(id, 1).unwrap(), 0);
        memory.unmap(id).unwrap();
    }
    assert!(memory.unmap(0).is_err());
}

#[test]
fn program_copy() {
    let mut memory = Memory::new(vec![1]).unwrap();
    let id = memory.map(2).unwrap();
    memory.store(id, 0, 4).unwrap();
    memory.load_program(id).unwrap();
    assert_eq!(memory.load(0, 0).unwrap(), 4);
    memory.store(0, 0, 5).unwrap();
    assert_eq!(memory.load(id, 0).unwrap(), 4);
    memory.load_program(0).unwrap();
    assert_eq!(memory.load(0, 0).unwrap(), 5);
    assert!(memory.load_program(99).is_err());
}

#[test]
fn halt_and_initial_state() {
    let (m, out) = run(vec![op(7, 0, 0, 0)], &[]);
    assert_eq!(m.registers, [0; 8]);
    assert_eq!(m.pc, 1);
    assert!(out.is_empty());
}

#[test]
fn arithmetic() {
    let (m, _) = run(vec![
        value(0, 10), value(1, 3), op(3, 2, 0, 1),
        op(4, 3, 0, 1), op(5, 4, 0, 1), op(6, 5, 0, 1),
        op(7, 0, 0, 0),
    ], &[]);
    assert_eq!(m.registers[2], 13);
    assert_eq!(m.registers[3], 30);
    assert_eq!(m.registers[4], 3);
    assert_eq!(m.registers[5], !(10u32 & 3));
}

#[test]
fn wrapping_arithmetic() {
    let (m, _) = run(vec![
        op(6, 1, 0, 0), value(2, 66), op(3, 1, 1, 2),
        value(3, 65536), op(4, 4, 3, 3),
        value(5, 203), value(6, 3), op(5, 5, 5, 6), op(7, 0, 0, 0),
    ], &[]);
    assert_eq!(m.registers[1], 65);
    assert_eq!(m.registers[4], 0);
    assert_eq!(m.registers[5], 67);
}

#[test]
fn conditional_move() {
    let (m, _) = run(vec![
        value(0, 21), value(1, 42), op(0, 0, 1, 2),
        value(3, 1), op(0, 4, 1, 3), op(7, 0, 0, 0),
    ], &[]);
    assert_eq!(m.registers[0], 21);
    assert_eq!(m.registers[4], 42);
}

#[test]
fn memory_instructions() {
    let (m, _) = run(vec![
        value(0, 2), op(8, 0, 1, 0), value(2, 1), value(3, 77),
        op(2, 1, 2, 3), op(1, 4, 1, 2), op(9, 0, 0, 1),
        op(8, 0, 5, 0), op(1, 6, 5, 2), op(7, 0, 0, 0),
    ], &[]);
    assert_eq!(m.registers[4], 77);
    assert_eq!(m.registers[1], m.registers[5]);
    assert_eq!(m.registers[6], 0);
}

#[test]
fn jump() {
    let (m, _) = run(vec![value(1, 3), op(12, 0, 0, 1), value(2, 99), op(7, 0, 0, 0)], &[]);
    assert_eq!(m.registers[2], 0);
}

#[test]
fn load_another_program() {
    let mut m = Machine::new(vec![op(12, 0, 1, 2)]).unwrap();
    let id = m.memory.map(2).unwrap();
    m.memory.store(id, 0, value(3, 55)).unwrap();
    m.memory.store(id, 1, op(7, 0, 0, 0)).unwrap();
    m.registers[1] = id;
    m.run(&mut io::empty(), &mut Vec::new()).unwrap();
    assert_eq!(m.registers[3], 55);
    assert_eq!(m.memory.load(id, 1).unwrap(), op(7, 0, 0, 0));
}

#[test]
fn self_modifying_program() {
    let mut m = Machine::new(vec![op(2, 0, 1, 2), value(3, 99)]).unwrap();
    m.registers[1] = 1;
    m.registers[2] = op(7, 0, 0, 0);
    m.run(&mut io::empty(), &mut Vec::new()).unwrap();
    assert_eq!(m.registers[3], 0);
}

#[test]
fn input_and_output() {
    let bytes: Vec<u8> = (0..=255).collect();
    let mut program = Vec::new();
    for _ in 0..256 {
        program.push(op(11, 0, 0, 1));
        program.push(op(10, 0, 0, 1));
    }
    program.push(op(11, 0, 0, 2));
    program.push(op(7, 0, 0, 0));
    let (m, out) = run(program, &bytes);
    assert_eq!(out, bytes);
    assert_eq!(m.registers[2], u32::MAX);
}

#[derive(Default)]
struct TestOutput {
    bytes: Vec<u8>,
    flushes: usize,
}
impl Write for TestOutput {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        self.flushes += 1;
        Ok(())
    }
}

#[test]
fn immediate_flush() {
    let mut m = Machine::new(vec![value(1, 65), op(10, 0, 0, 1), op(7, 0, 0, 0)]).unwrap();
    let mut out = TestOutput::default();
    m.run(&mut io::empty(), &mut out).unwrap();
    assert_eq!(out.bytes, b"A".to_vec());
    assert_eq!(out.flushes, 1);
}

struct BrokenIo;
impl Read for BrokenIo {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::new(io::ErrorKind::Other, "read error"))
    }
}
impl Write for BrokenIo {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::Error::new(io::ErrorKind::Other, "write error"))
    }
    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}

#[test]
fn io_errors() {
    let mut m = Machine::new(vec![op(11, 0, 0, 0)]).unwrap();
    assert!(m.run(&mut BrokenIo, &mut Vec::new()).is_err());
    let mut m = Machine::new(vec![op(10, 0, 0, 0)]).unwrap();
    assert!(m.run(&mut io::empty(), &mut BrokenIo).is_err());
}

#[test]
fn machine_errors() {
    for program in [
        vec![], vec![0xE0000000], vec![op(5, 0, 0, 0)],
        vec![value(0, 256), op(10, 0, 0, 0)], vec![op(9, 0, 0, 0)],
        vec![value(1, 99), op(1, 0, 1, 0)],
        vec![value(1, 99), op(12, 0, 1, 0)],
    ] {
        let mut m = Machine::new(program).unwrap();
        assert!(m.run(&mut io::empty(), &mut Vec::new()).is_err());
    }
}
