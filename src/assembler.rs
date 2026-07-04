use crate::isa::{Op, encode_op};

pub fn assemble_source(source: &str) -> Result<(Vec<u8>, Vec<String>), String> {
    let mut code: Vec<u8> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();

    let mut last_instruction_was_halt = false;

    for (index, line) in source.lines().enumerate() {
        let line_number = index + 1;

        // Remove UTF-8 BOM if PowerShell/Windows adds it
        let line = line.trim_start_matches('\u{feff}');

        // Remove comments
        let without_comment = match line.split_once(';') {
            Some((before_comment, _comment)) => before_comment,
            None => line,
        };

        let clean_line = without_comment.trim();

        // Ignore blank lines
        if clean_line.is_empty() {
            continue;
        }

        last_instruction_was_halt = false;

        let parts: Vec<&str> = clean_line.split_whitespace().collect();

        let mnemonic = parts[0].to_uppercase();

        match mnemonic.as_str() {
            "PUSH" => {
                if parts.len() != 2 {
                    return Err(format!("line {}: PUSH needs one i64 operand", line_number));
                }

                let number = match parts[1].parse::<i64>() {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(format!("line {}: PUSH operand must be an i64", line_number));
                    }
                };

                encode_op(Op::Push(number), &mut code);
            }

            "POP" => {
                check_no_operand(&parts, line_number, "POP")?;
                encode_op(Op::Pop, &mut code);
            }

            "DUP" => {
                check_no_operand(&parts, line_number, "DUP")?;
                encode_op(Op::Dup, &mut code);
            }

            "SWAP" => {
                check_no_operand(&parts, line_number, "SWAP")?;
                encode_op(Op::Swap, &mut code);
            }

            "ADD" => {
                check_no_operand(&parts, line_number, "ADD")?;
                encode_op(Op::Add, &mut code);
            }

            "SUB" => {
                check_no_operand(&parts, line_number, "SUB")?;
                encode_op(Op::Sub, &mut code);
            }

            "MUL" => {
                check_no_operand(&parts, line_number, "MUL")?;
                encode_op(Op::Mul, &mut code);
            }

            "DIV" => {
                check_no_operand(&parts, line_number, "DIV")?;
                encode_op(Op::Div, &mut code);
            }

            "MOD" => {
                check_no_operand(&parts, line_number, "MOD")?;
                encode_op(Op::Mod, &mut code);
            }

            "NEG" => {
                check_no_operand(&parts, line_number, "NEG")?;
                encode_op(Op::Neg, &mut code);
            }

            "LOAD" => {
                if parts.len() != 2 {
                    return Err(format!("line {}: LOAD needs one slot operand", line_number));
                }

                let slot = parse_slot(parts[1], line_number, "LOAD")?;

                encode_op(Op::Load(slot), &mut code);
            }

            "STORE" => {
                if parts.len() != 2 {
                    return Err(format!(
                        "line {}: STORE needs one slot operand",
                        line_number
                    ));
                }

                let slot = parse_slot(parts[1], line_number, "STORE")?;

                encode_op(Op::Store(slot), &mut code);
            }

            "PRINT" => {
                check_no_operand(&parts, line_number, "PRINT")?;
                encode_op(Op::Print, &mut code);
            }

            "HALT" => {
                check_no_operand(&parts, line_number, "HALT")?;
                encode_op(Op::Halt, &mut code);
                last_instruction_was_halt = true;
            }

            _ => {
                return Err(format!(
                    "line {}: unknown instruction {}",
                    line_number, parts[0]
                ));
            }
        }
    }

    if !last_instruction_was_halt {
        warnings.push("warning: program does not end with HALT".to_string());
    }

    Ok((code, warnings))
}

fn check_no_operand(parts: &[&str], line_number: usize, instruction: &str) -> Result<(), String> {
    if parts.len() != 1 {
        return Err(format!(
            "line {}: {} does not take any operand",
            line_number, instruction
        ));
    }

    Ok(())
}

fn parse_slot(text: &str, line_number: usize, instruction: &str) -> Result<u8, String> {
    let number = match text.parse::<i64>() {
        Ok(value) => value,
        Err(_) => {
            return Err(format!(
                "line {}: {} slot must be a number from 0 to 255",
                line_number, instruction
            ));
        }
    };

    if number < 0 || number > 255 {
        return Err(format!(
            "line {}: {} slot must be from 0 to 255",
            line_number, instruction
        ));
    }

    Ok(number as u8)
}
