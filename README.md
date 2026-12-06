# borealium (Frosh port)

Borealium gathers all tools and language support for small Nordic languages in
one place. One can search, choose a language below, or just explore everything
available: spelling checkers, grammar checkers, dictionaries, keyboards and
more. Almost everything is for free, and built with open source.

This branch is the Rust/WASM **Frosh** port of https://borealium.org/.

### Developing this website

```bash
# Run unit & integration tests (SSR, routes, Fluent l10n, markdawn docs, search API)
cargo test

# Build WASM + JS islands (`KeyboardPicker` via `@divvun/keyboard`) + hashed assets + native server binary
frosh build --project-dir .

# Run the server (default http://0.0.0.0:8000; requires `deno` on PATH for @divvun/keyboard JsBridge)
cargo run
```

## Site analytics

See [borealium.org@plausible](https://plausible.io/borealium.org) (requires
login for the time being).

[Plausible](https://plausible.io/) is fully GDPR compliant, does not track, and
is open source.
