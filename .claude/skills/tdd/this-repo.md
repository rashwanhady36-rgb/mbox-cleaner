# Behaviour tests in this repository

A behaviour test says what a person gets. It stays green when the code is rewritten and the
behaviour is the same. An implementation test breaks then, although nothing is wrong.

**The check before keeping a test:** if I rewrote the inside of this and the user saw no
difference, would it still pass?

## Name it as a promise
- Yes: `marking_a_group_spares_protected_mail`
- No: `protected_sql_filters_starred_rows`

If the name needs a function, table or SQL word, the test is about the implementation.

## Where to test, best first
| Seam | File | Use for |
|---|---|---|
| The built program: commands, keys, output files | `tests/e2e.rs` | what a person does |
| Use cases and ports: `import`, `toggle_group`, `export`, `MailStore` | `tests/flow.rs` | rules and failures that are slow or hard to reach from the screen |
| A public `domain` function, such as `gmail_queries` | beside it | rules with many edge cases |

Pick the highest row that can show the behaviour.

## Rules
- Arrange and assert through the same seam. Do not read SQL tables to check a result.
- Do not test private functions. Reach them through the public one that uses them.
- Make a situation happen instead of faking it by editing a value.
- Expected values are written out by hand, never computed the way the code computes them.
- Fake only what is outside the program, such as a disk that fails (`FailsHalfway`).
- Do not assert how many times something was called, or in what order.

## Example
```rust
// No: edits the row by hand to pretend it is old
let mut shown = store.messages(&Selection::All)?.remove(0);
shown.message_id = "replaced@test".into();
assert!(!store.toggle_message(&shown)?);

// Yes: really replaces the mailbox while the old row is still "on screen"
let shown = store.messages(&Selection::All)?.remove(0);
import(&mut another_mailbox, &mut store, &mut |_, _| {})?;
assert!(!store.toggle_message(&shown)?);
```
