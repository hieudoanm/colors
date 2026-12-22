TARGET := wasm32-wasip2
OUT := download

.PHONY: build package clean format lint typecheck

build:
	cargo build --release --locked --target $(TARGET)

package: build
	rm -rf $(OUT)
	mkdir -p $(OUT)/pkg
	cp -R extension.toml Cargo.toml src $(OUT)/pkg/
	cp ../../../../Cargo.lock $(OUT)/pkg/Cargo.lock
	tar -czf $(OUT)/extension-zed-open-colors.tar.gz -C $(OUT)/pkg .
	rm -rf $(OUT)/pkg

clean:
	rm -rf target $(OUT)

format:
	cargo fmt

lint:
	cargo clippy --locked --target $(TARGET) -- -D warnings
