# rust-stm32-starter

Absolutely minimal STM32 embedded Rust starter template.

## Prerequisites

- Rust
- `probe-rs`
- `rustup target add thumbv7em-none-eabihf thumbv7m-none-eabi`

## What's here

- `cortex-m-rt` crate for minimal Cortex-M runtime and startup
- `memory.x` files for target device memory layout
- `no_std` `main.rs` with `cortex_m_rt` entrypoint with panic handler
- `.cargo/config.toml` files with build target and necessary flags
- `Embed.toml` with target chip for `probe-rs`
- `.vscode/settings.json` so `rust-analyzer` is cool

Each chip has its own `memory.x`, `.cargo/config.toml`, and `Embed.toml` under `chips/`. The root `.cargo/config.toml` holds the shared linker flags, and `build.rs` picks the chip's memory layout.

## Supported MCUs

For now the supported MCUs are:

- STM32F446RE (for example the NUCLEO-F446RE board)
- STM32F103C8 (for example the Blue Pill board)

## Run

Run from the repository root:

```sh
cargo embed --work-dir chips/stm32f446re
cargo embed --work-dir chips/stm32f103c8
```

Both commands build and flash the firmware, then open the RTT terminal.

## Based on

- [The Rusty Bits](https://www.youtube.com/@TheRustyBits) on YouTube:
    - [Embedded Rust setup explained](https://youtu.be/TOAynddiu5M)
    - [Blinking an LED: Embedded Rust ecosystem explored](https://youtu.be/A9wvA_S6m7Y)
- [rust-embedded/cortex-m-quickstart](https://github.com/rust-embedded/cortex-m-quickstart) on GitHub (deprecated)
- [knurling-rs/app-template](https://github.com/knurling-rs/app-template) on GitHub
- [The Embedded Rust Book](https://docs.rust-embedded.org/book/)
- Adapted by me, with what I would find useful if starting again (and also currently). The idea is to have a useful starting point, but without hiding the complexity.