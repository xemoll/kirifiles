%global debug_package %{nil}
%{!?rfver:%global rfver 1.3.0~beta.1}

Name:           kirifiles
Version:        %{rfver}
Release:        1%{?dist}
Summary:        Kiri Files file manager for Linux and Windows
License:        MIT
URL:            https://github.com/xemoll/kirifiles
Source0:        kirifiles
Source2:        kirifiles.desktop
Source3:        kirifiles.png
Source4:        kirifiles.svg
Source5:        copyright
Source6:        THIRD-PARTY-NOTICES.md
Source7:        licenses.tar

# The binaries are built beforehand for the machine that runs rpmbuild, so the package takes its architecture (issue 3943)
ExclusiveArch:  x86_64 aarch64
# Loaded at run time, so rpm does not find them by itself: the Vulkan loader and Wayland/EGL for drawing,
# and a font (with none at all the window cannot start). File and font() names work on Fedora and openSUSE.
Requires:       libvulkan.so.1()(64bit)
Requires:       libwayland-client.so.0()(64bit)
Requires:       libwayland-egl.so.1()(64bit)
Requires:       libEGL.so.1()(64bit)
Requires:       fontconfig
Requires:       font(dejavusans)
Recommends:     (mesa-vulkan-drivers or libvulkan_intel or libvulkan_radeon or libvulkan_lvp)
Recommends:     /usr/bin/gio
Recommends:     /usr/bin/xdg-open

%description
Kiri Files is a personal fork of RustyFiles with tabs, dual panes,
archives that open like folders and previews.
This package is the Linux port; Windows-only integrations are stubbed.

%prep
%build

%install
rm -rf %{buildroot}
install -d %{buildroot}%{_bindir}
install -m 0755 %{SOURCE0} %{buildroot}%{_bindir}/kirifiles
install -d %{buildroot}%{_datadir}/applications
install -m 0644 %{SOURCE2} %{buildroot}%{_datadir}/applications/kirifiles.desktop
install -d %{buildroot}%{_datadir}/icons/hicolor/256x256/apps
install -m 0644 %{SOURCE3} %{buildroot}%{_datadir}/icons/hicolor/256x256/apps/kirifiles.png
install -d %{buildroot}%{_datadir}/icons/hicolor/scalable/apps
install -m 0644 %{SOURCE4} %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/kirifiles.svg
install -d %{buildroot}%{_datadir}/doc/kirifiles
install -m 0644 %{SOURCE5} %{buildroot}%{_datadir}/doc/kirifiles/copyright
install -m 0644 %{SOURCE6} %{buildroot}%{_datadir}/doc/kirifiles/THIRD-PARTY-NOTICES.md
tar -xf %{SOURCE7} -C %{buildroot}%{_datadir}/doc/kirifiles

%files
%{_bindir}/kirifiles
%{_datadir}/applications/kirifiles.desktop
%{_datadir}/icons/hicolor/256x256/apps/kirifiles.png
%{_datadir}/icons/hicolor/scalable/apps/kirifiles.svg
%{_datadir}/doc/kirifiles

%changelog
* Tue Dec 15 2026 Moses Olabhele Esangbedo <mesangbedo@gmail.com> - 1.3.0~beta.1-1
- Initial Linux RPM package
