FROM rust:1-alpine AS builder

WORKDIR /usr/src/app

COPY src/ ./src
COPY web/ ./web
COPY Cargo.lock .
COPY Cargo.toml .

RUN cargo build --release

FROM scratch

COPY --from=builder /usr/src/app/target/release/meow-rs /meow-rs

EXPOSE 7878

CMD [ "/meow-rs" ]
