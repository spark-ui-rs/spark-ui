FROM rust:1.89-bookworm AS build
WORKDIR /source
COPY . .
ENV CARGO_INCREMENTAL=0 CARGO_PROFILE_RELEASE_DEBUG=0
RUN cargo build --locked --release -p spark-ui-designer-collaboration-host --features server --bin spark-ui-collaboration-server

FROM debian:bookworm-slim
RUN groupadd --gid 10001 spark_ui && useradd --uid 10001 --gid 10001 --no-create-home spark_ui \
    && mkdir -p /var/lib/spark_ui && chown spark_ui:spark_ui /var/lib/spark_ui && chmod 700 /var/lib/spark_ui
COPY --from=build /source/target/release/spark-ui-collaboration-server /usr/local/bin/spark-ui-collaboration-server
USER spark_ui
VOLUME /var/lib/spark_ui
ENTRYPOINT ["spark-ui-collaboration-server"]
CMD ["--storage", "/var/lib/spark_ui", "--bind", "127.0.0.1:7491"]
