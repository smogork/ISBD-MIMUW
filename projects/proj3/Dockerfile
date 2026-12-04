FROM rust:1-alpine AS build
RUN apk add --no-cache musl-dev
WORKDIR /src
COPY proj2 proj2
COPY proj3 proj3
WORKDIR /src/proj3
RUN cargo build --release --locked

FROM alpine:3
RUN addgroup -S db && adduser -S -G db db && mkdir /db && chown db:db /db
COPY --from=build /src/proj3/target/release/proj3 /usr/local/bin/proj3
USER db
EXPOSE 8080
ENTRYPOINT ["proj3", "/db", "8080"]
