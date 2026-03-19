#![allow(non_snake_case)]
use super::Cpu;
use rand::Rng;

impl Cpu{
    pub(super) fn ins_00E0(&mut self){
        self.video.fill(0);
    }
    pub(super) fn ins_00EE(&mut self){
        self.stack_pointer-=1;
        self.program_counter = self.stack[self.stack_pointer];
    }
    pub(super) fn ins_1NNN(&mut self){
        self.program_counter = self.opcode & 0x0FFF;
    }
    pub(super) fn ins_2NNN(&mut self){
        self.stack[self.stack_pointer] = self.program_counter;
        self.stack_pointer+=1;

        self.program_counter = self.opcode & 0x0FFF;
    }
    pub(super) fn ins_3XKK(&mut self){
        let vx = (self.opcode & 0x0F00) >> 8;
        let val = (self.opcode & 0x00FF) as u8;

        if self.registers[vx as usize] == val{
            self.program_counter+=2
        }
    }
    pub(super) fn ins_4XKK(&mut self){
        let vx = (self.opcode & 0x0F00) >> 8;
        let val = (self.opcode & 0x00FF) as u8;

        if self.registers[vx as usize] != val{
            self.program_counter+=2
        }
    }
    pub(super) fn ins_5XY0(&mut self){
        let vx = (self.opcode & 0x0F00) >> 8;
        let vy = (self.opcode & 0x00F0) >> 4;

        if self.registers[vx as usize] == self.registers[vy as usize]{
            self.program_counter += 2;
        }
    }
    pub(super) fn ins_6XKK(&mut self){
        let vx = (self.opcode & 0x0F00) >> 8;
        let val = (self.opcode & 0x00FF) as u8;

        self.registers[vx as usize] = val;
    }
    pub(super) fn ins_7XKK(&mut self){
        let vx = (self.opcode & 0x0F00) >> 8;
        let val = (self.opcode & 0x00FF) as u8;

        self.registers[vx as usize] = self.registers[vx as usize].wrapping_add(val);
    }
    pub(super) fn ins_8XY0(&mut self){
        let vx = (self.opcode & 0x0F00) >> 8;
        let vy = (self.opcode & 0x00F0) >> 4;

        self.registers[vx as usize] = self.registers[vy as usize];
    }
    pub(super) fn ins_8XY1(&mut self){
        let vx = (self.opcode & 0x0F00) >> 8;
        let vy = (self.opcode & 0x00F0) >> 4;

        self.registers[vx as usize] |= self.registers[vy as usize];
    }
    pub(super) fn ins_8XY2(&mut self){
        let vx = (self.opcode & 0x0F00) >> 8;
        let vy = (self.opcode & 0x00F0) >> 4;

        self.registers[vx as usize] &= self.registers[vy as usize];
    }
    pub(super) fn ins_8XY3(&mut self){
        let vx = (self.opcode & 0x0F00) >> 8;
        let vy = (self.opcode & 0x00F0) >> 4;

        self.registers[vx as usize] ^= self.registers[vy as usize];
    }
    pub(super) fn ins_8XY4(&mut self){
        let vx = (self.opcode & 0x0F00) >> 8;
        let vy = (self.opcode & 0x00F0) >> 4;

        let (sum,carry) = self.registers[vx as usize].overflowing_add(self.registers[vy as usize]);

        self.registers[vx as usize] = sum;
        self.registers[0xF] = if carry {1} else {0};
    }
    pub(super) fn ins_8XY5(&mut self){
        let vx = (self.opcode & 0x0F00) >> 8;
        let vy = (self.opcode & 0x00F0) >> 4;

        self.registers[vx as usize] = self.registers[vx as usize].wrapping_sub(self.registers[vy as usize]);

        self.registers[0xF] = if self.registers[vx as usize] > self.registers[vy as usize] {1} else {0};
    }
    pub(super) fn ins_8XY6(&mut self){
        let vx = (self.opcode & 0x0F00) >> 8;
        self.registers[0xF] = self.registers[vx as usize] & 0x1;
        self.registers[vx as usize] >>= 1;
    }
    pub(super) fn ins_8XY7(&mut self){
        let vx = (self.opcode & 0x0F00) >> 8;
        let vy = (self.opcode & 0x00F0) >> 4;

        self.registers[vx as usize] = self.registers[vy as usize].wrapping_sub(self.registers[vx as usize]);

        self.registers[0xF] = if self.registers[vy as usize] > self.registers[vx as usize] {1} else {0};
    }
    pub(super) fn ins_8XYE(&mut self){
        let vx = (self.opcode & 0x0F00) >> 8;
        self.registers[0xF] = (self.registers[vx as usize] & 0b10000000) >> 7;
        self.registers[vx as usize] <<= 1;
    }
    pub(super) fn ins_9XY0(&mut self){
        let vx = (self.opcode & 0x0F00) >> 8;
        let vy = (self.opcode & 0x00F0) >> 4;

        if self.registers[vx as usize] != self.registers[vy as usize]{
            self.program_counter += 2;
        }
    }
    pub(super) fn ins_ANNN(&mut self){
        self.index_register = (self.opcode & 0x0FFF) as usize;
    }
    pub(super) fn ins_BNNN(&mut self){
        self.program_counter = (self.registers[0] as u16) + (self.opcode & 0x0FFF); 
    }
    pub(super) fn ins_CXKK(&mut self){
        let vx = (self.opcode & 0x0F00) >> 8;
        let rand_num: u8 = rand::thread_rng().r#gen();

        self.registers[vx as usize] = rand_num & ((self.opcode & 0x00FF) as u8);
    }
    pub(super) fn ins_DXYN(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        let vy = ((self.opcode & 0x00F0) >> 4) as usize;
        let height = (self.opcode & 0x000F) as usize;

        let x_pos = (self.registers[vx] as usize) % super::VIDEO_WIDTH;
        let y_pos = (self.registers[vy] as usize) % super::VIDEO_HEIGHT;

        self.registers[0xF] = 0;

        for row in 0..height {
            let sprite_byte = self.memory[(self.index_register as usize) + row];

            for col in 0..8 {
                let sprite_pixel = sprite_byte & (0x80 >> col);

                let screen_index = (y_pos + row) * super::VIDEO_WIDTH + (x_pos + col);
                let screen_pixel = &mut self.video[screen_index];


                if sprite_pixel != 0 {

                    if *screen_pixel == 0xFFFFFFFF {
                        self.registers[0xF] = 1;
                    }

                    *screen_pixel ^= 0xFFFFFFFF;
                }
            }
        }
    }
    pub(super) fn ins_EX9E(& mut self){
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        let key = self.registers[vx] as usize;

        if self.keypad[key] == 1 {
            self.program_counter +=2;
        }
    }
    pub(super) fn ins_EXA1(&mut self){
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        let key = self.registers[vx] as usize;

        if self.keypad[key] == 0{
            self.program_counter +=2;
        }
    }
    pub(super) fn ins_FX07(&mut self){
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        self.registers[vx] = self.delay_timer;
    }
    pub(super) fn ins_FX0A(&mut self){
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;

        for i in 0..16{
            if self.keypad[i] == 1{
                self.registers[vx] = i as u8;
                return;
            }
        }

        self.program_counter -=2;
    }
    pub(super) fn ins_FX15(&mut self){
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        self.delay_timer = self.registers[vx];
    }
    pub(super) fn ins_FX18(&mut self){
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        self.sound_timer = self.registers[vx];
    }
    pub(super) fn ins_FX1E(&mut self){
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        self.index_register += self.registers[vx] as usize;
    }
    pub(super) fn ins_FX29(&mut self){
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        
        self.index_register = super::FONTSET_START_ADDRESS + (5*self.registers[vx] as usize);
    }
    pub(super) fn ins_FX33(&mut self){
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;
        let mut val = self.registers[vx];
        let index = self.index_register as usize;
        
        self.memory[index+2] = val %10;
        val/=10;
        self.memory[index+1] = val %10;
        val/=10;
        self.memory[index] = val %10;
    }
    pub(super) fn ins_FX55(&mut self){
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;

        for i in 0..vx+1{
            self.memory[self.index_register + i] = self.registers[i];
        }
    }
    pub(super) fn ins_FX65(&mut self){
        let vx = ((self.opcode & 0x0F00) >> 8) as usize;

        for i in 0..vx+1{
            self.registers[i] = self.memory[self.index_register + i];
        }
    }
}