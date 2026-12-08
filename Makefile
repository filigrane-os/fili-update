# Arrivage (fili-update): build, test and install.
#
#   make                build the release binary
#   make test           unit tests
#   make check          formatting, then make test
#   sudo make install   install under /usr/local (PREFIX=/usr for a system package)
PREFIX ?= /usr/local
DESTDIR ?=
BINDIR ?= $(PREFIX)/bin
CARGO ?= cargo
TARGET_DIR ?= $(if $(CARGO_TARGET_DIR),$(CARGO_TARGET_DIR),target)

.PHONY: all build test check install uninstall

all: build

build:
	$(CARGO) build --release --locked

test:
	$(CARGO) test --release --locked

check:
	$(CARGO) fmt --check
	$(MAKE) test

install: build
	install -Dm755 $(TARGET_DIR)/release/fili-update $(DESTDIR)$(BINDIR)/fili-update

uninstall:
	rm -f $(DESTDIR)$(BINDIR)/fili-update
