FROM ghcr.io/rust-cross/rust-musl-cross:aarch64-musl AS chef

RUN cargo install cargo-chef

WORKDIR /home/rust/src


FROM chef AS planner

COPY . .

RUN cargo chef prepare --recipe-path recipe.json


FROM chef AS builder

RUN apt-get update \
    && apt-get install -y --no-install-recommends upx-ucl \
    && rm -rf /var/lib/apt/lists/*q

COPY --from=planner /home/rust/src/recipe.json recipe.json

RUN cargo chef cook \
    --release \
    --target aarch64-unknown-linux-musl \
    --recipe-path recipe.json

COPY . .

RUN cargo build \
    --release \
    --target aarch64-unknown-linux-musl

RUN musl-strip \
    target/aarch64-unknown-linux-musl/release/tiny-serve \
    && upx --best --lzma \
    target/aarch64-unknown-linux-musl/release/tiny-serve \
    && mkdir /html

FROM scratch

COPY --from=builder /home/rust/src/target/aarch64-unknown-linux-musl/release/tiny-serve /tiny-serve
COPY --from=builder /html /html
COPY ./html /html

EXPOSE 3000

ENTRYPOINT ["/tiny-serve"]
