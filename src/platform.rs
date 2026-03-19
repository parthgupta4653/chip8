use sdl2::{
    event::Event,
    keyboard::Keycode,
    render::{Canvas, Texture},
    video::{Window},
};

pub struct Platform {
    pub canvas: Canvas<Window>,
    pub event_pump: sdl2::EventPump,
}

impl Platform {
    pub fn new(title: &str, window_width: u32, window_height: u32) -> Self {
        let sdl = sdl2::init().expect("Could not initialize SDL");
        let video = sdl.video().expect("Could not initialize video");

        let window = video
            .window(title, window_width, window_height)
            .position_centered()
            .build()
            .expect("Could not create window");

        let canvas = window
            .into_canvas()
            .accelerated()
            .build()
            .expect("Could not create canvas");

        let event_pump = sdl.event_pump().expect("Could not create event pump");

        Self {
            canvas,
            event_pump,
        }
    }

    pub fn update(&mut self, texture: &mut Texture, buffer: &[u8], pitch: usize) {
        texture.update(None, buffer, pitch).expect("Failed to update texture");
        self.canvas.clear();
        self.canvas.copy(texture, None, None).expect("Failed to copy texture to canvas");
        self.canvas.present();
    }

    pub fn process_input(&mut self, keys: &mut [u8; 16]) -> bool {
        for event in self.event_pump.poll_iter() {
            match event {
                Event::Quit { .. } | Event::KeyDown { keycode: Some(Keycode::Escape), .. } => {
                    return true;
                }
                Event::KeyDown { keycode: Some(k), .. } => {
                    if let Some(i) = map_key(k) {
                        keys[i] = 1;
                    }
                }
                Event::KeyUp { keycode: Some(k), .. } => {
                    if let Some(i) = map_key(k) {
                        keys[i] = 0;
                    }
                }
                _ => {}
            }
        }
        false
    }
}

fn map_key(key: Keycode) -> Option<usize> {
    match key {
        Keycode::X => Some(0x0),
        Keycode::Num1 => Some(0x1),
        Keycode::Num2 => Some(0x2),
        Keycode::Num3 => Some(0x3),
        Keycode::Q => Some(0x4),
        Keycode::W => Some(0x5),
        Keycode::E => Some(0x6),
        Keycode::A => Some(0x7),
        Keycode::S => Some(0x8),
        Keycode::D => Some(0x9),
        Keycode::Z => Some(0xA),
        Keycode::C => Some(0xB),
        Keycode::Num4 => Some(0xC),
        Keycode::R => Some(0xD),
        Keycode::F => Some(0xE),
        Keycode::V => Some(0xF),
        _ => None,
    }
}