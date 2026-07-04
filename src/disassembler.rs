use crate::isa::{decode_op, op_to_asm};

pub fn disassemble_code(code: &[u8]) -> Result<String, String> {
    let mut output = String::new();
    let mut ip: usize = 0;

    while ip < code.len() {
        let current_ip = ip;

        let decoded = decode_op(code, ip);

        let (op, size) = match decoded {
            Ok(value) => value,

            Err(message) => {
                return Err(format!(
                    "disassemble error at ip=0x{:04X}: {}",
                    current_ip, message
                ));
            }
        };

        let line = op_to_asm(op);

        output.push_str(&line);
        output.push('\n');

        ip = ip + size;
    }

    Ok(output)
}
