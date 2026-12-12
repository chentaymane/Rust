# Errors

## What I learned

I learned to show failure in a function’s return type. In `cipher`, `Result<(), CipherError>` lets the caller distinguish success from a failed check and inspect the error. In `banner`, a calculation can return a `ParseFloatError` when its text input cannot be parsed. The `question_mark` exercise gave me practice returning early from a nested lookup with `?`.

## Exercises

- [banner](banner/)
- [boxing_todo](boxing_todo/)
- [cipher](cipher/)
- [error_types](error_types/)
- [handling](handling/)
- [panic](panic/)
- [profanity_filter](profanity_filter/)
- [question_mark](question_mark/)
- [unwrap_or_expect](unwrap_or_expect/)

[All Rust learning topics](../README.md)
