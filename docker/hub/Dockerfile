FROM rust:1.95.0-bookworm AS kryvon-docker-builder

RUN apt-get update \
 && apt-get install -y --no-install-recommends clang cmake libclang-dev pkg-config \
 && rm -rf /var/lib/apt/lists/*

WORKDIR /kryvon
COPY ./ .

RUN make prod-docker

FROM debian:bookworm-slim
LABEL description="KRYVON node and miner for a proof-of-work blockchain with quantum-resistant transaction signatures."
LABEL maintainer="KRYVON <info@kryvon.org>"

RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates libssl3 libstdc++6 \
 && rm -rf /var/lib/apt/lists/* \
 && groupadd -g 1000 kryvon \
 && useradd -m -u 1000 -g kryvon -s /bin/sh kryvon \
 && mkdir -p /var/lib/kryvon

WORKDIR /var/lib/kryvon

COPY --from=kryvon-docker-builder /kryvon/target/prod/kryvon /kryvon/docker/docker-entrypoint.sh /bin/
RUN chown -R kryvon:kryvon /var/lib/kryvon \
 && chmod 755 /var/lib/kryvon

USER kryvon
ENV KRYVON_CHAIN=mainnet
ENV KRYVON_HOME=/var/lib/kryvon

EXPOSE 8114 8115
VOLUME ["/var/lib/kryvon"]
ENTRYPOINT ["/bin/docker-entrypoint.sh"]
