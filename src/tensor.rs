use super::storage::Storage;

/// The core data structure of our TinyTensor.
#[derive(Debug, Clone)]
pub struct Tensor {
    storage: Storage,
    shape: Vec<usize>,
    strides: Vec<usize>,
}

impl Tensor {
    /// Creates a new Tensor with the given shape and data.
    ///
    /// # Arguments
    /// * `data` - A flat vector of all elements.
    /// * `shape` - The dimensions of the tensor.
    ///
    /// # Panics
    /// * If the number of elements in `data` does not match the product of `shape`.
    pub fn new(data: Vec<f32>, shape: Vec<usize>) -> Self {
        // 1. Calculate the expected length (product of shape).
        // 2. Assert that data.len() == expected_length.
        // 3. Create the Storage.
        // 4. Calculate strides (Use a dummy value like `vec![0; shape.len()]` for now).
        // 5. Return the Tensor.
        let expected_length = shape.iter().product();

        if data.len() != expected_length {
            panic!("Number of elements are not enough with respect to the dimensions");
        }

        Self {
            storage: Storage::new(data),
            shape,
            strides: vec![0; shape.len()],
        }
    }
}
