use std::ffi::CString;
use std::marker::PhantomData;

pub struct HashTable<T> {
    table: *mut ffi::Hashtable,
    _phantom: PhantomData<T>,
}

#[derive(Debug)]
pub enum HashTableError {
    InsertFailed,
    InvalidKey,
}

impl<T> HashTable<T> {
    pub fn new(capacity: usize) -> Option<Self> {
        // SAFETY: hashtable_create returns NULL on failure.
        let table = unsafe { ffi::hashtable_create(capacity) };

        if table.is_null() {
            None
        } else {
            Some(HashTable {
                table,
                _phantom: PhantomData,
            })
        }
    }

    pub fn insert(&mut self, key: String, value: T) -> Result<(), HashTableError> {
        let c_key = CString::new(key).map_err(|_| HashTableError::InvalidKey)?;

        // Box the value and convert to void pointer
        let boxed = Box::new(value);
        let value_ptr = Box::into_raw(boxed) as *mut std::os::raw::c_void;

        // SAFETY:
        // - self.table is valid (checked in new, not yet destroyed)
        // - c_key.as_ptr() points to a valid null-terminated string
        // - value_ptr came from Box::into_raw, so it's a valid pointer
        let result = unsafe {
            ffi::hashtable_insert(self.table, c_key.as_ptr(), value_ptr)
        };

        if result == 0 {
            Ok(())
        } else {
            // Insert failed, reclaim the box to avoid leaking
            unsafe {
                let _ = Box::from_raw(value_ptr as *mut T);
            }
            Err(HashTableError::InsertFailed)
        }
    }

    pub fn get(&self, key: &str) -> Option<&T> {
        let c_key = CString::new(key).ok()?;

        // SAFETY:
        // - self.table is valid
        // - c_key.as_ptr() points to a valid null-terminated string
        let value_ptr = unsafe {
            ffi::hashtable_get(self.table, c_key.as_ptr())
        };

        if value_ptr.is_null() {
            None
        } else {
            // SAFETY: value_ptr came from a Box we stored, so it's valid and properly aligned.
            // The C library promises the pointer remains valid until removed or table destroyed.
            // We return a reference with lifetime tied to &self, ensuring the table outlives it.
            unsafe {
                Some(&*(value_ptr as *const T))
            }
        }
    }

    pub fn remove(&mut self, key: &str) -> Option<T> {
        let c_key = CString::new(key).ok()?;

        // SAFETY:
        // - self.table is valid
        // - c_key.as_ptr() points to a valid null-terminated string
        let value_ptr = unsafe {
            ffi::hashtable_remove(self.table, c_key.as_ptr())
        };

        if value_ptr.is_null() {
            None
        } else {
            // SAFETY: value_ptr came from a Box we stored. We reconstruct the Box
            // to properly drop the value and free its memory.
            unsafe {
                Some(*Box::from_raw(value_ptr as *mut T))
            }
        }
    }
}

impl<T> Drop for HashTable<T> {
    fn drop(&mut self) {
        // The C library does not clean up values, so we cannot retrieve them to drop properly.
        // In production code, we would need to either:
        // 1. Track all keys and remove each value before destroying the table
        // 2. Require T: Copy and accept that values are leaked
        // 3. Modify the C library to provide an iterator for cleanup
        //
        // For this example, we document that HashTable should be empty when dropped,
        // or contain only types where leaking is acceptable.

        // SAFETY: self.table is valid and has not been destroyed yet.
        unsafe {
            ffi::hashtable_destroy(self.table);
        }
    }
}

unsafe impl<T: Send> Send for HashTable<T> {}
