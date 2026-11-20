use crate::audio_buffer_metadata::{AudioBufferMetadata, LayoutError};

pub struct AudioBuffer {
    metadata: AudioBufferMetadata,
    samples: Vec<f32>,
}

pub struct AudioBufferView<'a> {
    metadata: &'a AudioBufferMetadata,
    samples: &'a [f32],
}

pub struct AudioBufferViewMut<'a> {
    metadata: &'a AudioBufferMetadata,
    samples: &'a mut [f32],
}

impl AudioBuffer {
    pub fn new(metadata: AudioBufferMetadata) -> Self {
        let samples = vec![0.0; metadata.sample_count()];
        Self { metadata, samples }
    }

    pub fn from_samples(
        metadata: AudioBufferMetadata,
        samples: Vec<f32>,
    ) -> Result<Self, LayoutError> {
        if samples.len() != metadata.sample_count() {
            Err(LayoutError::SampleCountMismatch(
                metadata.sample_count(),
                samples.len(),
            ))
        } else {
            Ok(Self { metadata, samples })
        }
    }

    pub fn metadata(&self) -> &AudioBufferMetadata {
        &self.metadata
    }

    pub fn channel(&self, index: usize) -> Option<&[f32]> {
        let (start, end) = channel_bounds(&self.metadata, &self.samples, index)?;
        Some(&self.samples[start..end])
    }

    pub fn channel_mut(&mut self, index: usize) -> Option<&mut [f32]> {
        let (start, end) = channel_bounds(&self.metadata, &self.samples, index)?;
        Some(&mut self.samples[start..end])
    }

    pub fn view(&self) -> AudioBufferView<'_> {
        AudioBufferView {
            metadata: &self.metadata,
            samples: &self.samples,
        }
    }

    pub fn view_mut(&mut self) -> AudioBufferViewMut<'_> {
        AudioBufferViewMut {
            metadata: &self.metadata,
            samples: &mut self.samples,
        }
    }

    pub fn channels(&self) -> Option<Vec<&[f32]>> {
        split_cannels(
            &self.samples,
            self.metadata.frame_count().get(),
            self.metadata.channel_layout().channel_count(),
        )
    }

    pub fn channels_mut(&mut self) -> Option<Vec<&mut [f32]>> {
        split_cannels_mut(
            &mut self.samples,
            self.metadata.frame_count().get(),
            self.metadata.channel_layout().channel_count(),
        )
    }
}

impl<'a> AudioBufferView<'a> {
    pub fn metadata(&self) -> &AudioBufferMetadata {
        self.metadata
    }

    pub fn channel(&self, index: usize) -> Option<&[f32]> {
        let (start, end) = channel_bounds(self.metadata, self.samples, index)?;
        Some(&self.samples[start..end])
    }

    pub fn channels(&self) -> Option<Vec<&[f32]>> {
        split_cannels(
            self.samples,
            self.metadata.frame_count().get(),
            self.metadata.channel_layout().channel_count(),
        )
    }
}

impl<'a> AudioBufferViewMut<'a> {
    pub fn metadata(&self) -> &AudioBufferMetadata {
        self.metadata
    }

    pub fn channel(&self, index: usize) -> Option<&[f32]> {
        let (start, end) = channel_bounds(self.metadata, self.samples, index)?;
        Some(&self.samples[start..end])
    }

    pub fn channel_mut(&mut self, index: usize) -> Option<&mut [f32]> {
        let (start, end) = channel_bounds(self.metadata, self.samples, index)?;
        Some(&mut self.samples[start..end])
    }

    pub fn channels(&self) -> Option<Vec<&[f32]>> {
        split_cannels(
            self.samples,
            self.metadata.frame_count().get(),
            self.metadata.channel_layout().channel_count(),
        )
    }

    pub fn channels_mut(&mut self) -> Option<Vec<&mut [f32]>> {
        split_cannels_mut(
            self.samples,
            self.metadata.frame_count().get(),
            self.metadata.channel_layout().channel_count(),
        )
    }
}

fn channel_bounds(
    metadata: &AudioBufferMetadata,
    samples: &[f32],
    index: usize,
) -> Option<(usize, usize)> {
    if index >= metadata.channel_layout().channel_count() {
        return None;
    }
    let start = metadata.frame_count().get().checked_mul(index)?;
    let end = start.checked_add(metadata.frame_count().get())?;
    if end <= samples.len() {
        Some((start, end))
    } else {
        None
    }
}

