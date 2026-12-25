use super::*;

#[test]
fn media_codec_registry_sniffs_and_decodes_image_bmp_gif_live_video_audio_wav_pdf_html_and_svg() {
    assert_eq!(
        MediaCodecRegistry::detect_media_kind("a.bin", b"%PDF-1.7\n"),
        MediaKind::Pdf
    );
    assert_eq!(
        MediaCodecRegistry::detect_media_kind("a.bin", b"GIF89a\x01\x00"),
        MediaKind::AnimatedGif
    );
    assert_eq!(
        MediaCodecRegistry::detect_media_kind("a.bin", b"RIFF\x24\x00\x00\x00WAVE"),
        MediaKind::Audio
    );
    assert_eq!(
        MediaCodecRegistry::detect_media_kind("clip.mp4", b"\x00\x00\x00\x18ftypmp42"),
        MediaKind::Video
    );
    assert_eq!(
        MediaCodecRegistry::detect_media_kind("photo.livp", &[]),
        MediaKind::LivePhoto
    );
    assert_eq!(
        MediaCodecRegistry::detect_media_kind("doc.html", b"<!DOCTYPE html><h1>Hi</h1>"),
        MediaKind::Html
    );
    assert_eq!(
        MediaCodecRegistry::detect_media_kind("icon.svg", b"<svg viewBox=\"0 0 10 10\"></svg>"),
        MediaKind::Svg
    );
    assert_eq!(
        MediaCodecRegistry::detect_image_format("hero.webp", b"RIFF\x00\x00\x00\x00WEBP"),
        ImageFormat::WebP
    );
    let mut bmp: Vec<u8> = vec![0; 54 + 16];
    bmp[0] = b'B';
    bmp[1] = b'M';
    bmp[10] = 54;
    bmp[14] = 40;
    bmp[18] = 2;
    bmp[22] = 2;
    bmp[26] = 1;
    bmp[28] = 24;
    bmp[54] = 0x10;
    bmp[55] = 0x80;
    bmp[56] = 0xFF;
    let decoded_bmp: ImageAsset = MediaCodecRegistry::decode_bmp(&bmp, "test_bmp").unwrap();
    assert_eq!(decoded_bmp.get_format(), ImageFormat::Bmp);
    assert_eq!(decoded_bmp.get_buffer().get_width(), 2);
    assert_eq!(decoded_bmp.get_buffer().get_height(), 2);
    assert_eq!(decoded_bmp.get_buffer().get_pixels()[8], 0xFF);
    let gif_palette: Vec<[u8; 3]> =
        vec![[15, 23, 42], [56, 189, 248], [244, 63, 94], [52, 211, 153]];
    let gif_frame0: GifEncodeFrameInput = GifEncodeFrameInput {
        left: 0,
        top: 0,
        width: 32,
        height: 24,
        interlaced: false,
        disposal: GifDisposalMethod::Keep,
        transparent_index: None,
        delay_cs: 8,
        local_palette: None,
        indices: vec![1; 32 * 24],
    };
    let gif_frame1: GifEncodeFrameInput = GifEncodeFrameInput {
        left: 0,
        top: 0,
        width: 32,
        height: 24,
        interlaced: false,
        disposal: GifDisposalMethod::Keep,
        transparent_index: None,
        delay_cs: 12,
        local_palette: None,
        indices: vec![2; 32 * 24],
    };
    let gif_bytes: Vec<u8> =
        GifEncoder::encode(32, 24, &gif_palette, Some(0), &[gif_frame0, gif_frame1]);
    let mut gif: GifAnimation = MediaCodecRegistry::decode_gif(&gif_bytes, "test_gif").unwrap();
    assert_eq!(gif.get_frames().len(), 2);
    assert_eq!(gif.get_frames()[0].get_delay_ms(), 80);
    assert_eq!(gif.get_frames()[1].get_delay_ms(), 120);
    assert_eq!(gif.get_frames()[0].get_image().get_pixels()[0], 56);
    assert_eq!(gif.get_frames()[1].get_image().get_pixels()[0], 244);
    assert!(gif.step_ms(90));
    assert_eq!(gif.get_current_frame(), 1);
    let mut live: LivePhotoAsset = LivePhotoAsset::sample_live_photo();
    let still_px: Vec<u8> = live.active_image().get_pixels().to_vec();
    live.set_motion_playing(true);
    live.step_ms(120);
    let motion_px: Vec<u8> = live.active_image().get_pixels().to_vec();
    assert_ne!(still_px, motion_px);
    let mut video: VideoTrack = VideoTrack::sample_hdr_video();
    video.toggle_play();
    video.step(3.5);
    assert!(video.get_current_time_secs() >= 3.4);
    assert!(!video.active_caption().is_empty());
    let mut audio: AudioTrack = AudioTrack::sample_synth_wav();
    assert_eq!(audio.get_codec(), AudioCodec::Wav);
    assert_eq!(audio.get_waveform_peaks().len(), 48);
    assert!(audio.get_metadata().get_duration_secs() > 7.5);
    audio.toggle_play();
    audio.step(2.0);
    assert!((audio.get_current_time_secs() - 2.0).abs() < 0.05);
    let mut pdf: PdfDocument = PdfDocument::sample_pdf();
    assert_eq!(pdf.get_version(), "1.7");
    assert_eq!(pdf.get_pages().len(), 3);
    pdf.next_page();
    assert_eq!(pdf.get_current_page(), 1);
    pdf.adjust_zoom(0.25);
    assert!((pdf.get_zoom() - 1.25).abs() < 0.01);
    let html: HtmlDocument = HtmlDocument::sample_html();
    assert_eq!(html.get_links_count(), 1);
    assert!(html.get_blocks().len() >= 6);
    assert!(
        html.get_blocks()
            .iter()
            .any(|blue_val: &HtmlBlock| blue_val.get_kind() == HtmlNodeKind::Heading(1))
    );
    let svg: SvgDocument = SvgDocument::sample_svg();
    assert_eq!(svg.get_primitive_count(), 5);
    assert_eq!(svg.get_rasterized().get_width(), 480);
}

