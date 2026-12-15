PREFIX ?= $(HOME)/.local

.PHONY: build install uninstall test clean

build:
	./scripts/bangun-sendiri.sh

install:
	./install.sh --prefix "$(PREFIX)"

uninstall:
	./install.sh --uninstall --prefix "$(PREFIX)"

test:
	./scripts/uji-native.sh

clean:
	rm -rf build
