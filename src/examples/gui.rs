use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use std::time::Duration;

pub fn main() {
    let sdl_context = sdl2::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();

    let window = video_subsystem
        .window("rust-sdl2 demo", 800, 600)
        .position_centered()
        .build()
        .unwrap();

    let mut canvas = window.into_canvas().build().unwrap();

    let mut event_pump = sdl_context.event_pump().unwrap();

    'running: loop {
        // 背景
        canvas.set_draw_color(Color::RGB(0, 0, 0));
        canvas.clear();

        // 適当な矩形 1
        canvas.set_draw_color(Color::RGB(255, 255, 255));
        let rect = Rect::new(300, 200, 200, 150);
        canvas.fill_rect(rect).unwrap();
        // 適当な矩形 2
        canvas.set_draw_color(Color::RGB(255, 0, 0));
        let rect2 = Rect::new(350, 250, 100, 75);
        canvas.fill_rect(rect2).unwrap();

        // 適当な矩形 3 (for loop)
        canvas.set_draw_color(Color::RGB(0, 255, 0));
        for i in 0..5 {
            let rect = Rect::new(50 + i * 60, 500, 50, 50);
            canvas.fill_rect(rect).unwrap();
        }

        // 画面に表示
        canvas.present();

        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => {
                    break 'running;
                }
                _ => {}
            }
        }
        canvas.present();
        std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 60));
    }
}
