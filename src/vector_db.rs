use std::cmp::Ordering;

use crate::vector_math::euclidean_distance;

pub struct VectorEntry {
    pub vector: Vec<f32>,
    pub data: String,
}

pub struct SimpleDb {
    storage: Vec<VectorEntry>,
}

impl SimpleDb {
    pub fn new() -> Self {
        Self {
            storage: Vec::new(),
        }
    }

    pub fn add(&mut self, vector: Vec<f32>, data: String) {
        self.storage.push(VectorEntry { vector, data });
    }

    pub fn search(&self, query: &[f32]) -> Option<&str> {
        self.storage
            .iter()
            .filter_map(|entry| {
                euclidean_distance(query, &entry.vector).map(|distance| (distance, entry.data.as_str()))
            })
            .min_by(|(a, _), (b, _)| a.partial_cmp(b).unwrap_or(Ordering::Equal))
            .map(|(_, data)| data)
    }
}
