.PHONY: build run test fmt clippy clean release install

build:
	cargo build

release:
	cargo build --release

run:
	cargo run -- summary .

report:
	cargo run -- report . --open

test:
	cargo test

fmt:
	cargo fmt

clippy:
	cargo clippy -- -D warnings

clean:
	cargo clean

install:
	cargo install --path .
