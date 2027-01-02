ci:
    cargo check --all-targets
    cargo fmt --check
    # deny default clippy violations
    cargo clippy --all-targets -- -D warnings
    cargo clippy --all-targets -- -W clippy::pedantic
    cargo nextest run

build:
    cross build --target=arm-unknown-linux-gnueabihf --release
