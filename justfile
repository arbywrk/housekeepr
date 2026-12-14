mod examples

# List the recipes
default:
    @just --list

# Build the release binary
build:
    cargo build --release --quiet

# Install house-keeper into ~/.cargo/bin
install:
    cargo install --path .

# Run clippy and check formatting
lint:
    cargo clippy
    cargo fmt --check

# Format the code
fmt:
    cargo fmt
