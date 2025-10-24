# Pokedex

Pokedex web server.

## Requirements

Before running, make sure you have the following installed:

- **Rust** Install via [rustup.rs](https://rustup.rs)
- **Docker** (optional, for containerized builds)
- **Cargo** (comes with Rust)


## Run Locally

Clone the repo:

```bash
git clone https://github.com/yourusername/pokedes.git
cd pokedex
```

Build and run in release mode:

```bash
RUST_LOG=warn cargo run --release
```

That’s it! You should see something like:

```bash
pokedex server running on port 3000
```

Then visit `http://localhost:3000`

## Run with Docker

```bash
docker build -t pokedex .
docker run -p 3000:3000 pokedex
```

Then visit `http://localhost:3000`


## Considerations

- There’s currently no tracing configuration or metrics collection in place
- End-to-end tests are included to verify that the web server behaves correctly after refactoring or when swapping frameworks and libraries
- The application follows a hexagonal architecture design, even though this is not explicitly reflected in the directory structure:
    - The business logic defines ports (traits) and remains independent of the adapter implementations
    - The dependency direction of domain objects flows from the core (inner layers) to the outer layers. The API layer currently exposes domain objects directly, which is acceptable given the simplicity of the logic and the absence of field mismatches. If the API and domain models diverge in the future, introducing a dedicated API-specific object should be straightforward
- There is no `openapi.json` specification exposed, but providing one would make it easier for developers to integrate with the web server
- A cache can be evaluated since Pokemon definitions should be pretty stable and we can avoid hitting the upstream services for the most requested Pokemons
