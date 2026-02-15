use super::storage::Storage;

/// The core data structure of our TinyTensor.
#[derive(Debug, Clone)]
pub struct Tensor {
    pub storage: Storage,
    pub shape: Vec<usize>,
    pub strides: Vec<usize>,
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
            strides: Self::compute_strides(&shape),
            shape,
        }
        
    }
    
    fn compute_strides(shape: &[usize]) -> Vec<usize> {
        let mut stride_product = shape.iter().product();
        
        let mut strides: Vec<usize> = Vec::new();
        
        shape.iter().for_each(|s| {
            stride_product = stride_product / s;
            strides.push(stride_product);
        });
        
        strides
    }
}


// Tests
// 

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tensor_creation() {
        let data = vec![1.0, 2.0, 3.0, 4.0];
        let shape = vec![2, 2];

        let tensor = Tensor::new(data, shape);

        assert_eq!(tensor.storage, Storage::new(vec![1.0f32, 2.0f32, 3.0f32, 4.0f32]));
        assert_eq!(tensor.shape, &[2, 2]);
        assert_eq!(tensor.strides, &[2, 1]);
    }
}