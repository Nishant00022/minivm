mod assembler;
mod bytecode;
mod disassembler;
mod isa;
mod vm;

use std::env;
use std::fs;
use std::process;

use assembler::assemble_source;
use bytecode::{read_bytecode_file, write_bytecode_file};
use disassembler::disassemble_code;
use vm::run_vm;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_usage();
        process::exit(1);
    }

    let command = &args[1];

    if command == "asm" {
        run_asm_command(&args);
    } else if command == "run" {
        run_run_command(&args);
    } else if command == "dis" {
        run_dis_command(&args);
    } else {
        eprintln!("unknown command: {}", command);
        print_usage();
        process::exit(1);
    }
}

fn run_asm_command(args: &[String]) {
    if args.len() != 5 {
        eprintln!("usage: minivm asm <input.tasm> -o <output.tbc>");
        process::exit(1);
    }

    let input_file = &args[2];

    if args[3] != "-o" {
        eprintln!("expected -o before output file");
        process::exit(1);
    }

    let output_file = &args[4];

    let source = match fs::read_to_string(input_file) {
        Ok(text) => text,

        Err(error) => {
            eprintln!("could not read {}: {}", input_file, error);
            process::exit(1);
        }
    };

    let (code, warnings) = match assemble_source(&source) {
        Ok(result) => result,

        Err(message) => {
            eprintln!("assembler error: {}", message);
            process::exit(1);
        }
    };

    for warning in warnings {
        eprintln!("{}", warning);
    }

    match write_bytecode_file(output_file, &code) {
        Ok(_) => {
            println!("wrote {}", output_file);
        }

        Err(message) => {
            eprintln!("{}", message);
            process::exit(1);
        }
    }
}

fn run_run_command(args: &[String]) {
    let mut trace = false;
    let input_file: &String;

    if args.len() == 3 {
        input_file = &args[2];
    } else if args.len() == 4 && args[2] == "--trace" {
        trace = true;
        input_file = &args[3];
    } else {
        eprintln!("usage: minivm run [--trace] <input.tbc>");
        process::exit(1);
    }

    let code = match read_bytecode_file(input_file) {
        Ok(code) => code,

        Err(message) => {
            eprintln!("{}", message);
            process::exit(1);
        }
    };

    match run_vm(&code, trace) {
        Ok(_) => {}

        Err(message) => {
            eprintln!("{}", message);
            process::exit(1);
        }
    }
}

fn run_dis_command(args: &[String]) {
    if args.len() != 3 {
        eprintln!("usage: minivm dis <input.tbc>");
        process::exit(1);
    }

    let input_file = &args[2];

    let code = match read_bytecode_file(input_file) {
        Ok(code) => code,

        Err(message) => {
            eprintln!("{}", message);
            process::exit(1);
        }
    };

    let assembly = match disassemble_code(&code) {
        Ok(text) => text,

        Err(message) => {
            eprintln!("{}", message);
            process::exit(1);
        }
    };

    print!("{}", assembly);
}

fn print_usage() {
    eprintln!("usage:");
    eprintln!("  minivm asm <input.tasm> -o <output.tbc>");
    eprintln!("  minivm run <input.tbc>");
    eprintln!("  minivm run --trace <input.tbc>");
    eprintln!("  minivm dis <input.tbc>");
}
