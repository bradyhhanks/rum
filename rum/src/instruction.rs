use bitpack::getu;

#[derive(Debug, PartialEq, Eq)]
pub enum Instruction {
    ThreeReg { opcode: u32, a: usize, b: usize, c: usize },
    LoadValue { a: usize, value: u32 },
}

pub fn decode(word: u32) -> Result<Instruction, String> {
    let word = word as u64;
    let opcode = getu(word, 4, 28).unwrap() as u32;

    // Load value has a different layout than the other instructions
    if opcode == 13 {
        let a = getu(word, 3, 25).unwrap() as usize;
        let value = getu(word, 25, 0).unwrap() as u32;
        Ok(Instruction::LoadValue { a, value })
    } else if opcode <= 12 {
        let a = getu(word, 3, 6).unwrap() as usize;
        let b = getu(word, 3, 3).unwrap() as usize;
        let c = getu(word, 3, 0).unwrap() as usize;
        Ok(Instruction::ThreeReg { opcode, a, b, c })
    } else {
        Err(format!("Invalid opcode: {}", opcode))
    }
}