fn split_cannels(samples: &[f32], frame_count: usize, channel_count: usize) -> Option<Vec<&[f32]>> {
    if frame_count == 0 || samples.len() / frame_count != channel_count {
        None
    } else {
        let mut slices: Vec<&[f32]> = Vec::with_capacity(channel_count);
        for chunk in samples.chunks_exact(frame_count) {
            slices.push(chunk);
        }
        Some(slices)
    }
}

fn split_cannels_mut(
    samples: &mut [f32],
    frame_count: usize,
    channel_count: usize,
) -> Option<Vec<&mut [f32]>> {
    if frame_count == 0 || samples.len() / frame_count != channel_count {
        None
    } else {
        let mut slices: Vec<&mut [f32]> = Vec::with_capacity(channel_count);
        for chunk in samples.chunks_exact_mut(frame_count) {
            slices.push(chunk);
        }
        Some(slices)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_eq;

    use crate::audio_buffer_metadata::{
        ChannelLayoutBuilder, ChannelPosition, FrameCount, LayoutError, SampleRate,
    };

    #[test]
    fn audio_buffer() {
        assert_eq!(
            Err(LayoutError::DuplicateChannelPosition(
                ChannelPosition::FrontCenter
            )),
            ChannelLayoutBuilder::mono().with(ChannelPosition::FrontCenter)
        );

        assert_eq!(
            Err(LayoutError::DuplicateChannelPosition(
                ChannelPosition::FrontLeft
            )),
            ChannelLayoutBuilder::stereo().with(ChannelPosition::FrontLeft)
        );

        assert_eq!(
            Err(LayoutError::DuplicateChannelPosition(
                ChannelPosition::FrontRight
            )),
            ChannelLayoutBuilder::stereo().with(ChannelPosition::FrontRight)
        );

        let empty_buffer = AudioBuffer::new(
            AudioBufferMetadata::new(
                SampleRate::new(1).unwrap(),
                FrameCount::new(0),
                ChannelLayoutBuilder::mono().build().unwrap(),
            )
            .unwrap(),
        );
        assert_eq!(None, empty_buffer.channel(1));
        assert_eq!(Some(&[][..]), empty_buffer.channel(0));

        let metadata = AudioBufferMetadata::new(
            SampleRate::new(48_000).unwrap(),
            FrameCount::new(2 * 48_000),
            ChannelLayoutBuilder::mono().build().unwrap(),
        )
        .unwrap();

        let mut from_samples = AudioBuffer::from_samples(
            AudioBufferMetadata::new(
                SampleRate::new(48_000).unwrap(),
                FrameCount::new(1),
                ChannelLayoutBuilder::stereo().build().unwrap(),
            )
            .unwrap(),
            vec![0.5, -0.5],
        )
        .unwrap();
        assert_eq!(from_samples.channel(0).unwrap()[0], 0.5);
        assert_eq!(from_samples.channel(1).unwrap()[0], -0.5);

        {
            let channels = from_samples.channels_mut().unwrap();
            assert_eq!(channels[0], [0.5]);
            assert_eq!(channels[1], [-0.5]);
        }

        let mut audio_buffer = AudioBuffer::new(metadata.clone());

        assert_eq!(metadata.duration(), std::time::Duration::from_secs(2));
        assert_eq!(*audio_buffer.metadata(), metadata);

        {
            let audio_buffer_view = audio_buffer.view();
            assert_eq!(*audio_buffer_view.metadata(), metadata);
            assert_eq!(audio_buffer_view.channel(1), None);
            let channel = audio_buffer_view.channel(0).unwrap();
            assert_eq!(channel.len(), 96_000);
            assert_eq!(channel[0], 0.0);
        }

        {
            let mut audio_buffer_view_mut = audio_buffer.view_mut();
            assert_eq!(*audio_buffer_view_mut.metadata(), metadata);
            let channel = audio_buffer_view_mut.channel_mut(0).unwrap();
            assert_eq!(channel.len(), 96_000);
            assert_eq!(channel[0], 0.0);
            channel[0] = -1.0;
        }

        assert_eq!(audio_buffer.channel(1), None);
        let channel = audio_buffer.channel(0).unwrap();
        assert_eq!(channel.len(), 96_000);
        assert_eq!(channel[0], -1.0)
    }
}
