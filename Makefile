.PHONY: build test install release clean

BINARY = velodiff
TARGET_DIR = target/release
INSTALL_DIR ?= /usr/local/bin

# Default target
all: build

build:
	cargo build --release

test:
	cargo test --release

install: build
	sudo install -m 755 $(TARGET_DIR)/$(BINARY) $(INSTALL_DIR)/$(BINARY)
	@echo "$(BINARY) installed to $(INSTALL_DIR)"

release:
	cargo build --release --target x86_64-unknown-linux-gnu
	cargo build --release --target i686-unknown-linux-gnu
	cargo build --release --target aarch64-unknown-linux-gnu
	cargo build --release --target armv7-unknown-linux-gnueabihf
	cargo build --release --target x86_64-apple-darwin
	cargo build --release --target aarch64-apple-darwin
	@echo "All release targets built."

clean:
	cargo clean
	rm -rf upload *.tar.gz SHA256SUMS installer.sh
