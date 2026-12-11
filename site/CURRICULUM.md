# Curriculum — Build AI From Scratch

Draft curriculum for future milestones; only 001 has an implemented Rust model. Examples are illustrative designs, not measured results.

## Stage 1 — Foundations

### 001 — Single weight (1 parameters)

**Status:** implemented-original-verification

**Theory:** A trainable weight maps input to prediction: ŷ=wx. Training minimizes mean squared error.

**Worked example:** For (1,2),(2,4), w=0 gives MSE 10; gradient −10; rate .1 gives w=1.

**Proposed interactive experiment:** Change input and weight, then train and compare unseen predictions.

**Mastery question:** Derive the gradient and explain why input is not a parameter.

**Reference answer:** Gradient is mean 2x(wx−y); only w is optimized.

### 002 — Weight and bias (2 parameters)

**Status:** planned-draft

**Theory:** An intercept b allows ŷ=wx+b to fit relationships not passing through zero.

**Worked example:** w=2,b=5,x=3 gives 11; at x=0 prediction is 5.

**Proposed interactive experiment:** Adjust slope and intercept independently; fit points (0,5),(1,7),(2,9).

**Mastery question:** Why can a weight alone never fit these points? Derive both gradients.

**Reference answer:** At zero a weight-only model predicts zero; gradients are mean 2x(error) and mean 2(error).

### 003 — Multiple inputs (3 parameters)

**Status:** planned-draft

**Theory:** Two feature weights and a bias combine two inputs into one prediction.

**Worked example:** w1=2,w2=3,b=1,x1=4,x2=5 gives 24.

**Proposed interactive experiment:** Vary each feature separately and plot a prediction surface.

**Mastery question:** Can correlated features make individual weights hard to identify?

**Reference answer:** Yes; identical features constrain their sum rather than individual weights.

### 004 — Neurons and activation (4–10 parameters)

**Status:** planned-draft

**Theory:** A neuron applies an activation to a weighted sum; nonlinear activations enable nonlinear models.

**Worked example:** ReLU(−2)=0; ReLU(3)=3. Two inputs plus bias per neuron.

**Proposed interactive experiment:** Compare identity, ReLU and sigmoid curves; count weights and biases.

**Mastery question:** Why do stacked linear layers remain linear or affine?

**Reference answer:** Composition of affine maps is affine; nonlinear activation changes that.

### 005 — Basic neural network (10–50 parameters)

**Status:** planned-draft

**Theory:** Layers transform features into hidden representations and outputs.

**Worked example:** 2→4→1 dense network has (2+1)4+(4+1)1=17 parameters.

**Proposed interactive experiment:** Visualize forward passes through a small network and experiment with XOR.

**Mastery question:** Why can a nonlinear hidden layer solve XOR when a single linear classifier cannot?

**Reference answer:** XOR is not linearly separable; hidden units can construct nonlinear features.

### 006 — Hidden layers and backpropagation (50–100 parameters)

**Status:** planned-draft

**Theory:** Backpropagation applies the chain rule from loss to each parameter.

**Worked example:** 2→6→6→1 has 18+42+7=67 parameters.

**Proposed interactive experiment:** Trace gradients backward; compare analytic and finite-difference gradients.

**Mastery question:** How would you check a gradient implementation?

**Reference answer:** Compare it with (L(w+ε)−L(w−ε))/(2ε) for small ε.

## Stage 2 — Learning

### 007 — Pattern recognition (100–250 parameters)

**Status:** planned-draft

**Theory:** Learn reusable features from labeled patterns rather than memorizing individual examples.

**Worked example:** 16→8→2 has 138 parameters for a toy 4×4 binary image classifier.

**Proposed interactive experiment:** Draw patterns, add noise and compare held-out predictions.

**Mastery question:** Why separate training and test patterns?

**Reference answer:** To estimate generalization rather than memorization.

### 008 — Classification (250–500 parameters)

**Status:** planned-draft

**Theory:** Logits become class probabilities through softmax; cross-entropy penalizes low true-class probability.

**Worked example:** 16→16→3 has 323 parameters; equal logits give probabilities 1/3.

**Proposed interactive experiment:** Change logits and inspect probabilities and loss.

