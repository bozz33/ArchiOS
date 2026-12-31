# Environnement de construction du runtime Wine 11.0 x86-64 de laboratoire WCE.
# Debian trixie ; les dépendances de compilation restent dans l'image de build
# et ne sont pas copiées dans le runtime WCE.
FROM debian:trixie-slim

RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      build-essential ca-certificates xz-utils \
      gcc-mingw-w64-x86-64 flex bison pkg-config gettext \
      libx11-dev libxext-dev libxcomposite-dev libxcursor-dev libxi-dev \
      libxrandr-dev libxrender-dev libxinerama-dev libxfixes-dev \
      libfreetype-dev libfontconfig-dev libgnutls28-dev libkrb5-dev \
      libdbus-1-dev libxml2-dev libunwind-dev \
      xvfb xauth \
 && rm -rf /var/lib/apt/lists/*

WORKDIR /build
