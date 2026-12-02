fn main() {
    let sample_rate = 48000.0;
    let mut buffer = [0.0f32; 48000];
    let mut phase = 0.0;

    rappiodes_core::sin(&mut buffer, &mut phase, 440.0, sample_rate);

    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 48000,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };

    let mut writer = hound::WavWriter::create("la440.wav", spec).unwrap();
    for sample in buffer.iter() {
        writer.write_sample(*sample).unwrap();
    }
    writer.finalize().unwrap();
}
