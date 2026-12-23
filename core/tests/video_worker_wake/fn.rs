use super::*;

struct WakeProbeDecoder {
    inner: SoftwareVideoDecoder,
    first_decode_entered: Option<mpsc::Sender<Instant>>,
    first_decode_gate: Option<mpsc::Receiver<()>>,
    decode_delay: Duration,
    decoded: mpsc::Sender<Instant>,
    flushed: mpsc::Sender<Instant>,
}

impl VideoDecoderBackend for WakeProbeDecoder {
    fn backend_kind(&self) -> HardwareDecoderKind {
        self.inner.backend_kind()
    }

    fn capabilities(&self) -> HardwareDecoderCapabilities {
        self.inner.capabilities()
    }

    fn configure(&mut self, config: &VideoDecoderConfig) -> Result<(), String> {
        self.inner.configure(config)
    }

    fn decode_packet(
        &mut self,
        packet: &EncodedVideoPacket,
        pool: &VideoFramePool,
    ) -> Result<Option<DecodedVideoFrame>, String> {
        if let Some(entered) = self.first_decode_entered.take() {
            let _: Result<(), mpsc::SendError<Instant>> = entered.send(Instant::now());
        }
        if let Some(gate) = self.first_decode_gate.take() {
            let _: Result<(), mpsc::RecvTimeoutError> = gate.recv_timeout(Duration::from_secs(2));
        }
        let _: Result<(), mpsc::SendError<Instant>> = self.decoded.send(Instant::now());
        thread::sleep(self.decode_delay);
        self.inner.decode_packet(packet, pool)
    }

    fn flush(&mut self) {
        let _: Result<(), mpsc::SendError<Instant>> = self.flushed.send(Instant::now());
        self.inner.flush();
    }
}

fn wake_probe_mp4(frame_count: usize) -> Vec<u8> {
    let samples: Vec<Mp4BuilderSample> = (0..frame_count)
        .map(|index: usize| Mp4BuilderSample {
            duration_ticks: 1_000,
            composition_offset_ticks: 0,
            is_keyframe: true,
            payload: SoftwareVideoDecoder::encode_intra_rgba_packet(2, 2, &[index as u8; 16]),
        })
        .collect();
    Mp4ContainerBuilder::build_video_mp4(
        2,
        2,
        60_000,
        VideoCodec::H264,
        VideoColorInfo::sdr_bt709(),
        &samples,
    )
}

fn wait_for_worker_park(pipeline: &VideoPlaybackPipeline) -> (u64, u64) {
    wait_for_worker_park_after(pipeline, 0)
}

fn wait_for_worker_park_after(pipeline: &VideoPlaybackPipeline, previous_parks: u64) -> (u64, u64) {
    wait_for_settled_park(previous_parks, || pipeline.worker_wake_stats())
}

#[test]
fn park_probe_requires_a_new_stable_snapshot_after_a_pending_wake() {
    let samples: [(u64, u64); 5] = [(4, 2), (4, 2), (5, 2), (6, 2), (6, 2)];
    let mut observations: usize = 0;
    let settled: (u64, u64) = wait_for_settled_park(4, || {
        let stats: (u64, u64) = samples[observations];
        observations += 1;
        stats
    });
    assert_eq!(settled, (6, 2));
    assert_eq!(observations, samples.len());
}

