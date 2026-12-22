# Arrivage (fili-update): build, test and install.
#
#   make                build the release binary
#   make test           unit tests, the root helper against fake programs, translations, bar menu, ctl catalog
#   make check          formatting, clippy (pedantic, warnings are errors), then make test
#   make dev run        quick build without link-time optimisation, then the window with the QML read from the sources
#   sudo make install   install under /usr/local (PREFIX=/usr for a system package)
#   make install-data   everything but the programs (launcher, icon, licences, what the shell reads)
PREFIX ?= /usr/local
DESTDIR ?=
BINDIR ?= $(PREFIX)/bin
LIBEXECDIR ?= $(PREFIX)/libexec
DATADIR ?= $(PREFIX)/share
CARGO ?= cargo
TARGET_DIR ?= $(if $(CARGO_TARGET_DIR),$(CARGO_TARGET_DIR),target)
# cxx-qt finds Qt through qmake (Qt 6 only)
QMAKE ?= $(firstword $(wildcard /usr/lib/qt6/bin/qmake6 /usr/lib64/qt6/bin/qmake6 /usr/lib/qt6/bin/qmake /usr/lib64/qt6/bin/qmake) $(shell command -v qmake6 qmake-qt6 2>/dev/null))
export QMAKE

.PHONY: all build dev run test check install install-data uninstall

all: build

build:
	$(CARGO) build --release --locked

test: build
	$(CARGO) test --release --locked
	sh tests/helper.sh
	python3 -I scripts/check-i18n.py
	python3 -I scripts/check-shell-menu.py
	python3 -I scripts/fili-api-lint --app .
	python3 -I scripts/fili-settings-lint --app .

check:
	$(CARGO) fmt --check
	$(CARGO) clippy --release --locked --all-targets -- -D warnings
	$(MAKE) test

install: build install-data
	install -Dm755 $(TARGET_DIR)/release/fili-update $(DESTDIR)$(BINDIR)/fili-update
	ln -sf fili-update $(DESTDIR)$(BINDIR)/arrivage
	install -Dm755 data/fili-update-helper $(DESTDIR)$(LIBEXECDIR)/fili-update-helper
	mkdir -p $(DESTDIR)$(DATADIR)/polkit-1/actions
	sed 's|@HELPER@|$(LIBEXECDIR)/fili-update-helper|' data/org.filigrane.update.policy.in > $(DESTDIR)$(DATADIR)/polkit-1/actions/org.filigrane.update.policy

install-data:
	install -Dm644 data/fili-update.desktop $(DESTDIR)$(DATADIR)/applications/fili-update.desktop
	install -Dm644 icons/fili-update.svg $(DESTDIR)$(DATADIR)/icons/hicolor/scalable/apps/fili-update.svg
	install -Dm644 LICENSE $(DESTDIR)$(DATADIR)/licenses/fili-update/LICENSE
	for f in licenses/*; do install -Dm644 $$f $(DESTDIR)$(DATADIR)/licenses/fili-update/$$(basename $$f); done
	mkdir -p $(DESTDIR)$(DATADIR)/filigrane/shell
	cp -r shell/. $(DESTDIR)$(DATADIR)/filigrane/shell/

uninstall:
	rm -f $(DESTDIR)$(BINDIR)/fili-update $(DESTDIR)$(BINDIR)/arrivage $(DESTDIR)$(LIBEXECDIR)/fili-update-helper
	rm -f $(DESTDIR)$(DATADIR)/polkit-1/actions/org.filigrane.update.policy
	rm -f $(DESTDIR)$(DATADIR)/applications/fili-update.desktop $(DESTDIR)$(DATADIR)/icons/hicolor/scalable/apps/fili-update.svg
	rm -f $(DESTDIR)$(DATADIR)/filigrane/shell/ctl/fili-update.json $(DESTDIR)$(DATADIR)/filigrane/shell/appmenu/fili-update.json $(DESTDIR)$(DATADIR)/filigrane/shell/lia/fili-update.md $(DESTDIR)$(DATADIR)/filigrane/shell/firewall/fili-update.toml $(DESTDIR)$(DATADIR)/filigrane/shell/settings/updates.toml
	for f in module.toml UpdatesModule.qml UpdatesPanel.qml i18n/fr.json; do rm -f $(DESTDIR)$(DATADIR)/filigrane/shell/fili-bar/updates/$$f; done
	-rmdir $(DESTDIR)$(DATADIR)/filigrane/shell/fili-bar/updates/i18n $(DESTDIR)$(DATADIR)/filigrane/shell/fili-bar/updates
	for f in LICENSE licenses/*; do rm -f $(DESTDIR)$(DATADIR)/licenses/fili-update/$$(basename $$f); done
	-rmdir $(DESTDIR)$(DATADIR)/licenses/fili-update

# Development: after a change of a .qml file just run again, no build (the kit stays the one pinned in Cargo.toml)
dev:
	$(CARGO) build --profile fast

run:
	@test -x $(TARGET_DIR)/fast/fili-update || { echo "build first (make dev)" >&2; exit 1; }
	FILI_QML_DIR=$(CURDIR)/qml QT_QUICK_BACKEND=software $(TARGET_DIR)/fast/fili-update $(ARGS)
