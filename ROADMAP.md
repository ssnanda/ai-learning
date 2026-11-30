# AI Learning Roadmap

All milestones pending until verified. Rust, standard library initially; local CPU. Parameter budgets are experimental, not capability guarantees.

## Stage 1 — Foundations
- [ ] 001 — 1 parameter: single weight, gradient descent, save/load, unseen inputs.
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
- User: install Rust/Cargo and clone repository.
- ChatGPT: implement milestone 001, test, document and record benchmarks.
- Completion: verify parameter count, training, save/load, unseen inputs, size and performance.

## Milestone 001 implementation
- Implemented: single f64 weight, MSE, gradient descent, binary persistence, unseen-input tests and benchmark command.
- Verification pending: GitHub Actions Linux/macOS results and measured timings. Do not mark complete until verified.
