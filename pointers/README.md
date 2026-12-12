# Pointers

## What I learned

In `box_recursion`, I learned why a linked list uses `Option<Box<Worker>>`: the box has a known size even when the chain is long, and `None` marks its end. In `how_many_references`, I practiced reading an `Rc` strong count to see how many owners share one allocation.

## Exercises

- [borrow_box](borrow_box/)
- [box_it](box_it/)
- [box_recursion](box_recursion/)
- [drop_the_thread](drop_the_thread/)
- [how_many_references](how_many_references/)

[All Rust learning topics](../README.md)
