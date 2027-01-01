mod config;
mod input;
mod layer;
mod server;
mod tiling;
mod visuals;
mod vulkan;
mod xdg;

use server::Server;

fn main() {
    unsafe {
        let server = Server::new();

        if std::env::var_os("UWSM_FINALIZE_VARNAMES").is_some() {
            let _ = std::process::Command::new("uwsm")
                .arg("finalize")
                .spawn();
        }

        server.run();
    }
}
