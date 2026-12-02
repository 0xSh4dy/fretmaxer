use std::fmt;

pub struct Ringbuffer<T, const N: usize> {
    data: [T; N],
    read_ptr: usize,
    write_ptr: usize,
}

impl<T: Copy + Default, const N: usize> Ringbuffer<T, N> {
    pub fn new() -> Ringbuffer<T, N> {
        Ringbuffer {
            data: [T::default(); N],
            read_ptr: 0,
            write_ptr: 0,
        }
    }
    pub fn append(&mut self, val: T) {
        self.data[self.write_ptr] = val;
        self.write_ptr = (self.write_ptr + 1) % N;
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
}