#[test]
fn media_gif_real_lzw_interlaced_lct_transparency_disposals_and_streaming() {
    let gct: Vec<[u8; 3]> = vec![[10, 20, 30], [220, 40, 50], [40, 200, 90], [60, 120, 240]];
    let lct: Vec<[u8; 3]> = vec![[0, 0, 0], [250, 220, 30], [180, 70, 230], [255, 255, 255]];
    let mut f0_indices: Vec<u8> = Vec::with_capacity(16 * 10);
    for pos_y in 0..10usize {
        for pos_x in 0..16usize {
            let idx: u8 = ((pos_x + pos_y) % 4) as u8;
            f0_indices.push(idx);
        }
    }
    let frame0: GifEncodeFrameInput = GifEncodeFrameInput {
        left: 0,
        top: 0,
        width: 16,
        height: 10,
        interlaced: true,
        disposal: GifDisposalMethod::Keep,
        transparent_index: None,
        delay_cs: 4,
        local_palette: None,
        indices: f0_indices.clone(),
    };
    let mut f1_indices: Vec<u8> = vec![0; 6 * 4];
    for row in 0..4usize {
        for col in 0..6usize {
            if (row + col) % 2 == 0 {
                f1_indices[row * 6 + col] = 1;
            }
        }
    }
    let frame1: GifEncodeFrameInput = GifEncodeFrameInput {
        left: 2,
        top: 2,
        width: 6,
        height: 4,
        interlaced: false,
        disposal: GifDisposalMethod::RestoreToBackground,
        transparent_index: Some(0),
        delay_cs: 0,
        local_palette: None,
        indices: f1_indices,
    };
    let frame2: GifEncodeFrameInput = GifEncodeFrameInput {
        left: 4,
        top: 3,
        width: 4,
        height: 4,
        interlaced: false,
        disposal: GifDisposalMethod::RestoreToPrevious,
        transparent_index: None,
        delay_cs: 6,
        local_palette: None,
        indices: vec![2; 4 * 4],
    };
    let frame3: GifEncodeFrameInput = GifEncodeFrameInput {
        left: 10,
        top: 1,
        width: 4,
        height: 4,
        interlaced: true,
        disposal: GifDisposalMethod::Keep,
        transparent_index: None,
        delay_cs: 5,
        local_palette: Some(lct.clone()),
        indices: vec![1; 4 * 4],
    };
    let encoded: Vec<u8> =
        GifEncoder::encode(16, 10, &gct, Some(2), &[frame0, frame1, frame2, frame3]);
    let mut compat_cfg: GifDecodeConfig = GifDecodeConfig::default();
    compat_cfg.set_max_predecode_frames(2);
    let mut player: GifStreamPlayer =
        GifStreamPlayer::from_bytes_with_config(&encoded, compat_cfg).unwrap();
    assert_eq!(player.get_decoder().get_logical_width(), 16);
    assert_eq!(player.get_decoder().get_logical_height(), 10);
    assert_eq!(player.get_decoder().get_loop_count(), 2);
    assert_eq!(player.get_decoder().get_frames().len(), 4);
    assert_eq!(player.get_decoder().get_frames()[1].get_delay_ms(), 100);
    let dec0: GifDecodedFrame = player.decode_frame(0).unwrap();
    let p0_px: &[u8] = dec0.get_image().get_pixels();
    for coord_y in 0..10usize {
        for coord_x in 0..16usize {
            let expected_rgb: [u8; 3] = gct[f0_indices[coord_y * 16 + coord_x] as usize];
            let off: usize = (coord_y * 16 + coord_x) * 4;
            assert_eq!(&p0_px[off..(off + 3)], &expected_rgb);
            assert_eq!(p0_px[off + 3], 255);
        }
    }
    let dec1: GifDecodedFrame = player.step_ms(40).unwrap().unwrap();
    assert_eq!(player.get_current_frame(), 1);
    let p1_px: &[u8] = dec1.get_image().get_pixels();
    let opaque_off: usize = (2 * 16 + 2) * 4;
    assert_eq!(&p1_px[opaque_off..(opaque_off + 4)], &[220, 40, 50, 255]);
    let transp_off: usize = (2 * 16 + 3) * 4;
    let f0_at_transp: [u8; 3] = gct[f0_indices[2 * 16 + 3] as usize];
    assert_eq!(&p1_px[transp_off..(transp_off + 3)], &f0_at_transp);
    let dec2: GifDecodedFrame = player.step_ms(100).unwrap().unwrap();
    assert_eq!(player.get_current_frame(), 2);
    let dirty2: GifDirtyRect = dec2.get_dirty_rect();
    assert_eq!(dirty2.get_x(), 2);
    assert_eq!(dirty2.get_y(), 2);
    assert_eq!(dirty2.get_width(), 6);
    assert_eq!(dirty2.get_height(), 5);
    let p2_px: &[u8] = dec2.get_image().get_pixels();
    let cleared_off: usize = (2 * 16 + 2) * 4;
    assert_eq!(&p2_px[cleared_off..(cleared_off + 4)], &[0, 0, 0, 0]);
    let f2_drawn_off: usize = (3 * 16 + 4) * 4;
    assert_eq!(
        &p2_px[f2_drawn_off..(f2_drawn_off + 4)],
        &[40, 200, 90, 255]
    );
    let dec3: GifDecodedFrame = player.step_ms(60).unwrap().unwrap();
    assert_eq!(player.get_current_frame(), 3);
    let p3_px: &[u8] = dec3.get_image().get_pixels();
    assert_eq!(&p3_px[f2_drawn_off..(f2_drawn_off + 4)], &[0, 0, 0, 0]);
    let lct_off: usize = (16 + 10) * 4;
    assert_eq!(&p3_px[lct_off..(lct_off + 4)], &[250, 220, 30, 255]);
    assert!(player.get_cache().len() <= 2);
    player.set_visible(false);
    assert_eq!(player.get_status(), GifPlaybackStatus::PausedOffscreen);
    assert!(player.step_ms(500).unwrap().is_none());
    player.set_visible(true);
    assert_eq!(player.get_status(), GifPlaybackStatus::Playing);
    for _ in 0..20 {
        let _: Option<GifDecodedFrame> = player.step_ms(100).unwrap();
    }
    assert_eq!(player.get_status(), GifPlaybackStatus::Ended);
    let mut strict_cfg: GifDecodeConfig = GifDecodeConfig::default();
    strict_cfg.set_strict_delays(true);
    let strict_decoder: GifDecoder = GifDecoder::parse_with_config(&encoded, strict_cfg).unwrap();
    assert_eq!(strict_decoder.get_frames()[1].get_delay_ms(), 0);
    let mut big_palette: Vec<[u8; 3]> = Vec::with_capacity(16);
    for item_index in 0..16u8 {
        big_palette.push([item_index * 15, 255 - item_index * 10, item_index * 12]);
    }
    let mut big_indices: Vec<u8> = Vec::with_capacity(64 * 32);
    for outer_index in 0..(64 * 32) {
        big_indices.push(((outer_index * 7 + (outer_index / 13) * 3) % 16) as u8);
    }
    let big_frame: GifEncodeFrameInput = GifEncodeFrameInput {
        left: 0,
        top: 0,
        width: 64,
        height: 32,
        interlaced: false,
        disposal: GifDisposalMethod::Keep,
        transparent_index: None,
        delay_cs: 5,
        local_palette: None,
        indices: big_indices.clone(),
    };
    let big_gif: Vec<u8> = GifEncoder::encode(64, 32, &big_palette, Some(0), &[big_frame]);
    let big_anim: GifAnimation = MediaCodecRegistry::decode_gif(&big_gif, "lzw_expand").unwrap();
    let big_px: &[u8] = big_anim.get_frames()[0].get_image().get_pixels();
    for step_index in 0..(64 * 32) {
        let rgb: [u8; 3] = big_palette[big_indices[step_index] as usize];
        assert_eq!(&big_px[(step_index * 4)..(step_index * 4 + 3)], &rgb);
    }
    let mut corrupt_gif: Vec<u8> = Vec::new();
    corrupt_gif.extend_from_slice(b"GIF89a");
    corrupt_gif.extend_from_slice(&4_u16.to_le_bytes());
    corrupt_gif.extend_from_slice(&4_u16.to_le_bytes());
    corrupt_gif.extend_from_slice(&[0x80, 0, 0, 0, 0, 0, 255, 255, 255]);
    corrupt_gif.extend_from_slice(&[0x2C, 0, 0, 0, 0, 4, 0, 4, 0, 0, 2, 0, 0x3B]);
    assert!(MediaCodecRegistry::decode_gif(&corrupt_gif, "corrupt").is_err());
    let mut tiny_budget: GifDecodeConfig = GifDecodeConfig::default();
    tiny_budget.set_max_canvas_bytes(64);
    assert!(GifDecoder::parse_with_config(&encoded, tiny_budget).is_err());
}

