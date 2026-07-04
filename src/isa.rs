#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Op {
    Push(i64),
    Pop,
    Dup,
    Swap,

    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Neg,

    Load(u8),
    Store(u8),

    Print,
    Halt,
}

pub fn encode_op(op: Op, code: &mut Vec<u8>) {
    match op {
        Op::Push(n) => {
            code.push(0x01);
            code.extend_from_slice(&n.to_le_bytes());
        }

        Op::Pop => code.push(0x02),
        Op::Dup => code.push(0x03),
        Op::Swap => code.push(0x04),

        Op::Add => code.push(0x10),
        Op::Sub => code.push(0x11),
        Op::Mul => code.push(0x12),
        Op::Div => code.push(0x13),
        Op::Mod => code.push(0x14),
        Op::Neg => code.push(0x15),

        Op::Load(slot) => {
            code.push(0x40);
            code.push(slot);
        }

        Op::Store(slot) => {
            code.push(0x41);
            code.push(slot);
        }

        Op::Print => code.push(0x60),
        Op::Halt => code.push(0xFF),
    }
}

pub fn decode_op(code: &[u8], ip: usize) -> Result<(Op, usize), String> {
    if ip >= code.len() {
        return Err("truncated instruction".to_string());
    }

    let opcode = code[ip];

    match opcode {
        0x01 => {
            if ip + 9 > code.len() {
                return Err("truncated instruction".to_string());
            }

            let mut bytes = [0u8; 8];
            bytes.copy_from_slice(&code[ip + 1..ip + 9]);

            let number = i64::from_le_bytes(bytes);

            Ok((Op::Push(number), 9))
        }

        0x02 => Ok((Op::Pop, 1)),
        0x03 => Ok((Op::Dup, 1)),
        0x04 => Ok((Op::Swap, 1)),

        0x10 => Ok((Op::Add, 1)),
        0x11 => Ok((Op::Sub, 1)),
        0x12 => Ok((Op::Mul, 1)),
        0x13 => Ok((Op::Div, 1)),
        0x14 => Ok((Op::Mod, 1)),
        0x15 => Ok((Op::Neg, 1)),

        0x40 => {
            if ip + 2 > code.len() {
                return Err("truncated instruction".to_string());
            }

            let slot = code[ip + 1];

            Ok((Op::Load(slot), 2))
        }

        0x41 => {
            if ip + 2 > code.len() {
                return Err("truncated instruction".to_string());
            }

            let slot = code[ip + 1];

            Ok((Op::Store(slot), 2))
        }

        0x60 => Ok((Op::Print, 1)),
        0xFF => Ok((Op::Halt, 1)),

        _ => Err(format!("unknown opcode 0x{:02X}", opcode)),
    }
}

pub fn op_to_asm(op: Op) -> String {
    match op {
        Op::Push(n) => {
            format!("PUSH {}", n)
        }

        Op::Pop => "POP".to_string(),

        Op::Dup => "DUP".to_string(),

        Op::Swap => "SWAP".to_string(),

        Op::Add => "ADD".to_string(),

        Op::Sub => "SUB".to_string(),

        Op::Mul => "MUL".to_string(),

        Op::Div => "DIV".to_string(),

        Op::Mod => "MOD".to_string(),

        Op::Neg => "NEG".to_string(),

        Op::Load(slot) => {
            format!("LOAD {}", slot)
        }

        Op::Store(slot) => {
            format!("STORE {}", slot)
        }

        Op::Print => "PRINT".to_string(),

        Op::Halt => "HALT".to_string(),
    }
}
