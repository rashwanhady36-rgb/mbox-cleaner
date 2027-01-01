---
name: code-walkthrough
description: "Build a page that walks a JavaScript developer through this Rust code: folders and layers, which functions each command calls, every function explained. Use when asked to explain or walk through the code."
---

# Code walkthrough

## Build
```
python3 .claude/skills/code-walkthrough/build.py
```
Writes `target/walkthrough/index.html`. Publish it as an artifact if the session can,
otherwise send the file.

## Keep it true
The code shown is read from `src/` on each build. The words are not, so after changing code:
- `notes.py` `F`: one entry per function (what it does, Rust notes). The build fails
  when a function has no entry.
- `notes.py` `FLOWS`: the call order of each command and key. Nothing checks this:
  reread the changed functions.
- `template.html`: the folder tree, layers and interfaces are written by hand.

## Writing for the reader
They know JavaScript, not Rust. Order: map, then flows, then one function at a time.
Compare each unfamiliar piece of syntax to its nearest JavaScript form, in plain words.
