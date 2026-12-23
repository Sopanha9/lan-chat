use std::collections::HashMap;
use std::io;
use std::net::UdpSocket;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

const DISCOVERY_PORT: u16 = 9999;

pub type PeerList = Arc<Mutex<HashMap<String, String>>>;

pub fn start(my_name: String, my_tcp_port: u16, peers: PeerList) {
    // 1. thread 1
    thread::spawn(move || {
        if let Err(e) = run_listener(peers) {
            eprintln!("UDP Listener error: {e}");
        }
    });

    // 2. thread 2
    thread::spawn(move || {
        if let Err(e) = run_broadcaster(&my_name, my_tcp_port) {
            eprintln!("UDP Broadcaster error: {e}");
        }
    });
}

fn run_listener(peers: PeerList) -> io::Result<()> {
    let socket = UdpSocket::bind(("0.0.0.0", DISCOVERY_PORT))?;
    let mut buf = [0u8; 1024];

    loop {
        let (size, sender_addr) = socket.recv_from(&mut buf)?;
        let message = String::from_utf8_lossy(&buf[..size]);

        // split
        let parts: Vec<&str> = message.split(':').collect();
        if parts.len() == 3 && parts[0] == "HELLO" {
            let name = parts[1].to_string();
            let tcp_port = parts[2];
            let peer_address = format!("{}:{}", sender_addr.ip(), tcp_port);

            // lock name list
            if let Ok(mut list) = peers.lock() {
                list.insert(peer_address, name);
            }
        }
    }
}

fn run_broadcaster(name: &str, tcp_port: u16) -> io::Result<()> {
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.set_broadcast(true)?;

    let broadcast_addr = format!("255.255.255.255:{DISCOVERY_PORT}");
    let message = format!("HELLO:{name}:{tcp_port}");

    loop {
        let _ = socket.send_to(message.as_bytes(), &broadcast_addr);
        thread::sleep(Duration::from_secs(2));
    }
}