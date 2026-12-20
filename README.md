# Rust Tutorial for AI Engineers

Build a movie review tool, one change at a time. First print `great but slow`. By chapter 32 your program can stream a file, explain a bad row, and tell the difference between `great` and `not great`.

Then follow data from tokens to a small neural network. Finish with a separate two-feature inference project and an independent Python check. The examples run on a CPU using the standard library.

## Start here

Install [stable Rust and Cargo](https://rustup.rs/). Choose **Code → Download ZIP** and extract it, or clone this repository. Open a terminal in the extracted folder containing this README. All Rust examples use the standard library. The training demonstration and the independent parity check use Python 3.10 or later. Precomputed weights are included for Rust-only practice.

```sh
rustc --version
cargo --version
cargo run --manifest-path desk/Cargo.toml --bin lab01
```

Look for **Hello, Rust!**. Now create a separate project with `cargo new reviews`. Open its `src/main.rs`, type the first program from the course, and run `cargo run` inside that new directory. Keep the four [checkpoints](workshop/checkpoints) handy. Replace the contents of your own file with a checkpoint if you get stuck. Single files also work in the [Rust Playground](https://play.rust-lang.org/) with the appropriate edition.

## Follow the chapters

A lab number identifies a file, so you can return to it in several chapters. Find functions by name. The video collapses blank space and wraps long expressions to keep whole functions visible. Run the commands in the folder shown on screen. Examples below start from the repository root.

```sh
cargo run --manifest-path desk/Cargo.toml --bin lab07
cargo run --manifest-path studio/Cargo.toml --bin seats
cargo run --manifest-path workshop/Cargo.toml --example threads
cargo test --manifest-path desk/Cargo.toml --bin lab09
```

### Orientation

Chapter | Try this | Files
--- | --- | ---
01 · What is Rust? | Follow a program from source code to a running application. | [Reading](#reading)
02 · History | Explain why the stable release mattered to library authors. | [Reading](#reading)
03 · Rust in practice | Follow a web request and explain when a view of its data expires. | [Reading](#reading)
04 · Why choose Rust? | Choose a language for a search tool and explain one cost. | [`search.rs`](first_steps/search.rs)

### Getting started

Chapter | Try this | Files
--- | --- | ---
05 · Setup and course files | Check your tools, create reviews and find src/main.rs. | [`hello.rs`](first_steps/hello.rs)
06 · Your first program | Change a greeting into a review and predict the output. | [`01_print.rs`](workshop/checkpoints/01_print.rs) · [`hello.rs`](first_steps/hello.rs)
07 · Reading compiler errors | Rename a binding, reproduce the error and repair the use. | [`lab01.rs`](desk/lab01.rs)
08 · Variables and types | Distinguish a changed value from a new binding. | [`lab02.rs`](desk/lab02.rs)
09 · Numbers and limits | Predict what happens to 300 in an eight-bit field. | [`numbers.rs`](studio/numbers.rs)
10 · Loops and decisions | Trace ranges, branch on a condition and return a value from a loop. | [`lab03.rs`](desk/lab03.rs)
11 · Writing a function | Calculate how many screenings are needed and handle zero seats. | [`seats.rs`](studio/seats.rs)

### Your review program

Chapter | Try this | Files
--- | --- | ---
12 · Scoring a review | Write vote and score, trace a running total and stop a loop early. | [`02_score.rs`](workshop/checkpoints/02_score.rs) · [`gates.rs`](studio/gates.rs)
13 · Ownership and moves | Follow a String through a move, a clone and a shared borrow. | [`03_borrow.rs`](workshop/checkpoints/03_borrow.rs) · [`lab07.rs`](desk/lab07.rs)
14 · Mutable borrowing | Resolve overlapping reads and writes by changing the last use. | [`lab07.rs`](desk/lab07.rs) · [`extend.rs`](first_steps/extend.rs) · [`compile_errors`](desk/compile_errors) · [`repeat.rs`](studio/repeat.rs)
15 · Slices and Unicode | Split a collection and locate the byte boundaries of café. | [`text.rs`](studio/text.rs) · [`split.rs`](studio/split.rs)
16 · Enums and verdicts | Name the possible outcomes and expose the not great bug. | [`04_classify.rs`](workshop/checkpoints/04_classify.rs)

### Working with data

Chapter | Try this | Files
--- | --- | ---
17 · Structs and validation | Turn a text rating into a checked value and protect an invariant. | [`stars.rs`](studio/stars.rs) · [`ticket.rs`](studio/ticket.rs)
18 · Option and Result | Distinguish missing input from malformed input. | [`combine.rs`](studio/combine.rs) · [`lab05.rs`](desk/lab05.rs)
19 · Collections and iterators | Filter scores, count words and observe lazy evaluation. | [`lab06.rs`](desk/lab06.rs) · [`words.rs`](studio/words.rs) · [`streams.rs`](studio/streams.rs)
20 · Closures | Track which value a closure reads, changes or consumes. | [`capture.rs`](studio/capture.rs)
21 · Traits and generics | Swap scoring rules, choose a bound and write an iterator. | [`scorers.rs`](workshop/examples/scorers.rs) · [`lab08.rs`](desk/lab08.rs) · [`maximum.rs`](studio/maximum.rs) · [`frames.rs`](studio/frames.rs)
22 · Errors and tests | Propagate a parsing error and repair a failing test. | [`lab09.rs`](desk/lab09.rs) · [`parse.rs`](studio/parse.rs)

### Systems programming

Chapter | Try this | Files
--- | --- | ---
23 · Lifetimes and cleanup | Tie a result to the correct input and trace shared ownership. | [`lifetimes.rs`](workshop/examples/lifetimes.rs) · [`lending.rs`](studio/lending.rs)
24 · Threads and channels | Send work to a thread and close the channel cleanly. | [`threads.rs`](workshop/examples/threads.rs) · [`queue.rs`](studio/queue.rs)
25 · Async and futures | Trace a future from Pending through a wakeup to Ready. | [`future.rs`](workshop/examples/future.rs)
26 · Macros | Expand a macro by hand and check how often an argument runs. | [`future.rs`](workshop/examples/future.rs)
27 · Safe interfaces | Check the conditions for reading a two-byte field. | [`boundary.rs`](studio/boundary.rs)

### Review pipeline

Chapter | Try this | Files
--- | --- | ---
28 · Modules and file input | Create the package and parse a tab-separated review. | [`row.rs`](capstone/src/row.rs) · [`examples`](capstone/examples)
29 · Two scoring policies | Handle not great once and compare it with single-word voting. | [`rules.rs`](capstone/src/rules.rs)
30 · Streaming a report | Process each line and handle read and write failures. | [`lib.rs`](capstone/src/lib.rs)
31 · The command line | Choose a policy, run the tool and separate output from errors. | [`main.rs`](capstone/src/main.rs)
32 · Testing the application | Test the public contract and add a rule for not slow. | [`contract.rs`](capstone/tests/contract.rs) · [`negation.rs`](exercises/start/negation.rs)
33 · Review and next steps | Explain how borrowing lets two workers read the same list. | [`lib.rs`](capstone/src/lib.rs)

### AI engineering

Chapter | Try this | Files
--- | --- | ---
34 · Rust, Python and AI | Distinguish a language prediction from a real engineering choice. | [Reading](#reading)
35 · From text to tokens | Build a vocabulary and compare two ways to split a review. | [`lab13.rs`](desk/lab13.rs)
36 · Learning word weights | Learn two weights in Python and read them from Rust. | [`train.py`](workshop/train.py) · [`lib.rs`](workshop/src/lib.rs)
37 · Building a neuron | Apply weights and check the lengths of paired inputs. | [`lab04.rs`](desk/lab04.rs) · [`dimensions.rs`](studio/dimensions.rs) · [`frames.rs`](studio/frames.rs)
38 · Activations and layers | Select a function with an enum and connect layers with a trait. | [`lab08.rs`](desk/lab08.rs) · [`lab05.rs`](desk/lab05.rs)
39 · Matrix multiplication | Compute an output cell and test the layout of a matrix. | [`lab10.rs`](desk/lab10.rs) · [`matrix.rs`](studio/matrix.rs)
40 · Gradient descent | Predict, measure the error and update a weight and bias. | [`lab11.rs`](desk/lab11.rs) · [`slope.rs`](studio/slope.rs)
41 · A neural network in Rust | Trace a prediction and test what happens when an input is zero. | [`lab12.rs`](desk/lab12.rs)
42 · Batching and padding | Turn reviews into rows of four tokens and handle an invalid input. | [`inference.rs`](workshop/examples/inference.rs) · [`weights.rs`](workshop/src/weights.rs)
43 · Embeddings and masked pooling | Average the real token vectors and apply the two trained weights. | [`inference.rs`](workshop/examples/inference.rs) · [`weights.rs`](workshop/src/weights.rs)
44 · Checking inference against Python | Check order and scores against Python, then find a failure both programs share. | [`inference.rs`](workshop/examples/inference.rs) · [`weights.rs`](workshop/src/weights.rs) · [`parity.py`](workshop/parity.py)
45 · Measuring inference speed | Measure a release build, define throughput and design a useful follow-up test. | [`inference.rs`](workshop/examples/inference.rs) · [`weights.rs`](workshop/src/weights.rs)

## Try the borrowing experiment

Paste [search.rs](first_steps/search.rs) into the Playground. Predict which line prints. Why does `latest news` stay out? Now move `buffer.clear();` just below the line beginning with `let line`. Run again. Error **E0502** points to a conflict. The borrowed view is still needed for the search when the buffer would be cleared. Move the clear back to the beginning of the loop, after the previous view's last use. Compare this with saving an owned copy using `line.to_owned()`.

The five short files under [compile_errors](desk/compile_errors) deliberately fail. Try each separately. For `fixed`, make the binding mutable. For `move` and `repeat`, decide whether a reference is enough. In `twice`, end the first exclusive borrow before the second. In `escape`, keep the owner alive until the last read.

## Build and test the final project

Run these commands from the **capstone** folder.

```sh
cargo test
cargo run -- single examples/reviews.tsv
cargo run -- pairs examples/reviews.tsv
cargo run -- pairs examples/broken.tsv
```

Film 102 scores +1 in single mode and −1 in pairs mode. Film 103 scores zero in pairs mode because each word counts just once. The last command deliberately fails on line 2. Earlier output is kept. The report goes to standard output, while diagnostics and the count go to standard error.

**Your turn.** Change the expected result for `not slow` in the [starter](exercises/start/negation.rs) to +1. See the failure before you change the rule. Then try `not slow great` and `not slow not great`. Compare with the [solution](exercises/solution/negation.rs) and apply your idea to the pairs policy without changing single mode.

## Training experiment

Inside **workshop**, run `python3 train.py` (or `py train.py` on Windows). This writes two learned constants to `src/weights.rs`. Review the numbers, then run `cargo run -- "great great slow"` and `cargo test`. These weights fit two teaching examples. Try a negative sentence with a positive word and explain why the model misses it.

## From training to inference

In `workshop`, keep the original +1 and −1 weights for these exercises.

```sh
cargo run --example inference
cargo test --example inference
python3 parity.py
cargo run --release --example inference -- bench
```

The example accepts at most four whitespace-separated words per review. Each row is processed independently in order. It uses two hand-designed features, averages only real word positions and applies the two weights from training. Scores are signed averages, not calibrated probabilities. This CPU example has no model downloads, GPU batching or network requests.

1. Compare `great` (1) with `great but` (0.5). Why does an unknown word change the denominator while a pad does not?
2. Supply five words. Verify that only this row fails. Check the original empty row too.
3. Run the Python reference with the unchanged fixtures. Both implementations agree on `not great` (0.5). Write a separate test that expects a negative score. Try a phrase feature and change both implementations. Explain why parity alone misses this bug.
4. Benchmark the release build several times on one machine. The timer includes 50,000 requests with one invalid row per five. It excludes printing, compilation and warmup. Compare successful predictions per second separately. Repeat with different review lengths, keeping the input mix and hardware fixed for each comparison.

## Reading

- [Early Rust sources](https://github.com/graydon/rust-prehistory), [Rust 1.0](https://blog.rust-lang.org/2015/05/15/Rust-1.0/) and [the Rust Foundation](https://blog.mozilla.org/blogarchive/blog/2021/02/08/mozilla-welcomes-the-rust-foundation/)
- [Language influences](https://doc.rust-lang.org/reference/influences.html), [ownership](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html) and [the Rust book](https://doc.rust-lang.org/book/)
- [Firefox style engine](https://hacks.mozilla.org/2017/08/inside-a-super-fast-css-engine-quantum-css-aka-stylo/) and [Cloudflare Pingora](https://blog.cloudflare.com/how-we-built-pingora-the-proxy-that-connects-cloudflare-to-the-internet/)
- [Hugging Face Tokenizers](https://github.com/huggingface/tokenizers) demonstrates how Python can call a tokenizer implemented in Rust.
