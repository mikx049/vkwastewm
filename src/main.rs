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

        server.run();
    }
}
