.PHONY: build test clippy fmt run install clean

build:
	cargo build --release
	@echo ""
	@echo "Binary sizes:"
	@ls -lh target/release/open-colors | awk '{printf "  %s  %s\n", $$5, $$9}'

test:
	cargo test --workspace

coverage:
	cargo llvm-cov --workspace --fail-under-lines 80 --fail-under-functions 80 \
		--ignore-filename-regex 'packages/apps/desktop/rune/src/(camera|sensor|main)\.rs'

clippy:
	cargo clippy --workspace --all-targets

fmt:
	cargo fmt --all

install:
	./scripts/install-local.sh

run:
	cargo run --release -- $(ARGS)

clean:
	cargo clean
