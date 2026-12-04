use super::*;

fn compute_brand_laplacian_energy(image: &ImageBuffer) -> f64 {
    let w: usize = image.get_width() as usize;
    let h: usize = image.get_height() as usize;
    let px: &[u8] = image.get_pixels();
    let mut luma: Vec<f64> = vec![0.0; w * h];
    let mut idx: usize = 0;
    while idx < w * h {
        let off: usize = idx * 4;
        let a: f64 = f64::from(px[off + 3]) / 255.0;
        luma[idx] = (0.299 * f64::from(px[off])
            + 0.587 * f64::from(px[off + 1])
            + 0.114 * f64::from(px[off + 2]))
            * a;
        idx += 1;
    }
    let mut acc: f64 = 0.0;
    let mut count: usize = 0;
    let mut y: usize = 1;
    while y + 1 < h {
        let mut x: usize = 1;
        while x + 1 < w {
            let center: f64 = luma[y * w + x];
            let lap: f64 = 4.0 * center
                - luma[(y - 1) * w + x]
                - luma[(y + 1) * w + x]
                - luma[y * w + x - 1]
                - luma[y * w + x + 1];
            acc += lap.abs();
            count += 1;
            x += 1;
        }
        y += 1;
    }
    if count == 0 {
        0.0
    } else {
        acc / (count as f64)
    }
}

#[test]
fn brand_logo_master_is_hd_256_and_crisp_across_all_dpr_scales() {
    assert_eq!(EUV_BRAND_LOGO_SIZE, 256);
    assert!(EUV_BRAND_LOGO_DATA_URI.starts_with("data:image/png;base64,"));
    assert!(EUV_BRAND_LOGO_DATA_URI.len() > 15_000);
    let master: ImageBuffer = euv_brand_logo_image();
    assert_eq!(master.get_width(), 256);
    assert_eq!(master.get_height(), 256);
    assert_eq!(master.get_pixels().len(), 256 * 256 * 4);
    assert_eq!(master.get_pixels()[3], 0);
    let master_sharpness: f64 = compute_brand_laplacian_energy(&master);
    assert!(master_sharpness > 20.0);
    let scales: [(f32, f32, u32); 5] = [
        (48.0, 1.0, 48),
        (48.0, 2.0, 96),
        (48.0, 3.0, 144),
        (128.0, 2.0, 256),
        (128.0, 3.0, 384),
    ];
    for &(logical_px, dpr, expected_dim) in scales.iter() {
        let scaled: ImageBuffer = euv_brand_logo_image_for_scale(logical_px, dpr);
        assert_eq!(scaled.get_width(), expected_dim);
        assert_eq!(scaled.get_height(), expected_dim);
        assert_eq!(scaled.get_pixels()[3], 0);
        let energy: f64 = compute_brand_laplacian_energy(&scaled);
        assert!(energy > 10.0);
        if expected_dim == 256 {
            assert_eq!(
                scaled.get_pixels().as_ptr(),
                euv_brand_logo_image_ref().get_pixels().as_ptr()
            );
        }
    }
}