#[test]
fn media_video_mp4_demux_hdr_bframes_sw_yuv_delta_avsync_and_worker_seek() {
    let width: u32 = 8;
    let height: u32 = 4;
    let rgba_len: usize = (width * height * 4) as usize;
    let hdr_info: VideoColorInfo = VideoColorInfo::hdr10_bt2020_pq(1000, 400);
    let y_plane: Vec<u8> = vec![180; (width * height) as usize];
    let u_plane: Vec<u8> = vec![128; ((width / 2) * (height / 2)) as usize];
    let v_plane: Vec<u8> = vec![128; ((width / 2) * (height / 2)) as usize];
    let f0_pkt: Vec<u8> = SoftwareVideoDecoder::encode_intra_yuv420p_packet(
        width, height, &y_plane, &u_plane, &v_plane,
    );
    let mut ref_dec: SoftwareVideoDecoder = SoftwareVideoDecoder::default();
    let config_spec: VideoDecoderConfig =
        VideoDecoderConfig::new(VideoCodec::H265, width, height, hdr_info);
    ref_dec.configure(&config_spec).unwrap();
    let temp_pool: VideoFramePool = VideoFramePool::with_capacity(2);
    let f0_probe_pkt: EncodedVideoPacket =
        EncodedVideoPacket::from_bytes(0, 1, (0, 0, 16_667), true, f0_pkt.clone());
    let f0_decoded: DecodedVideoFrame = ref_dec
        .decode_packet(&f0_probe_pkt, &temp_pool)
        .unwrap()
        .unwrap();
    let f0_rgba: Vec<u8> = f0_decoded.cpu_rgba_pixels().unwrap().to_vec();
    temp_pool.recycle_decoded_frame(f0_decoded);
    let mut f1_rgba: Vec<u8> = vec![0; rgba_len];
    let mut f2_rgba: Vec<u8> = vec![0; rgba_len];
    let mut f3_rgba: Vec<u8> = vec![0; rgba_len];
    let mut f4_rgba: Vec<u8> = vec![0; rgba_len];
    let mut f5_rgba: Vec<u8> = vec![0; rgba_len];
    for px in 0..(width * height) as usize {
        let base: usize = px * 4;
        f1_rgba[base..(base + 4)].copy_from_slice(&[40, 120, 220, 255]);
        f2_rgba[base..(base + 4)].copy_from_slice(&[200, 60, 180, 255]);
        f3_rgba[base..(base + 4)].copy_from_slice(&[30, 210, 90, 255]);
        f4_rgba[base..(base + 4)].copy_from_slice(&[250, 180, 40, 255]);
        f5_rgba[base..(base + 4)].copy_from_slice(&[15, 240, 240, 255]);
    }
    let f1_pkt: Vec<u8> =
        SoftwareVideoDecoder::encode_delta_xor_packet(width, height, &f0_rgba, &f1_rgba);
    let f2_pkt: Vec<u8> =
        SoftwareVideoDecoder::encode_delta_xor_packet(width, height, &f1_rgba, &f2_rgba);
    let f3_pkt: Vec<u8> =
        SoftwareVideoDecoder::encode_delta_xor_packet(width, height, &f2_rgba, &f3_rgba);
    let f4_pkt: Vec<u8> = SoftwareVideoDecoder::encode_intra_rgba_packet(width, height, &f4_rgba);
    let f5_pkt: Vec<u8> =
        SoftwareVideoDecoder::encode_delta_xor_packet(width, height, &f4_rgba, &f5_rgba);
    let samples: Vec<Mp4BuilderSample> = vec![
        Mp4BuilderSample {
            duration_ticks: 1_000,
            composition_offset_ticks: 0,
            is_keyframe: true,
            payload: f0_pkt,
        },
        Mp4BuilderSample {
            duration_ticks: 1_000,
            composition_offset_ticks: 0,
            is_keyframe: false,
            payload: f1_pkt,
        },
        Mp4BuilderSample {
            duration_ticks: 1_000,
            composition_offset_ticks: 0,
            is_keyframe: false,
            payload: f2_pkt,
        },
        Mp4BuilderSample {
            duration_ticks: 1_000,
            composition_offset_ticks: 0,
            is_keyframe: false,
            payload: f3_pkt,
        },
        Mp4BuilderSample {
            duration_ticks: 1_000,
            composition_offset_ticks: 0,
            is_keyframe: true,
            payload: f4_pkt,
        },
        Mp4BuilderSample {
            duration_ticks: 1_000,
            composition_offset_ticks: 0,
            is_keyframe: false,
            payload: f5_pkt,
        },
    ];
    let mp4_bytes: Vec<u8> = Mp4ContainerBuilder::build_video_mp4(
        width,
        height,
        60_000,
        VideoCodec::H265,
        hdr_info,
        &samples,
    );
    let demuxer: Mp4Demuxer = Mp4Demuxer::parse(mp4_bytes.clone()).unwrap();
    assert_eq!(demuxer.get_major_brand(), "isom");
    assert_eq!(demuxer.get_video_track().get_width(), width);
    assert_eq!(demuxer.get_video_track().get_height(), height);
    assert_eq!(
        demuxer.get_video_track().get_video_codec(),
        VideoCodec::H265
    );
    assert!(demuxer.get_video_track().get_color_info().is_hdr());
    assert_eq!(
        demuxer.get_video_track().get_color_info().get_primaries(),
        ColorPrimaries::Bt2020
    );
    assert_eq!(demuxer.video_sample_count(), 6);
    assert_eq!(demuxer.seek_keyframe_index(33_333), 0);
    assert_eq!(demuxer.seek_keyframe_index(70_000), 4);
    let mut pipeline: VideoPlaybackPipeline =
        VideoPlaybackPipeline::from_mp4_bytes(mp4_bytes.clone()).unwrap();
    assert!(pipeline.wait_until_queued(3, 2_000) >= 3);
    let mut presented_count: u64 = 0;
    let mut held_count: u64 = 0;
    for tick in 0..14u64 {
        let dt_us: u64 = if tick == 0 { 0 } else { 6_944 };
        match pipeline.present_vsync(None, dt_us) {
            VideoPresentOutcome::Presented { .. } => presented_count += 1,
            VideoPresentOutcome::HoldCurrentFrame => held_count += 1,
            VideoPresentOutcome::Buffering | VideoPresentOutcome::Ended => {}
        }
    }
    assert!(presented_count <= 6);
    assert!(held_count > presented_count);
    let target_f2_pts_us: i64 = demuxer.get_video_track().get_samples()[2].get_pts_us();
    let gen2: u64 = pipeline.seek_us(target_f2_pts_us);
    assert_eq!(gen2, 2);
    assert!(pipeline.wait_until_queued(1, 2_000) >= 1);
    let seek_outcome: VideoPresentOutcome = pipeline.present_vsync(Some(target_f2_pts_us), 0);
    assert!(matches!(
        seek_outcome,
        VideoPresentOutcome::Presented {
            sample_index: 2,
            generation: 2,
            ..
        }
    ));
    let seek_px: &[u8] = pipeline.current_frame().unwrap().cpu_rgba_pixels().unwrap();
    assert_eq!(seek_px, f2_rgba.as_slice());
    assert!(pipeline.seek_preroll_frames_discarded() >= 2);
    assert_eq!(
        pipeline.scheduler().get_clock_source(),
        AvSyncClockSource::AudioMaster
    );
    let pool_stats: VideoFramePoolStats = pipeline.frame_pool().stats();
    assert!(pool_stats.get_reuse_hits() > 0);
    assert!(pool_stats.get_in_use() <= pool_stats.get_capacity());
    let track_from_mp4: VideoTrack =
        VideoTrack::from_mp4_bytes(mp4_bytes.clone(), "HDR MP4").unwrap();
    assert_eq!(track_from_mp4.get_frames().len(), 6);
    assert_eq!(track_from_mp4.active_frame_ref().get_width(), width);
    let host_hw: HardwareDecoderKind = HardwareDecoderProbe::preferred_for_host();
    let hw_decoder: Box<dyn VideoDecoderBackend> =
        Box::new(HardwareZeroCopyDecoder::for_backend(host_hw, 1));
    let mut hw_pipeline: VideoPlaybackPipeline =
        VideoPlaybackPipeline::from_mp4_with_backend(mp4_bytes, hw_decoder, 4, 2).unwrap();
    assert!(hw_pipeline.wait_until_queued(2, 2_000) >= 2);
    let hw_out: VideoPresentOutcome = hw_pipeline.present_vsync(Some(0), 0);
    assert!(matches!(
        hw_out,
        VideoPresentOutcome::Presented {
            zero_copy_gpu: true,
            ..
        }
    ));
    let gpu_handle: VideoGpuSurfaceHandle =
        hw_pipeline.current_frame().unwrap().gpu_surface().unwrap();
    assert!(gpu_handle.get_zero_copy());
    assert_eq!(gpu_handle.get_pixel_format(), VideoPixelFormat::P010);
    assert_eq!(hw_pipeline.frame_pool().stats().get_allocations(), 0);
    let bframe_samples: Vec<Mp4BuilderSample> = vec![
        Mp4BuilderSample {
            duration_ticks: 1_000,
            composition_offset_ticks: 2_000,
            is_keyframe: true,
            payload: SoftwareVideoDecoder::encode_intra_rgba_packet(width, height, &f4_rgba),
        },
        Mp4BuilderSample {
            duration_ticks: 1_000,
            composition_offset_ticks: -1_000,
            is_keyframe: true,
            payload: SoftwareVideoDecoder::encode_intra_rgba_packet(width, height, &f5_rgba),
        },
    ];
    let bframe_mp4: Vec<u8> = Mp4ContainerBuilder::build_video_mp4(
        width,
        height,
        60_000,
        VideoCodec::H264,
        VideoColorInfo::sdr_bt709(),
        &bframe_samples,
    );
    let b_demux: Mp4Demuxer = Mp4Demuxer::parse(bframe_mp4).unwrap();
    assert!(
        b_demux.get_video_track().get_samples()[0].get_pts_us()
            > b_demux.get_video_track().get_samples()[1].get_pts_us()
    );
    let mut b_queue: PtsFrameQueue = PtsFrameQueue::with_capacity(4);
    let mut sw_b: SoftwareVideoDecoder = SoftwareVideoDecoder::default();
    sw_b.configure(&b_demux.video_decoder_config()).unwrap();
    for idx in 0..2usize {
        let pkt: EncodedVideoPacket = b_demux.read_video_packet(idx, 1).unwrap();
        let frm: DecodedVideoFrame = sw_b.decode_packet(&pkt, &temp_pool).unwrap().unwrap();
        assert!(b_queue.push_ordered(frm).is_none());
    }
    assert_eq!(b_queue.get_frames()[0].get_sample_index(), 1);
    assert_eq!(b_queue.get_frames()[1].get_sample_index(), 0);
    b_queue.clear_and_recycle(&temp_pool);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn video_frame_pool_recycle_and_acquire_wait_for_transient_write_contention() {
    let pool: VideoFramePool = VideoFramePool::with_capacity(1);
    let first: PooledVideoFrame = pool.acquire(1, 1).unwrap();
    let guard: RwLockWriteGuard<'_, VideoFramePoolState> = pool.inner.blocking_write();
    let (tx, rx): (
        mpsc::Sender<Option<PooledVideoFrame>>,
        mpsc::Receiver<Option<PooledVideoFrame>>,
    ) = mpsc::channel();
    let worker_pool: VideoFramePool = pool.clone();
    let worker: JoinHandle<()> = thread::spawn(move || {
        worker_pool.recycle(first);
        let reacquired: Option<PooledVideoFrame> = worker_pool.acquire(2, 2);
        let _: Result<(), mpsc::SendError<Option<PooledVideoFrame>>> = tx.send(reacquired);
    });
    sleep(Duration::from_millis(25));
    drop(guard);
    let reacquired: Option<PooledVideoFrame> = rx.recv_timeout(Duration::from_secs(2)).unwrap();
    worker.join().unwrap();
    assert!(reacquired.is_some());
    if let Some(frame) = reacquired {
        pool.recycle(frame);
    }
    let stats: VideoFramePoolStats = pool.stats();
    assert_eq!(stats.get_in_use(), 0);
    assert_eq!(stats.get_recycled_count(), 2);
}

#[test]
fn image_buffer_zero_copy_arc_clone_and_monotonic_id() {
    let img_a: ImageBuffer = ImageBuffer::new(4, 2, vec![12_u8; 32]);
    let img_b: ImageBuffer = ImageBuffer::new(4, 2, vec![12_u8; 32]);
    let img_diff: ImageBuffer = ImageBuffer::new(4, 2, vec![99_u8; 32]);
    assert!(img_a.get_id() > 0);
    assert!(img_b.get_id() > img_a.get_id());
    assert_eq!(img_a, img_b);
    assert_ne!(img_a, img_diff);
    let cloned_a: ImageBuffer = img_a.clone();
    assert_eq!(cloned_a.get_id(), img_a.get_id());
    assert!(Arc::ptr_eq(img_a.pixels_arc(), cloned_a.pixels_arc()));
    assert_eq!(
        img_a.pixels_slice().as_ptr(),
        cloned_a.get_pixels().as_ptr()
    );
    let shared_b: ImageBuffer = ImageBuffer::new(4, 2, Arc::clone(img_a.pixels_arc()));
    assert!(shared_b.get_id() > img_b.get_id());
    assert!(Arc::ptr_eq(img_a.pixels_arc(), shared_b.pixels_arc()));
    assert_eq!(img_a, shared_b);
}

#[test]
fn media_video_zero_copy_mp4_yuv_q16_fidelity_and_vsync_fast_hold() {
    let width: u32 = 5;
    let height: u32 = 3;
    let cw: usize = (width as usize).div_ceil(2);
    let ch: usize = (height as usize).div_ceil(2);
    let mut y_plane: Vec<u8> = Vec::with_capacity((width * height) as usize);
    for idx in 0..((width * height) as usize) {
        y_plane.push(((idx * 19 + 12) % 256) as u8);
    }
    let mut u_plane: Vec<u8> = Vec::with_capacity(cw * ch);
    let mut v_plane: Vec<u8> = Vec::with_capacity(cw * ch);
    for idx in 0..(cw * ch) {
        u_plane.push(((idx * 37 + 40) % 256) as u8);
        v_plane.push(((idx * 53 + 20) % 256) as u8);
    }
    let yuv_pkt: Vec<u8> = SoftwareVideoDecoder::encode_intra_yuv420p_packet(
        width, height, &y_plane, &u_plane, &v_plane,
    );
    let profiles: [(MatrixCoefficients, ColorRange, f64, f64); 6] = [
        (MatrixCoefficients::Bt601, ColorRange::Limited, 0.299, 0.114),
        (MatrixCoefficients::Bt601, ColorRange::Full, 0.299, 0.114),
        (
            MatrixCoefficients::Bt709,
            ColorRange::Limited,
            0.2126,
            0.0722,
        ),
        (MatrixCoefficients::Bt709, ColorRange::Full, 0.2126, 0.0722),
        (
            MatrixCoefficients::Bt2020Ncl,
            ColorRange::Limited,
            0.2627,
            0.0593,
        ),
        (
            MatrixCoefficients::Bt2020Ncl,
            ColorRange::Full,
            0.2627,
            0.0593,
        ),
    ];
    let pool: VideoFramePool = VideoFramePool::with_capacity(4);
    for (matrix, range, kr, kb) in profiles.iter().copied() {
        let info: VideoColorInfo = VideoColorInfo::new(
            ColorPrimaries::Bt709,
            TransferCharacteristics::Bt709,
            matrix,
            range,
            8,
            0,
            0,
        );
        let config_spec: VideoDecoderConfig =
            VideoDecoderConfig::new(VideoCodec::H264, width, height, info);
        let mut dec: SoftwareVideoDecoder = SoftwareVideoDecoder::default();
        dec.configure(&config_spec).unwrap();
        let pkt: EncodedVideoPacket =
            EncodedVideoPacket::from_bytes(0, 1, (0, 0, 16_667), true, yuv_pkt.clone());
        let frame: DecodedVideoFrame = dec.decode_packet(&pkt, &pool).unwrap().unwrap();
        let rgba: &[u8] = frame.cpu_rgba_pixels().unwrap();
        let kg: f64 = 1.0 - kr - kb;
        let full: bool = range == ColorRange::Full;
        for row in 0..(height as usize) {
            for col in 0..(width as usize) {
                let y_raw: f64 = y_plane[row * (width as usize) + col] as f64;
                let uv_idx: usize = (row / 2) * cw + (col / 2);
                let cb_raw: f64 = u_plane[uv_idx] as f64;
                let cr_raw: f64 = v_plane[uv_idx] as f64;
                let (yn, callback_fn, cr): (f64, f64, f64) = if full {
                    (
                        y_raw / 255.0,
                        (cb_raw - 128.0) / 255.0,
                        (cr_raw - 128.0) / 255.0,
                    )
                } else {
                    (
                        ((y_raw - 16.0) / 219.0).clamp(0.0, 1.0),
                        (cb_raw - 128.0) / 224.0,
                        (cr_raw - 128.0) / 224.0,
                    )
                };
                let exp_r: i32 =
                    ((yn + 2.0 * (1.0 - kr) * cr).clamp(0.0, 1.0) * 255.0).round() as i32;
                let exp_b: i32 =
                    ((yn + 2.0 * (1.0 - kb) * callback_fn).clamp(0.0, 1.0) * 255.0).round() as i32;
                let exp_g: i32 = ((yn
                    - (2.0 * kb * (1.0 - kb) / kg) * callback_fn
                    - (2.0 * kr * (1.0 - kr) / kg) * cr)
                    .clamp(0.0, 1.0)
                    * 255.0)
                    .round() as i32;
                let off: usize = (row * (width as usize) + col) * 4;
                assert!((rgba[off] as i32 - exp_r).abs() <= 1);
                assert!((rgba[off + 1] as i32 - exp_g).abs() <= 1);
                assert!((rgba[off + 2] as i32 - exp_b).abs() <= 1);
                assert_eq!(rgba[off + 3], 255);
            }
        }
        pool.recycle_decoded_frame(frame);
    }
    let samples: Vec<Mp4BuilderSample> = (0..4usize)
        .map(|_: usize| Mp4BuilderSample {
            duration_ticks: 1_000,
            composition_offset_ticks: 0,
            is_keyframe: true,
            payload: yuv_pkt.clone(),
        })
        .collect();
    let mp4_bytes: Vec<u8> = Mp4ContainerBuilder::build_video_mp4(
        width,
        height,
        60_000,
        VideoCodec::H264,
        VideoColorInfo::sdr_bt709(),
        &samples,
    );
    let demuxer: Mp4Demuxer = Mp4Demuxer::parse(mp4_bytes.clone()).unwrap();
    let cloned_demuxer: Mp4Demuxer = demuxer.clone();
    assert!(Arc::ptr_eq(demuxer.bytes_arc(), cloned_demuxer.bytes_arc()));
    let pkt0: EncodedVideoPacket = demuxer.read_video_packet(0, 1).unwrap();
    assert!(Arc::ptr_eq(demuxer.bytes_arc(), pkt0.source_arc()));
    assert_eq!(pkt0.data_slice(), yuv_pkt.as_slice());
    let mut queue: PtsFrameQueue = PtsFrameQueue::with_capacity(4);
    let mut sw_dec: SoftwareVideoDecoder = SoftwareVideoDecoder::default();
    sw_dec.configure(&demuxer.video_decoder_config()).unwrap();
    let stale_pkt: EncodedVideoPacket = demuxer.read_video_packet(0, 1).unwrap();
    let fresh_pkt: EncodedVideoPacket = demuxer.read_video_packet(1, 2).unwrap();
    let stale_frame: DecodedVideoFrame = sw_dec.decode_packet(&stale_pkt, &pool).unwrap().unwrap();
    let fresh_frame: DecodedVideoFrame = sw_dec.decode_packet(&fresh_pkt, &pool).unwrap().unwrap();
    assert!(queue.push_ordered(stale_frame).is_none());
    assert!(queue.push_ordered(fresh_frame).is_none());
    assert_eq!(queue.drain_stale_generations(2, &pool), 1);
    assert_eq!(queue.len(), 1);
    assert_eq!(queue.drain_stale_generations(2, &pool), 0);
    queue.clear_and_recycle(&pool);
    let mut pipeline: VideoPlaybackPipeline =
        VideoPlaybackPipeline::from_mp4_bytes(mp4_bytes).unwrap();
    assert!(pipeline.wait_until_queued(4, 2_000) >= 4);
    assert!(pipeline.wait_until_queued(0, u64::MAX) >= 4);
    let first: VideoPresentOutcome = pipeline.present_vsync(None, 0);
    assert!(matches!(
        first,
        VideoPresentOutcome::Presented {
            sample_index: 0,
            ..
        }
    ));
    let mut held_480hz: u64 = 0;
    for _ in 0..7 {
        let out: VideoPresentOutcome = pipeline.present_vsync(None, 2_083);
        assert_eq!(out, VideoPresentOutcome::HoldCurrentFrame);
        held_480hz += 1;
    }
    assert_eq!(held_480hz, 7);
    assert!(pipeline.scheduler().get_frames_held_vsync() >= 7);
    let second: VideoPresentOutcome = pipeline.present_vsync(None, 2_083);
    assert!(matches!(
        second,
        VideoPresentOutcome::Presented {
            sample_index: 1,
            ..
        }
    ));
}

#[test]
fn media_gif_flat_lzw_table_clear_code_and_zero_copy_lru_cache() {
    let mut palette: Vec<[u8; 3]> = Vec::with_capacity(64);
    for item_index in 0..64u8 {
        palette.push([
            item_index.wrapping_mul(4),
            255 - item_index.wrapping_mul(3),
            item_index.wrapping_mul(5),
        ]);
    }
    let width: u16 = 96;
    let height: u16 = 64;
    let pixel_count: usize = (width as usize) * (height as usize);
    let mut f0_indices: Vec<u8> = Vec::with_capacity(pixel_count);
    let mut f1_indices: Vec<u8> = Vec::with_capacity(pixel_count);
    let mut f2_indices: Vec<u8> = Vec::with_capacity(pixel_count);
    for outer_index in 0..pixel_count {
        let hash0: usize = (outer_index.wrapping_mul(1103515245).wrapping_add(12345) >> 10) & 63;
        let hash1: usize = (outer_index.wrapping_mul(214013).wrapping_add(2531011) >> 12) & 63;
        let hash2: usize = ((outer_index * 13 + (outer_index / 17) * 7) ^ (outer_index >> 3)) & 63;
        f0_indices.push(hash0 as u8);
        f1_indices.push(hash1 as u8);
        f2_indices.push(hash2 as u8);
    }
    let inputs: Vec<GifEncodeFrameInput> = vec![
        GifEncodeFrameInput {
            left: 0,
            top: 0,
            width,
            height,
            interlaced: false,
            disposal: GifDisposalMethod::Keep,
            transparent_index: None,
            delay_cs: 5,
            local_palette: None,
            indices: f0_indices.clone(),
        },
        GifEncodeFrameInput {
            left: 0,
            top: 0,
            width,
            height,
            interlaced: false,
            disposal: GifDisposalMethod::Keep,
            transparent_index: None,
            delay_cs: 5,
            local_palette: None,
            indices: f1_indices.clone(),
        },
        GifEncodeFrameInput {
            left: 0,
            top: 0,
            width,
            height,
            interlaced: false,
            disposal: GifDisposalMethod::Keep,
            transparent_index: None,
            delay_cs: 5,
            local_palette: None,
            indices: f2_indices.clone(),
        },
    ];
    let encoded: Vec<u8> = GifEncoder::encode(width, height, &palette, Some(0), &inputs);
    let mut config_spec: GifDecodeConfig = GifDecodeConfig::default();
    config_spec.set_max_predecode_frames(2);
    let mut player: GifStreamPlayer =
        GifStreamPlayer::from_bytes_with_config(&encoded, config_spec).unwrap();
    let d0_first: GifDecodedFrame = player.decode_frame(0).unwrap();
    let d1_first: GifDecodedFrame = player.decode_frame(1).unwrap();
    let d0_hit: GifDecodedFrame = player.decode_frame(0).unwrap();
    assert_eq!(player.get_cache_hits(), 1);
    assert_eq!(d0_first.get_image().get_id(), d0_hit.get_image().get_id());
    assert!(Arc::ptr_eq(
        d0_first.get_image().pixels_arc(),
        d0_hit.get_image().pixels_arc(),
    ));
    let d2_first: GifDecodedFrame = player.decode_frame(2).unwrap();
    assert_eq!(player.get_cache().len(), 2);
    assert_eq!(player.get_cache()[0].get_frame_index(), 0);
    assert_eq!(player.get_cache()[1].get_frame_index(), 2);
    let px0: &[u8] = d0_first.get_image().get_pixels();
    let px1: &[u8] = d1_first.get_image().get_pixels();
    let px2: &[u8] = d2_first.get_image().get_pixels();
    for step_index in 0..pixel_count {
        assert_eq!(
            &px0[(step_index * 4)..(step_index * 4 + 3)],
            &palette[f0_indices[step_index] as usize]
        );
        assert_eq!(
            &px1[(step_index * 4)..(step_index * 4 + 3)],
            &palette[f1_indices[step_index] as usize]
        );
        assert_eq!(
            &px2[(step_index * 4)..(step_index * 4 + 3)],
            &palette[f2_indices[step_index] as usize]
        );
    }
}

#[test]
fn media_bmp_openexr_overflow_and_gif_lzw_reserve_regressions() {
    let mut bad_bmp: Vec<u8> = vec![0; 54];
    bad_bmp[0] = b'B';
    bad_bmp[1] = b'M';
    bad_bmp[10] = 54;
    bad_bmp[14] = 40;
    bad_bmp[18..22].copy_from_slice(&i32::MAX.to_le_bytes());
    bad_bmp[22..26].copy_from_slice(&i32::MAX.to_le_bytes());
    bad_bmp[26] = 1;
    bad_bmp[28] = 32;
    assert!(MediaCodecRegistry::decode_bmp(&bad_bmp, "bad").is_err());
    let mut bad_attr_exr: Vec<u8> = vec![0x76, 0x2F, 0x31, 0x01, 2, 0, 0, 0];
    bad_attr_exr.extend_from_slice(b"a\0b\0");
    bad_attr_exr.extend_from_slice(&u32::MAX.to_le_bytes());
    assert!(decode_openexr_hdr(&bad_attr_exr).is_err());
    let mut bad_win_exr: Vec<u8> = vec![0x76, 0x2F, 0x31, 0x01, 2, 0, 0, 0];
    bad_win_exr.extend_from_slice(b"channels\0chlist\0");
    let ch_payload: [u8; 19] = [b'R', 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0];
    bad_win_exr.extend_from_slice(&(ch_payload.len() as u32).to_le_bytes());
    bad_win_exr.extend_from_slice(&ch_payload);
    bad_win_exr.extend_from_slice(b"dataWindow\0box2i\0");
    bad_win_exr.extend_from_slice(&16_u32.to_le_bytes());
    bad_win_exr.extend_from_slice(&i32::MIN.to_le_bytes());
    bad_win_exr.extend_from_slice(&0_i32.to_le_bytes());
    bad_win_exr.extend_from_slice(&i32::MAX.to_le_bytes());
    bad_win_exr.extend_from_slice(&0_i32.to_le_bytes());
    bad_win_exr.push(0);
    assert!(decode_openexr_hdr(&bad_win_exr).is_err());
    let mut lzw_out: Vec<u8> = Vec::with_capacity(8);
    let _: Result<(), String> =
        GifDecoder::decode_lzw_subblocks(&[1, 0x2C, 0], 2, 64, &mut lzw_out);
    assert!(lzw_out.capacity() >= 64);
}

fn push_vp8l_test_bits(out: &mut Vec<u8>, buf: &mut u64, blen: &mut u32, val: u32, cnt: u32) {
    *buf |= ((val as u64) & ((1_u64 << cnt) - 1)) << *blen;
    *blen += cnt;
    while *blen >= 8 {
        out.push((*buf & 0xFF) as u8);
        *buf >>= 8;
        *blen -= 8;
    }
}

fn wrap_vp8l_test_chunk(payload: &[u8]) -> Vec<u8> {
    let pad: usize = payload.len() & 1;
    let riff_sz: u32 = (12 + payload.len() + pad) as u32;
    let mut out: Vec<u8> = Vec::with_capacity(8 + riff_sz as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_sz.to_le_bytes());
    out.extend_from_slice(b"WEBPVP8L");
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(payload);
    if pad == 1 {
        out.push(0);
    }
    out
}

#[test]
fn round7_webp_lossless_and_compressed_wav_codecs() {
    let solid_rgba: Vec<u8> = [42u8, 128, 220, 255].repeat(16);
    let solid_webp: Vec<u8> =
        DecodedRgbaImage::encode_webp_lossless_rgba(4, 4, &solid_rgba).unwrap();
    let solid_dec: DecodedRgbaImage = DecodedRgbaImage::decode_webp_rgba(&solid_webp).unwrap();
    let auto_dec: DecodedRgbaImage = decode_raster_image_rgba(&solid_webp).unwrap();
    assert_eq!(auto_dec.get_format(), DecodedImageFormat::WebP);
    assert_eq!(auto_dec.get_pixels(), &solid_rgba);
    assert_eq!(solid_dec.get_format(), DecodedImageFormat::WebP);
    assert_eq!(solid_dec.get_width(), 4);
    assert_eq!(solid_dec.get_height(), 4);
    assert_eq!(solid_dec.get_pixels(), &solid_rgba);
    let mut two_color_rgba: Vec<u8> = Vec::with_capacity(64);
    for idx in 0..16usize {
        if idx % 2 == 0 {
            two_color_rgba.extend_from_slice(&[10, 20, 30, 255]);
        } else {
            two_color_rgba.extend_from_slice(&[240, 200, 100, 180]);
        }
    }
    let two_webp: Vec<u8> =
        DecodedRgbaImage::encode_webp_lossless_rgba(4, 4, &two_color_rgba).unwrap();
    let two_asset: ImageAsset = MediaCodecRegistry::decode_image(&two_webp, "two").unwrap();
    assert_eq!(two_asset.get_buffer().get_width(), 4);
    assert_eq!(two_asset.get_buffer().get_height(), 4);
    assert_eq!(two_asset.get_buffer().get_pixels(), &two_color_rgba);
    let mut grad_rgba: Vec<u8> = Vec::with_capacity(8 * 8 * 4);
    for y in 0..8u8 {
        for x in 0..8u8 {
            grad_rgba.extend_from_slice(&[x.wrapping_mul(31), y.wrapping_mul(29), x ^ y, 255]);
        }
    }
    let grad_webp: Vec<u8> = DecodedRgbaImage::encode_webp_lossless_rgba(8, 8, &grad_rgba).unwrap();
    let grad_asset: ImageAsset = MediaCodecRegistry::decode_webp(&grad_webp, "grad").unwrap();
    assert_eq!(grad_asset.get_buffer().get_pixels(), &grad_rgba);
    assert!(DecodedRgbaImage::encode_webp_lossless_rgba(0, 4, &[]).is_err());
    assert!(DecodedRgbaImage::encode_webp_lossless_rgba(4, 4, &[0; 8]).is_err());
    assert!(DecodedRgbaImage::decode_webp_rgba(b"not-webp").is_err());
    assert!(
        DecodedRgbaImage::decode_webp_rgba(b"RIFF\x0c\x00\x00\x00WEBPJUNK\x00\x00\x00\x00")
            .is_err()
    );
    let px0: u32 = (255u32 << 24) | (20u32 << 16) | (10u32 << 8) | 30u32;
    let h_idx: u32 = px0.wrapping_mul(0x1e35_a7bd) >> 31;
    let mut vp8l: Vec<u8> = Vec::new();
    vp8l.push(0x2F);
    let hdr_bits: u32 = 3 | (1 << 14);
    vp8l.extend_from_slice(&hdr_bits.to_le_bytes());
    let mut bbuf: u64 = 0;
    let mut blen: u32 = 0;
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 1, 1);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 2, 2);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 0, 1);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 1, 1);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 1, 4);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 0, 1);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 0, 1);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 1, 4);
    for len_val in [2u32, 2, 0, 2, 2] {
        push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, len_val, 3);
    }
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 1, 1);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 1, 3);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 5, 4);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 1, 2);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 7, 3);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 0, 2);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 3, 2);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 127, 7);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 3, 2);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 100, 7);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 2, 2);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 3, 2);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 8 + h_idx, 7);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 2, 2);
    for ch_val in [20u32, 30, 255] {
        push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 1, 1);
        push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 0, 1);
        push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 1, 1);
        push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, ch_val, 8);
    }
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 1, 1);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 1, 1);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 1, 1);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 1, 8);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 13, 8);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 0, 1);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 3, 2);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 1, 2);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 0, 1);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 0, 1);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 1, 2);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 0, 1);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 1, 1);
    push_vp8l_test_bits(&mut vp8l, &mut bbuf, &mut blen, 24, 5);
    if blen > 0 {
        vp8l.push((bbuf & 0xFF) as u8);
    }
    let lz_webp: Vec<u8> = wrap_vp8l_test_chunk(&vp8l);
    let lz_dec: DecodedRgbaImage = DecodedRgbaImage::decode_webp_rgba(&lz_webp).unwrap();
    assert_eq!(lz_dec.get_width(), 4);
    assert_eq!(lz_dec.get_height(), 2);
    assert_eq!(lz_dec.get_pixels(), &[30u8, 10, 40, 255].repeat(8));
    assert!(
        DecodedRgbaImage::decode_webp_rgba(&wrap_vp8l_test_chunk(&[0x2E, 0, 0, 0, 0])).is_err()
    );
    let bad_ver: u32 = 1 << 29;
    let mut bad_ver_p: Vec<u8> = vec![0x2F];
    bad_ver_p.extend_from_slice(&bad_ver.to_le_bytes());
    assert!(DecodedRgbaImage::decode_webp_rgba(&wrap_vp8l_test_chunk(&bad_ver_p)).is_err());
    let bad_tx: Vec<u8> = vec![0x2F, 0, 0, 0, 0, 0b0000_0001];
    assert!(DecodedRgbaImage::decode_webp_rgba(&wrap_vp8l_test_chunk(&bad_tx)).is_err());
    let bad_cache: Vec<u8> = vec![0x2F, 0, 0, 0, 0, 0b0000_0010];
    assert!(DecodedRgbaImage::decode_webp_rgba(&wrap_vp8l_test_chunk(&bad_cache)).is_err());
    let bad_meta: Vec<u8> = vec![0x2F, 0, 0, 0, 0, 0b0000_0100];
    assert!(DecodedRgbaImage::decode_webp_rgba(&wrap_vp8l_test_chunk(&bad_meta)).is_err());
    let trunc_vp8l: Vec<u8> = vec![0x2F, 0, 0, 0, 0];
    assert!(DecodedRgbaImage::decode_webp_rgba(&wrap_vp8l_test_chunk(&trunc_vp8l)).is_err());
    let mut sine_pcm: Vec<i16> = Vec::with_capacity(200);
    for idx in 0..200usize {
        let phase: f32 = (idx as f32) * 0.15;
        sine_pcm.push((phase.sin() * 14_000.0) as i16);
    }
    let adpcm_wav: Vec<u8> = MediaCodecRegistry::encode_ima_adpcm_mono_wav(&sine_pcm, 16_000);
    assert!(adpcm_wav.len() < sine_pcm.len() * 2);
    let adpcm_asset: AudioTrack = MediaCodecRegistry::decode_wav(&adpcm_wav, "adpcm").unwrap();
    assert_eq!(adpcm_asset.get_metadata().get_sample_rate_hz(), 16_000);
    assert_eq!(adpcm_asset.get_metadata().get_channels(), 1);
    assert!(adpcm_asset.get_samples().len() >= sine_pcm.len());
    assert!(MediaCodecRegistry::encode_ima_adpcm_mono_wav(&[], 16_000).is_empty());
    let build_wav: fn(u16, u16, u16, u16, &[u8]) -> Vec<u8> =
        |audio_fmt: u16, ch: u16, bps: u16, block_align: u16, payload: &[u8]| -> Vec<u8> {
            let mut out: Vec<u8> = Vec::new();
            out.extend_from_slice(b"RIFF");
            let total: u32 = 36u32.saturating_add(payload.len() as u32);
            out.extend_from_slice(&total.to_le_bytes());
            out.extend_from_slice(b"WAVEfmt ");
            out.extend_from_slice(&16u32.to_le_bytes());
            out.extend_from_slice(&audio_fmt.to_le_bytes());
            out.extend_from_slice(&ch.to_le_bytes());
            out.extend_from_slice(&8_000u32.to_le_bytes());
            out.extend_from_slice(&(8_000u32 * u32::from(block_align)).to_le_bytes());
            out.extend_from_slice(&block_align.to_le_bytes());
            out.extend_from_slice(&bps.to_le_bytes());
            out.extend_from_slice(b"data");
            out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
            out.extend_from_slice(payload);
            out
        };
    let ulaw_wav: Vec<u8> = build_wav(0x0007, 1, 8, 1, &[0xFF, 0x80, 0x00, 0x7F, 0x55, 0xAA]);
    let ulaw_audio: AudioTrack = MediaCodecRegistry::decode_wav(&ulaw_wav, "ulaw").unwrap();
    assert_eq!(ulaw_audio.get_samples().len(), 6);
    let alaw_wav: Vec<u8> = build_wav(0x0006, 1, 8, 1, &[0xD5, 0x55, 0x2A, 0xAA, 0x00, 0xFF]);
    let alaw_audio: AudioTrack = MediaCodecRegistry::decode_wav(&alaw_wav, "alaw").unwrap();
    assert_eq!(alaw_audio.get_samples().len(), 6);
    let mut f32_bytes: Vec<u8> = Vec::new();
    for sample in [0.0f32, 0.5, -0.5, 1.5] {
        f32_bytes.extend_from_slice(&sample.to_le_bytes());
    }
    let f32_wav: Vec<u8> = build_wav(0x0003, 1, 32, 4, &f32_bytes);
    let f32_audio: AudioTrack = MediaCodecRegistry::decode_wav(&f32_wav, "f32").unwrap();
    assert_eq!(f32_audio.get_samples().len(), 4);
    assert!((f32_audio.get_samples()[1] - 0.5).abs() < 1e-4);
    let mut stereo_adpcm: Vec<u8> = Vec::new();
    stereo_adpcm.extend_from_slice(&1000i16.to_le_bytes());
    stereo_adpcm.push(4);
    stereo_adpcm.push(0);
    stereo_adpcm.extend_from_slice(&(-1000i16).to_le_bytes());
    stereo_adpcm.push(4);
    stereo_adpcm.push(0);
    stereo_adpcm.extend_from_slice(&[0x12, 0x34, 0x56, 0x78, 0x89, 0xAB, 0xCD, 0xEF]);
    let stereo_wav: Vec<u8> = build_wav(0x0011, 2, 4, 16, &stereo_adpcm);
    let stereo_audio: AudioTrack = MediaCodecRegistry::decode_wav(&stereo_wav, "stereo").unwrap();
    assert_eq!(stereo_audio.get_metadata().get_channels(), 2);
    assert_eq!(stereo_audio.get_samples().len(), 18);
    let bad_fmt_wav: Vec<u8> = build_wav(0x0099, 1, 16, 2, &[0, 0, 0, 0]);
    assert!(MediaCodecRegistry::decode_wav(&bad_fmt_wav, "bad").is_err());
}
