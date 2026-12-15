# wakegate
Power gateway for a homelab server, written in Rust. Wakes it on demand, shuts it down when idle, holds incoming HTTP requests while it boots, and logs uptime.

wakegate is a lightweight Rust daemon for a Raspberry Pi that sits in front of a homelab server which doesn't run 24/7. It wakes the server via Wake on LAN when a request arrives, buffers HTTP traffic while it boots, then forwards it once the server is ready. It also shuts the server down when idle, tracks power on/off times in SQLite, and shows status and uptime stats in a small web UI.

# **Important**
**wakegate is under active development and not ready for production use. Expect breaking changes, missing features**

## License

Licensed under AGPL-3.0-or-later. See [LICENSE](LICENSE) for details.
