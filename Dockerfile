# Build stage
FROM rust:1.75 as builder

WORKDIR /app

# Copy manifests
COPY Cargo.toml ./

# Create a dummy src/main.rs to cache dependencies
RUN mkdir src && \
    echo "fn main() {}" > src/main.rs && \
    cargo build --release && \
    rm -rf src

# Copy source code
COPY src ./src
COPY migrations ./migrations
COPY static ./static

# Build the application
RUN touch src/main.rs && cargo build --release

# Runtime stage
FROM debian:bookworm-slim

# Install OpenSSL and CA certificates
RUN apt-get update && \
    apt-get install -y libssl3 ca-certificates && \
    rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy the binary from builder
COPY --from=builder /app/target/release/idle-weather-app /app/idle-weather-app

# Copy migrations and static files
COPY migrations ./migrations
COPY static ./static

# Create .env file template
RUN echo "DATABASE_URL=postgres://postgres:postgres@db:5432/idleweather" > .env.example

ENV PORT=3000
EXPOSE 3000

CMD ["/app/idle-weather-app"]
