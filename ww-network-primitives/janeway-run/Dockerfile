# janeway check universe for Rust SRC (base: debian bookworm + rustc 1.63, python3); no network, read-only /src.
FROM wet163-rust
ENV PYTHONDONTWRITEBYTECODE=1 HOME=/tmp JANEWAY_SRC=/src CARGO_HOME=/tmp/cargo
WORKDIR /tmp
