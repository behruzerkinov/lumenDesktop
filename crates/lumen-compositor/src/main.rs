//! Lumen compositor — Wayland display server and window manager.
//! M1: Nested compositor using the winit backend (development mode).
//! Runs as an ordinary window inside the existing XFCE session.

use std::os::unix::io::OwnedFd;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use tracing::{info, warn};

use wayland_protocols::xdg::shell::server::xdg_toplevel;
use wayland_server::{
    backend::{ClientData, ClientId, DisconnectReason},
    protocol::{wl_buffer, wl_surface::WlSurface},
    Client, ListeningSocket,
};

use lumen_common::{PROJECT_NAME, VERSION};
use smithay::{
    backend::{
        input::{AbsolutePositionEvent, Event, InputEvent, KeyboardKeyEvent, PointerButtonEvent},
        renderer::{
            element::{
                surface::{render_elements_from_surface_tree, WaylandSurfaceRenderElement},
                Kind,
            },
            gles::GlesRenderer,
            utils::{draw_render_elements, on_commit_buffer_handler},
            Color32F, Frame, Renderer,
        },
        winit::{self as backend_winit, WinitEvent},
    },
    delegate_compositor, delegate_data_device, delegate_seat, delegate_shm, delegate_xdg_shell,
    input::{
        keyboard::{FilterResult, KeyboardHandle},
        pointer::{ButtonEvent, MotionEvent, PointerHandle},
        Seat, SeatHandler, SeatState,
    },
    reexports::wayland_server::{protocol::wl_seat, Display},
    utils::{Point, Rectangle, Serial, Transform},
    wayland::{
        buffer::BufferHandler,
        compositor::{
            with_surface_tree_downward, CompositorClientState, CompositorHandler, CompositorState,
            SurfaceAttributes, TraversalAction,
        },
        selection::{
            data_device::{
                ClientDndGrabHandler, DataDeviceHandler, DataDeviceState, ServerDndGrabHandler,
            },
            SelectionHandler,
        },
        shell::xdg::{
            PopupSurface, PositionerState, ToplevelSurface, XdgShellHandler, XdgShellState,
        },
        shm::{ShmHandler, ShmState},
    },
};

use winit::platform::pump_events::PumpStatus;

/// Global serial counter for input events.
static SERIAL_COUNTER: AtomicU32 = AtomicU32::new(1);

#[derive(Default)]
struct ClientState {
    compositor_state: CompositorClientState,
}

impl BufferHandler for App {
    fn buffer_destroyed(&mut self, _buffer: &wl_buffer::WlBuffer) {}
}

impl XdgShellHandler for App {
    fn xdg_shell_state(&mut self) -> &mut XdgShellState {
        &mut self.xdg_shell_state
    }

    fn new_toplevel(&mut self, surface: ToplevelSurface) {
        surface.with_pending_state(|state| {
            state.states.set(xdg_toplevel::State::Activated);
        });
        surface.send_configure();
        info!("New toplevel surface created");
    }

    fn new_popup(&mut self, _surface: PopupSurface, _positioner: PositionerState) {}

    fn grab(&mut self, _surface: PopupSurface, _seat: wl_seat::WlSeat, _serial: Serial) {}

    fn reposition_request(
        &mut self,
        _surface: PopupSurface,
        _positioner: PositionerState,
        _token: u32,
    ) {
    }
}

impl SelectionHandler for App {
    type SelectionUserData = ();
}

impl DataDeviceHandler for App {
    fn data_device_state(&self) -> &DataDeviceState {
        &self.data_device_state
    }
}

impl ClientDndGrabHandler for App {}

impl ServerDndGrabHandler for App {
    fn send(&mut self, _mime_type: String, _fd: OwnedFd, _seat: Seat<Self>) {}
}

impl CompositorHandler for App {
    fn compositor_state(&mut self) -> &mut CompositorState {
        &mut self.compositor_state
    }

    fn client_compositor_state<'a>(&self, client: &'a Client) -> &'a CompositorClientState {
        &client
            .get_data::<ClientState>()
            .expect("client state is set when the client is inserted")
            .compositor_state
    }

    fn commit(&mut self, surface: &WlSurface) {
        on_commit_buffer_handler::<Self>(surface);
    }
}

impl ShmHandler for App {
    fn shm_state(&self) -> &ShmState {
        &self.shm_state
    }
}

impl SeatHandler for App {
    type KeyboardFocus = WlSurface;
    type PointerFocus = WlSurface;
    type TouchFocus = WlSurface;

    fn seat_state(&mut self) -> &mut SeatState<Self> {
        &mut self.seat_state
    }

    fn focus_changed(&mut self, _seat: &Seat<Self>, _focused: Option<&WlSurface>) {}

    fn cursor_image(
        &mut self,
        _seat: &Seat<Self>,
        _image: smithay::input::pointer::CursorImageStatus,
    ) {
    }
}

impl ClientData for ClientState {
    fn initialized(&self, _client_id: ClientId) {
        info!("Client initialized");
    }

    fn disconnected(&self, _client_id: ClientId, _reason: DisconnectReason) {
        info!("Client disconnected");
    }
}

struct App {
    compositor_state: CompositorState,
    xdg_shell_state: XdgShellState,
    shm_state: ShmState,
    seat_state: SeatState<Self>,
    data_device_state: DataDeviceState,
    seat: Seat<Self>,
}

delegate_xdg_shell!(App);
delegate_compositor!(App);
delegate_shm!(App);
delegate_seat!(App);
delegate_data_device!(App);

