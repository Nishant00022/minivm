# MiniVM

MiniVM is a simple stack-based bytecode virtual machine written in Rust using only the standard library.

It includes:

* An assembler
* A bytecode file format
* A stack-based virtual machine
* A disassembler
* Trace mode
* Trap/error handling

The full pipeline is:

```txt
program.tasm -> minivm asm -> program.tbc -> minivm run -> output
```

And the reverse disassembly pipeline is:

```txt
program.tbc -> minivm dis -> assembly text
```

---

## Build

```bash
cargo build
```

---

## Commands

### Assemble a `.tasm` file into `.tbc`

```bash
cargo run -- asm programs/arith.tasm -o programs/arith.tbc
```

### Run a `.tbc` bytecode file

```bash
cargo run -- run programs/arith.tbc
```

### Run with trace mode

```bash
cargo run -- run --trace programs/arith.tbc
```

### Disassemble a `.tbc` bytecode file

```bash
cargo run -- dis programs/arith.tbc
```

---

## Bytecode File Format

A `.tbc` file has this format:

| Part        |     Size | Description               |
| ----------- | -------: | ------------------------- |
| Magic       |  4 bytes | `MVM\0`                   |
| Version     |   1 byte | `0x01`                    |
| Code length |  4 bytes | `u32` little-endian       |
| Code        | variable | raw bytecode instructions |

The magic bytes are:

```txt
0x4D 0x56 0x4D 0x00
```

The version byte is:

```txt
0x01
```

---

## Instruction Set

MiniVM uses 64-bit signed integers.

It has:

* Operand stack with max size 1024
* 256 global `i64` slots
* Global slots are zero-initialized
* Instruction pointer only moves forward
* Program stops on `HALT`

|   Byte | Mnemonic  | Operand   | Effect                         |
| -----: | --------- | --------- | ------------------------------ |
| `0x01` | `PUSH n`  | `i64`     | Push `n`                       |
| `0x02` | `POP`     | none      | Discard top                    |
| `0x03` | `DUP`     | none      | Duplicate top                  |
| `0x04` | `SWAP`    | none      | Swap top two                   |
| `0x10` | `ADD`     | none      | Pop `b`, pop `a`, push `a + b` |
| `0x11` | `SUB`     | none      | Pop `b`, pop `a`, push `a - b` |
| `0x12` | `MUL`     | none      | Pop `b`, pop `a`, push `a * b` |
| `0x13` | `DIV`     | none      | Pop `b`, pop `a`, push `a / b` |
| `0x14` | `MOD`     | none      | Pop `b`, pop `a`, push `a % b` |
| `0x15` | `NEG`     | none      | Pop `a`, push `-a`             |
| `0x40` | `LOAD s`  | `u8` slot | Push global slot `s`           |
| `0x41` | `STORE s` | `u8` slot | Pop into global slot `s`       |
| `0x60` | `PRINT`   | none      | Pop and print with newline     |
| `0xFF` | `HALT`    | none      | Stop program                   |

---

## Assembly Syntax

One instruction per line:

```asm
PUSH 7
PUSH 3
ADD
PRINT
HALT
```

Comments start with `;`:

```asm
PUSH 7 ; this pushes 7
```

Mnemonics are case-insensitive:

```asm
push 7
push 3
add
print
halt
```

A program should end with `HALT`. If it does not, the assembler prints a warning.

---

## Trap Handling

MiniVM detects and reports traps with the offending instruction pointer.

Trap format:

```txt
trap at ip=0x002A: stack underflow (POP on empty stack)
```

Supported traps:

| Trap                     | Example                      |
| ------------------------ | ---------------------------- |
| Stack underflow          | `POP` on empty stack         |
| Stack overflow           | More than 1024 values pushed |
| Division by zero         | `DIV` with divisor `0`       |
| Modulo by zero           | `MOD` with divisor `0`       |
| Unknown opcode           | Invalid bytecode instruction |
| Truncated instruction    | Incomplete instruction bytes |
| IP past end without HALT | Program ends without `HALT`  |

---

## Acceptance Programs

### 1. `arith.tasm`

Expression:

```txt
(7 + 3) * (9 - 4) / 5
```

Expected output:

```txt
10
```

Run:

```bash
cargo run -- asm programs/arith.tasm -o programs/arith.tbc
cargo run -- run programs/arith.tbc
```

---

### 2. `horner.tasm`

Expression:

```txt
3x^3 + 2x^2 + 5x + 7
```

At:

```txt
x = 11
```

Horner form:

