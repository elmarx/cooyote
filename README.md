# COOyote

Reads CO₂ ppm and temperature from [TFA Dostmann AIRCO2NTROL](https://www.tfa-dostmann.de/produkt/co2-monitor-airco2ntrol-mini-31-5006/) monitors via USB HID and publishes to Prometheus or Home Assistant via MQTT.

## Overview

Connect AIRCO2NTROL monitors and publish sensor data in two ways:

- **Prometheus:** exposes `/metrics` endpoint with CO₂ and temperature gauges
- **MQTT:** publishes readings to Home Assistant with discovery support

Both outputs can run simultaneously or independently via config.

## Configuration

Create a config file (e.g. `config.toml`) based on `config.toml.example`.

cooyote looks in the following order for config files:

- CLI argument `--config`
- Environment variable `COOYOTE_CONFIG`
- Current working directory: `config.toml`
- global `/etc/cooyote.toml`

Without a config file, cooyote defaults to Prometheus on `:8080` with MQTT disabled.

### Prometheus

```toml
[http]
enabled = true
port = 8080
```

Metrics are exposed at `http://localhost:8080/metrics`.

### MQTT

```toml
[mqtt]
enabled = true
host = "localhost"
port = 1883
topic_prefix = "cooyote"
username = "your_username"
password = "your_password"
```

Environment variable overrides: `MQTT_HOST`, `MQTT_USERNAME`, `MQTT_PASSWORD` (or `MQTT_PASSWORD_FILE` for systemd's `LoadCredential=`).

Supports [Home Assistant MQTT discovery](https://www.home-assistant.io/integrations/sensor.mqtt/).

## Installation

Build with [Rust](https://www.rust-lang.org/):

```bash
cargo install cooyote --git https://github.com/elmarx/cooyote
```

### Raspberry Pi OS / generic systemd Linux

Cross-compile using [cross](https://github.com/cross-rs/cross), picking the target matching your OS:

```bash
# Raspberry Pi 1, Pi Zero, or any 32-bit Raspberry Pi OS (including on the Zero 2)
cross build --release --target arm-unknown-linux-gnueabihf
# Raspberry Pi running 64-bit Raspberry Pi OS
cross build --release --target aarch64-unknown-linux-gnu
```

Install the binary, the [systemd unit](examples/raspberry-pi-os/cooyote.service)
and the [udev rule](examples/raspberry-pi-os/60-cooyote.rules) (it starts the
service when the device is plugged in):

```bash
sudo install -m 755 target/<target>/release/cooyote /usr/local/bin/cooyote
sudo install -m 644 examples/raspberry-pi-os/cooyote.service /etc/systemd/system/
sudo install -m 644 examples/raspberry-pi-os/60-cooyote.rules /etc/udev/rules.d/
sudo systemctl daemon-reload
sudo udevadm control --reload
sudo udevadm trigger --action=add
```

Without a config file cooyote serves Prometheus metrics on port 8080. To
configure it (e.g. for MQTT), create `/etc/cooyote.toml`, which is picked up
automatically (see [Configuration](#configuration)). The commented examples in
[`cooyote.service`](examples/raspberry-pi-os/cooyote.service) show how to pass a different path, environment variables or
an MQTT password via systemd credentials.

### NixOS

The flake provides a package, development shell, overlay, and NixOS module for
`x86_64-linux` and `aarch64-linux`. Use `nix build` to build Cooyote or
`nix develop` to enter the Rust development shell.

Add the flake to your NixOS configuration:

```nix
inputs.cooyote.url = "github:elmarx/cooyote";
inputs.cooyote.inputs.nixpkgs.follows = "nixpkgs";
```

Import `cooyote.nixosModules.default` and enable the service:

```nix
services.cooyote = {
  enable = true;
  http.openFirewall = true; # optional; serves /metrics on port 8080
  mqtt = {
    enable = true; # disabled by default
    host = "mqtt.example.com";
    username = "cooyote";
  };
  mqttPasswordFile = "/run/agenix/cooyote-mqtt-password";
};
```

HTTP is enabled by default; set `http.enable = false` for MQTT-only operation.
The module generates the TOML configuration, grants access to AIRCO2NTROL HID
devices through udev, and runs Cooyote as a dynamic systemd user. The service is
started when the device is plugged in and stopped when it is removed. Passwords are
loaded using systemd credentials; provision the password file separately and use
a quoted runtime path to keep it out of the Nix store.

See [examples/nixos/flake-sample.nix](examples/nixos/flake-sample.nix) for a complete flake
structure.

### Fedora IoT

Another low-maintenance option is to use the cooyote OCI image and run it on [Fedora IoT](./examples/fedora-iot/README.md).

## Implementation

Newer AIRCO2NTROL devices transmit unencrypted data (reverse engineered [here](https://hackaday.io/project/5301-reverse-engineering-a-low-cost-usb-co-monitor)), enabling straightforward decoding. Uses [hidapi-rs](https://github.com/ruabmbua/hidapi-rs) with [basic-udev](https://github.com/xobs/basic-udev) for USB HID access without native library dependencies.

# License

Licensed under either of

* Apache License, Version 2.0
  ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
* MIT license
  ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
