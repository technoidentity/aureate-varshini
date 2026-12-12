FROM rust:1

WORKDIR /app

COPY . .

RUN cargo build --release --locked

RUN mkdir -p /data

CMD ["./target/release/rust-volume-app"]
