# Memory

## What I learned

I learned to read a function signature as an ownership decision. In `borrow`, a function takes `&str` to measure text. In `borrow_me_the_reference`, it takes `&mut String` to edit the caller’s text in place. In `ownership`, it takes a `String` by value, so the function owns the input and can return an owned result.

## Exercises

- [arrange_it](arrange_it/)
- [borrow](borrow/)
- [borrow_me_the_reference](borrow_me_the_reference/)
- [copy](copy/)
- [doubtful](doubtful/)
- [name_initials](name_initials/)
- [ownership](ownership/)
- [string_literals](string_literals/)
- [tic_tac_toe](tic_tac_toe/)
- [to_url](to_url/)

[All Rust learning topics](../README.md)
