mod instructions;

const START_ADDRESS: usize = 0x200;
const FONTSET_START_ADDRESS: usize = 0x50;
pub const VIDEO_HEIGHT:usize = 32;
pub const VIDEO_WIDTH: usize = 64;
const FONTSET_SIZE : usize = 80;
const FONTSET : [u8;FONTSET_SIZE] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
	0x20, 0x60, 0x20, 0x20, 0x70, // 1
	0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
	0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
	0x90, 0x90, 0xF0, 0x10, 0x10, // 4
	0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
	0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
	0xF0, 0x10, 0x20, 0x40, 0x40, // 7
	0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
	0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
	0xF0, 0x90, 0xF0, 0x90, 0x90, // A
	0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
	0xF0, 0x80, 0x80, 0x80, 0xF0, // C
	0xE0, 0x90, 0x90, 0x90, 0xE0, // D
	0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
	0xF0, 0x80, 0xF0, 0x80, 0x80  // F
    ];

pub struct Cpu {
    registers: [u8; 16],
    memory: [u8; 4096],
    index_register: usize,
    program_counter: u16,
    stack: [u16; 16],
    stack_pointer: usize,
    delay_timer: u8,
    sound_timer: u8,
    pub keypad: [u8; 16],
    pub video: [u32; 2048],
    opcode: u16
}

impl Cpu{
    pub fn new() -> Self{
        let mut cpu = Cpu{
            registers: [0; 16],
            memory: [0; 4096],
            index_register : 0,
            program_counter : START_ADDRESS as u16,
            stack : [0; 16],
            stack_pointer : 0,
            delay_timer : 0,
            sound_timer : 0,
            keypad: [0; 16],
            video: [0; 2048],
            opcode: 0
        };

        for i in 0..FONTSET_SIZE{
            cpu.memory[FONTSET_START_ADDRESS + i] = FONTSET[i];
        }
        cpu
    }

    pub fn load_rom(&mut self, file: &String){
        let rom = std::fs::read(file).expect("Erorr in Reading the instructions");
        for (i,&byte) in rom.iter().enumerate(){
            self.memory[START_ADDRESS + i] = byte;
        }
    }
    pub fn cycle(&mut self){
        let pc = self.program_counter as usize;
        self.opcode = (self.memory[pc] as u16) << 8 | self.memory[pc+1] as u16;
        self.program_counter += 2;

        self.execute();

        if self.delay_timer > 0 {
            self.delay_timer -= 1;
        }
        if self.sound_timer > 0 {
            self.sound_timer -= 1;
        }
    }
    fn execute(&mut self){
        match self.opcode >> 12{
            0x0 => self.table_0(),
            0x1 => self.ins_1NNN(),
            0x2 => self.ins_2NNN(),
            0x3 => self.ins_3XKK(),
            0x4 => self.ins_4XKK(),
            0x5 => self.ins_5XY0(),
            0x6 => self.ins_6XKK(),
            0x7 => self.ins_7XKK(),
            0x8 => self.table_8(),
            0x9 => self.ins_9XY0(),
            0xA => self.ins_ANNN(),
            0xB => self.ins_BNNN(),
            0xC => self.ins_CXKK(),
            0xD => self.ins_DXYN(),
            0xE => self.table_e(),
            0xF => self.table_f(),
            _ => panic!("Unknown opcode {:04X}", self.opcode),
        }
    }
    fn table_0(&mut self) {
        match self.opcode {
            0x00E0 => self.ins_00E0(),
            0x00EE => self.ins_00EE(),
            _ => panic!("Unknown 0 opcode"),
        }
    }
    fn table_8(&mut self) {
        match self.opcode & 0x000F {
            0x0 => self.ins_8XY0(),
            0x1 => self.ins_8XY1(),
            0x2 => self.ins_8XY2(),
            0x3 => self.ins_8XY3(),
            0x4 => self.ins_8XY4(),
            0x5 => self.ins_8XY5(),
            0x6 => self.ins_8XY6(),
            0x7 => self.ins_8XY7(),
            0xE => self.ins_8XYE(),
            _ => panic!("Unknown 8XY_ opcode"),
        }
    }
    fn table_e(&mut self) {
        match self.opcode & 0x00FF {
            0x9E => self.ins_EX9E(),
            0xA1 => self.ins_EXA1(),
            _ => panic!("Unknown EX opcode"),
        }
    }
    fn table_f(&mut self) {
        match self.opcode & 0x00FF {
            0x07 => self.ins_FX07(),
            0x0A => self.ins_FX0A(),
            0x15 => self.ins_FX15(),
            0x18 => self.ins_FX18(),
            0x1E => self.ins_FX1E(),
            0x29 => self.ins_FX29(),
            0x33 => self.ins_FX33(),
            0x55 => self.ins_FX55(),
            0x65 => self.ins_FX65(),
            _ => panic!("Unknown FX opcode"),
        }
    }
}