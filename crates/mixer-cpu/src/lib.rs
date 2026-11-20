use mixer_core::{
    AudioBufferView, AudioBufferViewMut, ChannelMismatchError, ChannelStatistics, MixError,
    MixStatistics, Mixer,
};
struct MixerCpu {}

impl MixerCpu {
    pub fn new() -> Self {
        Self {}
    }
}

struct ChannelMix<'a> {
    in_samples: Vec<&'a [f32]>,
    out_samples: &'a mut [f32],
}

impl Mixer for MixerCpu {
    fn mix(
        &mut self,
        inputs: &[AudioBufferView],
        output: &mut AudioBufferViewMut,
    ) -> Result<Option<MixStatistics>, MixError> {
        if inputs.is_empty() {
            return Ok(None);
        }

        //let output_metadata = output.metadata();

        let mut output_channels = match output.channels_mut() {
            None => return Ok(None),
            Some(output_channels) => output_channels,
        };

        let mut channel_mixes: Vec<ChannelMix> = output_channels
            .iter_mut()
            .map(|out_samples| ChannelMix {
                in_samples: Vec::with_capacity(inputs.len()),
                out_samples: *out_samples,
            })
            .collect();

        // group channels from inputs into mixes
        for (input_index, input) in inputs.iter().enumerate() {
            //let input_metadata = input.metadata();
            //if input_metadata != output_metadata {
            //    return Err(!todo!()); // what exacly mismatches
            //}

            for (index, channel_mix) in channel_mixes.iter_mut().enumerate() {
                channel_mix.in_samples.push(input.channel(index).ok_or(
                    MixError::ChannelMismatch(ChannelMismatchError::ChannelLayout { input_index }),
                )?);
            }
        }

        // mix channels in each group
        let channels_stats: Vec<Option<ChannelStatistics>> = channel_mixes
            .into_iter()
            .map(|channel_mix| {
                let mut stats: Option<ChannelStatistics> = None;

                for (input_index, samples) in channel_mix.in_samples.iter().enumerate() {
                    for (sample_index, sample) in samples.iter().enumerate() {
                        let output_sample = match channel_mix.out_samples.get_mut(sample_index) {
                            Some(output_sample) => output_sample,
                            None => {
                                return Err(MixError::ChannelMismatch(
                                    ChannelMismatchError::FrameCount { input_index },
                                ));
                            }
                        };

                        *output_sample += sample;

                        stats = match stats {
                            None => Some(ChannelStatistics {
                                min: *output_sample,
                                max: *output_sample,
                                mean_square: *output_sample as f64 * *output_sample as f64,
                                sample_count: 1,
                            }),
                            Some(stats) => Some(ChannelStatistics {
                                min: stats.min.min(*output_sample),
                                max: stats.max.max(*output_sample),
                                mean_square: stats.mean_square
                                    + *output_sample as f64 * *output_sample as f64,
                                sample_count: stats.sample_count + 1,
                            }),
                        }
                    }
                }

                if let Some(stats) = stats.as_mut() {
                    stats.mean_square /= stats.sample_count as f64;
                }
                Ok(stats)
            })
            .collect::<Result<Vec<_>, _>>()?;

        let channels_stats = channels_stats.into_iter().collect::<Option<Vec<_>>>();
        let mix_stats = channels_stats.map(|channels| MixStatistics { channels });
        Ok(mix_stats)
    }
}

#[cfg(test)]
mod tests {
    use std::{assert_eq, vec};

    use mixer_core::{
        AudioBuffer, AudioBufferMetadata, ChannelLayoutBuilder, ChannelStatistics, FrameCount,
        SampleRate,
    };

    use super::*;

    #[test]
    fn test_none() {
        let mut m = MixerCpu::new();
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

    #[test]
    fn test_empty() {
        let mut m = MixerCpu::new();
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

    #[test]
    fn test_mono() {
        let mut m = MixerCpu::new();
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