**Mastery question:** Why is accuracy alone insufficient for imbalanced classes?

**Reference answer:** A majority-class predictor can have high accuracy while failing minority classes.

### 009 — Sequence prediction (500–1,000 parameters)

**Status:** planned-draft

**Theory:** A recurrent state summarizes earlier inputs and is updated at each step.

**Worked example:** For input width 4, hidden 20, output 4, simple RNN has 20(4+20+1)+4(20+1)=584 parameters.

**Proposed interactive experiment:** Step through a repeating symbol sequence and inspect state.

**Mastery question:** Why does order matter even when symbol counts match?

**Reference answer:** The recurrent state depends on the sequence of previous states.

### 010 — Character prediction (1,000–2,500 parameters)

**Status:** planned-draft

**Theory:** Predict the next character from prior characters using a categorical distribution.

**Worked example:** Vocabulary 16, hidden 24, simple one-hot RNN has 24(16+24+1)+16(24+1)=1384 parameters.

**Proposed interactive experiment:** Encode a small alphabet and compare next-character distributions.

**Mastery question:** Why should validation text be separate from training text?

**Reference answer:** To measure prediction on unseen sequences and detect memorization.

### 011 — Text generation (2,500–5,000 parameters)

**Status:** planned-draft

**Theory:** Repeatedly sample next characters and feed them back into the model.

**Worked example:** Vocabulary 24, hidden 32, one-hot RNN has 32(24+32+1)+24(32+1)=2616 parameters.

**Proposed interactive experiment:** Compare greedy decoding and temperature sampling on toy logits.

**Mastery question:** What happens as temperature approaches zero?

**Reference answer:** Probability concentrates on maximum logits, approaching greedy decoding apart from ties.

## Stage 3 — Language

### 012 — Word prediction (5–10K parameters)

**Status:** planned-draft

**Theory:** Predict vocabulary tokens rather than individual characters.

**Worked example:** Vocabulary 100, embedding 24, output projection 24→100: 2400+2500=4900 before context layers; a 24→24 layer adds 600.

**Proposed interactive experiment:** Compare word and character tokenization on a tiny corpus.

**Mastery question:** What trade-off comes with word vocabularies?

**Reference answer:** Shorter sequences but larger vocabulary and unknown-word handling.

### 013 — Tokenization and embeddings (10–25K parameters)

**Status:** planned-draft

**Theory:** Tokenization maps text to IDs; embeddings map IDs to learned vectors.

**Worked example:** Vocabulary 512 × dimension 32 gives 16,384 embedding parameters.

**Proposed interactive experiment:** Inspect token IDs and vector similarities.

**Mastery question:** Why is token ID 10 not inherently closer to 11 than 50?

**Reference answer:** IDs are categorical indices; learned vectors encode relationships.

### 014 — Contextual prediction (25–50K parameters)

**Status:** planned-draft

**Theory:** A prediction depends on preceding tokens, not merely the last token.

**Worked example:** A 4-token window of 32-dimensional embeddings yields 128 features.

**Proposed interactive experiment:** Compare ambiguous words in different contexts.

**Mastery question:** Why must causal prediction exclude future tokens?

**Reference answer:** Future tokens leak the answer and are unavailable at generation time.

### 015 — Attention (50–100K parameters)

**Status:** planned-draft

**Theory:** Queries and keys determine normalized weights over values.

**Worked example:** Equal attention logits over two values produce their average.

**Proposed interactive experiment:** Adjust query/key scores and inspect attention weights and causal masking.

**Mastery question:** Why divide dot products by sqrt(key dimension)?

**Reference answer:** To control logit scale and reduce softmax saturation.

### 016 — Transformer (100–250K parameters)

**Status:** planned-draft

**Theory:** Combine masked attention, residual connections, normalization and feed-forward layers.

**Worked example:** At width 64, four attention projections use 4×64²=16,384 weights before biases.

**Proposed interactive experiment:** Trace token embeddings through a decoder block.

**Mastery question:** Why are positional signals needed?

**Reference answer:** Attention alone does not encode token order.

## Stage 4 — Miniature language models

### 017 — Miniature language model (250–367K parameters)

**Status:** planned-draft

**Theory:** Train a small causal transformer on a curated corpus.

