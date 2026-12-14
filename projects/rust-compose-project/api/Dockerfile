FROM rust:1

RUN useradd --create-home appuser

ENV CARGO_HOME=/home/appuser/.cargo

USER appuser

RUN mkdir /home/appuser/app

WORKDIR /home/appuser/app

COPY --chown=appuser:appuser . .

RUN cargo build --release --locked

EXPOSE 3000

CMD ["./target/release/api"]