#[cfg(test)]
mod tests {

    use mixer_core::*;
    use mixer_cpu::*;
    use rstest::rstest;

    #[rstest]
    fn test_none(#[values(Box::new(MixerCpu::new()))] mut m: Box<dyn Mixer>) {
        let mut dst = AudioBuffer::from_samples(
            AudioBufferMetadata::new(
                SampleRate::new(44100).unwrap(),
                FrameCount::new(0),
                ChannelLayoutBuilder::mono().build().unwrap(),
            )
            .unwrap(),
            Vec::new(),
        )
        .unwrap();
        let res = m.mix(&[], &mut dst.view_mut()).unwrap();
        assert_eq!(res, None);
    }

    #[rstest]
    fn test_empty(#[values(Box::new(MixerCpu::new()))] mut m: Box<dyn Mixer>) {
        let src = AudioBuffer::from_samples(
            AudioBufferMetadata::new(
                SampleRate::new(44100).unwrap(),
                FrameCount::new(0),
                ChannelLayoutBuilder::mono().build().unwrap(),
            )
            .unwrap(),
            Vec::new(),
        )
        .unwrap();
        let mut dst = AudioBuffer::from_samples(
            AudioBufferMetadata::new(
                SampleRate::new(44100).unwrap(),
                FrameCount::new(0),
                ChannelLayoutBuilder::mono().build().unwrap(),
            )
            .unwrap(),
            Vec::new(),
        )
        .unwrap();
        let res = m.mix(&[src.view()], &mut dst.view_mut()).unwrap();
        assert_eq!(res, None);
    }

    #[rstest]
    fn test_mono(#[values(Box::new(MixerCpu::new()))] mut m: Box<dyn Mixer>) {
        let src = AudioBuffer::from_samples(
            AudioBufferMetadata::new(
                SampleRate::new(44100).unwrap(),
                FrameCount::new(3),
                ChannelLayoutBuilder::mono().build().unwrap(),
            )
            .unwrap(),
            vec![-2.0, 1.0, 3.0],
        )
        .unwrap();
        let mut dst = AudioBuffer::from_samples(
            AudioBufferMetadata::new(
                SampleRate::new(44100).unwrap(),
                FrameCount::new(3),
                ChannelLayoutBuilder::mono().build().unwrap(),
            )
            .unwrap(),
            vec![0.0; 3],
        )
        .unwrap();
        let res = m.mix(&[src.view()], &mut dst.view_mut()).unwrap().unwrap();
        assert_eq!(
            res,
            MixStatistics {
                channels: vec![ChannelStatistics {
                    min: -2.0,
                    max: 3.0,
                    mean_square: 14.0 / 3.0,
                    sample_count: 3
                }]
            }
        );
    }
}
