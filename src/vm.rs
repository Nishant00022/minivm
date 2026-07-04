use crate::isa::{Op, decode_op, op_to_asm};

const MAX_STACK: usize = 1024;

pub fn run_vm(code: &[u8], trace: bool) -> Result<(), String> {
    let mut ip: usize = 0;
    let mut stack: Vec<i64> = Vec::new();
    let mut globals = [0i64; 256];

    loop {
        if ip >= code.len() {
            return Err(format!("trap at ip=0x{:04X}: ip past end without HALT", ip));
        }

        let current_ip = ip;

        let decoded = decode_op(code, ip);

        let (op, size) = match decoded {
            Ok(value) => value,
            Err(message) => {
                return Err(format!("trap at ip=0x{:04X}: {}", current_ip, message));
            }
        };

        if trace {
            println!(
                "ip=0x{:04X} {} stack={:?}",
                current_ip,
                op_to_asm(op),
                stack
            );
        }

        ip = ip + size;

        match op {
            Op::Push(n) => {
                if stack.len() >= MAX_STACK {
                    return Err(format!("trap at ip=0x{:04X}: stack overflow", current_ip));
                }

                stack.push(n);
            }

            Op::Pop => {
                if stack.is_empty() {
                    return Err(format!(
                        "trap at ip=0x{:04X}: stack underflow (POP on empty stack)",
                        current_ip
                    ));
                }

                stack.pop();
            }

            Op::Dup => {
                if stack.is_empty() {
                    return Err(format!(
                        "trap at ip=0x{:04X}: stack underflow (DUP on empty stack)",
                        current_ip
                    ));
                }

                if stack.len() >= MAX_STACK {
                    return Err(format!("trap at ip=0x{:04X}: stack overflow", current_ip));
                }

                let value = stack[stack.len() - 1];
                stack.push(value);
            }

            Op::Swap => {
                if stack.len() < 2 {
                    return Err(format!(
                        "trap at ip=0x{:04X}: stack underflow (SWAP needs two values)",
                        current_ip
                    ));
                }

                let last = stack.len() - 1;
                stack.swap(last, last - 1);
            }

            Op::Add => {
                let b = pop_value(&mut stack, current_ip, "ADD")?;
                let a = pop_value(&mut stack, current_ip, "ADD")?;

                stack.push(a + b);
            }

            Op::Sub => {
                let b = pop_value(&mut stack, current_ip, "SUB")?;
                let a = pop_value(&mut stack, current_ip, "SUB")?;

                stack.push(a - b);
            }

            Op::Mul => {
                let b = pop_value(&mut stack, current_ip, "MUL")?;
                let a = pop_value(&mut stack, current_ip, "MUL")?;

                stack.push(a * b);
            }

            Op::Div => {
                let b = pop_value(&mut stack, current_ip, "DIV")?;
                let a = pop_value(&mut stack, current_ip, "DIV")?;

                if b == 0 {
                    return Err(format!("trap at ip=0x{:04X}: division by zero", current_ip));
                }

                stack.push(a / b);
            }

            Op::Mod => {
                let b = pop_value(&mut stack, current_ip, "MOD")?;
                let a = pop_value(&mut stack, current_ip, "MOD")?;

                if b == 0 {
                    return Err(format!("trap at ip=0x{:04X}: modulo by zero", current_ip));
                }

                stack.push(a % b);
            }

            Op::Neg => {
                let a = pop_value(&mut stack, current_ip, "NEG")?;

                stack.push(-a);
            }

            Op::Load(slot) => {
                let value = globals[slot as usize];

                if stack.len() >= MAX_STACK {
                    return Err(format!("trap at ip=0x{:04X}: stack overflow", current_ip));
                }

                stack.push(value);
            }

            Op::Store(slot) => {
                let value = pop_value(&mut stack, current_ip, "STORE")?;

                globals[slot as usize] = value;
            }

            Op::Print => {
                let value = pop_value(&mut stack, current_ip, "PRINT")?;

                println!("{}", value);
            }

            Op::Halt => {
                break;
            }
        }
    }

    Ok(())
}

fn pop_value(stack: &mut Vec<i64>, ip: usize, instruction: &str) -> Result<i64, String> {
    match stack.pop() {
        Some(value) => Ok(value),
        None => Err(format!(
            "trap at ip=0x{:04X}: stack underflow ({} needs value)",
            ip, instruction
        )),
    }
}
