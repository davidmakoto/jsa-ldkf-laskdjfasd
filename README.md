# Idle Weather App

A simple Rust-based idle application designed for capacitive touch screens, featuring weather information and a picture slideshow.

## Features

- **Weather View**: Real-time weather information with temperature, humidity, wind speed, and weather conditions
- **Pictures View**: Automatic slideshow of curated images with touch navigation
- **Touch-Friendly UI**: Large buttons and swipe-friendly interface optimized for touch screens
- **Containerized**: Fully dockerized application with PostgreSQL database

## Prerequisites

- Docker and Docker Compose installed
- OpenWeatherMap API key (free tier available at https://openweathermap.org/api)

## Quick Start

1. **Set up environment variables**

   Copy the example env file and edit it with your settings:
   ```bash
   cp .env.example .env
   ```

   Edit `.env` and add your OpenWeatherMap API key:
   ```
   WEATHER_API_KEY=your_api_key_here
   CITY=Your City
   LATITUDE=your_latitude
   LONGITUDE=your_longitude
   ```

2. **Start the application**

   ```bash
   docker compose up
   ```

   The first build will take a few minutes as it compiles the Rust application.

3. **Access the application**

   Open your browser and navigate to:
   ```
   http://localhost:3000
   ```

## Configuration

### Environment Variables

- `WEATHER_API_KEY`: Your OpenWeatherMap API key (required for weather data)
- `CITY`: City name for display (default: San Francisco)
- `LATITUDE`: Latitude for weather lookup (default: 37.7749)
- `LONGITUDE`: Longitude for weather lookup (default: -122.4194)
- `PORT`: Application port (default: 3000)
- `DATABASE_URL`: PostgreSQL connection string (auto-configured in Docker)

### Adding Custom Pictures

Pictures are stored in the PostgreSQL database. To add custom pictures:

1. Connect to the database:
   ```bash
   docker compose exec db psql -U postgres -d idleweather
   ```

2. Insert new pictures:
   ```sql
   INSERT INTO pictures (url, caption) VALUES
       ('https://example.com/image.jpg', 'Custom Image Caption');
   ```

## Usage

### Views

- **Weather**: Displays current weather conditions with auto-refresh every 10 minutes
- **Pictures**: Auto-rotating slideshow (5 seconds per image) with manual navigation

### Touch Controls

- Tap "Weather" or "Pictures" buttons to switch views
- In Pictures view, tap left/right arrows to navigate manually
- Auto-rotation continues in Pictures view

## Development

### Building Locally

```bash
cargo build --release
```

### Running Locally (requires PostgreSQL)

1. Start PostgreSQL:
   ```bash
   docker run -d -p 5432:5432 -e POSTGRES_PASSWORD=postgres -e POSTGRES_DB=idleweather postgres:16-alpine
   ```

2. Run migrations:
   ```bash
   cargo install sqlx-cli
   sqlx migrate run
   ```

3. Start the application:
   ```bash
   cargo run
   ```

## Architecture

- **Backend**: Rust with Axum web framework
- **Database**: PostgreSQL 16
- **Frontend**: Vanilla HTML/CSS/JavaScript (no frameworks)
- **Weather API**: OpenWeatherMap API
- **Containerization**: Docker multi-stage builds for optimized images

## Project Structure

```
.
├── src/
│   ├── main.rs          # Application entry point and routes
│   ├── weather.rs       # Weather API integration
│   └── db.rs            # Database queries
├── migrations/          # SQL migrations
├── static/
│   └── index.html       # Frontend UI
├── Dockerfile           # Multi-stage Docker build
├── docker-compose.yml   # Service orchestration
└── Cargo.toml          # Rust dependencies
```

## Troubleshooting

### Weather not loading
- Verify your `WEATHER_API_KEY` is set correctly in `.env`
- Check that your API key is active and has not exceeded rate limits
- View logs: `docker compose logs app`

### Database connection issues
- Ensure the database container is healthy: `docker compose ps`
- Check logs: `docker compose logs db`

### Port already in use
- Change the port mapping in `docker-compose.yml`:
  ```yaml
  ports:
    - "8080:3000"  # Use port 8080 instead
  ```

## License

MIT