**Worked example:** Perplexity equals exp(mean token cross-entropy); loss ln(4) gives perplexity 4.

**Proposed interactive experiment:** Plan corpus split, parameter count and learning curves.

**Mastery question:** Does low perplexity prove factual accuracy?

**Reference answer:** No; it measures predictive likelihood on the evaluated data.

### 018 — Experimental Q&A (367–500K parameters)

**Status:** planned-draft

**Theory:** Train and evaluate question-answer formatting on constrained examples.

**Worked example:** Prompt 'Q: 2+2? A:' is a prefix for predicting answer tokens.

**Proposed interactive experiment:** Compare held-out question templates and paraphrases.

**Mastery question:** How can template memorization inflate results?

**Reference answer:** Repeated surface forms can hide failure on new phrasing or facts.

### 019 — Language generation (500–750K parameters)

**Status:** planned-draft

**Theory:** Evaluate coherent continuation using decoding controls.

**Worked example:** Top-k=1 selects the highest-logit token.

**Proposed interactive experiment:** Compare temperature, top-k and repetition behavior.

**Mastery question:** Why can fluent text still be wrong?

**Reference answer:** Next-token likelihood does not guarantee truth.

### 020 — Conversation experiments (750K–1M parameters)

**Status:** planned-draft

**Theory:** Represent turns and roles as serialized context.

**Worked example:** A conversation prefix includes earlier user and assistant turns.

**Proposed interactive experiment:** Test role formatting and context truncation.

**Mastery question:** Does a model remember earlier chats automatically?

**Reference answer:** No; earlier turns must be supplied or retrieved by an external system.

## Stage 5 — Scaling

### 021 — Specialized knowledge (1–2M parameters)

**Status:** planned-draft

**Theory:** Domain-focused data changes the distribution a model learns.

**Worked example:** Compare domain and general held-out losses.

**Proposed interactive experiment:** Design a domain corpus with deduplication and held-out evaluation.

**Mastery question:** Why can domain training reduce general performance?

**Reference answer:** Distribution shift and forgetting can reduce performance elsewhere.

### 022 — Context (2–5M parameters)

**Status:** planned-draft

**Theory:** Context length limits how much prior text is available.

**Worked example:** Doubling dense attention sequence length quadruples score matrix entries.

**Proposed interactive experiment:** Measure context length versus memory and accuracy.

**Mastery question:** Is context length the same as parameter count?

**Reference answer:** No; context is input length, parameters are learned values.

### 023 — Instruction following (5–10M parameters)

**Status:** planned-draft

**Theory:** Supervised instruction examples teach response formats and task behavior.

**Worked example:** An instruction-response pair can mask prompt tokens from loss.

**Proposed interactive experiment:** Compare instruction variants and held-out tasks.

**Mastery question:** Why separate instruction tuning from evaluation?

**Reference answer:** To avoid leakage and measure generalization.

### 024 — Domain assistant (10–25M parameters)

**Status:** planned-draft

**Theory:** Combine domain tasks, uncertainty and evaluation; retrieval may supply external facts.

**Worked example:** A retrieved passage can be appended to a prompt without changing weights.

**Proposed interactive experiment:** Design grounded Q&A and abstention tests.

**Mastery question:** Does retrieval add trainable parameters to the language model?

**Reference answer:** Not necessarily; it can be an external context mechanism.

### 025 — Language capabilities (25–50M parameters)

**Status:** planned-draft

**Theory:** Measure capabilities across tasks instead of assuming scale guarantees intelligence.

**Worked example:** Compare exact match, token loss and human rubric scores.

**Proposed interactive experiment:** Create a fixed evaluation suite across model sizes.

**Mastery question:** Why hold evaluation conditions constant?

**Reference answer:** To isolate model changes from prompt, data and decoding differences.

### 026 — Experimental language model (50–100M parameters)

**Status:** planned-draft

**Theory:** Scale training while monitoring compute, memory, data and quality.

**Worked example:** 100M float32 weights occupy 400 MB decimal before optimizer or activations.

**Proposed interactive experiment:** Estimate memory and compare measured throughput.

**Mastery question:** Why is training memory larger than weight storage?

**Reference answer:** Gradients, optimizer state and activations require additional memory.

