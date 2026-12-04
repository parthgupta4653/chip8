# CHIP-8 Emulator

A CHIP-8 interpreter written in Rust, built to explore low-level instruction execution, memory management, graphics rendering, and input handling. The emulator loads CHIP-8 ROMs and executes their instructions using a software implementation of the virtual machine, with SDL2 providing the display and keyboard interface.

## Features

- 4 KB of memory, 16 8-bit registers, an index register, program counter, and a 16-entry stack.
- Fetch, decode, and execute loop for CHIP-8 instructions, including arithmetic, bitwise operations, branching, subroutines, and memory access.
- 64 × 32 monochrome display with XOR-based sprite rendering and collision detection.
- Built-in hexadecimal font set and 16-key keypad emulation.
- Delay and sound timer registers.
- Configurable display scaling and instruction-cycle delay.
- SDL2-based graphics rendering and keyboard input.

## Architecture

The emulator separates virtual machine state and instruction execution from platform-specific input and rendering.

## Getting Started

### Requirements

- Rust 1.85 or newer and Cargo (Rust 2024 edition).
- Native SDL2 development libraries installed for your operating system.
- A CHIP-8 ROM file obtained from a source you are authorized to use.

### Build and Run

```bash
git clone https://github.com/parthgupta4653/chip8.git
cd chip8
cargo run --release -- 10 2 path/to/rom.ch8
```

Arguments, in order:

| Argument | Description | Example |
| --- | --- | --- |
| Scale | Display scaling factor | `10` (640 × 320 window) |
| Delay | Instruction-cycle delay threshold in milliseconds | `2` |
| ROM | Path to the CHIP-8 program | `path/to/rom.ch8` |

## Keyboard Controls

```text
CHIP-8 keypad        Computer keyboard
1 2 3 C              1 2 3 4
4 5 6 D              Q W E R
7 8 9 E              A S D F
A 0 B F              Z X C V
```

Press `Esc` or close the window to exit.

## Current Status

The core interpreter, graphics, and keypad handling are implemented. The project is an experimental emulator: timers currently advance with instruction cycles rather than an independent 60 Hz clock, sound output is not implemented, and sprite edge handling and opcode compatibility require further refinement.

## Tech Stack

Rust · SDL2 · Cargo · rand · bytemuck
