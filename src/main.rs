mod cpu;
mod platform;

use cpu::Cpu;
use platform::Platform;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 4{
        panic!("Incorrect number of arguments");
    }
    let scale: u32 = args[1].parse().expect("Scale should be an int");
    let cycle_delay: u128 = args[2].parse().expect("Delay should be an int");
    let filename = &args[3];

    let window_width = scale*(cpu::VIDEO_WIDTH as u32);
    let window_height = scale*(cpu::VIDEO_HEIGHT as u32);
    let mut chip8_platform = Platform::new("Chip-8 Emulator",  window_width, window_height);

    let mut chip8_cpu = Cpu::new();
    chip8_cpu.load_rom(filename);

    let texture_creator = chip8_platform.canvas.texture_creator();
    let mut texture = texture_creator.create_texture_streaming( sdl2::pixels::PixelFormatEnum::RGBA8888, cpu::VIDEO_WIDTH as u32, cpu::VIDEO_HEIGHT as u32,)
        .expect("Failed to create texture");


    let video_pitch = std::mem::size_of_val(&chip8_cpu.video[0]) * cpu::VIDEO_WIDTH;
    let mut last_cycle_time = std::time::Instant::now();

    let mut quit = false;

    while !quit {
        quit = chip8_platform.process_input(&mut chip8_cpu.keypad);
        
        let current_time = std::time::Instant::now();
        let dt = current_time.duration_since(last_cycle_time).as_millis();

        if dt > cycle_delay{
            last_cycle_time = current_time;
            
            chip8_cpu.cycle();
            chip8_platform.update(&mut texture, bytemuck::cast_slice(&chip8_cpu.video), video_pitch);
        }
    }
}