fn wait_for_settled_park<ReadStats>(previous_parks: u64, mut read_stats: ReadStats) -> (u64, u64)
where
    ReadStats: FnMut() -> (u64, u64),
{
    let deadline: Instant = Instant::now() + Duration::from_secs(1);
    let mut last: Option<(u64, u64)> = None;
    loop {
        let stats: (u64, u64) = read_stats();
        if stats.0 > previous_parks && last == Some(stats) {
            return stats;
        }
        last = Some(stats);
        assert!(
            Instant::now() < deadline,
            "worker did not park after {} previous parks: {:?}",
            previous_parks,
            stats
        );
        thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn video_worker_pause_parks_without_idle_polling_and_play_resumes_promptly() {
    let (entered_tx, entered_rx): (mpsc::Sender<Instant>, mpsc::Receiver<Instant>) =
        mpsc::channel();
    let (gate_tx, gate_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let (decoded_tx, decoded_rx): (mpsc::Sender<Instant>, mpsc::Receiver<Instant>) =
        mpsc::channel();
    let (flushed_tx, _flushed_rx): (mpsc::Sender<Instant>, mpsc::Receiver<Instant>) =
        mpsc::channel();
    let decoder: WakeProbeDecoder = WakeProbeDecoder {
        inner: SoftwareVideoDecoder::default(),
        first_decode_entered: Some(entered_tx),
        first_decode_gate: Some(gate_rx),
        decode_delay: Duration::ZERO,
        decoded: decoded_tx,
        flushed: flushed_tx,
    };
    let mut pipeline: VideoPlaybackPipeline =
        VideoPlaybackPipeline::from_mp4_with_backend(wake_probe_mp4(8), Box::new(decoder), 4, 4)
            .unwrap();
    let _: Instant = entered_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    pipeline.pause();
    let _: Result<(), mpsc::SendError<()>> = gate_tx.send(());
    let _: Instant = decoded_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    assert!(pipeline.wait_until_queued(1, 1_000) >= 1);
    let settled_stats: (u64, u64) = wait_for_worker_park(&pipeline);
    thread::sleep(Duration::from_millis(150));
    assert_eq!(pipeline.worker_wake_stats(), settled_stats);
    let resume_started: Instant = Instant::now();
    pipeline.play();
    let worker_at: Instant = decoded_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    let resume_latency: Duration = worker_at
        .checked_duration_since(resume_started)
        .expect("worker event predates its trigger");
    let wake_limit: Duration = if env::var_os("LLVM_PROFILE_FILE").is_some() {
        Duration::from_millis(25)
    } else {
        Duration::from_millis(8)
    };
    assert!(resume_latency < wake_limit);
    let resumed_stats: (u64, u64) = pipeline.worker_wake_stats();
    assert!(resumed_stats.1 > settled_stats.1);
    println!(
        "video worker idle=150ms parks={} wakes={} resume_us={}",
        settled_stats.0,
        settled_stats.1,
        resume_latency.as_micros()
    );
}

#[test]
fn video_worker_seek_wakes_paused_worker_and_flushes_promptly() {
    let (entered_tx, entered_rx): (mpsc::Sender<Instant>, mpsc::Receiver<Instant>) =
        mpsc::channel();
    let (gate_tx, gate_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let (decoded_tx, _decoded_rx): (mpsc::Sender<Instant>, mpsc::Receiver<Instant>) =
        mpsc::channel();
    let (flushed_tx, flushed_rx): (mpsc::Sender<Instant>, mpsc::Receiver<Instant>) =
        mpsc::channel();
    let decoder: WakeProbeDecoder = WakeProbeDecoder {
        inner: SoftwareVideoDecoder::default(),
        first_decode_entered: Some(entered_tx),
        first_decode_gate: Some(gate_rx),
        decode_delay: Duration::ZERO,
        decoded: decoded_tx,
        flushed: flushed_tx,
    };
    let mut pipeline: VideoPlaybackPipeline =
        VideoPlaybackPipeline::from_mp4_with_backend(wake_probe_mp4(8), Box::new(decoder), 4, 4)
            .unwrap();
    let _: Instant = entered_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    pipeline.pause();
    let _: Result<(), mpsc::SendError<()>> = gate_tx.send(());
    assert!(pipeline.wait_until_queued(1, 1_000) >= 1);
    let first_settled_stats: (u64, u64) = wait_for_worker_park(&pipeline);
    let warm_generation: u64 = pipeline.seek_us(16_666);
    assert_eq!(warm_generation, 2);
    let _: Instant = flushed_rx.recv_timeout(Duration::from_millis(250)).unwrap();
    assert_eq!(pipeline.queued_frame_count(), 0);
    let settled_stats: (u64, u64) = wait_for_worker_park_after(&pipeline, first_settled_stats.0);
    assert!(settled_stats.1 > first_settled_stats.1);
    let seek_started: Instant = Instant::now();
    let generation: u64 = pipeline.seek_us(33_333);
    let worker_at: Instant = flushed_rx.recv_timeout(Duration::from_millis(250)).unwrap();
    let seek_latency: Duration = worker_at
        .checked_duration_since(seek_started)
        .expect("worker event predates its trigger");
    let seek_limit: Duration = if env::var_os("LLVM_PROFILE_FILE").is_some() {
        Duration::from_millis(25)
    } else {
        Duration::from_millis(8)
    };
    assert!(
        seek_latency < seek_limit,
        "paused seek wake latency exceeded 1ms: {}us",
        seek_latency.as_micros()
    );
    assert_eq!(generation, 3);
    assert_eq!(pipeline.queued_frame_count(), 0);
    let seek_stats: (u64, u64) = wait_for_worker_park_after(&pipeline, settled_stats.0);
    assert!(seek_stats.1 > settled_stats.1);
    println!(
        "video worker paused_seek_us={} parks={} wakes={}",
        seek_latency.as_micros(),
        seek_stats.0,
        seek_stats.1
    );
}

#[test]
fn video_worker_frame_consumption_wakes_queue_full_worker_promptly() {
    let (decoded_tx, decoded_rx): (mpsc::Sender<Instant>, mpsc::Receiver<Instant>) =
        mpsc::channel();
    let (flushed_tx, _flushed_rx): (mpsc::Sender<Instant>, mpsc::Receiver<Instant>) =
        mpsc::channel();
    let decoder: WakeProbeDecoder = WakeProbeDecoder {
        inner: SoftwareVideoDecoder::default(),
        first_decode_entered: None,
        first_decode_gate: None,
        decode_delay: Duration::ZERO,
        decoded: decoded_tx,
        flushed: flushed_tx,
    };
    let mut pipeline: VideoPlaybackPipeline =
        VideoPlaybackPipeline::from_mp4_with_backend(wake_probe_mp4(8), Box::new(decoder), 2, 4)
            .unwrap();
    let deadline: Instant = Instant::now() + Duration::from_secs(1);
    while pipeline.queued_frame_count() < 2 {
        assert!(Instant::now() < deadline, "worker did not fill queue");
        thread::sleep(Duration::from_millis(1));
    }
    let settled_stats: (u64, u64) = wait_for_worker_park(&pipeline);
    loop {
        let event: Result<Instant, mpsc::TryRecvError> = decoded_rx.try_recv();
        if event.is_err() {
            break;
        }
    }
    let consume_started: Instant = Instant::now();
    let outcome: VideoPresentOutcome = pipeline.present_vsync(Some(0), 0);
    assert!(matches!(
        outcome,
        VideoPresentOutcome::Presented {
            sample_index: 0,
            ..
        }
    ));
    let worker_at: Instant = decoded_rx.recv_timeout(Duration::from_millis(250)).unwrap();
    let consume_latency: Duration = worker_at
        .checked_duration_since(consume_started)
        .expect("worker event predates its trigger");
    let consume_limit: Duration = if env::var_os("LLVM_PROFILE_FILE").is_some() {
        Duration::from_millis(25)
    } else {
        Duration::from_millis(8)
    };
    assert!(consume_latency < consume_limit);
    let consumed_stats: (u64, u64) = pipeline.worker_wake_stats();
    assert!(consumed_stats.1 > settled_stats.1);
    println!(
        "video worker queue_consume_us={} parks={} wakes={}",
        consume_latency.as_micros(),
        consumed_stats.0,
        consumed_stats.1
    );
}

#[test]
fn video_worker_shutdown_unparks_idle_worker_without_hanging() {
    let (entered_tx, entered_rx): (mpsc::Sender<Instant>, mpsc::Receiver<Instant>) =
        mpsc::channel();
    let (gate_tx, gate_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let (decoded_tx, _decoded_rx): (mpsc::Sender<Instant>, mpsc::Receiver<Instant>) =
        mpsc::channel();
    let (flushed_tx, _flushed_rx): (mpsc::Sender<Instant>, mpsc::Receiver<Instant>) =
        mpsc::channel();
    let decoder: WakeProbeDecoder = WakeProbeDecoder {
        inner: SoftwareVideoDecoder::default(),
        first_decode_entered: Some(entered_tx),
        first_decode_gate: Some(gate_rx),
        decode_delay: Duration::ZERO,
        decoded: decoded_tx,
        flushed: flushed_tx,
    };
    let mut pipeline: VideoPlaybackPipeline =
        VideoPlaybackPipeline::from_mp4_with_backend(wake_probe_mp4(8), Box::new(decoder), 4, 4)
            .unwrap();
    let _: Instant = entered_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    pipeline.pause();
    let _: Result<(), mpsc::SendError<()>> = gate_tx.send(());
    assert!(pipeline.wait_until_queued(1, 1_000) >= 1);
    let settled_stats: (u64, u64) = wait_for_worker_park(&pipeline);
    let (dropped_tx, dropped_rx): (mpsc::Sender<Instant>, mpsc::Receiver<Instant>) =
        mpsc::channel();
    let shutdown_started: Instant = Instant::now();
    let dropper: thread::JoinHandle<()> = thread::spawn(move || {
        drop(pipeline);
        let _: Result<(), mpsc::SendError<Instant>> = dropped_tx.send(Instant::now());
    });
    let _: Instant = dropped_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    let shutdown_latency: Duration = Instant::now().saturating_duration_since(shutdown_started);
    dropper.join().unwrap();
    assert!(shutdown_latency < Duration::from_secs(1));
    println!(
        "video worker shutdown_us={} idle_parks={} idle_wakes={}",
        shutdown_latency.as_micros(),
        settled_stats.0,
        settled_stats.1
    );
}

#[test]
fn video_worker_eos_parks_without_idle_polling() {
    let mut pipeline: VideoPlaybackPipeline =
        VideoPlaybackPipeline::from_mp4_bytes(wake_probe_mp4(2)).unwrap();
    assert!(pipeline.wait_until_queued(2, 1_000) >= 2);
    let deadline: Instant = Instant::now() + Duration::from_secs(1);
    while !pipeline.reached_eos() {
        assert!(Instant::now() < deadline, "worker did not reach EOS");
        thread::sleep(Duration::from_millis(1));
    }
    let settled_stats: (u64, u64) = wait_for_worker_park(&pipeline);
    thread::sleep(Duration::from_millis(150));
    assert_eq!(pipeline.worker_wake_stats(), settled_stats);
    assert_eq!(pipeline.packets_decoded(), 2);
    println!(
        "video worker eos_idle=150ms parks={} wakes={}",
        settled_stats.0, settled_stats.1
    );
}

#[test]
fn video_worker_rapid_pause_play_cycles_never_lose_wakeups() {
    let (entered_tx, entered_rx): (mpsc::Sender<Instant>, mpsc::Receiver<Instant>) =
        mpsc::channel();
    let (gate_tx, gate_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let (decoded_tx, decoded_rx): (mpsc::Sender<Instant>, mpsc::Receiver<Instant>) =
        mpsc::channel();
    let (flushed_tx, _flushed_rx): (mpsc::Sender<Instant>, mpsc::Receiver<Instant>) =
        mpsc::channel();
    let decoder: WakeProbeDecoder = WakeProbeDecoder {
        inner: SoftwareVideoDecoder::default(),
        first_decode_entered: Some(entered_tx),
        first_decode_gate: Some(gate_rx),
        decode_delay: Duration::from_micros(100),
        decoded: decoded_tx,
        flushed: flushed_tx,
    };
    let mut pipeline: VideoPlaybackPipeline = VideoPlaybackPipeline::from_mp4_with_backend(
        wake_probe_mp4(4_096),
        Box::new(decoder),
        512,
        512,
    )
    .unwrap();
    let _: Instant = entered_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    pipeline.pause();
    let _: Result<(), mpsc::SendError<()>> = gate_tx.send(());
    assert!(pipeline.wait_until_queued(1, 1_000) >= 1);
    wait_for_worker_park(&pipeline);
    let _: Instant = decoded_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    pipeline.play();
    let _: Instant = decoded_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    let mut worst_resume: Duration = Duration::ZERO;
    for _cycle in 0..32usize {
        let before_pause: (u64, u64) = pipeline.worker_wake_stats();
        pipeline.pause();
        let paused_stats: (u64, u64) = wait_for_worker_park_after(&pipeline, before_pause.0);
        loop {
            let event: Result<Instant, mpsc::TryRecvError> = decoded_rx.try_recv();
            if event.is_err() {
                break;
            }
        }
        thread::sleep(Duration::from_micros(25));
        let resume_started: Instant = Instant::now();
        pipeline.play();
        let worker_at: Instant = decoded_rx.recv_timeout(Duration::from_secs(1)).unwrap();
        let resume_latency: Duration = worker_at
            .checked_duration_since(resume_started)
            .expect("worker event predates its trigger");
        let cycle_limit: Duration = if env::var_os("LLVM_PROFILE_FILE").is_some() {
            Duration::from_millis(25)
        } else {
            Duration::from_millis(8)
        };
        assert!(resume_latency < cycle_limit);
        worst_resume = worst_resume.max(resume_latency);
        assert!(pipeline.worker_wake_stats().1 > paused_stats.1);
    }
    println!(
        "video worker pause_play_cycles=32 worst_resume_us={}",
        worst_resume.as_micros()
    );
}
