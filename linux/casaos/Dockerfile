# The app in a browser, for servers without a desktop such as CasaOS. Put the .deb from build-deb.sh next to this file.
FROM jlesage/baseimage-gui:debian-12-v4
LABEL org.opencontainers.image.source=https://github.com/Deb-git15/Modern-Handbrake org.opencontainers.image.licenses=GPL-2.0-only
COPY handbrake-modern_*_amd64.deb /tmp/
RUN add-pkg /tmp/handbrake-modern_*_amd64.deb dbus dbus-x11 adwaita-icon-theme fonts-dejavu-core && rm /tmp/*.deb
COPY --chmod=755 startapp.sh /startapp.sh
RUN set-cont-env APP_NAME "HandBrake Modern"
# quitting the app only starts it again, the container is stopped in CasaOS
ENV KEEP_APP_RUNNING=1
VOLUME ["/config", "/videos"]
