.PHONY: all build sdk cli test clippy doc fmt clean install

all: build

build:
	cargo build --workspace

sdk:
	cargo build -p massive-sdk

cli:
	cargo build -p massive-cli

test:
	cargo test --workspace

clippy:
	cargo clippy --workspace --all-targets --all-features -- -D warnings

doc:
	cargo doc --workspace --no-deps --all-features

fmt:
	cargo fmt --all --check

clean:
	cargo clean

install:
	cargo install --path crates/massive-cli