fn send_frames_surface_tree(surface: &WlSurface, time: u32) {
    with_surface_tree_downward(
        surface,
        (),
        |_, _, &()| TraversalAction::DoChildren(()),
        |_surf, states, &()| {
            for callback in states
                .cached_state
                .get::<SurfaceAttributes>()
                .current()
                .frame_callbacks
                .drain(..)
            {
                callback.done(time);
            }
        },
        |_, _, &()| true,
    );
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("{} compositor {}", PROJECT_NAME, VERSION);
        return;
    }

    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("Usage: lumen-compositor [--backend winit|x11] [--version] [--help]");
        println!();
        println!("Backends:");
        println!("  winit   Nested window mode (default, M1)");
        println!("  x11     Nested X11 mode (M1, not yet implemented)");
        return;
    }

    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    if let Err(e) = run() {
        eprintln!("Compositor error: {}", e);
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let use_x11 = args.iter().any(|a| a == "x11");

    if use_x11 {
        return Err(
            "the x11 backend is not implemented yet in M1; run with --backend winit or no flag"
                .into(),
        );
    }

    let mut display: Display<App> = Display::new()?;
    let dh = display.handle();

    let compositor_state = CompositorState::new::<App>(&dh);
    let shm_state = ShmState::new::<App>(&dh, vec![]);
    let mut seat_state = SeatState::new();
    let seat = seat_state.new_wl_seat(&dh, "lumen");

    let mut state = App {
        compositor_state,
        xdg_shell_state: XdgShellState::new::<App>(&dh),
        shm_state,
        seat_state,
        data_device_state: DataDeviceState::new::<App>(&dh),
        seat,
    };

    let listener = ListeningSocket::bind("lumen-0")?;

    let (mut backend, mut winit) = backend_winit::init::<GlesRenderer>()?;
    let mut window_size = backend.window_size().to_logical(1);
    let start_time = std::time::Instant::now();

    let keyboard: KeyboardHandle<App> = state.seat.add_keyboard(Default::default(), 200, 200)?;
    let pointer: PointerHandle<App> = state.seat.add_pointer();

    std::env::set_var("WAYLAND_DISPLAY", "lumen-0");
    info!("Lumen compositor starting, WAYLAND_DISPLAY=lumen-0");
    info!("Backend: winit (nested X11), Renderer: GlesRenderer");

    // Spawn a test client if available. Failure is not fatal.
    match Command::new("weston-terminal")
        .env("WAYLAND_DISPLAY", "lumen-0")
        .spawn()
    {
        Ok(_) => info!("Started weston-terminal test client"),
        Err(e) => warn!("Could not start weston-terminal test client: {e}"),
    }

    loop {
        let mut quit = false;

        let status =
            winit.dispatch_new_events(|event| match event {
                WinitEvent::Resized { size, .. } => {
                    window_size = size.to_logical(1);
                }
                WinitEvent::CloseRequested => {
                    quit = true;
                }
                WinitEvent::Input(event) => match event {
                    InputEvent::Keyboard { event } => {
                        let serial = SERIAL_COUNTER.fetch_add(1, Ordering::SeqCst).into();
                        keyboard.input::<(), _>(
                            &mut state,
                            event.key_code(),
                            event.state(),
                            serial,
                            event.time() as u32,
                            |_, _, _| FilterResult::Forward,
                        );
                    }
                    InputEvent::PointerMotionAbsolute { event } => {
                        let location = event.position_transformed(window_size);
                        let focus =
                            state.xdg_shell_state.toplevel_surfaces().iter().next().map(
                                |surface| (surface.wl_surface().clone(), Point::from((0.0, 0.0))),
                            );
                        let serial = SERIAL_COUNTER.fetch_add(1, Ordering::SeqCst).into();
                        pointer.motion(
                            &mut state,
                            focus,
                            &MotionEvent {
                                location,
                                serial,
                                time: event.time() as u32,
                            },
                        );
                        pointer.frame(&mut state);
                    }
                    InputEvent::PointerButton { event } => {
                        let serial = SERIAL_COUNTER.fetch_add(1, Ordering::SeqCst).into();
                        pointer.button(
                            &mut state,
                            &ButtonEvent {
                                serial,
                                time: event.time() as u32,
                                button: event.button_code(),
                                state: event.state(),
                            },
                        );
                        pointer.frame(&mut state);
                    }
                    _ => {}
                },
                _ => {}
            });

        match status {
            PumpStatus::Continue => {}
            PumpStatus::Exit(_) => break,
        }

        if quit {
            break;
        }

        let size = backend.window_size();
        let damage = Rectangle::from_size(size);
        {
            let (renderer, mut framebuffer) = backend.bind()?;
            let elements = state
                .xdg_shell_state
                .toplevel_surfaces()
                .iter()
                .flat_map(|surface| {
                    render_elements_from_surface_tree(
                        renderer,
                        surface.wl_surface(),
                        (0, 0),
                        1.0,
                        1.0,
                        Kind::Unspecified,
                    )
                })
                .collect::<Vec<WaylandSurfaceRenderElement<GlesRenderer>>>();

            let mut frame = renderer.render(&mut framebuffer, size, Transform::Flipped180)?;
            frame.clear(Color32F::new(0.1, 0.1, 0.15, 1.0), &[damage])?;
            draw_render_elements(&mut frame, 1.0, &elements, &[damage])?;
            let _ = frame.finish()?;

            for surface in state.xdg_shell_state.toplevel_surfaces() {
                send_frames_surface_tree(
                    surface.wl_surface(),
                    start_time.elapsed().as_millis() as u32,
                );
            }

            if let Some(stream) = listener.accept()? {
                info!("New client connected");
                display
                    .handle()
                    .insert_client(stream, Arc::new(ClientState::default()))?;
            }

            display.dispatch_clients(&mut state)?;
            display.flush_clients()?;
        }

        backend.submit(Some(&[damage]))?;
    }

    Ok(())
}
