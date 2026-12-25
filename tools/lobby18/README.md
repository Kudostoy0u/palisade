# PALISADE beta lobby host

Players only need the packaged game. These notes are for running a separate host.

Use the same source revision on the host and clients. The protocol build ID includes Rust sources from several crates. Copy the contents of the Mac server's packed `island` directory beside the host binary under `island/`. The HTTPS service and game process must agree on the public IPv4 address and UDP port.

Run these processes under a dedicated unprivileged account with a shared private runtime directory, for example with separate supervised services. Start the HTTP service first so the server can read its lease.

```sh
mkdir -m 700 -p /run/palisade
python3 tools/lobby18/door.py --run /run/palisade --address "$PUBLIC_IPV4" --build "$(./pal_server --build)"
```

```sh
./pal_server --public --matches 1 --port 7177 --run /run/palisade
```

Point a rate-limited HTTPS reverse proxy at the loopback-only HTTP listener on port 8181, forwarding POST requests to `/`. Disable response caching and body logging. Permit game traffic on UDP 7177. Keep the runtime directory off the web server's document root. The client receives a fresh connection invitation from this service and then communicates directly with the encrypted game server. Restart both services together on each upgrade.

This helper is for a hosted beta. It renews the server's local permission to start matches every minute, even when idle. It does not provision, start, stop, or meter cloud instances. Only use it on capacity you intend to keep running.

## Behaviour

- Discovery returns pending when the game process has no recent heartbeat. Mismatched clients get an update notice.
- To add someone, both players must be online in the same lobby. The server compares display names case insensitively. If a name is ambiguous, use a party code. Names are not registered identities.
- Acceptance creates a mutual friendship stored on both Macs. This does not create an account. Friends do not transfer automatically to another Mac, and clearing the profile clears local friendships.
- The beta lobby supports up to 32 connected players and parties of four. The sample command limits the host to one simultaneous match. Increase `--matches` only after load testing. Presence and party messages are transient.

Run `python3 -B tools/lobby18/test_door.py` for discovery tests and `cargo test --release --locked -p pal_server --test hall` for protocol and simulated party tests.
