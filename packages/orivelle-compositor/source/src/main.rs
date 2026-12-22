//! A small nested Smithay compositor for OrivelleOS development.
//!
//! This is a real Wayland server: it creates a Winit output, accepts native
//! clients, handles XDG toplevels, and renders their SHM/EGL surfaces. DRM,
//! libinput, the shell, and full XWayland process management build on this
//! loop next.

use std::{os::unix::io::OwnedFd, sync::Arc, time::Instant};

use smithay::{
    backend::{
        input::{InputEvent, KeyboardKeyEvent},
        renderer::{element::{surface::{render_elements_from_surface_tree, WaylandSurfaceRenderElement}, Kind}, gles::GlesRenderer, utils::{draw_render_elements, on_commit_buffer_handler}, Color32F, Frame, Renderer},
        winit::{self, WinitEvent},
    },
    delegate_compositor, delegate_data_device, delegate_seat, delegate_shm, delegate_xdg_shell,
    input::{keyboard::FilterResult, Seat, SeatHandler, SeatState},
    reexports::wayland_server::{protocol::wl_seat, Display},
    utils::{Rectangle, Serial, Transform},
    wayland::{
        buffer::BufferHandler,
        compositor::{with_surface_tree_downward, CompositorClientState, CompositorHandler, CompositorState, SurfaceAttributes, TraversalAction},
        selection::{data_device::{ClientDndGrabHandler, DataDeviceHandler, DataDeviceState, ServerDndGrabHandler}, SelectionHandler},
        shell::xdg::{PopupSurface, PositionerState, ToplevelSurface, XdgShellHandler, XdgShellState},
        shm::{ShmHandler, ShmState},
    },
};
use wayland_protocols::xdg::shell::server::xdg_toplevel;
use wayland_server::{backend::{ClientData, ClientId, DisconnectReason}, protocol::{wl_buffer, wl_surface::WlSurface}, Client, ListeningSocket};

struct App {
    compositor_state: CompositorState,
    xdg_shell_state: XdgShellState,
    shm_state: ShmState,
    seat_state: SeatState<Self>,
    data_device_state: DataDeviceState,
    seat: Seat<Self>,
}

impl BufferHandler for App { fn buffer_destroyed(&mut self, _buffer: &wl_buffer::WlBuffer) {} }

impl XdgShellHandler for App {
    fn xdg_shell_state(&mut self) -> &mut XdgShellState { &mut self.xdg_shell_state }
    fn new_toplevel(&mut self, surface: ToplevelSurface) {
        surface.with_pending_state(|state| state.states.set(xdg_toplevel::State::Activated));
        surface.send_configure();
    }
    fn new_popup(&mut self, _surface: PopupSurface, _positioner: PositionerState) {}
    fn grab(&mut self, _surface: PopupSurface, _seat: wl_seat::WlSeat, _serial: Serial) {}
    fn reposition_request(&mut self, _surface: PopupSurface, _positioner: PositionerState, _token: u32) {}
}

impl SelectionHandler for App { type SelectionUserData = (); }
impl DataDeviceHandler for App { fn data_device_state(&self) -> &DataDeviceState { &self.data_device_state } }
impl ClientDndGrabHandler for App {}
impl ServerDndGrabHandler for App { fn send(&mut self, _mime_type: String, _fd: OwnedFd, _seat: Seat<Self>) {} }

impl CompositorHandler for App {
    fn compositor_state(&mut self) -> &mut CompositorState { &mut self.compositor_state }
    fn client_compositor_state<'a>(&self, client: &'a Client) -> &'a CompositorClientState { &client.get_data::<ClientState>().expect("client state").compositor_state }
    fn commit(&mut self, surface: &WlSurface) { on_commit_buffer_handler::<Self>(surface); }
}

impl ShmHandler for App { fn shm_state(&self) -> &ShmState { &self.shm_state } }

