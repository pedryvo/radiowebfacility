use mp3lame_encoder::{Bitrate, Builder, DualPcm, FlushNoGap, Quality};
use rtrb::Consumer;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::sync::mpsc;
use tracing::{debug, error};

pub fn run_encoder_loop(
    mut pcm_rx: Consumer<f32>,
    net_tx: mpsc::Sender<Vec<u8>>,
    bitrate_kbps: u32,
    sample_rate: u32,
    shutdown: Arc<AtomicBool>,
) {
    let mut builder = match Builder::new() {
        Some(b) => b,
        None => {
            error!("Falha ao inicializar mp3lame-encoder");
            return;
        }
    };

    let brate = match bitrate_kbps {
        96 => Bitrate::Kbps96,
        128 => Bitrate::Kbps128,
        160 => Bitrate::Kbps160,
        256 => Bitrate::Kbps256,
        320 => Bitrate::Kbps320,
        _ => Bitrate::Kbps192,
    };

    if let Err(err) = builder
        .set_num_channels(2)
        .and_then(|_| builder.set_sample_rate(sample_rate))
        .and_then(|_| builder.set_brate(brate))
        .and_then(|_| builder.set_quality(Quality::Best))
    {
        error!("Erro configurando LAME: {err:?}");
        return;
    }

    let mut encoder = match builder.build() {
        Ok(enc) => enc,
        Err(err) => {
            error!("Erro construindo encoder LAME: {err:?}");
            return;
        }
    };

    debug!("Encoder MP3 iniciado ({bitrate_kbps} kbps @ {sample_rate} Hz)");

    const CHUNK_FRAMES: usize = 1152;
    let mut left = Vec::with_capacity(CHUNK_FRAMES);
    let mut right = Vec::with_capacity(CHUNK_FRAMES);
    let mut mp3_out = Vec::with_capacity(mp3lame_encoder::max_required_buffer_size(CHUNK_FRAMES));

    while !shutdown.load(Ordering::Relaxed) {
        if pcm_rx.slots() < CHUNK_FRAMES * 2 {
            std::thread::sleep(std::time::Duration::from_millis(5));
            continue;
        }

        left.clear();
        right.clear();
        if let Ok(chunk) = pcm_rx.read_chunk(CHUNK_FRAMES * 2) {
            let (s1, s2) = chunk.as_slices();
            for pair in s1.as_chunks::<2>().0 {
                left.push(pair[0]);
                right.push(pair[1]);
            }
            for pair in s2.as_chunks::<2>().0 {
                left.push(pair[0]);
                right.push(pair[1]);
            }
            chunk.commit_all();
        }

        if left.is_empty() {
            continue;
        }

        let input = DualPcm {
            left: &left,
            right: &right,
        };

        mp3_out.clear();
        mp3_out.reserve(mp3lame_encoder::max_required_buffer_size(left.len()));
        if let Ok(encoded_len) = encoder.encode(input, mp3_out.spare_capacity_mut()) {
            // SAFETY: encode() inicializou `encoded_len` bytes no buffer.
            unsafe { mp3_out.set_len(encoded_len) };
            if !mp3_out.is_empty() {
                let _ = net_tx.try_send(mp3_out.clone());
            }
        }
    }

    mp3_out.clear();
    mp3_out.reserve(7200);
    if let Ok(flushed) = encoder.flush::<FlushNoGap>(mp3_out.spare_capacity_mut()) {
        unsafe { mp3_out.set_len(flushed) };
        if !mp3_out.is_empty() {
            let _ = net_tx.try_send(mp3_out);
        }
    }
}

pub fn soft_limit(sample: f32) -> f32 {
    if sample.abs() <= 0.85 {
        sample
    } else {
        sample.tanh()
    }
}

pub fn linear_to_db(linear: f32) -> f32 {
    if linear <= 0.0001 {
        -60.0
    } else {
        20.0 * linear.log10()
    }
}

pub fn gain_from_slider(percent: f32) -> f32 {
    let clamped = percent.clamp(0.0, 1.0);
    clamped * clamped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limiter_clamps_peaks() {
        assert!(soft_limit(2.5) <= 1.0);
        assert!(soft_limit(-2.5) >= -1.0);
        assert_eq!(soft_limit(0.5), 0.5);
    }

    #[test]
    fn db_conversion_floor() {
        assert_eq!(linear_to_db(0.0), -60.0);
        assert!((linear_to_db(1.0) - 0.0).abs() < 0.01);
    }
}
