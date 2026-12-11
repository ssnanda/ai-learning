# ai-learning

## Milestone 001
Run `./bin/build.sh`, `./bin/test.sh`, `./bin/train.sh`, then `./bin/run.sh 7`. Benchmark with `cargo run --release -- benchmark`. The model learns y = wx from four examples; only w is trainable. Original implementation verified; see ROADMAP.md.

## Interactive learning lab (0.1.1)
On macOS run `open index.html` from the repository root. The offline lab simulates the same mathematics in JavaScript and can inspect the actual Rust binary model. Run `cargo run --release -- trace` to compare actual Rust training steps. New revision verification pending.

## Optional local AI grading
Install Ollama and Python 3. Run `ollama pull qwen2.5:7b` and ensure Ollama is running. From the repository root run `python3 learn/server.py`, then open http://127.0.0.1:8765. Select Mastery Challenge and submit a free-form answer. No account or API key is required for local inference. Override the model with `AI_LEARNING_MODEL` if desired. The server binds only to loopback. Direct index.html remains available for offline self-study. AI grades are advisory; integration testing pending.

## Public website (0.1.2)
Publish the complete `site/` directory with `site/index.html` as entry point. No build command or backend is needed. Preserve relative links. Public lessons include narration, experiments, quiz, self-reported browser progress and a context-aware ChatGPT prompt handoff. ChatGPT opens in a separate tab; prefill is best-effort, with manual copy fallback. Public mastery grading is external, not automatic. Local Ollama remains in the root learning edition. The public directory is a snapshot and must be synchronized when lessons change. Preview locally with `python3 -m http.server 8080 --bind 127.0.0.1 --directory site`. Browser and Sites deployment verification pending.

## Full curriculum preview (0.1.3)
All 36 roadmap milestones have draft theory, illustrative examples, proposed experiments and mastery questions in `site/curriculum.json`, `site/CURRICULUM.md` and `site/curriculum.html`. Future milestones are not implemented or verified; proposed experiments are not working labs. Continue sequential Rust development only after 001 mastery. Public browser testing pending.