impl SeatHandler for App {
    type KeyboardFocus = WlSurface;
    type PointerFocus = WlSurface;
    type TouchFocus = WlSurface;
    fn seat_state(&mut self) -> &mut SeatState<Self> { &mut self.seat_state }
    fn focus_changed(&mut self, _seat: &Seat<Self>, _focused: Option<&WlSurface>) {}
    fn cursor_image(&mut self, _seat: &Seat<Self>, _image: smithay::input::pointer::CursorImageStatus) {}
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt().with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "orivelle_compositor=info".into())).init();
    let mut display: Display<App> = Display::new()?;
    let dh = display.handle();
    let compositor_state = CompositorState::new::<App>(&dh);
    let shm_state = ShmState::new::<App>(&dh, vec![]);
    let mut seat_state = SeatState::new();
    let seat = seat_state.new_wl_seat(&dh, "orivelle");
    let mut state = App { compositor_state, xdg_shell_state: XdgShellState::new::<App>(&dh), shm_state, seat_state, data_device_state: DataDeviceState::new::<App>(&dh), seat };
    let listener = ListeningSocket::bind("wayland-9")?;
    let mut clients = Vec::new();
    let (mut backend, mut winit) = winit::init::<GlesRenderer>()?;
    let keyboard = state.seat.add_keyboard(Default::default(), 200, 200)?;
    unsafe { std::env::set_var("WAYLAND_DISPLAY", "wayland-9"); }
    if std::env::var_os("ORIVELLE_SPAWN_TERMINAL").is_some() { let _ = std::process::Command::new("foot").spawn().or_else(|_| std::process::Command::new("weston-terminal").spawn()); }

    let start_time = Instant::now();
    loop {
        let status = winit.dispatch_new_events(|event| match event {
            WinitEvent::Input(InputEvent::Keyboard { event }) => { let _ = keyboard.input::<(), _>(&mut state, event.key_code(), event.state(), 0.into(), 0, |_, _, _| FilterResult::Forward); }
            WinitEvent::Resized { .. } => {}
            _ => {}
        });
        if matches!(status, ::winit::platform::pump_events::PumpStatus::Exit(_)) { break; }
        let size = backend.window_size();
        let damage = Rectangle::from_size(size);
        {
            let (renderer, mut framebuffer) = backend.bind()?;
            let elements: Vec<WaylandSurfaceRenderElement<GlesRenderer>> = state.xdg_shell_state.toplevel_surfaces().iter().flat_map(|surface| render_elements_from_surface_tree(renderer, surface.wl_surface(), (0, 0), 1.0, 1.0, Kind::Unspecified)).collect();
            let mut frame = renderer.render(&mut framebuffer, size, Transform::Flipped180)?;
            frame.clear(Color32F::new(0.035, 0.055, 0.11, 1.0), &[damage])?;
            draw_render_elements(&mut frame, 1.0, &elements, &[damage])?;
            let _ = frame.finish()?;
        }
        for surface in state.xdg_shell_state.toplevel_surfaces() { send_frames_surface_tree(surface.wl_surface(), start_time.elapsed().as_millis() as u32); }
        if let Some(stream) = listener.accept()? { clients.push(display.handle().insert_client(stream, Arc::new(ClientState::default()))?); }
        display.dispatch_clients(&mut state)?;
        display.flush_clients()?;
        backend.submit(Some(&[damage]))?;
    }
    Ok(())
}

fn send_frames_surface_tree(surface: &WlSurface, time: u32) {
    with_surface_tree_downward(surface, (), |_, _, &()| TraversalAction::DoChildren(()), |_surf, states, &()| {
        for callback in states.cached_state.get::<SurfaceAttributes>().current().frame_callbacks.drain(..) { callback.done(time); }
    }, |_, _, &()| true);
}

#[derive(Default)] struct ClientState { compositor_state: CompositorClientState }
impl ClientData for ClientState { fn initialized(&self, _client_id: ClientId) {} fn disconnected(&self, _client_id: ClientId, _reason: DisconnectReason) {} }

delegate_xdg_shell!(App);
delegate_compositor!(App);
delegate_shm!(App);
delegate_seat!(App);
delegate_data_device!(App);

