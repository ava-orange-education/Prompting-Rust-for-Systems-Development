pub struct CircularBuffer<T> {
    buffer: Box<[MaybeUninit<T>]>,
    head: usize,
    tail: usize,
    capacity: usize,
    len: usize,
}

impl<T> CircularBuffer<T> {
    pub fn new(capacity: usize) -> Self {
        let buffer = (0..capacity)
            .map(|_| MaybeUninit::uninit())
            .collect::<Vec<_>>()
            .into_boxed_slice();

        Self {
            buffer,
            head: 0,
            tail: 0,
            capacity,
            len: 0,
        }
    }

    pub fn push(&mut self, value: T) -> Result<(), T> {
        if self.len == self.capacity {
            return Err(value);
        }

        // SAFETY: tail is always < capacity due to wrapping in this method
        // and in pop(). The slot at tail is either uninitialized (if len < capacity)
        // or contains a value that was already read and marked as uninitialized.
        unsafe {
            self.buffer.get_unchecked_mut(self.tail).write(value);
        }

        self.tail = (self.tail + 1) % self.capacity;
        self.len += 1;
        Ok(())
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }

        // SAFETY: head is always < capacity due to wrapping. The slot at head
        // contains an initialized value because len > 0, and we only increment
        // len after writing a value. We immediately mark the slot as uninitialized
        // by replacing it with MaybeUninit::uninit(), preventing double-drop.
        let value = unsafe {
            self.buffer.get_unchecked(self.head).assume_init_read()
        };

        // Mark the slot as uninitialized to prevent double-drop
        self.buffer[self.head] = MaybeUninit::uninit();

        self.head = (self.head + 1) % self.capacity;
        self.len -= 1;
        Some(value)
    }
}

impl<T> Drop for CircularBuffer<T> {
    fn drop(&mut self) {
        // SAFETY: We must drop all initialized elements. Elements between
        // head and (head + len) % capacity are initialized. We use len to
        // track exactly how many elements exist, preventing drops of
        // uninitialized memory.
        while self.len > 0 {
            self.pop();
        }
    }
}
