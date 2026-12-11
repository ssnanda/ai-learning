# ai-learning

## Milestone 001
Run `./bin/build.sh`, `./bin/test.sh`, `./bin/train.sh`, then `./bin/run.sh 7`. Benchmark with `cargo run --release -- benchmark`. The model learns y = wx from four examples; only w is trainable. Original implementation verified; see ROADMAP.md.

## Interactive learning lab (0.1.1)
On macOS run `open learn/001.html` from the repository root. The offline lab simulates the same mathematics in JavaScript and can inspect the actual Rust binary model. Run `cargo run --release -- trace` to compare actual Rust training steps. New revision verification pending.
