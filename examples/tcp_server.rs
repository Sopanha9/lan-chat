use clap::Parser;
use std::io;
use std::net::{SocketAddr, TcpListener};

#[derive(Parser)]
#[command(about = "Listen for LAN chat connections and print their peer addresses")]
struct Args {
    #[arg(default_value = "0.0.0.0:8000")]
    address: SocketAddr,
}

fn main() -> io::Result<()> {
    let listener = TcpListener::bind(Args::parse().address)?;
    let address = listener.local_addr()?;
    println!("Listening on {address}. Waiting for connections...");
    if address.ip().is_unspecified() {
        println!(
            "From another device, connect to this computer's LAN IP on port {}.",
            address.port()
        );
    }

    loop {
        let (_stream, peer) = listener.accept()?;
        println!("Connection established with: {peer}");
    }
}
