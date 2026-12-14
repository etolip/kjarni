//! Tensors a checkpoint leaves out and the model can compute, served beside
//! the ones it has.

use std::any::Any;
use std::borrow::Cow;
use std::collections::HashMap;

use anyhow::{Result, anyhow};

use super::WeightLoader;
use crate::tensor::DType;
use crate::tensor::raw_tensor::TensorView;

/// A loader that answers for `extra` and passes everything else to `base`.
pub(crate) struct OverlayLoader {
    base: Box<dyn WeightLoader + Send + Sync>,
    /// Name to shape and the f32 values as little-endian bytes.
    extra: HashMap<String, (Vec<usize>, Vec<u8>)>,
}

impl OverlayLoader {
    pub(crate) fn new(
        base: Box<dyn WeightLoader + Send + Sync>,
        tensors: Vec<(String, Vec<usize>, Vec<f32>)>,
    ) -> Result<Self> {
        let mut extra = HashMap::new();
        for (name, shape, values) in tensors {
            if shape.iter().product::<usize>() != values.len() {
                return Err(anyhow!(
                    "tensor '{name}' is {shape:?} but has {} values",
                    values.len()
                ));
            }
            if base.contains(&name) {
                continue;
            }
            let bytes = values.iter().flat_map(|v| v.to_le_bytes()).collect();
            extra.insert(name, (shape, bytes));
        }
        Ok(Self { base, extra })
    }
}

impl WeightLoader for OverlayLoader {
    fn get_raw(&self, name: &str) -> Result<TensorView<'_>> {
        match self.extra.get(name) {
            Some((shape, bytes)) => Ok(TensorView {
                name: name.to_string(),
                bytes: Cow::Borrowed(bytes),
                shape: shape.clone(),
                dtype: DType::F32,
            }),
            None => self.base.get_raw(name),
        }
    }

    fn contains(&self, name: &str) -> bool {
        self.extra.contains_key(name) || self.base.contains(name)
    }

    fn release(&self, bytes: &[u8]) {
        self.base.release(bytes)
    }

    #[cfg(all(not(target_arch = "wasm32"), target_endian = "little"))]
    fn mapped_f32(&self, name: &str) -> Option<super::MappedF32Table> {
        if self.extra.contains_key(name) {
            None
        } else {
            self.base.mapped_f32(name)
        }
    }

    fn get_string(&self, key: &str) -> Option<&str> {
        self.base.get_string(key)
    }

    fn get_u32(&self, key: &str) -> Option<u32> {
        self.base.get_u32(key)
    }

    fn get_f32(&self, key: &str) -> Option<f32> {
        self.base.get_f32(key)
    }

    fn has_metadata(&self) -> bool {
        self.base.has_metadata()
    }

    /// The loader underneath, so a downcast to its type still works.
    fn as_any(&self) -> &dyn Any {
        self.base.as_any()
    }
}

#[cfg(test)]
mod tests {
    use crate::weights::ModelWeights;

    #[test]
    fn serves_extra_tensors_and_keeps_the_rest() {
        let bytes = {
            let data: Vec<u8> = [1.0f32, 2.0].iter().flat_map(|v| v.to_le_bytes()).collect();
            let header = br#"{"a":{"dtype":"F32","shape":[2],"data_offsets":[0,8]}}"#;
            let mut out = (header.len() as u64).to_le_bytes().to_vec();
            out.extend_from_slice(header);
            out.extend_from_slice(&data);
            out
        };
        let weights = ModelWeights::from_safetensors_bytes(&bytes, "{}")
            .unwrap()
            .with_tensors(vec![
                ("b".into(), vec![2, 2], vec![1.0, 2.0, 3.0, 4.0]),
                ("a".into(), vec![1], vec![9.0]),
            ])
            .unwrap();
        assert!(weights.contains("a") && weights.contains("b"));
        assert_eq!(weights.tensor_shape("b").unwrap(), vec![2, 2]);
        assert_eq!(weights.get_array2("b").unwrap()[[1, 0]], 3.0);
        // A tensor the checkpoint has is not replaced.
        assert_eq!(weights.get_array1("a").unwrap().to_vec(), vec![1.0, 2.0]);
    }

    #[test]
    fn rejects_values_that_do_not_fill_the_shape() {
        let bytes = {
            let header = br#"{}"#;
            let mut out = (header.len() as u64).to_le_bytes().to_vec();
            out.extend_from_slice(header);
            out
        };
        let weights = ModelWeights::from_safetensors_bytes(&bytes, "{}").unwrap();
        assert!(
            weights
                .with_tensors(vec![("b".into(), vec![2, 2], vec![1.0])])
                .is_err()
        );
    }
}
