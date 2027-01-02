# parabolic-macros guide

These rules add to the [root guide](../../AGENTS.md).

The procedural macros of `parabolic-core`, the only crate that uses them: the code they produce names `crate::config`, `crate::error` and `crate::translation`.

## Configure

- Every `Configure` type derives it with `#[configure(key = "…")]`.
- A key is the type's row in the database. Give one no other type uses, searching for `key = ` first, as nothing checks it, and never change a released one.

## HumanError

- Every core `Error` derives `HumanError`. A variant with `#[error(transparent)]` takes the code and description of the error it wraps; every other variant has `#[human(code = …, description = …)]`.
- A description is one translated sentence or two (`translation::_g("…")`) in plain everyday words. Say "the app", not its name.
- Add `expected` when the error is the user's to fix or a choice they made, so no bug report is offered.
- Give an enum with codes a `prefix` no other enum uses, searching for `prefix =` first: nothing checks it.
- Never change or reuse a released code: bug reports quote it. Keep the table under Error Codes in `CONTRIBUTING.md` in step.
- An error type from another crate implements `HumanError` by hand in `parabolic-core/src/error.rs`.

## Upkeep

- Always keep this file current: update or remove affected guidance in the same change that affects it.
- Keep this file under 10,000 characters. The root guide's Upkeep says what belongs in a guide.
