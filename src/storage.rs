use std::sync::Arc;

/// A contiguous block of memory holding float data.
/// This is a lightweight wrapper around an Arc, making it cheap to clone.
#[derive(Debug, Clone)]
pub struct Storage {
    data: Arc<Vec<f32>>
}

impl Storage {
    /// Creates a new Storage from a vector of data.
    pub fn new(data: Vec<f32>) -> Self {
        Self {
            data: Arc::new(data)
        }
    }
    
    /// Returns a slice of the underlying data.
    pub fn as_slice(&self) -> &[f32] {
        &self.data.as_slice()
    }
}