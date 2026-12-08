# Arrivage (fili-update): build, test and install.
#
#   make                build the release binary
#   make test           unit tests, then the root helper against fake programs
#   make check          formatting, then make test
#   sudo make install   install under /usr/local (PREFIX=/usr for a system package)
PREFIX ?= /usr/local
DESTDIR ?=
BINDIR ?= $(PREFIX)/bin
LIBEXECDIR ?= $(PREFIX)/libexec
DATADIR ?= $(PREFIX)/share
CARGO ?= cargo
TARGET_DIR ?= $(if $(CARGO_TARGET_DIR),$(CARGO_TARGET_DIR),target)

.PHONY: all build test check install uninstall

all: build

build:
	$(CARGO) build --release --locked

test: build
	$(CARGO) test --release --locked
	sh tests/helper.sh

check:
	$(CARGO) fmt --check
	$(MAKE) test

install: build
	install -Dm755 $(TARGET_DIR)/release/fili-update $(DESTDIR)$(BINDIR)/fili-update
	install -Dm755 data/fili-update-helper $(DESTDIR)$(LIBEXECDIR)/fili-update-helper
	mkdir -p $(DESTDIR)$(DATADIR)/polkit-1/actions
	sed 's|@HELPER@|$(LIBEXECDIR)/fili-update-helper|' data/org.filigrane.update.policy.in > $(DESTDIR)$(DATADIR)/polkit-1/actions/org.filigrane.update.policy

uninstall:
	rm -f $(DESTDIR)$(BINDIR)/fili-update $(DESTDIR)$(LIBEXECDIR)/fili-update-helper
	rm -f $(DESTDIR)$(DATADIR)/polkit-1/actions/org.filigrane.update.policy
