use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample};

const TARGET_RATE: u32 = 16_000;
const MIN_SECONDS: f32 = 0.3;
/// これ未満のピークしかない録音は無音とみなす（マイク権限拒否・ミュート対策）
const SILENCE_PEAK: f32 = 0.004;

enum Cmd {
    Start { reply: Sender<Result<(), String>> },
    Stop { reply: Sender<Result<Vec<u8>, String>> },
    Cancel,
}

/// cpal の Stream は !Send のため、専用スレッドが所有し
/// チャンネル経由で開始/停止/破棄を指示する。
#[derive(Clone)]
pub struct Recorder {
    tx: Sender<Cmd>,
    level: Arc<AtomicU32>,
}

impl Recorder {
    pub fn new() -> Recorder {
        let (tx, rx) = channel::<Cmd>();
        let level = Arc::new(AtomicU32::new(0));
        let lvl = level.clone();
        std::thread::spawn(move || worker(rx, lvl));
        Recorder { tx, level }
    }

    pub fn start(&self) -> Result<(), String> {
        let (reply, rx) = channel();
        self.tx
            .send(Cmd::Start { reply })
            .map_err(|_| "録音スレッドが停止しています".to_string())?;
        rx.recv_timeout(Duration::from_secs(8))
            .map_err(|_| "録音開始がタイムアウトしました".to_string())?
    }

    pub fn stop(&self) -> Result<Vec<u8>, String> {
        let (reply, rx) = channel();
        self.tx
            .send(Cmd::Stop { reply })
            .map_err(|_| "録音スレッドが停止しています".to_string())?;
        rx.recv_timeout(Duration::from_secs(15))
            .map_err(|_| "録音停止がタイムアウトしました".to_string())?
    }

    pub fn cancel(&self) {
        let _ = self.tx.send(Cmd::Cancel);
    }

    /// 直近の入力レベル（RMS, 0.0〜1.0 程度）
    pub fn level(&self) -> f32 {
        f32::from_bits(self.level.load(Ordering::Relaxed))
    }
}

struct Active {
    stream: cpal::Stream,
    buf: Arc<Mutex<Vec<f32>>>,
    channels: u16,
    sample_rate: u32,
}

fn worker(rx: Receiver<Cmd>, level: Arc<AtomicU32>) {
    let mut active: Option<Active> = None;
    while let Ok(cmd) = rx.recv() {
        match cmd {
            Cmd::Start { reply } => {
                if active.is_some() {
                    let _ = reply.send(Err("すでに録音中です".into()));
                    continue;
                }
                match start_stream(level.clone()) {
                    Ok(a) => {
                        active = Some(a);
                        let _ = reply.send(Ok(()));
                    }
                    Err(e) => {
                        let _ = reply.send(Err(e));
                    }
                }
            }
            Cmd::Stop { reply } => {
                let res = match active.take() {
                    Some(a) => finish(a),
                    None => Err("録音していません".into()),
                };
                level.store(0, Ordering::Relaxed);
                let _ = reply.send(res);
            }
            Cmd::Cancel => {
                active = None;
                level.store(0, Ordering::Relaxed);
            }
        }
    }
}

fn start_stream(level: Arc<AtomicU32>) -> Result<Active, String> {
    let host = cpal::default_host();
    let device = host
        .default_input_device()
        .ok_or("入力デバイス（マイク）が見つかりません")?;
    let config = device
        .default_input_config()
        .map_err(|e| format!("マイク設定の取得に失敗: {e}"))?;
    let channels = config.channels();
    let sample_rate = config.sample_rate();
    // リアルタイムコールバック内での再確保を減らすため60秒ぶん先に確保
    let buf = Arc::new(Mutex::new(Vec::<f32>::with_capacity(
        sample_rate as usize * channels.max(1) as usize * 60,
    )));

    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => build::<f32>(&device, config.into(), buf.clone(), level)?,
        cpal::SampleFormat::I16 => build::<i16>(&device, config.into(), buf.clone(), level)?,
        cpal::SampleFormat::U16 => build::<u16>(&device, config.into(), buf.clone(), level)?,
        other => return Err(format!("未対応のサンプル形式です: {other:?}")),
    };
    stream
        .play()
        .map_err(|e| format!("録音の開始に失敗: {e}"))?;

    Ok(Active {
        stream,
        buf,
        channels,
        sample_rate,
    })
}