## Stage 6 — Optimization

### 027 — Quantization (— parameters)

**Status:** planned-draft

**Theory:** Represent weights with fewer bits to reduce storage and potentially improve inference.

**Worked example:** 100M int8 weights occupy about 100 MB before metadata.

**Proposed interactive experiment:** Compare rounding error and task accuracy.

**Mastery question:** Does quantization reduce parameter count?

**Reference answer:** No; it changes representation precision.

### 028 — Compression and pruning (— parameters)

**Status:** planned-draft

**Theory:** Remove or encode redundant weights; sparsity does not automatically accelerate execution.

**Worked example:** Pruning half of weights creates 50% sparsity.

**Proposed interactive experiment:** Compare dense and sparse storage and actual latency.

**Mastery question:** Why might zero weights not speed up dense kernels?

**Reference answer:** Dense kernels still execute operations unless sparsity is exploited.

### 029 — Distillation (— parameters)

**Status:** planned-draft

**Theory:** Train a student to imitate teacher outputs or distributions.

**Worked example:** Soft teacher probabilities can reveal relative class preferences.

**Proposed interactive experiment:** Compare hard labels and soft targets.

**Mastery question:** Does distillation guarantee equal student quality?

**Reference answer:** No; capacity, data and optimization constrain the student.

### 030 — Custom inference engine (— parameters)

**Status:** planned-draft

**Theory:** Implement model loading, tensor operations and decoding independently.

**Worked example:** A matrix-vector product maps input features to output logits.

**Proposed interactive experiment:** Validate outputs against a reference implementation.

**Mastery question:** Why test numerical equivalence before optimization?

**Reference answer:** To distinguish correctness bugs from performance changes.

### 031 — CPU/GPU optimization (— parameters)

**Status:** planned-draft

**Theory:** Profile bottlenecks and exploit parallelism and memory locality.

**Worked example:** Matrix multiplication can benefit from tiling and vectorization.

**Proposed interactive experiment:** Measure throughput at fixed batch and sequence sizes.

**Mastery question:** Why can a GPU be slower for tiny models?

**Reference answer:** Launch and transfer overhead may dominate.

### 032 — Standalone execution (— parameters)

**Status:** planned-draft

**Theory:** Package model, tokenizer and runtime for reproducible local execution.

**Worked example:** A weight file alone lacks tokenization and architecture metadata.

**Proposed interactive experiment:** Design a versioned model format and load validation.

**Mastery question:** What should happen on incompatible model versions?

**Reference answer:** Reject clearly rather than silently interpreting incompatible bytes.

### 033 — Local API (— parameters)

**Status:** planned-draft

**Theory:** Expose inference through a local request-response interface.

**Worked example:** A request includes prompt and generation settings; response contains generated text.

**Proposed interactive experiment:** Design validation, timeouts and loopback binding.

**Mastery question:** Why avoid exposing an unauthenticated inference API publicly?

**Reference answer:** Resource abuse and data exposure risks.

### 034 — Chat interface (— parameters)

**Status:** planned-draft

**Theory:** Maintain conversation state and display streamed outputs.

**Worked example:** Append each turn to context subject to token budget.

**Proposed interactive experiment:** Design cancellation, history and error handling.

**Mastery question:** Why separate UI history from model context?

**Reference answer:** Not all stored history fits or belongs in the current prompt.

### 035 — Benchmark platform (— parameters)

**Status:** planned-draft

**Theory:** Measure quality, latency, throughput and memory reproducibly.

**Worked example:** Tokens per second equals generated tokens divided by generation time.

**Proposed interactive experiment:** Define warm-up, repetitions and fixed workload.

**Mastery question:** Why report distributions rather than a single timing?

**Reference answer:** Variability and outliers affect interpretation.

### 036 — Evaluate further scaling (— parameters)

**Status:** planned-draft

**Theory:** Use measured learning outcomes and resource costs to decide next experiments.

**Worked example:** Compare quality gains against compute and memory increases.

**Proposed interactive experiment:** Prepare a decision matrix using actual benchmark results.

**Mastery question:** Why is a larger model not automatically the next best step?

**Reference answer:** Data quality, architecture and optimization may offer better gains.
