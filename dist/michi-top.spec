# Packages a binary already built and staged by dist/stage.sh; see dist/package/rpm.sh
%global debug_package %{nil}
%global __strip /bin/true

Name:       michi-top
Version:    %{pkgversion}
Release:    1
Summary:    Resource monitor for CPU, memory, network, disks and processes
License:    MIT
URL:        https://github.com/michilinux/michi-top
BuildArch:  x86_64
AutoReqProv: no
Requires:   libwayland-client, libxkbcommon, libxkbcommon-x11, libX11, libX11-xcb, libxcb, libXcursor, libXi, fontconfig, hicolor-icon-theme

%description
A light resource monitor for Linux with its own window: CPU, memory, network and disks as
live graphs, and a table of processes. It draws on the CPU and needs no GPU drivers.

%install
mkdir -p %{buildroot}
cp -a %{stagedir}/. %{buildroot}/

%files
/usr/bin/michi-top
/usr/share/applications/io.github.michilinux.MichiTop.desktop
/usr/share/metainfo/io.github.michilinux.MichiTop.metainfo.xml
/usr/share/icons/hicolor/scalable/apps/io.github.michilinux.MichiTop.svg
/usr/share/icons/hicolor/symbolic/apps/io.github.michilinux.MichiTop-symbolic.svg
/usr/share/licenses/michi-top/LICENSE
/usr/share/doc/michi-top/README.md
