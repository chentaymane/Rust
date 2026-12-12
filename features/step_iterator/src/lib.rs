use std::ops::Add;

pub struct StepIterator<T> {
    beg: T,
    end: T,
    step: T,
}

impl<T> StepIterator<T> {
    pub fn new(beg: T, end: T, step: T) -> Self {
        Self { beg, end, step }
    }
}

impl<T: Copy + PartialOrd + Add<Output = T>> Iterator for StepIterator<T> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        if self.beg > self.end {
            return None;
        }

        let old = self.beg;
        self.beg = self.beg + self.step;

        Some(old)
    }
}