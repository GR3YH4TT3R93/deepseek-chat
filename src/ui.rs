use std::error::Error;

use tao::{
    dpi::LogicalSize,
    event::{Event, StartCause, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};
use wry::{WebContext, WebViewBuilder};

#[cfg(target_os = "linux")]
use tao::platform::unix::WindowExtUnix;

use crate::session::Session;

const URL: &str = "https://chat.deepseek.com/";

/// Build the window + webview, then run the event loop until close.
///
/// The webview's `WebContext` points at the session's tmpfs dir, so WebKitGTK
/// writes plaintext cookies there and never to persistent disk. On clean
/// exit we hand control back to `Session::persist`.
pub fn run(session: Session) -> Result<(), Box<dyn Error>> {
    let event_loop = EventLoop::new();

    let window = WindowBuilder::new()
        .with_title("DeepSeek Chat")
        .with_inner_size(LogicalSize::new(1200.0, 800.0))
        .build(&event_loop)?;

    let mut web_context = WebContext::new(Some(session.runtime_dir().to_path_buf()));

    let builder = WebViewBuilder::new_with_web_context(&mut web_context)
        .with_url(URL)
        .with_background_color((10, 10, 10, 255));

    #[cfg(not(target_os = "linux"))]
    let _webview = builder.build(&window)?;

    #[cfg(target_os = "linux")]
    let _webview = {
        use wry::WebViewBuilderExtUnix;
        let vbox = window.default_vbox().expect("GTK default vbox unavailable");
        builder.build_gtk(vbox)?
    };

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::NewEvents(StartCause::Init) => {
                println!("App ready. Plaintext cookies live only in tmpfs.");
            }

            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if let Err(e) = session.persist() {
                    eprintln!("Failed to encrypt cookies: {e}");
                }
                *control_flow = ControlFlow::Exit;
            }

            _ => (),
        }
    });
}
