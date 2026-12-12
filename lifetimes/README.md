# Lifetimes

## What I learned

In `delete_prefix`, I learned why the returned slice shares a lifetime with the input string: it points into that string’s storage. The prefix only helps locate the slice. In `matrix`, I used const generics to put the width and height in the type, so the dimensions are known at compile time.

## Exercises

- [border_cross](border_cross/)
- [delete_prefix](delete_prefix/)
- [events](events/)
- [lifetimes](lifetimes/)
- [matrix](matrix/)
- [matrix_mult](matrix_mult/)
- [matrix_ops](matrix_ops/)

[All Rust learning topics](../README.md)
