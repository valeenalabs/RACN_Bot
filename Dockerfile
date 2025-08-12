# Use official Rust nightly image as builder to support edition 2024 dependencies
FROM rustlang/rust:nightly as builder

# Set working directory
WORKDIR /app

# Copy Cargo files first for dependency caching
COPY Cargo.toml Cargo.lock ./

# Create a dummy main.rs to build dependencies
RUN mkdir src && echo "fn main() {}" > src/main.rs

# Build dependencies only (this layer will be cached)
RUN cargo build --release
RUN rm src/main.rs

# Copy source code
COPY src ./src
COPY config ./config

# Build the application in release mode (only rebuilds if source changed)
RUN cargo build --release

# Use a minimal runtime image
FROM debian:bookworm-slim

# Install required runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

# Create a non-root user
RUN useradd -m -u 1000 fmby

# Set working directory
WORKDIR /app

# Copy the binary from builder stage
COPY --from=builder /app/target/release/fmby ./fmby
COPY --from=builder /app/config ./config

# Change ownership to fmby user
RUN chown -R fmby:fmby /app

# Switch to non-root user
USER fmby

# Expose health check endpoint (if you add one later)
EXPOSE 8080

# Run the bot
CMD ["./fmby"]