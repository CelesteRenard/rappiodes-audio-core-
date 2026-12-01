pub fn sin(out: &mut [f32], phase: &mut f32, freq: f32, sample_rate:f32){
    for sample in out.iter_mut() {
        *sample = (2.0 * std::f32::consts::PI * *phase).sin();
        *phase += freq / sample_rate;
        if *phase >= 1.0 {
            *phase -= 1.0;
        }

    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_calls_equal_one_call() {
        let mut one_shot = [0.0f32; 64];
        let mut phase_one = 0.0;
        sin(&mut one_shot, &mut phase_one, 440.0, 48000.0);

        let mut two_shots = [0.0f32; 64];
        let mut phase_two = 0.0;
        let (first_half, second_half) = two_shots.split_at_mut(32);
        sin(first_half, &mut phase_two, 440.0, 48000.0);
        sin(second_half, &mut phase_two, 440.0, 48000.0);

        assert_eq!(one_shot, two_shots);
    }
}
