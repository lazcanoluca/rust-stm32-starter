# rust-stm32-starter

Absolutely minimal STM32 embedded Rust starter template.

## Prerequisites

- Rust
- `probe-rs`

## What's here

- `cortex-m-rt` crate for minimal Cortex-M runtime and startup
- `memory.x` file for target device memory layout
- `no_std` `main.rs` with `cortex_m_rt` entrypoint with panic handler
- `.cargo/config.toml` with build target and necessary flags
- `Embed.toml` with target chip for `probe-rs`
- `.vscode/settings.json` so `rust-analyzer` is cool

## Run

```sh
cargo embed
```

## Based on

- [The Rusty Bits](https://www.youtube.com/@TheRustyBits) on YouTube:
    - [Embedded Rust setup explained](https://youtu.be/TOAynddiu5M)
    - [Blinking an LED: Embedded Rust ecosystem explored](https://youtu.be/A9wvA_S6m7Y)
- [rust-embedded/cortex-m-quickstart](https://github.com/rust-embedded/cortex-m-quickstart) on GitHub (deprecated)
- [knurling-rs/app-template](https://github.com/knurling-rs/app-template) on GitHub
- [The Embedded Rust Book](https://docs.rust-embedded.org/book/)