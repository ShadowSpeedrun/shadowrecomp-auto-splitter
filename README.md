# 102 Dalmatians: Puppies to the Rescue - Auto Splitter (PC)

This repository contains the new WASM-based auto splitter for 102 Dalmatians: Puppies to the Rescue (PC).

Load removal is allowed on the [speedrun.com leaderboard](https://www.speedrun.com/102dalmatians) for all v1.X.X versions of the 
auto splitter, and load timing will not change until a future v2.X.X release.

## Quick Start

1. Download `pcdogs_auto_splitter.wasm` from the latest [releases page](https://gitlab.com/dogstuff/pcdogs-auto-splitter/-/releases).
2. Add an "Auto Splitting Runtime" component in LiveSplit and set its script path to the downloaded `.wasm` file.
3. If using load removal, set LiveSplit to compare against "Game Time."
4. Launch the game and verify the timer starts after the first Waddlesworth cutscene.

Once this project reaches 1.0.0, its link will be contributed upstream and be available directly from within LiveSplit.

## Improvements Over Legacy Auto Splitter

Compared to the [legacy ASL auto splitter](https://raw.githubusercontent.com/PorkySM/autosplitters/master/Dogs.asl), this auto splitter adds:

* Automatic load removal aligned with visual cues, making retiming easier for older runs and runs that do not use load removal.
* Signature scanning for more flexible and reliable cross-version support.
* Debug logging and other quality-of-life improvements.

## Tested Game Versions

All known retail PC releases of 102 Dalmatians: Puppies to the Rescue are supported:

* English
* French, German, Italian, Spanish, Dutch (European)
* Norwegian, Danish, Swedish (Scandinavian)

## Using Load Removal

If you're using load removal, you'll need to make sure your LiveSplit is set to compare against "Game Time".

This can be done by right-clicking and selecting "Compare Against" -> "Game Time."

This can also be configured at the bottom of the Splits tab in the layout editor,
which is handy if you want to show splits in both Real Time and Game Time.

## Compilation

This auto splitter is written in Rust. To compile it, install the Rust compiler: [Install Rust](https://www.rust-lang.org/tools/install).

Afterward, install the WebAssembly target:

```sh
rustup target add wasm32-unknown-unknown --toolchain stable
```

The auto splitter can now be compiled:

```sh
cargo build --release
```

The auto splitter is then available at:

```
target/wasm32-unknown-unknown/release/pcdogs_auto_splitter.wasm
```

## Testing

This repository includes simple unit tests for logic that does not strictly require a running game instance.

Because the default build target is WebAssembly, run tests on your host target instead:

```sh
cargo test --target <host-triple>
```

You can get your host triple from the `host:` line in the output of `rustc -vV`.

Example on Apple Silicon:

```sh
cargo test --target aarch64-apple-darwin
```

## Other Resources

* If you're having trouble running the PC version of the game, check out [Detours to the Rescue](https://gitlab.com/dogstuff/detours-to-the-rescue).
* For more information on running 102 Dalmatians, check out the speedrunning community's [speedrun.com leaderboard](https://www.speedrun.com/102dalmatians), [website](https://www.102.dog/), and [Discord server](https://discord.gg/xkCFSbkk4G).
* For technical details on WASM-based auto splitters, see the [API documentation](https://livesplit.org/asr/asr/) for the `asr` crate.
