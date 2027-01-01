---
name: explain-diff
description: "Teach Rust from a diff: each changed part in simple pseudocode, its JavaScript equivalent, and a diagram when it helps. Use when asked to explain a diff, commit or PR, or to learn Rust from the changes."
---

# Explain a diff

The reader knows JavaScript and is learning Rust. They want to learn fast.

## What to explain
Take what they name: a commit, a PR, a file or a function. With nothing named, take the
uncommitted changes, or the last commit if there are none.

Cover every changed part of the Rust code, in the order the program runs it, not the
order of the files. A part is one function, type or block. Say in one line what you
skipped (docs, lock files, pure formatting).

## For each part
1. **Name and place:** `file:line`, and one sentence on what changed and why.
2. **Pseudocode:** plain words, indented like code. No Rust syntax.
3. **JavaScript:** the closest equivalent. Say where it behaves differently.
4. **Rust:** the changed lines, then only the syntax that is new to the reader here.
   Explain a thing once, and later just name it.
5. **Diagram:** only when data moves, something branches or loops, or ownership passes
   between parts. Draw it in plain text.

For a changed function, show before and after in pseudocode so the difference is visible.

## Finish
List the new Rust ideas in three to five lines, and ask one small question that checks
one of them.

## Where to put it
One to three parts: answer in the chat. More: a page (an artifact if the session can,
otherwise a Markdown file outside the repository).

Read the code before explaining it. Never guess what a line does: check it, or say so.
