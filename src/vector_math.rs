pub fn euclidean_distance(v1: &[f32], v2: &[f32]) -> Option<f32> {
    if v1.len() != v2.len() {
        return None;
    }

    Some(
        v1.iter()
            .zip(v2.iter())
            .map(|(a, b)| (a - b).powi(2))
            .sum::<f32>()
            .sqrt(),
    )
}