fn build<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    buf: Arc<Mutex<Vec<f32>>>,
    level: Arc<AtomicU32>,
) -> Result<cpal::Stream, String>
where
    T: cpal::SizedSample,
    f32: FromSample<T>,
{
    device
        .build_input_stream(
            config,
            move |data: &[T], _| {
                let mut sumsq = 0.0f32;
                let mut b = buf.lock().unwrap();
                for &s in data {
                    let v = f32::from_sample(s);
                    sumsq += v * v;
                    b.push(v);
                }
                drop(b);
                if !data.is_empty() {
                    let rms = (sumsq / data.len() as f32).sqrt();
                    level.store(rms.to_bits(), Ordering::Relaxed);
                }
            },
            |e| eprintln!("audio stream error: {e}"),
            None,
        )
        .map_err(|e| format!("録音ストリームの作成に失敗: {e}"))
}

fn finish(a: Active) -> Result<Vec<u8>, String> {
    let Active {
        stream,
        buf,
        channels,
        sample_rate,
    } = a;
    drop(stream);

    let samples = {
        let mut g = buf.lock().unwrap();
        std::mem::take(&mut *g)
    };
    let mono = downmix(&samples, channels);
    let seconds = mono.len() as f32 / sample_rate as f32;
    if seconds < MIN_SECONDS {
        return Err("録音が短すぎます".into());
    }
    let peak = mono.iter().fold(0.0f32, |m, &v| m.max(v.abs()));
    if peak < SILENCE_PEAK {
        return Err(
            "音声が検出されませんでした。マイクの入力レベルと権限（システム設定 > プライバシーとセキュリティ > マイク）を確認してください".into(),
        );
    }

    let pcm = resample(&mono, sample_rate, TARGET_RATE);
    encode_wav(&pcm, TARGET_RATE)
}

/// チャンネル平均でモノラル化。
fn downmix(samples: &[f32], channels: u16) -> Vec<f32> {
    let ch = channels.max(1) as usize;
    let frames = samples.len() / ch;
    (0..frames)
        .map(|i| samples[i * ch..i * ch + ch].iter().sum::<f32>() / ch as f32)
        .collect()
}

/// 窓平均（簡易ローパス）で目標レートへ変換する。
fn resample(mono: &[f32], src_rate: u32, dst_rate: u32) -> Vec<i16> {
    let frames = mono.len();
    if frames == 0 {
        return Vec::new();
    }
    if src_rate == dst_rate {
        return mono.iter().map(|v| to_i16(*v)).collect();
    }

    let out_len = ((frames as u64 * dst_rate as u64) / src_rate as u64) as usize;
    let ratio = src_rate as f64 / dst_rate as f64;
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let start = ((i as f64 * ratio) as usize).min(frames - 1);
        let end = (((i + 1) as f64 * ratio) as usize).min(frames).max(start + 1);
        let avg = mono[start..end].iter().sum::<f32>() / (end - start) as f32;
        out.push(to_i16(avg));
    }
    out
}

fn to_i16(v: f32) -> i16 {
    (v.clamp(-1.0, 1.0) * 32767.0) as i16
}

fn encode_wav(samples: &[i16], rate: u32) -> Result<Vec<u8>, String> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut cur = std::io::Cursor::new(Vec::new());
    {
        let mut w = hound::WavWriter::new(&mut cur, spec).map_err(|e| e.to_string())?;
        for &s in samples {
            w.write_sample(s).map_err(|e| e.to_string())?;
        }
        w.finalize().map_err(|e| e.to_string())?;
    }
    Ok(cur.into_inner())
}
