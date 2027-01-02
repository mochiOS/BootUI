use bootui::{Diagnostic, Image, LoadingScreen, PixelFormat, Surface};
use std::{
    num::NonZeroU32,
    rc::Rc,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::{ElementState, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{Key, NamedKey},
    window::{Window, WindowId},
};

struct Preview {
    view: Option<softbuffer::Surface<Rc<Window>, Rc<Window>>>,
    logo: Vec<u8>,
    size: (u32, u32),
    start: Instant,
    error: bool,
    pixels: Vec<u8>,
}

impl ApplicationHandler for Preview {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let window = Rc::new(
            event_loop
                .create_window(
                    Window::default_attributes()
                        .with_title("BootUI   ·   Space: 起動 / エラー     Esc: 終了")
                        .with_inner_size(PhysicalSize::new(960, 600)),
                )
                .unwrap(),
        );
        let context = softbuffer::Context::new(window.clone()).unwrap();
        self.view = Some(softbuffer::Surface::new(&context, window).unwrap());
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(view) = self.view.as_mut() else {
            return;
        };
        match event {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::KeyboardInput { event, .. }
                if event.state == ElementState::Pressed && !event.repeat =>
            {
                match event.logical_key {
                    Key::Named(NamedKey::Escape) => el.exit(),
                    Key::Named(NamedKey::Space) => {
                        self.error = !self.error;
                        view.window().request_redraw();
                    }
                    _ => (),
                }
            }
            WindowEvent::Resized(_) => view.window().request_redraw(),
            WindowEvent::RedrawRequested => {
                let PhysicalSize {
                    width: w,
                    height: h,
                } = view.window().inner_size();
                let (Some(width), Some(height)) = (NonZeroU32::new(w), NonZeroU32::new(h)) else {
                    return;
                };
                view.resize(width, height).unwrap();
                self.pixels.resize(w as usize * h as usize * 4, 0);
                let mut canvas = Surface::new(&mut self.pixels, w, h, w, PixelFormat::Bgr).unwrap();
                if self.error {
                    Diagnostic::failure(
                        &mut canvas,
                        "Error 10",
                        "詳細   PCI 00:14.0   /   Resource probe",
                        "BAR 0: invalid size",
                        "機器の設定を確認できませんでした。",
                    );
                    Diagnostic::detail(&mut canvas, 1, "", "この画面を撮影してください。");
                } else {
                    let (lw, lh) = self.size;
                    let logo = Image::new(&self.logo, lw, lh, lw as usize * 4).unwrap();
                    LoadingScreen::new(logo)
                        .paint(&mut canvas, self.start.elapsed().as_millis() as u64);
                }
                let mut buffer = view.buffer_mut().unwrap();
                for (pixel, bytes) in buffer.iter_mut().zip(self.pixels.chunks_exact(4)) {
                    *pixel = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], 0]);
                }
                buffer.present().unwrap();
            }
            _ => (),
        }
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        if self.error {
            el.set_control_flow(ControlFlow::Wait);
        } else {
            el.set_control_flow(ControlFlow::WaitUntil(
                Instant::now() + Duration::from_millis(33),
            ));
        }
    }
    fn new_events(&mut self, _: &ActiveEventLoop, cause: winit::event::StartCause) {
        if let (Some(view), winit::event::StartCause::ResumeTimeReached { .. }) =
            (&self.view, cause)
        {
            view.window().request_redraw();
        }
    }
}
fn main() {
    let path = std::env::args_os()
        .nth(1)
        .expect("pass the mochiOS boot logo PNG");
    let mut reader = png::Decoder::new(std::fs::File::open(path).unwrap())
        .read_info()
        .unwrap();
    let mut logo = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut logo).unwrap();
    assert_eq!(
        (info.color_type, info.bit_depth),
        (png::ColorType::Rgba, png::BitDepth::Eight)
    );
    EventLoop::new()
        .unwrap()
        .run_app(&mut Preview {
            view: None,
            logo,
            size: (info.width, info.height),
            start: Instant::now(),
            error: true,
            pixels: Vec::new(),
        })
        .unwrap();
}
