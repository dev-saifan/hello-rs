RUSTC ?= rustc
RUSTFLAGS ?= -O -C strip=symbols
PREFIX ?= /usr/local
BINDIR ?= $(PREFIX)/bin

TARGET = hello
SRC = hello.rs

all: $(TARGET)

$(TARGET): $(SRC)
	$(RUSTC) $(RUSTFLAGS) $(SRC) -o $(TARGET)

install: $(TARGET)
	install -d $(DESTDIR)$(BINDIR)
	install -m 755 $(TARGET) $(DESTDIR)$(BINDIR)/$(TARGET)

uninstall:
	rm -f $(DESTDIR)$(BINDIR)/$(TARGET)

clean:
	rm -f $(TARGET)

.PHONY: all install uninstall clean
