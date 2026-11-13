use mixer_core::{AudioBufferView, AudioBufferViewMut, MixError, MixStatistics, Mixer};
struct MixerCpu {}

impl Mixer for MixerCpu {
    fn mix(
        &mut self,
        inputs: &[AudioBufferView],
        output: &mut AudioBufferViewMut,
    ) -> Result<Option<MixStatistics>, MixError> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {}
}
