use crate::instruction::{decode, Instruction};
use crate::memory::Memory;
use std::io::{ErrorKind, Read, Write};

pub struct Machine {
    pub registers: [u32; 8],
    pub pc: u32,
    pub memory: Memory,
    halted: bool,
}

impl Machine {
    pub fn new(program: Vec<u32>) -> Result<Self, String> {
        Ok(Self {
            registers: [0; 8],
            pc: 0,
            memory: Memory::new(program)?,
            halted: false,
        })
    }

    pub fn run<R: Read, W: Write>(&mut self, input: &mut R, output: &mut W) -> Result<(), String> {
        while !self.halted {
            self.step(input, output)?;
        }
        Ok(())
    }

    #[inline(never)]
    fn read_register(&self, reg: usize) -> u32 {
        self.registers[reg]
    }

    #[inline(never)]
    fn next_instruction(&mut self) -> Result<Instruction, String> {
        let word = self.memory.load(0, self.pc)?;

        // PC moves forward before executing
        self.pc = self.pc.wrapping_add(1);
        decode(word)
    }

    #[inline(never)]
    pub fn step<R: Read, W: Write>(&mut self, input: &mut R, output: &mut W) -> Result<(), String> {
        if self.halted {
            return Ok(());
        }

        let instruction = self.next_instruction()?;

        match instruction {
            Instruction::LoadValue { a, value } => self.registers[a] = value,
            Instruction::ThreeReg { opcode, a, b, c } => {
                match opcode {
                    0 => {
                        if self.registers[c] != 0 {
                            self.registers[a] = self.registers[b];
                        }
                    }
                    1 => {
                        self.registers[a] = self.memory.load(self.registers[b], self.registers[c])?;
                    }
                    2 => {
                        self.memory.store(self.registers[a], self.registers[b], self.registers[c])?;
                    }
                    // Keep the result within 32 bits
                    3 => {
                        let first = self.read_register(b);
                        let second = self.read_register(c);
                        self.registers[a] = first.wrapping_add(second);
                    }
                    4 => {
                        let first = self.read_register(b);
                        let second = self.read_register(c);
                        self.registers[a] = first.wrapping_mul(second);
                    }
                    5 => {
                        if self.registers[c] == 0 {
                            return Err("Division by zero".to_string());
                        }
                        self.registers[a] = self.registers[b] / self.registers[c];
                    }
                    6 => self.registers[a] = !(self.registers[b] & self.registers[c]),
                    7 => self.halted = true,
                    8 => {
                        let size = self.registers[c];
                        self.registers[b] = self.memory.map(size)?;
                    }
                    9 => self.memory.unmap(self.registers[c])?,
                    10 => {
                        if self.registers[c] > 255 {
                            return Err("Output is larger than 255".to_string());
                        }
                        output.write_all(&[self.registers[c] as u8]).map_err(|e| e.to_string())?;
                        output.flush().map_err(|e| e.to_string())?;
                    }
                    11 => {
                        // EOF is all 1s, not a zero byte
                        let mut byte = [0u8; 1];
                        loop {
                            match input.read(&mut byte) {
                                Ok(0) => self.registers[c] = u32::MAX,
                                Ok(_) => self.registers[c] = byte[0] as u32,
                                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                                Err(e) => return Err(e.to_string()),
                            }
                            break;
                        }
                    }
                    12 => {
                        self.memory.load_program(self.registers[b])?;
                        self.pc = self.registers[c];
                    }
                    _ => return Err("Invalid instruction".to_string()),
                }
            }
        }
        Ok(())
    }
}