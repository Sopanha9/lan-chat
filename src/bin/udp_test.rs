use std::env;
use std::io;
use std::net::UdpSocket;
use std::thread;
use std::time::Duration;

const DISCOVERY_PORT: u16 = 9999;

fn main() -> io::Result<()> {
    let mode = env::args().nth(1).unwrap_or_default();

    match mode.as_str() {
        "listen" => run_listener()?,
        "shout" => {
            let name = env::args().nth(2).unwrap_or_else(|| "Anonymous".to_string());
            run_broadcaster(&name)?;
        }
        _ => {
            println!("Usage:");
            println!("  cargo run --bin udp_test -- listen");
            println!("  cargo run --bin udp_test -- shout <YOUR_NAME>");
        }
    }

    Ok(())
}

/// Terminal 1: Listens on port 9999 for anyone shouting
fn run_listener() -> io::Result<()> {
    let socket = UdpSocket::bind(("0.0.0.0", DISCOVERY_PORT))?;
    println!("Listening for peers on UDP port {DISCOVERY_PORT}...");

    let mut buf = [0u8; 1024]; // Buffer to hold incoming bytes

    loop {
        // recv_from blocks until a UDP packet arrives, returning (size, sender_ip)
        let (size, sender_addr) = socket.recv_from(&mut buf)?;
        let message = String::from_utf8_lossy(&buf[..size]);

        println!("Heard \"{message}\" from {sender_addr}");
    }
}

/// Terminal 2: Shouts your name + TCP port every 2 seconds
fn run_broadcaster(name: &str) -> io::Result<()> {
    // Bind to port 0 -> OS picks any free port for sending
    let socket = UdpSocket::bind("0.0.0.0:0")?;

    // Required! Without this, the OS blocks sending to 255.255.255.255
    socket.set_broadcast(true)?;

    let broadcast_addr = format!("255.255.255.255:{DISCOVERY_PORT}");
    let message = format!("HELLO:{name}:8000");

    println!("Broadcasting \"{message}\" every 2 seconds...");

    loop {
        socket.send_to(message.as_bytes(), &broadcast_addr)?;
        thread::sleep(Duration::from_secs(2));
    }
}
