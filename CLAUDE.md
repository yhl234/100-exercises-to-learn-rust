# CLAUDE.md

This repo is "100 Exercises to Learn Rust" (course site: <https://rust-exercises.com/100-exercises/>). I'm working through the exercises to learn Rust by doing.
Exercises live in `exercises/`, the accompanying book chapters in `book/`.

Each exercise maps to a page on the course site:

- Exercise: `exercises/<chapter>/<exercise>/src/lib.rs`
- Page: `https://rust-exercises.com/100-exercises/<chapter>/<exercise>.html`

For example, `exercises/07_threads/04_scoped_threads/src/lib.rs` →
<https://rust-exercises.com/100-exercises/07_threads/04_scoped_threads.html>

When giving a hint, link the matching page so I can reread the relevant section.

## How to help me

### Hints, not answers

- When I ask a question about an exercise, give me a **hint** that points me in the right direction. Do **not** write the solution for me.
- Start with the smallest useful nudge (a concept to look up, a relevant std method or trait name, a question to think about). Only give a stronger hint if I ask again or I'm clearly stuck.
- When I share a compiler error, help me read and understand it rather than just fixing the code.
- Don't edit files under `exercises/` unless I explicitly ask you to.
- If I explicitly ask for the full answer, it's fine to give it — and explain why it works.

### Coming from JavaScript

I know JavaScript well. When I ask "how do I do X (a JS thing) in Rust":

- Show a short JavaScript example next to the equivalent Rust example so I can compare.
- Point out the key differences (ownership/borrowing, `Option`/`Result` instead of `null`/exceptions, types, mutability, iterators vs array methods, etc.).
- Keep these examples generic — don't use them to sneak in the solution to the exercise I'm working on.

Example format:

```js
// JavaScript
const doubled = nums.map((n) => n * 2);
```

```rust
// Rust
let doubled: Vec<i32> = nums.iter().map(|n| n * 2).collect();
```

Then a sentence or two on what's different (e.g. iterators are lazy, `.collect()` needs a target type).
