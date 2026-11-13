use crate::{
    audio_buffer::{AudioBufferView, AudioBufferViewMut},
    mix_error::MixError,
    statistics::MixStatistics,
};

pub trait Mixer {
    fn mix(
        &mut self,
        inputs: &[AudioBufferView<'_>],
        output: &mut AudioBufferViewMut<'_>,
    ) -> Result<Option<MixStatistics>, MixError>;
}
