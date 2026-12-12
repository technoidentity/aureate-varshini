FROM rust:1

RUN useradd --create-home --shell /bin/bash appuser

USER appuser

RUN mkdir /home/appuser/app

WORKDIR /home/appuser/app

COPY --chown=appuser:appuser . .

RUN cargo build --release --locked

EXPOSE 8080

CMD ["./target/release/rust-web-app"]
