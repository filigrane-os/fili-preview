# Épreuve (fili-preview): build and install.
#
#   make                       build the release binary
#   make test                  unit tests, the checks of the bar menu, of the translations and of the ctl catalog
#   make check                 the formatting, then make test (what the CI runs)
#   sudo make install          install under /usr/local (PREFIX=/usr for a system package)
#   make install DESTDIR=pkg PREFIX=/usr      stage into a directory (packagers)
#   make install-data PREFIX=~/.local         everything but the binary (launcher, icon, licences, what the shell reads)
#
# Everything the application brings to the Filigrane desktop lives here and is installed together: the program, the launcher,
# the icon, and shell/ (the module of the fili-bar, the fallback menu of the bar, the brief of Lia), which ends in
# $(DATADIR)/filigrane/shell/ where `fili-bar link-system` finds it.
#
# cxx-qt finds Qt through qmake. QMAKE overrides the search below (Qt 6 only), for example
#   make QMAKE=/opt/qt6/bin/qmake6
PREFIX ?= /usr/local
DESTDIR ?=
BINDIR ?= $(PREFIX)/bin
DATADIR ?= $(PREFIX)/share
CARGO ?= cargo
TARGET_DIR ?= $(if $(CARGO_TARGET_DIR),$(CARGO_TARGET_DIR),target)
QMAKE ?= $(firstword $(wildcard /usr/lib/qt6/bin/qmake6 /usr/lib64/qt6/bin/qmake6 /usr/lib/qt6/bin/qmake /usr/lib64/qt6/bin/qmake) $(shell command -v qmake6 qmake-qt6 2>/dev/null))
export QMAKE

.PHONY: all build dev run test check install install-data uninstall

all: build

build:
	$(CARGO) build --release --locked

test:
	$(CARGO) test --release --locked
	python3 -I scripts/check-i18n.py
	python3 -I scripts/check-shell-menu.py
	python3 -I scripts/check-win-calls.py
	python3 -I scripts/fili-api-lint --app .

check:
	$(CARGO) fmt --check
	$(CARGO) clippy --release --locked --all-targets -- -D warnings
	$(MAKE) test

install: build install-data
	install -Dm755 $(TARGET_DIR)/release/fili-preview $(DESTDIR)$(BINDIR)/fili-preview
	ln -sf fili-preview $(DESTDIR)$(BINDIR)/epreuve

install-data:
	install -Dm644 data/fili-preview.desktop $(DESTDIR)$(DATADIR)/applications/fili-preview.desktop
	install -Dm644 icons/fili-preview.svg $(DESTDIR)$(DATADIR)/icons/hicolor/scalable/apps/fili-preview.svg
	install -Dm644 LICENSE $(DESTDIR)$(DATADIR)/licenses/fili-preview/LICENSE
	for f in licenses/*; do install -Dm644 $$f $(DESTDIR)$(DATADIR)/licenses/fili-preview/$$(basename $$f); done
	mkdir -p $(DESTDIR)$(DATADIR)/filigrane/shell
	cp -r shell/. $(DESTDIR)$(DATADIR)/filigrane/shell/

uninstall:
	rm -f $(DESTDIR)$(BINDIR)/fili-preview $(DESTDIR)$(BINDIR)/epreuve
	rm -f $(DESTDIR)$(DATADIR)/applications/fili-preview.desktop
	rm -f $(DESTDIR)$(DATADIR)/icons/hicolor/scalable/apps/fili-preview.svg
	rm -rf $(DESTDIR)$(DATADIR)/licenses/fili-preview
	rm -f $(DESTDIR)$(DATADIR)/filigrane/shell/ctl/fili-preview.json $(DESTDIR)$(DATADIR)/filigrane/shell/appmenu/fili-preview.json $(DESTDIR)$(DATADIR)/filigrane/shell/lia/fili-preview.md $(DESTDIR)$(DATADIR)/filigrane/shell/firewall/fili-preview.toml

# Development. `make dev` builds without link-time optimisation (target/fast); `make run` starts that build with the QML read from the source folders (this one and ../fili-ui),
# so after a change of a .qml file just run it again, no build. `make run ARGS=...`.
FILI_UI ?= ../fili-ui

dev:
	$(CARGO) build --profile fast

run:
	@test -x $(TARGET_DIR)/fast/fili-preview || { echo "build first (make dev)" >&2; exit 1; }
	FILI_QML_DIR=$(CURDIR)/qml FILI_UI_QML=$(abspath $(FILI_UI))/qml QT_QUICK_BACKEND=software $(TARGET_DIR)/fast/fili-preview $(ARGS)
