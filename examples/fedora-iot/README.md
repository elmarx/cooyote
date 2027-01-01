# Cooyote on Fedora IoT

Replace the SSH key in `config.bu`, adjust `etc/config.toml` as needed, then write the image with the Butane config embedded (needs a recent arm-image-installer):

```sh
sudo arm-image-installer --image=Fedora-IoT-raw-*.aarch64.raw.xz \
  --media=/dev/sdX --target=rpi02w --resizefs --ignition=examples/fedora-iot/config.bu
```

Valid values for `--target=` are listed by `arm-image-installer --supported`.

For MQTT, store the password as a podman secret and uncomment the `Secret=` and `MQTT_PASSWORD_FILE` lines in `quadlet/cooyote.container` (a mounted file is not exposed via `podman inspect` or the process environment, unlike `MQTT_PASSWORD`):

```sh
printf '%s' 'secret' | sudo podman secret create mqtt_password -
```
