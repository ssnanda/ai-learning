# AI Learning Roadmap

Milestones are marked complete once verified. Rust, standard library initially; local CPU. Parameter budgets are experimental, not capability guarantees.

## Stage 1 — Foundations
- [x] 001 — 1 parameter: single weight, gradient descent, save/load, unseen inputs.
- [ ] 002 — 2 parameters: weight and bias.
- [ ] 003 — 3 parameters: multiple inputs.
- [ ] 004 — 4–10: neurons and activation.
- [ ] 005 — 10–50: basic neural network.
- [ ] 006 — 50–100: hidden layers and backpropagation.

## Stage 2 — Learning
- [ ] 007 — 100–250: pattern recognition.
- [ ] 008 — 250–500: classification.
- [ ] 009 — 500–1,000: sequence prediction.
- [ ] 010 — 1,000–2,500: character prediction.
- [ ] 011 — 2,500–5,000: text generation.

## Stage 3 — Language
- [ ] 012 — 5–10K: word prediction.
- [ ] 013 — 10–25K: tokenization and embeddings.
- [ ] 014 — 25–50K: contextual prediction.
- [ ] 015 — 50–100K: attention.
- [ ] 016 — 100–250K: transformer.

## Stage 4 — Miniature language models
- [ ] 017 — 250–367K: miniature language model.
- [ ] 018 — 367–500K: experimental Q&A.
- [ ] 019 — 500–750K: language generation.
- [ ] 020 — 750K–1M: conversation experiments.

## Stage 5 — Scaling
- [ ] 021 — 1–2M: specialized knowledge.
- [ ] 022 — 2–5M: context.
- [ ] 023 — 5–10M: instruction following.
- [ ] 024 — 10–25M: domain assistant.
- [ ] 025 — 25–50M: language capabilities.
- [ ] 026 — 50–100M: experimental language model.

## Stage 6 — Optimization
- [ ] 027 — Quantization.
- [ ] 028 — Compression and pruning.
- [ ] 029 — Distillation.
- [ ] 030 — Custom inference engine.
- [ ] 031 — CPU/GPU optimization.
- [ ] 032 — Standalone execution.
- [ ] 033 — Local API.
- [ ] 034 — Chat interface.
- [ ] 035 — Benchmark platform.
- [ ] 036 — Evaluate further scaling.

## Next actions
- Review Milestone 001 and how gradient descent learns the single weight before starting Milestone 002.

## Milestone 001 verification
- [GitHub Actions verification](https://github.com/ssnanda/ai-learning/actions/runs/46335458867) passed on Ubuntu and macOS for commit `57edb0c`. Both runners checked that the shell scripts were executable and valid, built in release mode, passed the tests, trained and reloaded the model, and verified that unseen input `7` predicted `14`.
- The model has one trainable `f64` weight. Gradient descent learned a weight of `2`, mean squared error dropped from `10` to `0`, and the saved model was 8 bytes.

| GitHub-hosted runner | Training (100 gradient steps) | 1 million predictions |
| --- | ---: | ---: |
| Ubuntu | 1.112 µs | 941.956 µs |
| macOS | 1.209 µs | 1.023625 ms |

These are single-run release-mode measurements, not cross-platform performance comparisons.

## Milestone 001 learning extension (0.1.1)
- Interactive offline lab: `learn/001.html`.
- Rust trace command and first-gradient-step test added.
- Original implementation verification retained; new revision and browser interaction verification pending. Learner review pending; do not start 002.

## Optional mastery evaluator
- Local Ollama grading bridge, free-form answers, feedback and adaptive follow-ups implemented. Python standard-library helper is separate from the Rust model. Integration testing and learner mastery pending. No milestone 002 work started.

- Browser speech synthesis narration added for all five instructional sections, with individual lesson playback, pause/resume, stop and speed selection. Browser/background playback verification pending.

## Public web edition 0.1.2
- Dedicated `site/` directory prepared with public lesson navigation, contextual ChatGPT handoff and local browser progress. Public assessment uses external grading; no API keys or backend required. Local edition preserved. Public snapshot synchronization, browser testing and deployment verification pending.

## Full curriculum preview (0.1.3)
All 36 roadmap milestones have draft theory, illustrative examples, proposed experiments and mastery questions in `site/curriculum.json`, `site/CURRICULUM.md` and `site/curriculum.html`. Future milestones are not implemented or verified; proposed experiments are not working labs. Continue sequential Rust development only after 001 mastery. Public browser testing pending.
