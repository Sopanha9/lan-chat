# LAN Chat

LAN Chat is a Rust command-line project for testing TCP connections between devices on the same local network.

## Requirements

- A stable Rust toolchain with Cargo and Rust 2024 edition support

## Run locally

From the project directory, start the example TCP server in one terminal.

```bash
cargo run --example tcp_server
```

The server listens on `0.0.0.0:8000` by default. To choose a different listening address or port, pass it after `--`.

```bash
cargo run --example tcp_server -- 0.0.0.0:9000
```

In a second terminal, start the client.

```bash
cargo run start
```

1. Select **1. Connect to friend**.
2. Enter `127.0.0.1:8000` if both processes are on the same computer. From another device on the same network, enter the server computer's LAN IP and port, such as `192.168.1.10:8000`. Use the port you chose when starting the server.
3. The client prints `Connection established!` and returns to the menu. The server logs the client's address.

Select **4. Exit** to close the client. Press **Ctrl+C** in the server terminal to stop the server.

## Current status

The client closes the TCP connection immediately after checking that it can connect. Text messaging, group creation, and joining groups are not implemented yet.
