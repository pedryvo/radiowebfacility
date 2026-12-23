use anyhow::Result;
use rtrb::Producer;
use rubato::{
    Resampler, SincFixedIn, SincInterpolationParameters, SincInterpolationType, WindowFunction,
};
use std::fs::File;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::DecoderOptions;
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::{FormatOptions, SeekMode, SeekTo};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;
use symphonia::core::units::Time;
use tracing::{debug, warn};

pub const TARGET_SAMPLE_RATE: u32 = 44100;

pub fn decode_file_to_ring(
    path: &Path,
    prod: &mut Producer<f32>,
    stop_flag: &AtomicBool,
    pause_flag: &AtomicBool,
    seek_req_ms: &AtomicU64,
    elapsed_ms: &AtomicU64,
    duration_ms: &AtomicU64,
) -> Result<bool> {
    let file = File::open(path)?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());

    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }

    let probed = symphonia::default::get_probe().format(
        &hint,
        mss,
        &FormatOptions::default(),
        &MetadataOptions::default(),
    )?;

    let mut format = probed.format;
    let track = format
        .default_track()
        .ok_or_else(|| anyhow::anyhow!("Nenhuma faixa de áudio encontrada"))?;
    let track_id = track.id;
    let src_rate = track.codec_params.sample_rate.unwrap_or(TARGET_SAMPLE_RATE);
    let src_channels = track.codec_params.channels.map(|c| c.count()).unwrap_or(2);
    let tb_denom = track
        .codec_params
        .time_base
        .map(|tb| tb.denom as u64)
        .unwrap_or(TARGET_SAMPLE_RATE as u64)
        .max(1);

    if let (Some(n_frames), Some(tb)) = (track.codec_params.n_frames, track.codec_params.time_base)
    {
        let total_secs = tb.calc_time(n_frames);
        let ms = total_secs.seconds * 1000 + (total_secs.frac * 1000.0) as u64;
        duration_ms.store(ms, Ordering::Relaxed);
    } else {
        duration_ms.store(0, Ordering::Relaxed);
    }

    let mut decoder =
        symphonia::default::get_codecs().make(&track.codec_params, &DecoderOptions::default())?;

    let mut resampler = if src_rate != TARGET_SAMPLE_RATE {
        let params = SincInterpolationParameters {
            sinc_len: 128,
            f_cutoff: 0.95,
            interpolation: SincInterpolationType::Linear,
            oversampling_factor: 128,
            window: WindowFunction::BlackmanHarris2,
        };
        Some(SincFixedIn::<f32>::new(
            TARGET_SAMPLE_RATE as f64 / src_rate as f64,
            2.0,
            params,
            1024,
            2,
        )?)
    } else {
        None
    };

    let mut resampler_in_l = Vec::with_capacity(2048);
    let mut resampler_in_r = Vec::with_capacity(2048);
    let mut total_samples_played: u64 = 0;

    loop {
        if stop_flag.load(Ordering::Relaxed) {
            return Ok(false);
        }

        while pause_flag.load(Ordering::Relaxed) {
            if stop_flag.load(Ordering::Relaxed) {
                return Ok(false);
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }

        let req_ms = seek_req_ms.swap(u64::MAX, Ordering::Relaxed);
        if req_ms != u64::MAX {
            let secs = req_ms / 1000;
            let frac = (req_ms % 1000) as f64 / 1000.0;
            if let Ok(seeked) = format.seek(
                SeekMode::Accurate,
                SeekTo::Time {
                    time: Time::new(secs, frac),
                    track_id: Some(track_id),
                },
            ) {
                decoder.reset();
                resampler_in_l.clear();
                resampler_in_r.clear();
                total_samples_played = (seeked.actual_ts * TARGET_SAMPLE_RATE as u64) / tb_denom;
                elapsed_ms.store(req_ms, Ordering::Relaxed);
            }
        }

        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(SymphoniaError::IoError(ref err))
                if err.kind() == std::io::ErrorKind::UnexpectedEof =>
            {
                debug!("Fim da faixa alcançado: {}", path.display());
                return Ok(true);
            }
            Err(err) => {
                warn!("Erro lendo pacote de áudio: {err}");
                return Ok(true);
            }
        };

        if packet.track_id() != track_id {
            continue;
        }

        let decoded = match decoder.decode(&packet) {
            Ok(d) => d,
            Err(SymphoniaError::DecodeError(_)) => continue,
            Err(err) => return Err(err.into()),
        };

        let spec = *decoded.spec();
        let frames = decoded.frames();
        let mut sbuf = SampleBuffer::<f32>::new(frames as u64, spec);
        sbuf.copy_interleaved_ref(decoded);
        let samples = sbuf.samples();

        // Converte para estéreo planar ou interleaved 44.1kHz
        for frame in samples.chunks(src_channels.max(1)) {
            let l = frame[0];
            let r = if src_channels >= 2 { frame[1] } else { l };
            resampler_in_l.push(l);
            resampler_in_r.push(r);
        }

        if let Some(ref mut rs) = resampler {
            while resampler_in_l.len() >= 1024 {
                let chunk_l: Vec<f32> = resampler_in_l.drain(..1024).collect();
                let chunk_r: Vec<f32> = resampler_in_r.drain(..1024).collect();
                let out = rs.process(&[chunk_l, chunk_r], None)?;
                let out_frames = out[0].len();
                push_stereo_to_ring(&out[0], &out[1], prod, stop_flag);
                total_samples_played += out_frames as u64;
            }
        } else {
            let out_frames = resampler_in_l.len();
            push_stereo_to_ring(&resampler_in_l, &resampler_in_r, prod, stop_flag);
            resampler_in_l.clear();
            resampler_in_r.clear();
            total_samples_played += out_frames as u64;
        }

        let ms = (total_samples_played * 1000) / TARGET_SAMPLE_RATE as u64;
        elapsed_ms.store(ms, Ordering::Relaxed);
    }
}

fn push_stereo_to_ring(
    left: &[f32],
    right: &[f32],
    prod: &mut Producer<f32>,
    stop_flag: &AtomicBool,
) {
    let mut idx = 0;
    while idx < left.len() {
        if stop_flag.load(Ordering::Relaxed) {
            return;
        }
        let avail = prod.slots() / 2;
        if avail == 0 {
            std::thread::sleep(std::time::Duration::from_millis(5));
            continue;
        }
        let to_write = avail.min(left.len() - idx);
        if let Ok(mut chunk) = prod.write_chunk(to_write * 2) {
            let (s1, s2) = chunk.as_mut_slices();
            let mut written = 0;
            for sample in s1.as_chunks_mut::<2>().0 {
                sample[0] = left[idx + written];
                sample[1] = right[idx + written];
                written += 1;
            }
            for sample in s2.as_chunks_mut::<2>().0 {
                sample[0] = left[idx + written];
                sample[1] = right[idx + written];
                written += 1;
            }
            chunk.commit_all();
            idx += written;
        }
    }
}
