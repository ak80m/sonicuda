#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MixError {
    ChannelMismatch(ChannelMismatchError),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChannelMismatchError {
    SampleRate { input_index: usize },
    ChannelLayout { input_index: usize },
    FrameCount { input_index: usize },
}
