Name:           fluffer
Version:        0.1.0
Release:        1%{?dist}
Summary:        Simple HTTP server for system information aggregation

License:        MIT
URL:            https://github.com/example/fluffer
Source0:        %{name}-%{version}.tar.gz

BuildRequires:  rust >= 1.70
BuildRequires:  cargo

%description
Fluffer is a lightweight HTTP server that provides system information
including uptime, process status, and can aggregate data from multiple nodes.

%prep
%setup -q

%build
cargo build --release --target x86_64-unknown-linux-gnu

%install
rm -rf $RPM_BUILD_ROOT
mkdir -p $RPM_BUILD_ROOT/usr/sbin
mkdir -p $RPM_BUILD_ROOT/etc/fluffer
mkdir -p $RPM_BUILD_ROOT/usr/lib/systemd/system

install -m 0755 target/x86_64-unknown-linux-gnu/release/fluffer $RPM_BUILD_ROOT/usr/sbin/fluffer
install -m 0644 config.toml.example $RPM_BUILD_ROOT/etc/fluffer/config.toml
install -m 0644 fluffer.service $RPM_BUILD_ROOT/usr/lib/systemd/system/fluffer.service

%pre
getent group fluffer >/dev/null || groupadd -r fluffer
getent passwd fluffer >/dev/null || \
    useradd -r -g fluffer -d /var/lib/fluffer -s /sbin/nologin \
    -c "Fluffer service user" fluffer
exit 0

%post
%systemd_post fluffer.service

%preun
%systemd_preun fluffer.service

%postun
%systemd_postun_with_restart fluffer.service

%files
%defattr(-,root,root,-)
/usr/sbin/fluffer
%config(noreplace) /etc/fluffer/config.toml
/usr/lib/systemd/system/fluffer.service

%changelog
* Sat Feb 21 2026 Builder <builder@example.com> - 0.1.0-1
- Initial package
