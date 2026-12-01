# ---- Builder Stage ----
# Use the official Rust image. The 'slim' variant is smaller and works for most cases.
FROM rust:1 AS builder

# Set the working directory.
WORKDIR /usr/src/app

# Copy your application's source code.
COPY . .

# Build a statically-linked, release-optimized binary.
RUN apt-get update && apt-get install pkg-config -y
RUN cargo build --release

FROM builder

# Copy the compiled binary from the builder stage
COPY --from=builder /usr/src/app/target/release/rpc_bot_rs ./rpc_bot_rs

# Set the entrypoint for the container
CMD ["./rpc_bot_rs"]
