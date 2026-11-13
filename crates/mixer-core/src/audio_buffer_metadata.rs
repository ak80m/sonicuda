use std::{num::NonZeroU32, time::Duration};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioBufferMetadata {
    sample_rate: SampleRate,
    frame_count: FrameCount,
    channel_layout: ChannelLayout,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SampleRate(NonZeroU32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameCount(usize);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelLayout {
    positions: Vec<ChannelPosition>,
}

#[derive(Debug, PartialEq)]
pub struct ChannelLayoutBuilder {
    positions: Vec<ChannelPosition>,
}

#[derive(Clone, Copy, Hash, Debug, PartialEq, Eq)]
pub enum ChannelPosition {
    FrontLeft,
    FrontRight,
    FrontCenter,
    LowFrequency,
    BackLeft,
    BackRight,
    SideLeft,
    SideRight,
    // continue according https://ffmpeg.org/doxygen/7.0/group__lavu__audio__channels.html
    Discrete(u32),
}

#[derive(Debug, PartialEq)]
pub enum LayoutError {
    EmptyChannelLayout,
    DuplicateChannelPosition(ChannelPosition),
    SampleCountOverflow,
    SampleCountMismatch(usize, usize), // expected vs. actual
    InvalidSampleRate,
}

impl AudioBufferMetadata {
    pub fn new(
        sample_rate: SampleRate,
        frame_count: FrameCount,
        channel_layout: ChannelLayout,
    ) -> Result<Self, LayoutError> {
        let _ = frame_count
            .0
            .checked_mul(channel_layout.channel_count())
            .ok_or(LayoutError::SampleCountOverflow)?;
        Ok(Self {
            sample_rate,
            frame_count,
            channel_layout,
        })
    }

    pub fn sample_rate(&self) -> SampleRate {
        self.sample_rate
    }

    pub fn frame_count(&self) -> FrameCount {
        self.frame_count
    }

    /// number if individual samples, not frames
    pub fn sample_count(&self) -> usize {
        self.frame_count.0 * self.channel_layout.channel_count()
    }

    pub fn duration(&self) -> Duration {
        let seconds = (self.frame_count.get() as u64) / (self.sample_rate.get() as u64);
        let subsecond_frames = (self.frame_count.get() as u64) % (self.sample_rate.get() as u64);
        let nanoseconds = subsecond_frames * 1_000_000_000 / (self.sample_rate.get() as u64);
        Duration::from_secs(seconds).saturating_add(Duration::from_nanos(nanoseconds))
    }

    pub fn channel_layout(&self) -> &ChannelLayout {
        &self.channel_layout
    }
}

impl ChannelLayout {
    pub fn channel_count(&self) -> usize {
        self.positions.len()
    }

    pub fn position(&self, index: usize) -> Option<ChannelPosition> {
        self.positions.get(index).copied()
    }

    pub fn index(&self, position: ChannelPosition) -> Option<usize> {
        self.positions.iter().position(|&x| x == position)
    }

    pub fn positions(&self) -> &[ChannelPosition] {
        &self.positions
    }
}

impl ChannelLayoutBuilder {
    pub fn new() -> Self {
        Self {
            positions: Vec::new(),
        }
    }

    pub fn mono() -> Self {
        Self {
            positions: vec![ChannelPosition::FrontCenter],
        }
    }

    pub fn stereo() -> Self {
        Self {
            positions: vec![ChannelPosition::FrontLeft, ChannelPosition::FrontRight],
        }
    }

    pub fn with(mut self, channel_position: ChannelPosition) -> Result<Self, LayoutError> {
        if self.positions.contains(&channel_position) {
            return Err(LayoutError::DuplicateChannelPosition(channel_position));
        }
        self.positions.push(channel_position);
        Ok(self)
    }

    pub fn build(self) -> Result<ChannelLayout, LayoutError> {
        if self.positions.is_empty() {
            Err(LayoutError::EmptyChannelLayout)
        } else {
            Ok(ChannelLayout {
                positions: self.positions,
            })
        }
    }
}

impl Default for ChannelLayoutBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl SampleRate {
    pub fn new(sample_rate: u32) -> Result<Self, LayoutError> {
        let sample_rate =
            std::num::NonZero::new(sample_rate).ok_or(LayoutError::InvalidSampleRate)?;
        Ok(Self(sample_rate))
    }

    pub fn get(self) -> u32 {
        self.0.get()
    }
}

impl FrameCount {
    pub fn new(frame_count: usize) -> Self {
        Self(frame_count)
    }

    pub fn get(&self) -> usize {
        self.0
    }
}
