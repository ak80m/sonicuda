#[derive(Debug, Clone, PartialEq)]
pub struct MixStatistics {
    pub channels: Vec<ChannelStatistics>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelStatistics {
    pub min: f32,
    pub max: f32,
    pub mean_square: f64,
    pub sample_count: usize,
}
