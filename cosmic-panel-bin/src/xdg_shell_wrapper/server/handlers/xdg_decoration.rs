// SPDX-License-Identifier: MPL-2.0

//! Window decorations of applets.
//!
//! An applet window is never framed. Without this protocol an applet still
//! builds a hidden client-side frame with a shared memory pool of its own, and
//! the panel holds one more descriptor per applet for it. Answering server-side
//! makes the applet drop the frame; the panel draws none either.

use smithay::reexports::wayland_protocols::xdg::decoration::zv1::server::zxdg_toplevel_decoration_v1::Mode;
use smithay::wayland::shell::xdg::ToplevelSurface;
use smithay::wayland::shell::xdg::decoration::XdgDecorationHandler;

use crate::xdg_shell_wrapper::shared_state::GlobalState;

impl XdgDecorationHandler for GlobalState {
    fn new_decoration(&mut self, toplevel: ToplevelSurface) {
        server_side(&toplevel);
    }

    fn request_mode(&mut self, toplevel: ToplevelSurface, _mode: Mode) {
        server_side(&toplevel);
    }

    fn unset_mode(&mut self, toplevel: ToplevelSurface) {
        server_side(&toplevel);
    }
}

fn server_side(toplevel: &ToplevelSurface) {
    toplevel.with_pending_state(|state| state.decoration_mode = Some(Mode::ServerSide));
    if toplevel.is_initial_configure_sent() {
        toplevel.send_pending_configure();
    }
}
