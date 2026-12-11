# Environment every check runs in (offline, read-only root).
# Build context: the repository root.
#   Rust 1.100.1 + gcc + make + python3
#   Freedoom 0.13.0 IWADs in /opt/freedoom (BSD-3-Clause, see COPYING.txt there)
#   doomref (the C reference, ref/) prebuilt in /opt/doomref, stamped with the
#   hash of its sources (scripts/swarm/build.py uses it only if they match)
FROM rust@sha256:e7e97f5b70b6b2ddad4aa07a235d2cf56863618ea254483aebf9e93fbac6f3bc

RUN apt-get update \
 && apt-get install -y --no-install-recommends make python3 curl ca-certificates \
 && rm -rf /var/lib/apt/lists/*

RUN mkdir -p /opt/freedoom && cd /opt/freedoom \
 && curl -sSfL -o fd.zip https://github.com/freedoom/freedoom/releases/download/v0.13.0/freedoom-0.13.0.zip \
 && echo "3f9b264f3e3ce503b4fb7f6bdcb1f419d93c7b546f4df3e874dd878db9688f59  fd.zip" | sha256sum -c - \
 && python3 -c "import zipfile; z = zipfile.ZipFile('fd.zip'); [open(n, 'wb').write(z.read('freedoom-0.13.0/' + n)) for n in ('freedoom1.wad', 'freedoom2.wad', 'COPYING.txt')]" \
 && rm fd.zip \
 && printf '%s\n' \
    "7323bcc168c5a45ff10749b339960e98314740a734c30d4b9f3337001f9e703d  freedoom1.wad" \
    "a8772e088847032510d97ba2312406a6998f21cbab44d4ff10696faa9c0ecd4b  freedoom2.wad" | sha256sum -c -

COPY ref /src/ref
COPY scripts/swarm/build.py /src/scripts/swarm/build.py
RUN make -C /src/ref/harness -s -j"$(nproc)" OUT=/opt/doomref \
 && rm -rf /opt/doomref/obj \
 && python3 /src/scripts/swarm/build.py ref-hash > /opt/doomref/SOURCE_SHA256 \
 && rm -rf /src

ENV DOOM_IWAD_DIR=/opt/freedoom
