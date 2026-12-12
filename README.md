# Shadow the Hedgehog Recompiled - Auto Splitter (PC)
This repository contains the new WASM-based auto splitter for [Shadow the Hedgehog Recompiled](https://github.com/FoxWorkshop/ShadowRecomp).

It is based on the work done for the 102 Dalmatians auto splitter found here: https://gitlab.com/dogstuff/pcdogs-auto-splitter

## TODO List
- [x] Connect to shadowrecomp.exe
  - [x] Test arbitrary timer control
  - [x] Test manually setting time. (Manual IGT Style)
- [ ] Option to automatically start on Story Mode or Expert Mode selection
  - [ ] Start on Select Mode Level Time Start
- [ ] Option to automatically reset upon returning to game menu.
- [ ] End Run Conditions
  - [ ] Story Mode - End run upon final boss end if enabled.
  - [ ] Expert Mode - End run upon The Last Way end.
  - [ ] Select Mode - End run upon mission complete if enabled.
- [ ] Remap addresses used in past autosplitter
  - [ ] GameTime
  - [ ] GameMode
  - [ ] StageAction
  - [ ] StageComplete
  - [ ] StageID
  - [ ] BossHP
  - [ ] HUDStatus
  - [ ] InCutscene (Recreate from mods)
- [ ] Add stage list to determine when different checks should be made.
  - [ ] Level Mission Completes
  - [ ] Boss HP == 0
    - [ ] HUD Status for Diablon

## Quick Start

1. Download `shadowrecomp_auto_splitter.wasm` from the latest `[releases page]`
2. Add an "Auto Splitting Runtime" component in LiveSplit and set its script path to the downloaded `.wasm` file.
3. If using load removal, set LiveSplit to compare against "Game Time."
4. Launch the game and verify the timer starts level timing starts.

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
target/wasm32-unknown-unknown/release/shadowrecomp_auto_splitter.wasm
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
