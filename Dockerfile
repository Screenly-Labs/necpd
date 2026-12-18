# syntax=docker/dockerfile:1.27.1@sha256:4edf897a3ffa55b89f906fc8cc78afdb3f1834cc9c7083565e611a8a7d5fe99e
#
# The syntax image is pulled and run by BuildKit in the job that pushes
# to GHCR, so it is pinned by digest like every other build image.
#
# Assembles the release image from the static musl binaries the release
# workflow already cross-compiled. There is deliberately no compiler in
# here: every architecture ships the same bytes as the GitHub Release.

FROM scratch

ARG TARGETARCH
ARG TARGETVARIANT

# dist/ holds necpd-amd64, necpd-arm64 and necpd-armv7;
# ${TARGETARCH}${TARGETVARIANT} resolves to exactly those names.
COPY --chmod=0755 dist/necpd-${TARGETARCH}${TARGETVARIANT} /necpd

LABEL org.opencontainers.image.title="necpd" \
      org.opencontainers.image.description="Control and diagnostics for Sharp/NEC displays over the NEC external control protocol" \
      org.opencontainers.image.source="https://github.com/Screenly-Labs/necpd" \
      org.opencontainers.image.licenses="MIT"

# Pass the display with --target, e.g.
#   docker run --rm ghcr.io/screenly-labs/necpd --target tcp://192.0.2.10 status
#   docker run --rm --device /dev/ttyS0 ghcr.io/screenly-labs/necpd --target /dev/ttyS0 status
ENTRYPOINT ["/necpd"]
