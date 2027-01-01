PREFIX ?= /usr
BINDIR = $(PREFIX)/bin
SESSIONSDIR = $(PREFIX)/share/wayland-sessions
LICENSEDIR = $(PREFIX)/share/licenses/vkwastewm

.PHONY: all build install uninstall clean

all: build

build:
	cargo build --release

install:
	install -Dm755 target/release/vkwastewm $(DESTDIR)$(BINDIR)/vkwastewm
	install -Dm644 contrib/vkwastewm.desktop $(DESTDIR)$(SESSIONSDIR)/vkwastewm.desktop
	install -Dm644 LICENSE $(DESTDIR)$(LICENSEDIR)/LICENSE

uninstall:
	rm -f $(DESTDIR)$(BINDIR)/vkwastewm
	rm -f $(DESTDIR)$(SESSIONSDIR)/vkwastewm.desktop
	rm -rf $(DESTDIR)$(LICENSEDIR)

clean:
	cargo clean
