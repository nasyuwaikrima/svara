PREFIX ?= $(HOME)/.local

.PHONY: build install uninstall test clean

build:
	cargo build --release

install:
	./install.sh --prefix "$(PREFIX)"

uninstall:
	./install.sh --uninstall --prefix "$(PREFIX)"

test:
	cargo test --all-targets

clean:
	cargo clean
