use std::fmt;

pub struct Ringbuffer<T, const N: usize> {
    data: [T; N],
    read_ptr: usize,
    write_ptr: usize,
    written: u64,
}

impl<T: Copy + Default, const N: usize> Ringbuffer<T, N> {
    pub fn new() -> Ringbuffer<T, N> {
        Ringbuffer {
            data: [T::default(); N],
            read_ptr: 0,
            write_ptr: 0,
            written: 0,
        }
    }

    pub fn append(&mut self, val: T) {
        self.data[self.write_ptr] = val;
        self.write_ptr = (self.write_ptr + 1) % N;
        self.written += 1;
    }

    pub fn written(&self) -> u64 {
        self.written
    }

    /// Values still stored; once full, an append overwrites the oldest.
    pub fn retained(&self) -> usize {
        self.written.min(N as u64) as usize
    }

    /// Absolute index of the oldest retained value.
    pub fn first_index(&self) -> u64 {
        self.written - self.retained() as u64
    }

    /// Copies retained values from `start` onward in order and returns the
    /// clamped start index.
    pub fn copy_since(&self, start: u64, out: &mut Vec<T>) -> u64 {
        out.clear();

        let start = start.max(self.first_index()).min(self.written);
        out.reserve((self.written - start) as usize);
        for index in start..self.written {
            out.push(self.data[(index % N as u64) as usize]);
        }
        start
    }

    pub fn read(&self) -> T {
        return self.data[self.read_ptr];
    }

    pub fn consume(&mut self) -> T {
        let ret = self.data[self.read_ptr];
        self.read_ptr = (self.read_ptr + 1) % N;
        return ret;
    }
}

impl<T: fmt::Display, const N: usize> fmt::Display for Ringbuffer<T, N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[")?;
        for (i, item) in self.data.iter().enumerate() {
            if i < N {
                write!(f, ",")?;
            }
            write!(f, "{}", item)?
        }
        write!(f, "]")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initial_state() {
        let rb = Ringbuffer::<f32, 4>::new();
        assert_eq!(rb.read_ptr, 0);
        assert_eq!(rb.write_ptr, 0);
        assert_eq!(rb.read(), 0.0); // Default initialized
    }

    #[test]
    fn test_append_advances_write_ptr() {
        let mut rb = Ringbuffer::<f32, 4>::new();

        rb.append(1.5);
        assert_eq!(rb.write_ptr, 1);
        assert_eq!(rb.read_ptr, 0);

        rb.append(2.5);
        assert_eq!(rb.write_ptr, 2);
        assert_eq!(rb.read_ptr, 0);
    }

    #[test]
    fn test_read_does_not_advance_read_ptr() {
        let mut rb = Ringbuffer::<f32, 4>::new();
        rb.append(42.0);

        // Multiple reads return the same element without moving `read_ptr`
        assert_eq!(rb.read(), 42.0);
        assert_eq!(rb.read(), 42.0);
        assert_eq!(rb.read_ptr, 0);
    }

    #[test]
    fn test_consume_fifo_and_advances_read_ptr() {
        let mut rb = Ringbuffer::<i32, 4>::new();
        rb.append(10);
        rb.append(20);
        rb.append(30);

        assert_eq!(rb.consume(), 10);
        assert_eq!(rb.read_ptr, 1);

        assert_eq!(rb.consume(), 20);
        assert_eq!(rb.read_ptr, 2);

        assert_eq!(rb.consume(), 30);
        assert_eq!(rb.read_ptr, 3);
    }

    #[test]
    fn test_wrap_around() {
        let mut rb = Ringbuffer::<i32, 3>::new();

        // Fill and drain twice to force both pointers to wrap around index 0
        for cycle in 0..2 {
            let base = cycle * 100;
            rb.append(base + 1);
            rb.append(base + 2);
            rb.append(base + 3);

            // After 3 appends on size 3, write_ptr wraps back to 0
            assert_eq!(rb.write_ptr, 0);

            assert_eq!(rb.consume(), base + 1);
            assert_eq!(rb.consume(), base + 2);
            assert_eq!(rb.consume(), base + 3);

            // After 3 consumes on size 3, read_ptr wraps back to 0
            assert_eq!(rb.read_ptr, 0);
        }
    }

    #[test]
    fn test_interleaved_append_and_consume() {
        let mut rb = Ringbuffer::<f32, 3>::new();

        rb.append(1.0); // write: 1, read: 0
        rb.append(2.0); // write: 2, read: 0
        assert_eq!(rb.consume(), 1.0); // write: 2, read: 1

        rb.append(3.0); // write: 0 (wrapped), read: 1
        rb.append(4.0); // write: 1, read: 1

        assert_eq!(rb.consume(), 2.0); // read: 2
        assert_eq!(rb.consume(), 3.0); // read: 0 (wrapped)
        assert_eq!(rb.consume(), 4.0); // read: 1
        assert_eq!(rb.read_ptr, rb.write_ptr);
    }

    #[test]
    fn test_overwrite_when_full() {
        // Because your current `append` does not check for full,
        // writing more than N items overwrites the oldest slots.
        let mut rb = Ringbuffer::<i32, 3>::new();

        rb.append(1); // index 0
        rb.append(2); // index 1
        rb.append(3); // index 2
        rb.append(4); // wraps to index 0, overwriting `1`

        assert_eq!(rb.read(), 4);
    }

    #[test]
    fn test_written_and_retained() {
        let mut rb = Ringbuffer::<i32, 3>::new();
        assert_eq!(rb.written(), 0);
        assert_eq!(rb.retained(), 0);
        assert_eq!(rb.first_index(), 0);

        rb.append(1);
        rb.append(2);
        assert_eq!(rb.written(), 2);
        assert_eq!(rb.retained(), 2);
        assert_eq!(rb.first_index(), 0);

        rb.append(3);
        rb.append(4);
        assert_eq!(rb.written(), 4);
        assert_eq!(rb.retained(), 3);
        assert_eq!(rb.first_index(), 1);
    }

    #[test]
    fn test_copy_since_returns_chronological_values() {
        let mut rb = Ringbuffer::<i32, 3>::new();
        rb.append(1);
        rb.append(2);
        rb.append(3);
        rb.append(4); // overwrites 1

        let mut out = Vec::new();
        rb.copy_since(0, &mut out);
        assert_eq!(out, vec![2, 3, 4]);

        rb.copy_since(2, &mut out);
        assert_eq!(out, vec![3, 4]);

        rb.copy_since(4, &mut out);
        assert!(out.is_empty());
    }

    #[test]
    fn test_copy_since_clears_stale_output() {
        let mut rb = Ringbuffer::<i32, 3>::new();
        rb.append(7);

        let mut out = vec![99];
        let start = rb.copy_since(5, &mut out);
        assert_eq!(start, 1);
        assert!(out.is_empty());
    }
}