```txt
(((3x + 2)x + 5)x + 7)
```

Expected output:

```txt
4297
```

Run:

```bash
cargo run -- asm programs/horner.tasm -o programs/horner.tbc
cargo run -- run programs/horner.tbc
```

---

### 3. `celsius.tasm`

Expression:

```txt
100 * 9 / 5 + 32
```

Expected output:

```txt
212
```

Run:

```bash
cargo run -- asm programs/celsius.tasm -o programs/celsius.tbc
cargo run -- run programs/celsius.tbc
```

---

### 4. `stackplay.tasm`

Expression:

```txt
12^2 + 35^2
```

Expected output:

```txt
1369
```

Run:

```bash
cargo run -- asm programs/stackplay.tasm -o programs/stackplay.tbc
cargo run -- run programs/stackplay.tbc
```

---

### 5. `digits.tasm`

Print digits of:

```txt
9274
```

Expected output:

```txt
9
2
7
4
```

Run:

```bash
cargo run -- asm programs/digits.tasm -o programs/digits.tbc
cargo run -- run programs/digits.tbc
```

---

## Infix Expression to Stack Code Translation Table

| Program          | Infix Expression        | Stack Code Idea                                                                                    | Output             |
| ---------------- | ----------------------- | -------------------------------------------------------------------------------------------------- | ------------------ |
| `arith.tasm`     | `(7 + 3) * (9 - 4) / 5` | Push `7`, push `3`, add. Push `9`, push `4`, subtract. Multiply both results, divide by `5`.       | `10`               |
| `horner.tasm`    | `3x^3 + 2x^2 + 5x + 7`  | Store `x = 11` in global slot `0`. Use Horner form: `(((3x + 2)x + 5)x + 7)`.                      | `4297`             |
| `celsius.tasm`   | `100 * 9 / 5 + 32`      | Push `100`, multiply by `9`, divide by `5`, add `32`.                                              | `212`              |
| `stackplay.tasm` | `12^2 + 35^2`           | Push each input once. Use `DUP` to square each number, store one square, then add both squares.    | `1369`             |
| `digits.tasm`    | Digits of `9274`        | Use unrolled `DIV` and `MOD`: `9274 / 1000`, `(9274 / 100) % 10`, `(9274 / 10) % 10`, `9274 % 10`. | `9`, `2`, `7`, `4` |

---

## Disassembler Round Trip

The disassembler should allow this round trip:

```txt
asm -> dis -> asm
```

The generated bytecode should remain byte-identical.

Example:

```bash
cargo run -- asm programs/arith.tasm -o programs/arith.tbc
cargo run -- dis programs/arith.tbc | Set-Content -Encoding UTF8 programs/arith_dis.tasm
cargo run -- asm programs/arith_dis.tasm -o programs/arith_dis.tbc
cmd /c fc /b programs\arith.tbc programs\arith_dis.tbc
```

Expected result:

```txt
FC: no differences encountered
```

---

## Trace Mode Example

Command:

```bash
cargo run -- run --trace programs/arith.tbc
```

Example output:

```txt
ip=0x0000 PUSH 7 stack=[]
ip=0x0009 PUSH 3 stack=[7]
ip=0x0012 ADD stack=[7, 3]
ip=0x0013 PUSH 9 stack=[10]
ip=0x001C PUSH 4 stack=[10, 9]
ip=0x0025 SUB stack=[10, 9, 4]
ip=0x0026 MUL stack=[10, 5]
ip=0x0027 PUSH 5 stack=[50]
ip=0x0030 DIV stack=[50, 5]
ip=0x0031 PRINT stack=[10]
10
ip=0x0032 HALT stack=[]
```

---

## Project Structure

```txt
minivm/
├── Cargo.toml
├── README.md
├── src/
│   ├── main.rs
│   ├── isa.rs
│   ├── bytecode.rs
│   ├── assembler.rs
│   ├── disassembler.rs
│   └── vm.rs
└── programs/
    ├── arith.tasm
    ├── horner.tasm
    ├── celsius.tasm
    ├── stackplay.tasm
    ├── digits.tasm
    └── traps/
        ├── stack_underflow.tasm
        ├── stack_overflow.tasm
        ├── div_by_zero.tasm
        ├── mod_by_zero.tasm
        ├── no_halt.tasm
        ├── bad_unknown_opcode.tbc
        └── bad_truncated_push.tbc
```

---

## Notes

This project intentionally does not include stretch goals like jumps, labels, comparisons, loops, or step mode. The core version implements only the frozen ISA.
