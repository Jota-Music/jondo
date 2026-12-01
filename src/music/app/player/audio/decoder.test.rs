use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicU32, AtomicU64};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

use super::*;

/// A 1.5 s stereo AAC tone, the shape a Spotify stream has.
const TONE: &[u8] = include_bytes!("../../../../../tests/fixtures/tone.m4a");
const RATE: u32 = 44_100;
const CHANNELS: usize = 2;

/// Serves the fixture over HTTP with the range support the stream source
/// expects, so the whole path under test is the one playback takes.
struct Server {
    url: String,
}

impl Server {
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("range server");
        let url = format!("http://{}/audio", listener.local_addr().unwrap());

        thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(stream) = stream else { continue };
                thread::spawn(move || serve(stream));
            }
        });

        Self { url }
    }
}

fn serve(mut stream: TcpStream) {
    let mut reader = match stream.try_clone() {
        Ok(clone) => BufReader::new(clone),
        Err(_) => return,
    };

    let mut line = String::new();
    if reader.read_line(&mut line).is_err() {
        return;
    }

    let mut range = None;
    loop {
        line.clear();
        if reader.read_line(&mut line).is_err() || line == "\r\n" || line.is_empty() {
            break;
        }

        let lower = line.to_ascii_lowercase();
        if let Some(value) = lower.trim().strip_prefix("range: bytes=")
            && let Some((start, end)) = value.split_once('-')
            && let (Ok(start), Ok(end)) = (start.parse::<u64>(), end.parse::<u64>())
        {
            range = Some((start, end));
        }
    }

    let total = TONE.len() as u64;
    let (start, end) = range.unwrap_or((0, total - 1));
    let end = end.min(total - 1);
    if start > end {
        return;
    }

    let header = format!(
        "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {start}-{end}/{total}\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
        end - start + 1
    );
    if stream.write_all(header.as_bytes()).is_err() {
        return;
    }
    let _ = stream.write_all(&TONE[start as usize..=end as usize]);
}

fn shared() -> Arc<Shared> {
    Arc::new(Shared {
        buffer: Mutex::new(VecDeque::with_capacity(RATE as usize * CHANNELS * 8)),
        playing: AtomicBool::new(true),
        volume: AtomicU32::new(1.0f32.to_bits()),
        muted: AtomicBool::new(false),
        base_ms: AtomicU64::new(0),
        played: AtomicU64::new(0),
        rate: AtomicU32::new(RATE),
        channels: AtomicU32::new(CHANNELS as u32),
        eos: AtomicBool::new(false),
        ended: AtomicBool::new(false),
        seeking: AtomicBool::new(false),
        epoch: AtomicU64::new(0),
        failure: Mutex::new(None),
    })
}

#[test]
fn a_stream_is_decoded_into_the_buffer() {
    let server = Server::start();
    let shared = shared();
    let (_commands, receiver) = mpsc::channel();

    decode(&shared, &receiver, &server.url, "test", 0.0, 0).expect("the tone decodes");

    let samples = mutex::lock(&shared.buffer);
    assert!(
        samples.len() > RATE as usize,
        "a second and a half of audio is more than a second of samples, got {}",
        samples.len()
    );
    assert!(
        samples.iter().any(|sample| sample.abs() > 0.01),
        "the tone is not silence"
    );
    assert!(
        samples.iter().all(|sample| sample.abs() <= 1.0),
        "decoded samples stay in range"
    );
    assert!(shared.eos.load(Ordering::SeqCst), "the stream ended");
}

#[test]
fn a_position_becomes_a_time_with_its_fraction() {
    assert_eq!(time(12.75).as_millis(), 12_750);
    assert_eq!(time(0.0), Time::ZERO);
    assert_eq!(time(-3.0), Time::ZERO, "a negative position clamps to zero");
}
