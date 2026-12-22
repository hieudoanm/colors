.PHONY: lint format build test wasm build-wasm

lint:
	cargo clippy --all-targets -- -D warnings

format:
	cargo fmt

build:
	cargo build --release

test:
	cargo test

wasm:
	cargo build --target wasm32-unknown-unknown

build-wasm:
	cargo build --release --target wasm32-unknown-unknown
	cargo install wasm-bindgen-cli --version 0.2.130 --locked
	wasm-bindgen --target web --out-dir pkg ../../target/wasm32-unknown-unknown/release/open_colors_wasm.wasm

build-wasm-node:
	cargo build --release --target wasm32-unknown-unknown
	cargo install wasm-bindgen-cli --version 0.2.130 --locked
	wasm-bindgen --target nodejs --out-dir ../../packages/extensions/editors/vscode/wasm ../../target/wasm32-unknown-unknown/release/open_colors_wasm.wasm
