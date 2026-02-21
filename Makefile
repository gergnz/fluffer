.PHONY: build build-linux build-arm build-arm64 build-x86 install clean rpm tar_gz

# Default target
build:
	cargo build --release

# Build for Linux x86_64
build-linux:
	cargo zigbuild --release --target x86_64-unknown-linux-gnu.2.17

# Build for ARM 32-bit
build-arm:
	cargo build --release --target armv7-unknown-linux-gnueabihf

# Build for ARM 64-bit
build-arm64:
	cargo build --release --target aarch64-unknown-linux-gnu

# Build for x86 (32-bit)
build-x86:
	cargo build --release --target i686-unknown-linux-gnu

# Build all Linux targets
build-all: build-linux build-arm build-arm64 build-x86

# Install locally (requires root)
install: build-linux
	install -m 0755 target/x86_64-unknown-linux-gnu/release/fluffer /usr/sbin/fluffer
	mkdir -p /etc/fluffer
	install -m 0644 config.toml.example /etc/fluffer/config.toml
	install -m 0644 fluffer.service /usr/lib/systemd/system/fluffer.service
	systemctl daemon-reload

# Build RPM package
rpm:
	mkdir -p ~/rpmbuild/{BUILD,RPMS,SOURCES,SPECS,SRPMS}
	tar czf ~/rpmbuild/SOURCES/fluffer-0.1.0.tar.gz --transform 's,^,fluffer-0.1.0/,' *
	cp fluffer.spec ~/rpmbuild/SPECS/
	rpmbuild -ba ~/rpmbuild/SPECS/fluffer.spec

# Create tar.gz distribution package
tar_gz: build-linux
	rm -rf dist/fluffer
	mkdir -p dist/fluffer
	cp target/x86_64-unknown-linux-gnu/release/fluffer dist/fluffer/
	cp fluffer.service dist/fluffer/
	cp config.toml.example dist/fluffer/
	cp install.sh dist/fluffer/
	chmod +x dist/fluffer/install.sh
	tar czf fluffer-0.1.0-x86_64.tar.gz -C dist fluffer
	rm -rf dist

clean:
	cargo clean
	rm -rf ~/rpmbuild dist *.tar.gz
