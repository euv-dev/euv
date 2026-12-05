use super::*;

/// Deterministic pseudo-random generation helpers for `DeterministicRng`.
impl DeterministicRng {
    /// Creates a new `DeterministicRng` seeded via four SplitMix64 mixing rounds.
    ///
    /// # Arguments
    ///
    /// - `u64` - Arbitrary 64-bit seed value.
    ///
    /// # Returns
    ///
    /// - `Self` - Seeded deterministic generator.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        let mut sm: u64 = seed;
        let s0: u64 = splitmix64_next(&mut sm);
        let s1: u64 = splitmix64_next(&mut sm);
        let s2: u64 = splitmix64_next(&mut sm);
        let s3: u64 = splitmix64_next(&mut sm);
        Self {
            state: [s0, s1, s2, s3],
        }
    }

    /// Generates the next uniform 64-bit unsigned integer.
    ///
    /// # Returns
    ///
    /// - `u64` - Pseudo-random 64-bit integer.
    pub fn next_u64(&mut self) -> u64 {
        let mut s: [u64; 4] = self.get_state();
        let result: u64 = s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t: u64 = s[1] << 17;
        s[2] ^= s[0];
        s[3] ^= s[1];
        s[1] ^= s[2];
        s[0] ^= s[3];
        s[2] ^= t;
        s[3] = s[3].rotate_left(45);
        self.set_state(s);
        result
    }

    /// Generates the next uniform 32-bit unsigned integer.
    ///
    /// # Returns
    ///
    /// - `u32` - Pseudo-random 32-bit integer.
    pub fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }

    /// Generates a uniform floating-point scalar in `[0.0, 1.0)`.
    ///
    /// # Returns
    ///
    /// - `f32` - Uniform scalar in `[0.0, 1.0)`.
    pub fn next_f32(&mut self) -> f32 {
        let bits: u32 = (self.next_u64() >> 40) as u32;
        (bits as f32) * (1.0 / 16_777_216.0)
    }

    /// Generates a uniform floating-point scalar in `[min, max)`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Lower bound.
    /// - `f32` - Upper bound.
    ///
    /// # Returns
    ///
    /// - `f32` - Uniform scalar within `[min, max]`.
    pub fn next_range_f32(&mut self, min: f32, max: f32) -> f32 {
        if !min.is_finite() || !max.is_finite() {
            return 0.0;
        }
        let lo: f32 = min.min(max);
        let hi: f32 = min.max(max);
        lo + (hi - lo) * self.next_f32()
    }

    /// Generates a uniform integer in `[min, max_exclusive)`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Inclusive lower bound.
    /// - `usize` - Exclusive upper bound.
    ///
    /// # Returns
    ///
    /// - `usize` - Uniform integer in range (or `min` when `max_exclusive <= min`).
    pub fn next_range_usize(&mut self, min: usize, max_exclusive: usize) -> usize {
        if max_exclusive <= min {
            return min;
        }
        let span: u64 = (max_exclusive - min) as u64;
        min + (self.next_u64() % span) as usize
    }
}

/// Seeded Perlin, Simplex, Worley, fBm, Ridged Multifractal, and Curl noise evaluation for `NoiseField`.
impl NoiseField {
    /// Builds a deterministic `NoiseField` from `seed`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Deterministic seed controlling the permutation table and cellular hashes.
    ///
    /// # Returns
    ///
    /// - `Self` - Seeded noise evaluator.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        let mut base: [u8; 256] = [0; 256];
        for (idx, slot) in base.iter_mut().enumerate() {
            *slot = idx as u8;
        }
        let mut rng: DeterministicRng = DeterministicRng::new(seed);
        let mut i: usize = 255;
        while i > 0 {
            let j: usize = rng.next_range_usize(0, i + 1);
            base.swap(i, j);
            i -= 1;
        }
        let mut perm: [u8; 512] = [0; 512];
        perm[..256].copy_from_slice(&base);
        perm[256..512].copy_from_slice(&base);
        Self { seed, perm }
    }

    /// Evaluates classic improved 2D Perlin gradient noise in `[-1.0, 1.0]`.
    ///
    /// # Arguments
    ///
    /// - `f32` - World X coordinate.
    /// - `f32` - World Y coordinate.
    ///
    /// # Returns
    ///
    /// - `f32` - Smooth deterministic Perlin value bounded in `[-1.0, 1.0]`.
    #[must_use]
    pub fn perlin_2d(&self, x: f32, y: f32) -> f32 {
        if !x.is_finite() || !y.is_finite() {
            return 0.0;
        }
        let perm: &[u8; 512] = self.get_perm();
        let fx: f32 = x.floor();
        let fy: f32 = y.floor();
        let xi: usize = (fx as i32 & 255) as usize;
        let yi: usize = (fy as i32 & 255) as usize;
        let xf: f32 = x - fx;
        let yf: f32 = y - fy;
        let u: f32 = noise_fade(xf);
        let v: f32 = noise_fade(yf);
        let aa: u8 = perm[perm[xi] as usize + yi];
        let ab: u8 = perm[perm[xi] as usize + yi + 1];
        let ba: u8 = perm[perm[xi + 1] as usize + yi];
        let bb: u8 = perm[perm[xi + 1] as usize + yi + 1];
        let x1: f32 = noise_lerp(grad_2d(aa, xf, yf), grad_2d(ba, xf - 1.0, yf), u);
        let x2: f32 = noise_lerp(
            grad_2d(ab, xf, yf - 1.0),
            grad_2d(bb, xf - 1.0, yf - 1.0),
            u,
        );
        noise_lerp(x1, x2, v).clamp(-1.0, 1.0)
    }

    /// Evaluates classic improved 3D Perlin gradient noise in `[-1.0, 1.0]`.
    ///
    /// # Arguments
    ///
    /// - `f32` - World X coordinate.
    /// - `f32` - World Y coordinate.
    /// - `f32` - World Z coordinate.
    ///
    /// # Returns
    ///
    /// - `f32` - Smooth deterministic 3D Perlin value bounded in `[-1.0, 1.0]`.
    #[must_use]
    pub fn perlin_3d(&self, x: f32, y: f32, z: f32) -> f32 {
        if !x.is_finite() || !y.is_finite() || !z.is_finite() {
            return 0.0;
        }
        let perm: &[u8; 512] = self.get_perm();
        let fx: f32 = x.floor();
        let fy: f32 = y.floor();
        let fz: f32 = z.floor();
        let xi: usize = (fx as i32 & 255) as usize;
        let yi: usize = (fy as i32 & 255) as usize;
        let zi: usize = (fz as i32 & 255) as usize;
        let xf: f32 = x - fx;
        let yf: f32 = y - fy;
        let zf: f32 = z - fz;
        let u: f32 = noise_fade(xf);
        let v: f32 = noise_fade(yf);
        let w: f32 = noise_fade(zf);
        let a: usize = perm[xi] as usize + yi;
        let aa: usize = perm[a] as usize + zi;
        let ab: usize = perm[a + 1] as usize + zi;
        let b: usize = perm[xi + 1] as usize + yi;
        let ba: usize = perm[b] as usize + zi;
        let bb: usize = perm[b + 1] as usize + zi;
        let x1: f32 = noise_lerp(
            grad_3d(perm[aa], xf, yf, zf),
            grad_3d(perm[ba], xf - 1.0, yf, zf),
            u,
        );
        let x2: f32 = noise_lerp(
            grad_3d(perm[ab], xf, yf - 1.0, zf),
            grad_3d(perm[bb], xf - 1.0, yf - 1.0, zf),
            u,
        );
        let y1: f32 = noise_lerp(x1, x2, v);
        let x3: f32 = noise_lerp(
            grad_3d(perm[aa + 1], xf, yf, zf - 1.0),
            grad_3d(perm[ba + 1], xf - 1.0, yf, zf - 1.0),
            u,
        );
        let x4: f32 = noise_lerp(
            grad_3d(perm[ab + 1], xf, yf - 1.0, zf - 1.0),
            grad_3d(perm[bb + 1], xf - 1.0, yf - 1.0, zf - 1.0),
            u,
        );
        let y2: f32 = noise_lerp(x3, x4, v);
        noise_lerp(y1, y2, w).clamp(-1.0, 1.0)
    }

    /// Evaluates 2D Simplex gradient noise in `[-1.0, 1.0]`.
    ///
    /// # Arguments
    ///
    /// - `f32` - World X coordinate.
    /// - `f32` - World Y coordinate.
    ///
    /// # Returns
    ///
    /// - `f32` - Isotropic 2D Simplex value bounded in `[-1.0, 1.0]`.
    #[must_use]
    pub fn simplex_2d(&self, x: f32, y: f32) -> f32 {
        if !x.is_finite() || !y.is_finite() {
            return 0.0;
        }
        let perm: &[u8; 512] = self.get_perm();
        let s: f32 = (x + y) * SIMPLEX_F2;
        let i: i32 = (x + s).floor() as i32;
        let j: i32 = (y + s).floor() as i32;
        let t: f32 = ((i + j) as f32) * SIMPLEX_G2;
        let x0: f32 = x - ((i as f32) - t);
        let y0: f32 = y - ((j as f32) - t);
        let (i1, j1): (i32, i32) = if x0 > y0 { (1, 0) } else { (0, 1) };
        let x1: f32 = x0 - (i1 as f32) + SIMPLEX_G2;
        let y1: f32 = y0 - (j1 as f32) + SIMPLEX_G2;
        let x2: f32 = x0 - 1.0 + 2.0 * SIMPLEX_G2;
        let y2: f32 = y0 - 1.0 + 2.0 * SIMPLEX_G2;
        let ii: usize = (i & 255) as usize;
        let jj: usize = (j & 255) as usize;
        let gi0: u8 = perm[ii + perm[jj] as usize];
        let gi1: u8 = perm[ii + (i1 as usize) + perm[jj + (j1 as usize)] as usize];
        let gi2: u8 = perm[ii + 1 + perm[jj + 1] as usize];
        let t0: f32 = 0.5 - x0 * x0 - y0 * y0;
        let n0: f32 = if t0 < 0.0 {
            0.0
        } else {
            let t0_sq: f32 = t0 * t0;
            t0_sq * t0_sq * grad_2d(gi0, x0, y0)
        };
        let t1: f32 = 0.5 - x1 * x1 - y1 * y1;
        let n1: f32 = if t1 < 0.0 {
            0.0
        } else {
            let t1_sq: f32 = t1 * t1;
            t1_sq * t1_sq * grad_2d(gi1, x1, y1)
        };
        let t2: f32 = 0.5 - x2 * x2 - y2 * y2;
        let n2: f32 = if t2 < 0.0 {
            0.0
        } else {
            let t2_sq: f32 = t2 * t2;
            t2_sq * t2_sq * grad_2d(gi2, x2, y2)
        };
        (70.0 * (n0 + n1 + n2)).clamp(-1.0, 1.0)
    }

    /// Evaluates 3D Simplex gradient noise in `[-1.0, 1.0]`.
    ///
    /// # Arguments
    ///
    /// - `f32` - World X coordinate.
    /// - `f32` - World Y coordinate.
    /// - `f32` - World Z coordinate.
    ///
    /// # Returns
    ///
    /// - `f32` - Isotropic 3D Simplex value bounded in `[-1.0, 1.0]`.
    #[must_use]
    pub fn simplex_3d(&self, x: f32, y: f32, z: f32) -> f32 {
        if !x.is_finite() || !y.is_finite() || !z.is_finite() {
            return 0.0;
        }
        let perm: &[u8; 512] = self.get_perm();
        let s: f32 = (x + y + z) * SIMPLEX_F3;
        let i: i32 = (x + s).floor() as i32;
        let j: i32 = (y + s).floor() as i32;
        let k: i32 = (z + s).floor() as i32;
        let t: f32 = ((i + j + k) as f32) * SIMPLEX_G3;
        let x0: f32 = x - ((i as f32) - t);
        let y0: f32 = y - ((j as f32) - t);
        let z0: f32 = z - ((k as f32) - t);
        let (i1, j1, k1, i2, j2, k2): (usize, usize, usize, usize, usize, usize) = if x0 >= y0 {
            if y0 >= z0 {
                (1, 0, 0, 1, 1, 0)
            } else if x0 >= z0 {
                (1, 0, 0, 1, 0, 1)
            } else {
                (0, 0, 1, 1, 0, 1)
            }
        } else if y0 < z0 {
            (0, 0, 1, 0, 1, 1)
        } else if x0 < z0 {
            (0, 1, 0, 0, 1, 1)
        } else {
            (0, 1, 0, 1, 1, 0)
        };
        let x1: f32 = x0 - (i1 as f32) + SIMPLEX_G3;
        let y1: f32 = y0 - (j1 as f32) + SIMPLEX_G3;
        let z1: f32 = z0 - (k1 as f32) + SIMPLEX_G3;
        let x2: f32 = x0 - (i2 as f32) + 2.0 * SIMPLEX_G3;
        let y2: f32 = y0 - (j2 as f32) + 2.0 * SIMPLEX_G3;
        let z2: f32 = z0 - (k2 as f32) + 2.0 * SIMPLEX_G3;
        let x3: f32 = x0 - 1.0 + 3.0 * SIMPLEX_G3;
        let y3: f32 = y0 - 1.0 + 3.0 * SIMPLEX_G3;
        let z3: f32 = z0 - 1.0 + 3.0 * SIMPLEX_G3;
        let ii: usize = (i & 255) as usize;
        let jj: usize = (j & 255) as usize;
        let kk: usize = (k & 255) as usize;
        let gi0: u8 = perm[ii + perm[jj + perm[kk] as usize] as usize];
        let gi1: u8 = perm[ii + i1 + perm[jj + j1 + perm[kk + k1] as usize] as usize];
        let gi2: u8 = perm[ii + i2 + perm[jj + j2 + perm[kk + k2] as usize] as usize];
        let gi3: u8 = perm[ii + 1 + perm[jj + 1 + perm[kk + 1] as usize] as usize];
        let corners: [(f32, f32, f32, u8); 4] = [
            (x0, y0, z0, gi0),
            (x1, y1, z1, gi1),
            (x2, y2, z2, gi2),
            (x3, y3, z3, gi3),
        ];
        let mut sum: f32 = 0.0;
        for &(cx, cy, cz, gi) in &corners {
            let term: f32 = 0.6 - cx * cx - cy * cy - cz * cz;
            if term > 0.0 {
                let term_sq: f32 = term * term;
                sum += term_sq * term_sq * grad_3d(gi, cx, cy, cz);
            }
        }
        (32.0 * sum).clamp(-1.0, 1.0)
    }

    /// Evaluates 2D Worley / cellular noise returning `F1`, `F2`, or `F2 - F1`.
    ///
    /// # Arguments
    ///
    /// - `f32` - World X coordinate.
    /// - `f32` - World Y coordinate.
    /// - `WorleyMetric` - Distance norm (`Euclidean`, `Manhattan`, or `Chebyshev`).
    /// - `WorleyOutput` - Feature distance selector (`F1`, `F2`, or `F2MinusF1`).
    ///
    /// # Returns
    ///
    /// - `f32` - Non-negative cellular distance value.
    #[must_use]
    pub fn worley_2d(&self, x: f32, y: f32, metric: WorleyMetric, output: WorleyOutput) -> f32 {
        if !x.is_finite() || !y.is_finite() {
            return 0.0;
        }
        let seed: u64 = self.get_seed();
        let ix: i32 = x.floor() as i32;
        let iy: i32 = y.floor() as i32;
        let mut f1: f32 = f32::INFINITY;
        let mut f2: f32 = f32::INFINITY;
        for dy in -1..=1 {
            for dx in -1..=1 {
                let cx: i32 = ix + dx;
                let cy: i32 = iy + dy;
                let (ox, oy): (f32, f32) = worley_hash_2d(cx, cy, seed);
                let dist: f32 = worley_dist_2d((cx as f32) + ox - x, (cy as f32) + oy - y, metric);
                if dist < f1 {
                    f2 = f1;
                    f1 = dist;
                } else if dist < f2 {
                    f2 = dist;
                }
            }
        }
        match output {
            WorleyOutput::F1 => f1,
            WorleyOutput::F2 => f2,
            WorleyOutput::F2MinusF1 => (f2 - f1).max(0.0),
        }
    }

    /// Evaluates 3D Worley / cellular noise returning `F1`, `F2`, or `F2 - F1`.
    ///
    /// # Arguments
    ///
    /// - `f32` - World X coordinate.
    /// - `f32` - World Y coordinate.
    /// - `f32` - World Z coordinate.
    /// - `WorleyMetric` - Distance norm.
    /// - `WorleyOutput` - Feature distance selector.
    ///
    /// # Returns
    ///
    /// - `f32` - Non-negative cellular distance value.
    #[must_use]
    pub fn worley_3d(
        &self,
        x: f32,
        y: f32,
        z: f32,
        metric: WorleyMetric,
        output: WorleyOutput,
    ) -> f32 {
        if !x.is_finite() || !y.is_finite() || !z.is_finite() {
            return 0.0;
        }
        let seed: u64 = self.get_seed();
        let ix: i32 = x.floor() as i32;
        let iy: i32 = y.floor() as i32;
        let iz: i32 = z.floor() as i32;
        let mut f1: f32 = f32::INFINITY;
        let mut f2: f32 = f32::INFINITY;
        for dz in -1..=1 {
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let cx: i32 = ix + dx;
                    let cy: i32 = iy + dy;
                    let cz: i32 = iz + dz;
                    let (ox, oy, oz): (f32, f32, f32) = worley_hash_3d(cx, cy, cz, seed);
                    let dist: f32 = worley_dist_3d(
                        (cx as f32) + ox - x,
                        (cy as f32) + oy - y,
                        (cz as f32) + oz - z,
                        metric,
                    );
                    if dist < f1 {
                        f2 = f1;
                        f1 = dist;
                    } else if dist < f2 {
                        f2 = dist;
                    }
                }
            }
        }
        match output {
            WorleyOutput::F1 => f1,
            WorleyOutput::F2 => f2,
            WorleyOutput::F2MinusF1 => (f2 - f1).max(0.0),
        }
    }

    /// Evaluates normalized 2D Fractional Brownian Motion (fBm) bounded in `[-1.0, 1.0]`.
    ///
    /// # Arguments
    ///
    /// - `f32` - World X coordinate.
    /// - `f32` - World Y coordinate.
    /// - `u32` - Number of octaves (clamped to `[1, 12]`).
    /// - `f32` - Frequency multiplier per octave (e.g. `2.0`).
    /// - `f32` - Amplitude persistence per octave (e.g. `0.5`).
    ///
    /// # Returns
    ///
    /// - `f32` - Normalized fBm scalar in `[-1.0, 1.0]`.
    #[must_use]
    pub fn fbm_2d(&self, x: f32, y: f32, octaves: u32, lacunarity: f32, gain: f32) -> f32 {
        let count: u32 = octaves.clamp(1, 12);
        let safe_lac: f32 = if lacunarity.is_finite() && lacunarity > 0.0 {
            lacunarity
        } else {
            2.0
        };
        let safe_gain: f32 = if gain.is_finite() && gain > 0.0 {
            gain
        } else {
            0.5
        };
        let mut amp: f32 = 1.0;
        let mut freq: f32 = 1.0;
        let mut sum: f32 = 0.0;
        let mut norm: f32 = 0.0;
        for _ in 0..count {
            sum += amp * self.perlin_2d(x * freq, y * freq);
            norm += amp;
            freq *= safe_lac;
            amp *= safe_gain;
        }
        if norm > 1e-6 {
            (sum / norm).clamp(-1.0, 1.0)
        } else {
            0.0
        }
    }

    /// Evaluates normalized 3D Fractional Brownian Motion (fBm) bounded in `[-1.0, 1.0]`.
    ///
    /// # Arguments
    ///
    /// - `f32` - World X coordinate.
    /// - `f32` - World Y coordinate.
    /// - `f32` - World Z coordinate.
    /// - `u32` - Number of octaves (clamped to `[1, 12]`).
    /// - `f32` - Frequency multiplier per octave.
    /// - `f32` - Amplitude persistence per octave.
    ///
    /// # Returns
    ///
    /// - `f32` - Normalized fBm scalar in `[-1.0, 1.0]`.
    #[must_use]
    pub fn fbm_3d(&self, x: f32, y: f32, z: f32, octaves: u32, lacunarity: f32, gain: f32) -> f32 {
        let count: u32 = octaves.clamp(1, 12);
        let safe_lac: f32 = if lacunarity.is_finite() && lacunarity > 0.0 {
            lacunarity
        } else {
            2.0
        };
        let safe_gain: f32 = if gain.is_finite() && gain > 0.0 {
            gain
        } else {
            0.5
        };
        let mut amp: f32 = 1.0;
        let mut freq: f32 = 1.0;
        let mut sum: f32 = 0.0;
        let mut norm: f32 = 0.0;
        for _ in 0..count {
            sum += amp * self.perlin_3d(x * freq, y * freq, z * freq);
            norm += amp;
            freq *= safe_lac;
            amp *= safe_gain;
        }
        if norm > 1e-6 {
            (sum / norm).clamp(-1.0, 1.0)
        } else {
            0.0
        }
    }

    /// Evaluates normalized 2D Ridged Multifractal noise bounded in `[0.0, 1.0]`.
    ///
    /// # Arguments
    ///
    /// - `f32` - World X coordinate.
    /// - `f32` - World Y coordinate.
    /// - `u32` - Octave count (clamped to `[1, 12]`).
    /// - `f32` - Frequency multiplier per octave.
    /// - `f32` - Amplitude gain per octave.
    ///
    /// # Returns
    ///
    /// - `f32` - Sharp mountain-ridge scalar in `[0.0, 1.0]`.
    #[must_use]
    pub fn ridged_2d(&self, x: f32, y: f32, octaves: u32, lacunarity: f32, gain: f32) -> f32 {
        let count: u32 = octaves.clamp(1, 12);
        let safe_lac: f32 = if lacunarity.is_finite() && lacunarity > 0.0 {
            lacunarity
        } else {
            2.0
        };
        let safe_gain: f32 = if gain.is_finite() && gain > 0.0 {
            gain
        } else {
            0.5
        };
        let mut amp: f32 = 1.0;
        let mut freq: f32 = 1.0;
        let mut weight: f32 = 1.0;
        let mut sum: f32 = 0.0;
        let mut norm: f32 = 0.0;
        for _ in 0..count {
            let signal_raw: f32 = 1.0 - self.simplex_2d(x * freq, y * freq).abs();
            let signal: f32 = signal_raw * signal_raw * weight;
            weight = (signal * 2.0).clamp(0.0, 1.0);
            sum += signal * amp;
            norm += amp;
            freq *= safe_lac;
            amp *= safe_gain;
        }
        if norm > 1e-6 {
            (sum / norm).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// Evaluates normalized 3D Ridged Multifractal noise bounded in `[0.0, 1.0]`.
    ///
    /// # Arguments
    ///
    /// - `f32` - World X coordinate.
    /// - `f32` - World Y coordinate.
    /// - `f32` - World Z coordinate.
    /// - `u32` - Octave count (clamped to `[1, 12]`).
    /// - `f32` - Frequency multiplier per octave.
    /// - `f32` - Amplitude gain per octave.
    ///
    /// # Returns
    ///
    /// - `f32` - Sharp 3D ridge scalar in `[0.0, 1.0]`.
    #[must_use]
    pub fn ridged_3d(
        &self,
        x: f32,
        y: f32,
        z: f32,
        octaves: u32,
        lacunarity: f32,
        gain: f32,
    ) -> f32 {
        let count: u32 = octaves.clamp(1, 12);
        let safe_lac: f32 = if lacunarity.is_finite() && lacunarity > 0.0 {
            lacunarity
        } else {
            2.0
        };
        let safe_gain: f32 = if gain.is_finite() && gain > 0.0 {
            gain
        } else {
            0.5
        };
        let mut amp: f32 = 1.0;
        let mut freq: f32 = 1.0;
        let mut weight: f32 = 1.0;
        let mut sum: f32 = 0.0;
        let mut norm: f32 = 0.0;
        for _ in 0..count {
            let signal_raw: f32 = 1.0 - self.simplex_3d(x * freq, y * freq, z * freq).abs();
            let signal: f32 = signal_raw * signal_raw * weight;
            weight = (signal * 2.0).clamp(0.0, 1.0);
            sum += signal * amp;
            norm += amp;
            freq *= safe_lac;
            amp *= safe_gain;
        }
        if norm > 1e-6 {
            (sum / norm).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// Evaluates divergence-free 2D Curl Noise `(dPsi/dy, -dPsi/dx)` for swirling flow fields.
    ///
    /// # Arguments
    ///
    /// - `f32` - World X coordinate.
    /// - `f32` - World Y coordinate.
    /// - `f32` - Central difference step size (defaults to `1e-3` when non-positive).
    ///
    /// # Returns
    ///
    /// - `Vec2` - Divergence-free 2D velocity vector.
    #[must_use]
    pub fn curl_2d(&self, x: f32, y: f32, epsilon: f32) -> Vec2 {
        let eps: f32 = if epsilon.is_finite() && epsilon > 1e-5 {
            epsilon
        } else {
            CURL_DEFAULT_EPS
        };
        let inv_2e: f32 = 0.5 / eps;
        let dpsi_dy: f32 = (self.perlin_2d(x, y + eps) - self.perlin_2d(x, y - eps)) * inv_2e;
        let dpsi_dx: f32 = (self.perlin_2d(x + eps, y) - self.perlin_2d(x - eps, y)) * inv_2e;
        Vec2::new(dpsi_dy, -dpsi_dx)
    }

    /// Evaluates divergence-free 3D Curl Noise `curl(Px, Py, Pz)` for turbulent incompressible fields.
    ///
    /// # Arguments
    ///
    /// - `f32` - World X coordinate.
    /// - `f32` - World Y coordinate.
    /// - `f32` - World Z coordinate.
    /// - `f32` - Central difference step size (defaults to `1e-3` when non-positive).
    ///
    /// # Returns
    ///
    /// - `Vec3` - Divergence-free 3D velocity vector.
    #[must_use]
    pub fn curl_3d(&self, x: f32, y: f32, z: f32, epsilon: f32) -> Vec3 {
        let eps: f32 = if epsilon.is_finite() && epsilon > 1e-5 {
            epsilon
        } else {
            CURL_DEFAULT_EPS
        };
        let inv_2e: f32 = 0.5 / eps;
        let px_dy_pos: f32 = self.perlin_3d(x, y + eps, z);
        let px_dy_neg: f32 = self.perlin_3d(x, y - eps, z);
        let px_dz_pos: f32 = self.perlin_3d(x, y, z + eps);
        let px_dz_neg: f32 = self.perlin_3d(x, y, z - eps);
        let py_x: f32 = x + 31.416;
        let py_y: f32 = y + 47.853;
        let py_z: f32 = z + 12.793;
        let py_dx_pos: f32 = self.perlin_3d(py_x + eps, py_y, py_z);
        let py_dx_neg: f32 = self.perlin_3d(py_x - eps, py_y, py_z);
        let py_dz_pos: f32 = self.perlin_3d(py_x, py_y, py_z + eps);
        let py_dz_neg: f32 = self.perlin_3d(py_x, py_y, py_z - eps);
        let pz_x: f32 = x - 19.191;
        let pz_y: f32 = y + 73.219;
        let pz_z: f32 = z - 54.321;
        let pz_dx_pos: f32 = self.perlin_3d(pz_x + eps, pz_y, pz_z);
        let pz_dx_neg: f32 = self.perlin_3d(pz_x - eps, pz_y, pz_z);
        let pz_dy_pos: f32 = self.perlin_3d(pz_x, pz_y + eps, pz_z);
        let pz_dy_neg: f32 = self.perlin_3d(pz_x, pz_y - eps, pz_z);
        let vx: f32 = ((pz_dy_pos - pz_dy_neg) - (py_dz_pos - py_dz_neg)) * inv_2e;
        let vy: f32 = ((px_dz_pos - px_dz_neg) - (pz_dx_pos - pz_dx_neg)) * inv_2e;
        let vz: f32 = ((py_dx_pos - py_dx_neg) - (px_dy_pos - px_dy_neg)) * inv_2e;
        Vec3::new(vx, vy, vz)
    }
}

/// Direction indexing and inversion helpers for `WfcDirection`.
impl WfcDirection {
    /// Returns the array index `0..4` corresponding to this direction.
    ///
    /// # Returns
    ///
    /// - `usize` - Direction slot index.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::North => 0,
            Self::East => 1,
            Self::South => 2,
            Self::West => 3,
        }
    }

    /// Returns the opposite cardinal direction (`North <-> South`, `East <-> West`).
    ///
    /// # Returns
    ///
    /// - `Self` - Opposite direction.
    #[must_use]
    pub const fn opposite(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::East => Self::West,
            Self::South => Self::North,
            Self::West => Self::East,
        }
    }

    /// Returns the signed grid offset `(dx, dy)` for stepping in this direction.
    ///
    /// # Returns
    ///
    /// - `(isize, isize)` - Neighbor offset `(dx, dy)`.
    #[must_use]
    pub const fn offset(self) -> (isize, isize) {
        match self {
            Self::North => (0, -1),
            Self::East => (1, 0),
            Self::South => (0, 1),
            Self::West => (-1, 0),
        }
    }
}

/// Bitwise domain operations for 128-bit `WfcMask`.
impl WfcMask {
    /// Returns an empty bitmask with zero enabled tiles.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty bitmask.
    pub(crate) const fn empty() -> Self {
        Self { words: [0, 0] }
    }

    /// Returns a bitmask with all tiles `0..tile_count` enabled.
    ///
    /// # Arguments
    ///
    /// - `usize` - Number of valid tiles (`<= 128`).
    ///
    /// # Returns
    ///
    /// - `Self` - Full domain mask.
    pub(crate) fn full(tile_count: usize) -> Self {
        let clamped: usize = tile_count.min(WFC_MAX_TILES);
        let lo: u64 = if clamped >= 64 {
            u64::MAX
        } else if clamped == 0 {
            0
        } else {
            (1_u64 << clamped) - 1
        };
        let hi: u64 = if clamped <= 64 {
            0
        } else if clamped >= 128 {
            u64::MAX
        } else {
            (1_u64 << (clamped - 64)) - 1
        };
        Self { words: [lo, hi] }
    }

    /// Returns a bitmask with only tile `tile_idx` enabled.
    ///
    /// # Arguments
    ///
    /// - `usize` - Tile index in `0..128`.
    ///
    /// # Returns
    ///
    /// - `Self` - Single-bit mask.
    pub(crate) fn single(tile_idx: usize) -> Self {
        if tile_idx < 64 {
            Self {
                words: [1_u64 << tile_idx, 0],
            }
        } else if tile_idx < WFC_MAX_TILES {
            Self {
                words: [0, 1_u64 << (tile_idx - 64)],
            }
        } else {
            Self::empty()
        }
    }

    /// Tests whether tile `tile_idx` is enabled in this mask.
    ///
    /// # Arguments
    ///
    /// - `usize` - Tile index.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when bit `tile_idx` is set.
    pub(crate) fn contains(self, tile_idx: usize) -> bool {
        let words: [u64; 2] = self.get_words();
        if tile_idx < 64 {
            (words[0] & (1_u64 << tile_idx)) != 0
        } else if tile_idx < WFC_MAX_TILES {
            (words[1] & (1_u64 << (tile_idx - 64))) != 0
        } else {
            false
        }
    }

    /// Returns the union `self | other`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Right-hand bitmask.
    ///
    /// # Returns
    ///
    /// - `Self` - Bitwise OR union.
    pub(crate) fn union(self, other: Self) -> Self {
        let lhs: [u64; 2] = self.get_words();
        let rhs: [u64; 2] = other.get_words();
        let w0: u64 = lhs[0] | rhs[0];
        let w1: u64 = lhs[1] | rhs[1];
        Self { words: [w0, w1] }
    }

    /// Returns the intersection `self & other`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Right-hand bitmask.
    ///
    /// # Returns
    ///
    /// - `Self` - Bitwise AND intersection.
    pub(crate) fn intersect(self, other: Self) -> Self {
        let lhs: [u64; 2] = self.get_words();
        let rhs: [u64; 2] = other.get_words();
        Self {
            words: [lhs[0] & rhs[0], lhs[1] & rhs[1]],
        }
    }

    /// Returns `self` with bit `tile_idx` cleared.
    ///
    /// # Arguments
    ///
    /// - `usize` - Tile index to clear.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated bitmask.
    pub(crate) fn without(self, tile_idx: usize) -> Self {
        let lhs: [u64; 2] = self.get_words();
        let single: [u64; 2] = Self::single(tile_idx).get_words();
        Self {
            words: [lhs[0] & !single[0], lhs[1] & !single[1]],
        }
    }

    /// Returns the number of enabled tiles in this domain mask.
    ///
    /// # Returns
    ///
    /// - `u32` - Popcount of set bits.
    pub(crate) fn count(self) -> u32 {
        let words: [u64; 2] = self.get_words();
        words[0].count_ones() + words[1].count_ones()
    }

    /// Returns the index of the lowest set tile bit, if non-empty.
    ///
    /// # Returns
    ///
    /// - `Option<usize>` - Lowest enabled tile index.
    pub(crate) fn first_tile(self) -> Option<usize> {
        let words: [u64; 2] = self.get_words();
        if words[0] != 0 {
            Some(words[0].trailing_zeros() as usize)
        } else if words[1] != 0 {
            Some(64 + words[1].trailing_zeros() as usize)
        } else {
            None
        }
    }
}

/// Rule-set construction and symmetric adjacency registration for `WfcRuleSet`.
impl WfcRuleSet {
    /// Creates an empty `WfcRuleSet` for `tile_count` tiles (clamped to `[1, 128]`), all weighted `1.0`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Number of tile types in `1..=128`.
    ///
    /// # Returns
    ///
    /// - `Self` - Rule set ready for adjacency registration.
    #[must_use]
    pub fn new(tile_count: usize) -> Self {
        let clamped: usize = tile_count.clamp(1, WFC_MAX_TILES);
        Self {
            tile_count: clamped,
            weights: vec![1.0; clamped],
            compat: vec![[WfcMask::empty(); 4]; clamped],
        }
    }

    /// Sets the relative selection weight for `tile_index` (clamped to `>= 1e-4`).
    ///
    /// # Arguments
    ///
    /// - `usize` - Tile index.
    /// - `f32` - Positive tile weight.
    pub fn set_weight(&mut self, tile_index: usize, weight: f32) {
        if tile_index < self.get_tile_count() {
            let safe: f32 = if weight.is_finite() && weight > 1e-4 {
                weight
            } else {
                1e-4
            };
            self.get_mut_weights()[tile_index] = safe;
        }
    }

    /// Allows `tile_b` to sit directly in direction `dir` from `tile_a` (and registers the symmetric opposite).
    ///
    /// # Arguments
    ///
    /// - `usize` - Source tile index.
    /// - `WfcDirection` - Cardinal direction from `tile_a` to `tile_b`.
    /// - `usize` - Neighbor tile index.
    pub fn allow_adjacency(&mut self, tile_a: usize, dir: WfcDirection, tile_b: usize) {
        let count: usize = self.get_tile_count();
        if tile_a >= count || tile_b >= count {
            return;
        }
        let d_idx: usize = dir.index();
        let opp_idx: usize = dir.opposite().index();
        let compat: &mut Vec<[WfcMask; 4]> = self.get_mut_compat();
        compat[tile_a][d_idx] = compat[tile_a][d_idx].union(WfcMask::single(tile_b));
        compat[tile_b][opp_idx] = compat[tile_b][opp_idx].union(WfcMask::single(tile_a));
    }

    /// Allows `tile_a` and `tile_b` to sit adjacent in all four cardinal directions.
    ///
    /// # Arguments
    ///
    /// - `usize` - First tile index.
    /// - `usize` - Second tile index.
    pub fn allow_all_directions(&mut self, tile_a: usize, tile_b: usize) {
        self.allow_adjacency(tile_a, WfcDirection::North, tile_b);
        self.allow_adjacency(tile_a, WfcDirection::East, tile_b);
        self.allow_adjacency(tile_a, WfcDirection::South, tile_b);
        self.allow_adjacency(tile_a, WfcDirection::West, tile_b);
    }

    /// Returns whether `tile_b` is permitted immediately in direction `dir` from `tile_a`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Source tile index.
    /// - `WfcDirection` - Cardinal direction to neighbor.
    /// - `usize` - Neighbor tile index.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if compatible.
    #[must_use]
    pub fn is_compatible(&self, tile_a: usize, dir: WfcDirection, tile_b: usize) -> bool {
        let count: usize = self.get_tile_count();
        if tile_a >= count || tile_b >= count {
            return false;
        }
        self.get_compat()[tile_a][dir.index()].contains(tile_b)
    }
}

/// Validation helpers for `WfcResult2D`.
impl WfcResult2D {
    /// Returns the collapsed tile index at `(x, y)` if inside bounds.
    ///
    /// # Arguments
    ///
    /// - `usize` - Column index.
    /// - `usize` - Row index.
    ///
    /// # Returns
    ///
    /// - `Option<usize>` - Tile index at `(x, y)`.
    #[must_use]
    pub fn tile_at(&self, x: usize, y: usize) -> Option<usize> {
        if x < self.get_width() && y < self.get_height() {
            Some(self.get_tiles()[y * self.get_width() + x])
        } else {
            None
        }
    }

    /// Verifies that every adjacent tile pair in the solved grid satisfies `rules`.
    ///
    /// # Arguments
    ///
    /// - `&WfcRuleSet` - Adjacency rule set to verify against.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when 100% of adjacent pairs are compatible.
    #[must_use]
    pub fn is_valid(&self, rules: &WfcRuleSet) -> bool {
        let width: usize = self.get_width();
        let height: usize = self.get_height();
        let tiles: &[usize] = self.get_tiles();
        if tiles.len() != width * height {
            return false;
        }
        for y in 0..height {
            for x in 0..width {
                let tile: usize = tiles[y * width + x];
                if tile >= rules.get_tile_count() {
                    return false;
                }
                if x + 1 < width {
                    let east: usize = tiles[y * width + (x + 1)];
                    if !rules.is_compatible(tile, WfcDirection::East, east) {
                        return false;
                    }
                }
                if y + 1 < height {
                    let south: usize = tiles[(y + 1) * width + x];
                    if !rules.is_compatible(tile, WfcDirection::South, south) {
                        return false;
                    }
                }
            }
        }
        true
    }
}

/// Wave Function Collapse solver with Shannon-entropy selection, propagation, and backtracking.
impl WfcSolver2D {
    /// Creates a `WfcSolver2D` from `rules` with the default backtracking budget (`4096`).
    ///
    /// # Arguments
    ///
    /// - `WfcRuleSet` - Tile weights and adjacency compatibility rules.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured WFC solver.
    #[must_use]
    pub fn new(rules: WfcRuleSet) -> Self {
        Self {
            rules,
            max_backtracks: WFC_DEFAULT_BACKTRACKS,
        }
    }

    /// Computes the Shannon entropy of a cell's candidate tile mask.
    ///
    /// # Arguments
    ///
    /// - `WfcMask` - Candidate tile bitmask.
    /// - `&[f32]` - Tile weights slice.
    ///
    /// # Returns
    ///
    /// - `f32` - Shannon entropy value `ln(sum_w) - sum(w * ln(w)) / sum_w`.
    fn shannon_entropy(mask: WfcMask, weights: &[f32]) -> f32 {
        let mut sum_w: f32 = 0.0;
        let mut sum_w_log_w: f32 = 0.0;
        for (tile_idx, &weight) in weights.iter().enumerate() {
            if mask.contains(tile_idx) {
                sum_w += weight;
                sum_w_log_w += weight * weight.ln();
            }
        }
        if sum_w <= 1e-8 {
            return 0.0;
        }
        sum_w.ln() - (sum_w_log_w / sum_w)
    }

    /// Selects a tile index from `mask` weighted by `weights` using deterministic `rng`.
    ///
    /// # Arguments
    ///
    /// - `WfcMask` - Non-empty candidate bitmask.
    /// - `&[f32]` - Tile weight slice.
    /// - `&mut DeterministicRng` - Deterministic PRNG.
    ///
    /// # Returns
    ///
    /// - `Option<usize>` - Selected tile index.
    fn pick_weighted_tile(
        mask: WfcMask,
        weights: &[f32],
        rng: &mut DeterministicRng,
    ) -> Option<usize> {
        let mut total_w: f32 = 0.0;
        let mut fallback: Option<usize> = None;
        for (tile_idx, &weight) in weights.iter().enumerate() {
            if mask.contains(tile_idx) {
                total_w += weight;
                fallback = Some(tile_idx);
            }
        }
        if total_w <= 0.0 {
            return fallback;
        }
        let mut target: f32 = rng.next_f32() * total_w;
        for (tile_idx, &weight) in weights.iter().enumerate() {
            if mask.contains(tile_idx) {
                if target <= weight {
                    return Some(tile_idx);
                }
                target -= weight;
            }
        }
        fallback
    }

    /// Propagates adjacency constraints from `prop_stack`; returns `false` on contradiction.
    ///
    /// # Arguments
    ///
    /// - `&mut [WfcMask]` - Grid of tile domain masks.
    /// - `usize` - Grid width.
    /// - `usize` - Grid height.
    /// - `&[[WfcMask; 4]]` - Compatibility table indexed by `[tile][dir]`.
    /// - `&mut Vec<usize>` - Reusable cell index propagation stack.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when consistent, `false` if any cell domain becomes empty.
    fn propagate(
        cells: &mut [WfcMask],
        width: usize,
        height: usize,
        compat: &[[WfcMask; 4]],
        prop_stack: &mut Vec<usize>,
    ) -> bool {
        let dirs: [WfcDirection; 4] = [
            WfcDirection::North,
            WfcDirection::East,
            WfcDirection::South,
            WfcDirection::West,
        ];
        while let Some(cell_idx) = prop_stack.pop() {
            let cur_mask: WfcMask = cells[cell_idx];
            if cur_mask.count() == 0 {
                return false;
            }
            let cx: isize = (cell_idx % width) as isize;
            let cy: isize = (cell_idx / width) as isize;
            for dir in dirs {
                let (dx, dy): (isize, isize) = dir.offset();
                let nx: isize = cx + dx;
                let ny: isize = cy + dy;
                let in_x: bool = nx >= 0 && nx < width as isize;
                let in_y: bool = ny >= 0 && ny < height as isize;
                if !in_x || !in_y {
                    continue;
                }
                let n_idx: usize = (ny as usize) * width + (nx as usize);
                let mut allowed: WfcMask = WfcMask::empty();
                let d_slot: usize = dir.index();
                for (tile_idx, row) in compat.iter().enumerate() {
                    if cur_mask.contains(tile_idx) {
                        allowed = allowed.union(row[d_slot]);
                    }
                }
                let prev_n: WfcMask = cells[n_idx];
                let next_n: WfcMask = prev_n.intersect(allowed);
                if next_n != prev_n {
                    if next_n.count() == 0 {
                        return false;
                    }
                    cells[n_idx] = next_n;
                    prop_stack.push(n_idx);
                }
            }
        }
        true
    }

    /// Solves a `width x height` 2D tile grid deterministically with Shannon entropy and backtracking.
    ///
    /// # Arguments
    ///
    /// - `usize` - Grid width in tiles.
    /// - `usize` - Grid height in tiles.
    /// - `u64` - Deterministic seed.
    ///
    /// # Returns
    ///
    /// - `Option<WfcResult2D>` - Valid solved grid if satisfiable within the backtrack budget.
    #[must_use]
    pub fn solve(&self, width: usize, height: usize, seed: u64) -> Option<WfcResult2D> {
        let total: usize = width.saturating_mul(height);
        if total == 0 {
            return None;
        }
        let tile_count: usize = self.get_rules().get_tile_count();
        let weights: &[f32] = self.get_rules().get_weights();
        let compat: &[[WfcMask; 4]] = self.get_rules().get_compat();
        let max_backtracks: usize = self.get_max_backtracks();
        let mut rng: DeterministicRng = DeterministicRng::new(seed);
        let mut cells: Vec<WfcMask> = vec![WfcMask::full(tile_count); total];
        let mut prop_stack: Vec<usize> = Vec::with_capacity(total);
        let mut history: Vec<WfcBacktrackFrame> = Vec::with_capacity(total);
        let mut backtracks: usize = 0;
        loop {
            let mut best_cell: Option<usize> = None;
            let mut best_entropy: f32 = f32::INFINITY;
            let mut contradiction: bool = false;
            for (idx, &mask) in cells.iter().enumerate() {
                let cnt: u32 = mask.count();
                if cnt == 0 {
                    contradiction = true;
                    break;
                }
                if cnt > 1 {
                    let jitter: f32 = rng.next_f32() * 1e-4;
                    let entropy: f32 = Self::shannon_entropy(mask, weights) + jitter;
                    if entropy < best_entropy {
                        best_entropy = entropy;
                        best_cell = Some(idx);
                    }
                }
            }
            if !contradiction {
                let Some(chosen_cell) = best_cell else {
                    let mut tiles: Vec<usize> = Vec::with_capacity(total);
                    for &mask in &cells {
                        tiles.push(mask.first_tile().unwrap_or(0));
                    }
                    return Some(WfcResult2D {
                        width,
                        height,
                        tiles,
                        backtracks,
                    });
                };
                let mask: WfcMask = cells[chosen_cell];
                let chosen_tile: usize = Self::pick_weighted_tile(mask, weights, &mut rng)?;
                let remaining: WfcMask = mask.without(chosen_tile);
                if remaining.count() > 0 {
                    history.push(WfcBacktrackFrame {
                        cells: cells.clone(),
                        cell_index: chosen_cell,
                        remaining,
                    });
                }
                cells[chosen_cell] = WfcMask::single(chosen_tile);
                prop_stack.clear();
                prop_stack.push(chosen_cell);
                if Self::propagate(&mut cells, width, height, compat, &mut prop_stack) {
                    continue;
                }
            }
            let mut recovered: bool = false;
            while let Some(frame) = history.pop() {
                if backtracks >= max_backtracks {
                    return None;
                }
                backtracks += 1;
                cells = frame.cells;
                let Some(next_tile) = Self::pick_weighted_tile(frame.remaining, weights, &mut rng)
                else {
                    continue;
                };
                let rest: WfcMask = frame.remaining.without(next_tile);
                if rest.count() > 0 {
                    history.push(WfcBacktrackFrame {
                        cells: cells.clone(),
                        cell_index: frame.cell_index,
                        remaining: rest,
                    });
                }
                cells[frame.cell_index] = WfcMask::single(next_tile);
                prop_stack.clear();
                prop_stack.push(frame.cell_index);
                if Self::propagate(&mut cells, width, height, compat, &mut prop_stack) {
                    recovered = true;
                    break;
                }
            }
            if !recovered {
                return None;
            }
        }
    }
}

/// Bridson's fast O(N) Poisson-disk sampling in 2D and 3D for `PoissonDiskSampler`.
impl PoissonDiskSampler {
    /// Generates blue-noise 2D samples inside `bounds` with exact minimum separation `min_distance`.
    ///
    /// # Arguments
    ///
    /// - `Bounds2D` - Sampling domain rectangle.
    /// - `f32` - Minimum Euclidean distance guaranteed between every sample pair.
    /// - `u64` - Deterministic RNG seed.
    ///
    /// # Returns
    ///
    /// - `Vec<Vec2>` - Well-spaced 2D sample positions.
    #[must_use]
    pub fn sample_2d(&self, bounds: Bounds2D, min_distance: f32, seed: u64) -> Vec<Vec2> {
        let size: Vec2 = bounds.size();
        if !min_distance.is_finite()
            || min_distance <= 1e-5
            || size.get_x() <= 0.0
            || size.get_y() <= 0.0
        {
            return Vec::new();
        }
        let max_attempts: usize = if self.get_max_attempts() == 0 {
            POISSON_DEFAULT_K
        } else {
            self.get_max_attempts()
        };
        let cell_size: f32 = min_distance / SQRT_2;
        let inv_cell: f32 = 1.0 / cell_size;
        let grid_w: usize = ((size.get_x() * inv_cell).ceil() as usize).max(1);
        let grid_h: usize = ((size.get_y() * inv_cell).ceil() as usize).max(1);
        let mut grid: Vec<usize> = vec![usize::MAX; grid_w * grid_h];
        let mut points: Vec<Vec2> = Vec::with_capacity((grid_w * grid_h) / 2);
        let mut active: Vec<usize> = Vec::with_capacity(64);
        let mut rng: DeterministicRng = DeterministicRng::new(seed);
        let mn: Vec2 = bounds.get_min();
        let first: Vec2 = Vec2::new(
            rng.next_range_f32(mn.get_x(), bounds.get_max().get_x()),
            rng.next_range_f32(mn.get_y(), bounds.get_max().get_y()),
        );
        let f_gx: usize =
            (((first.get_x() - mn.get_x()) * inv_cell).floor() as usize).min(grid_w - 1);
        let f_gy: usize =
            (((first.get_y() - mn.get_y()) * inv_cell).floor() as usize).min(grid_h - 1);
        points.push(first);
        grid[f_gy * grid_w + f_gx] = 0;
        active.push(0);
        let min_dist_sq: f32 = min_distance * min_distance;
        while !active.is_empty() {
            let act_slot: usize = rng.next_range_usize(0, active.len());
            let base: Vec2 = points[active[act_slot]];
            let mut accepted: bool = false;
            for _ in 0..max_attempts {
                let rad: f32 = min_distance * (1.0 + 3.0 * rng.next_f32()).sqrt();
                let angle: f32 = rng.next_f32() * TAU;
                let cand: Vec2 = Vec2::new(
                    base.get_x() + rad * angle.cos(),
                    base.get_y() + rad * angle.sin(),
                );
                if !bounds.contains_point(cand) {
                    continue;
                }
                let gx: isize = (((cand.get_x() - mn.get_x()) * inv_cell).floor() as isize)
                    .clamp(0, (grid_w as isize) - 1);
                let gy: isize = (((cand.get_y() - mn.get_y()) * inv_cell).floor() as isize)
                    .clamp(0, (grid_h as isize) - 1);
                let mut valid: bool = true;
                let y0: usize = (gy - 2).max(0) as usize;
                let y1: usize = (gy + 2).min((grid_h as isize) - 1) as usize;
                let x0: usize = (gx - 2).max(0) as usize;
                let x1: usize = (gx + 2).min((grid_w as isize) - 1) as usize;
                for ny in y0..=y1 {
                    for nx in x0..=x1 {
                        let existing_idx: usize = grid[ny * grid_w + nx];
                        if existing_idx != usize::MAX {
                            let existing: Vec2 = points[existing_idx];
                            let dx: f32 = cand.get_x() - existing.get_x();
                            let dy: f32 = cand.get_y() - existing.get_y();
                            if dx * dx + dy * dy < min_dist_sq {
                                valid = false;
                                break;
                            }
                        }
                    }
                    if !valid {
                        break;
                    }
                }
                if valid {
                    let new_idx: usize = points.len();
                    points.push(cand);
                    grid[(gy as usize) * grid_w + (gx as usize)] = new_idx;
                    active.push(new_idx);
                    accepted = true;
                    break;
                }
            }
            if !accepted {
                let _: usize = active.swap_remove(act_slot);
            }
        }
        points
    }

    /// Generates blue-noise 3D samples inside `bounds` with exact minimum separation `min_distance`.
    ///
    /// # Arguments
    ///
    /// - `AxisAlignedBox3D` - Sampling volume bounds.
    /// - `f32` - Minimum Euclidean 3D distance guaranteed between every sample pair.
    /// - `u64` - Deterministic RNG seed.
    ///
    /// # Returns
    ///
    /// - `Vec<Vec3>` - Well-spaced 3D sample positions.
    #[must_use]
    pub fn sample_3d(&self, bounds: AxisAlignedBox3D, min_distance: f32, seed: u64) -> Vec<Vec3> {
        let mn: Vec3 = bounds.get_min();
        let mx: Vec3 = bounds.get_max();
        let ext: Vec3 = mx.sub(mn);
        if !min_distance.is_finite()
            || min_distance <= 1e-5
            || ext.get_x() <= 0.0
            || ext.get_y() <= 0.0
            || ext.get_z() <= 0.0
        {
            return Vec::new();
        }
        let max_attempts: usize = if self.get_max_attempts() == 0 {
            POISSON_DEFAULT_K
        } else {
            self.get_max_attempts()
        };
        let cell_size: f32 = min_distance / 3.0_f32.sqrt();
        let inv_cell: f32 = 1.0 / cell_size;
        let grid_w: usize = ((ext.get_x() * inv_cell).ceil() as usize).max(1);
        let grid_h: usize = ((ext.get_y() * inv_cell).ceil() as usize).max(1);
        let grid_d: usize = ((ext.get_z() * inv_cell).ceil() as usize).max(1);
        let mut grid: Vec<usize> = vec![usize::MAX; grid_w * grid_h * grid_d];
        let mut points: Vec<Vec3> = Vec::with_capacity(64);
        let mut active: Vec<usize> = Vec::with_capacity(64);
        let mut rng: DeterministicRng = DeterministicRng::new(seed);
        let first: Vec3 = Vec3::new(
            rng.next_range_f32(mn.get_x(), mx.get_x()),
            rng.next_range_f32(mn.get_y(), mx.get_y()),
            rng.next_range_f32(mn.get_z(), mx.get_z()),
        );
        let fgx: usize =
            (((first.get_x() - mn.get_x()) * inv_cell).floor() as usize).min(grid_w - 1);
        let fgy: usize =
            (((first.get_y() - mn.get_y()) * inv_cell).floor() as usize).min(grid_h - 1);
        let fgz: usize =
            (((first.get_z() - mn.get_z()) * inv_cell).floor() as usize).min(grid_d - 1);
        points.push(first);
        grid[(fgz * grid_h + fgy) * grid_w + fgx] = 0;
        active.push(0);
        let min_dist_sq: f32 = min_distance * min_distance;
        while !active.is_empty() {
            let act_slot: usize = rng.next_range_usize(0, active.len());
            let base: Vec3 = points[active[act_slot]];
            let mut accepted: bool = false;
            for _ in 0..max_attempts {
                let rad: f32 = min_distance * (1.0 + 7.0 * rng.next_f32()).cbrt();
                let z_dir: f32 = 2.0 * rng.next_f32() - 1.0;
                let phi: f32 = rng.next_f32() * TAU;
                let xy_ring: f32 = (1.0 - z_dir * z_dir).max(0.0).sqrt();
                let cand: Vec3 = Vec3::new(
                    base.get_x() + rad * xy_ring * phi.cos(),
                    base.get_y() + rad * xy_ring * phi.sin(),
                    base.get_z() + rad * z_dir,
                );
                if cand.get_x() < mn.get_x()
                    || cand.get_x() > mx.get_x()
                    || cand.get_y() < mn.get_y()
                    || cand.get_y() > mx.get_y()
                    || cand.get_z() < mn.get_z()
                    || cand.get_z() > mx.get_z()
                {
                    continue;
                }
                let gx: isize = (((cand.get_x() - mn.get_x()) * inv_cell).floor() as isize)
                    .clamp(0, (grid_w as isize) - 1);
                let gy: isize = (((cand.get_y() - mn.get_y()) * inv_cell).floor() as isize)
                    .clamp(0, (grid_h as isize) - 1);
                let gz: isize = (((cand.get_z() - mn.get_z()) * inv_cell).floor() as isize)
                    .clamp(0, (grid_d as isize) - 1);
                let mut valid: bool = true;
                let z0: usize = (gz - 2).max(0) as usize;
                let z1: usize = (gz + 2).min((grid_d as isize) - 1) as usize;
                let y0: usize = (gy - 2).max(0) as usize;
                let y1: usize = (gy + 2).min((grid_h as isize) - 1) as usize;
                let x0: usize = (gx - 2).max(0) as usize;
                let x1: usize = (gx + 2).min((grid_w as isize) - 1) as usize;
                for nz in z0..=z1 {
                    for ny in y0..=y1 {
                        for nx in x0..=x1 {
                            let existing_idx: usize = grid[(nz * grid_h + ny) * grid_w + nx];
                            if existing_idx != usize::MAX
                                && cand.sub(points[existing_idx]).length_sq() < min_dist_sq
                            {
                                valid = false;
                                break;
                            }
                        }
                        if !valid {
                            break;
                        }
                    }
                    if !valid {
                        break;
                    }
                }
                if valid {
                    let new_idx: usize = points.len();
                    points.push(cand);
                    grid[((gz as usize) * grid_h + (gy as usize)) * grid_w + (gx as usize)] =
                        new_idx;
                    active.push(new_idx);
                    accepted = true;
                    break;
                }
            }
            if !accepted {
                let _: usize = active.swap_remove(act_slot);
            }
        }
        points
    }
}

/// Default configuration for `BspDungeonConfig`.
impl Default for BspDungeonConfig {
    /// Returns a balanced 64x64 dungeon layout configuration.
    ///
    /// # Returns
    ///
    /// - `Self` - Default BSP dungeon parameters.
    fn default() -> Self {
        Self {
            width: 64,
            height: 64,
            min_leaf_size: 10,
            max_leaf_size: 20,
            min_room_size: 4,
            room_padding: 1,
            corridor_width: 1,
        }
    }
}

/// Geometric helpers for `BspRoomRect`.
impl BspRoomRect {
    /// Returns the integer center coordinate of this room.
    ///
    /// # Returns
    ///
    /// - `GridCoord` - Center tile inside the room.
    #[must_use]
    pub fn center(&self) -> GridCoord {
        GridCoord::new(
            self.get_x() + self.get_width() / 2,
            self.get_y() + self.get_height() / 2,
        )
    }

    /// Tests whether `(tx, ty)` lies strictly inside this room's floor area.
    ///
    /// # Arguments
    ///
    /// - `usize` - Tile X coordinate.
    /// - `usize` - Tile Y coordinate.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `(tx, ty)` belongs to this room.
    #[must_use]
    pub fn contains(&self, tx: usize, ty: usize) -> bool {
        tx >= self.get_x()
            && tx < self.get_x() + self.get_width()
            && ty >= self.get_y()
            && ty < self.get_y() + self.get_height()
    }
}

/// Tile query helpers for `BspDungeonMap`.
impl BspDungeonMap {
    /// Returns the semantic tile at `(x, y)` (`Wall` if out of bounds).
    ///
    /// # Arguments
    ///
    /// - `usize` - Column index.
    /// - `usize` - Row index.
    ///
    /// # Returns
    ///
    /// - `BspTileKind` - Tile classification.
    #[must_use]
    pub fn tile_at(&self, x: usize, y: usize) -> BspTileKind {
        if x < self.get_width() && y < self.get_height() {
            self.get_tiles()[y * self.get_width() + x]
        } else {
            BspTileKind::Wall
        }
    }

    /// Returns whether `(x, y)` is a walkable floor, corridor, or doorway tile.
    ///
    /// # Arguments
    ///
    /// - `usize` - Column index.
    /// - `usize` - Row index.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when walkable.
    #[must_use]
    pub fn is_walkable(&self, x: usize, y: usize) -> bool {
        self.tile_at(x, y) != BspTileKind::Wall
    }
}

/// Binary Space Partitioning procedural room, corridor, and doorway generator for `BspDungeonGenerator`.
impl BspDungeonGenerator {
    /// Recursively splits `node_idx` into child BSP partitions when larger than limits.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<BspLeafNode>` - BSP node arena.
    /// - `usize` - Active node index to split.
    /// - `BspDungeonConfig` - Partition sizing rules.
    /// - `&mut DeterministicRng` - Deterministic PRNG.
    fn split_node(
        nodes: &mut Vec<BspLeafNode>,
        node_idx: usize,
        cfg: BspDungeonConfig,
        rng: &mut DeterministicRng,
    ) {
        let min_leaf: usize = cfg
            .get_min_leaf_size()
            .max(cfg.get_min_room_size() + cfg.get_room_padding() * 2);
        let max_leaf: usize = cfg.get_max_leaf_size().max(min_leaf * 2);
        let w: usize = nodes[node_idx].width;
        let h: usize = nodes[node_idx].height;
        let can_split_h: bool = h >= min_leaf * 2;
        let can_split_v: bool = w >= min_leaf * 2;
        if !can_split_h && !can_split_v {
            return;
        }
        let must_split: bool = w > max_leaf || h > max_leaf;
        if !must_split && rng.next_f32() < 0.2 {
            return;
        }
        let split_horizontal: bool = if can_split_h && can_split_v {
            if (w as f32) > (h as f32) * 1.25 {
                false
            } else if (h as f32) > (w as f32) * 1.25 {
                true
            } else {
                rng.next_f32() < 0.5
            }
        } else {
            can_split_h
        };
        let nx: usize = nodes[node_idx].x;
        let ny: usize = nodes[node_idx].y;
        let (left_node, right_node): (BspLeafNode, BspLeafNode) = if split_horizontal {
            let split: usize = rng.next_range_usize(min_leaf, h - min_leaf + 1);
            (
                BspLeafNode {
                    x: nx,
                    y: ny,
                    width: w,
                    height: split,
                    left: usize::MAX,
                    right: usize::MAX,
                    room_index: usize::MAX,
                },
                BspLeafNode {
                    x: nx,
                    y: ny + split,
                    width: w,
                    height: h - split,
                    left: usize::MAX,
                    right: usize::MAX,
                    room_index: usize::MAX,
                },
            )
        } else {
            let split: usize = rng.next_range_usize(min_leaf, w - min_leaf + 1);
            (
                BspLeafNode {
                    x: nx,
                    y: ny,
                    width: split,
                    height: h,
                    left: usize::MAX,
                    right: usize::MAX,
                    room_index: usize::MAX,
                },
                BspLeafNode {
                    x: nx + split,
                    y: ny,
                    width: w - split,
                    height: h,
                    left: usize::MAX,
                    right: usize::MAX,
                    room_index: usize::MAX,
                },
            )
        };
        let left_idx: usize = nodes.len();
        nodes.push(left_node);
        let right_idx: usize = nodes.len();
        nodes.push(right_node);
        nodes[node_idx].left = left_idx;
        nodes[node_idx].right = right_idx;
        Self::split_node(nodes, left_idx, cfg, rng);
        Self::split_node(nodes, right_idx, cfg, rng);
    }

    /// Collects all carved room indices beneath BSP subtree `node_idx`.
    ///
    /// # Arguments
    ///
    /// - `&[BspLeafNode]` - BSP node arena slice.
    /// - `usize` - Subtree root index.
    /// - `&mut Vec<usize>` - Output room index accumulator.
    fn collect_subtree_rooms(nodes: &[BspLeafNode], node_idx: usize, out: &mut Vec<usize>) {
        let node: &BspLeafNode = &nodes[node_idx];
        if node.room_index != usize::MAX {
            out.push(node.room_index);
            return;
        }
        if node.left != usize::MAX {
            Self::collect_subtree_rooms(nodes, node.left, out);
        }
        if node.right != usize::MAX {
            Self::collect_subtree_rooms(nodes, node.right, out);
        }
    }

    /// Carves an orthogonal corridor segment onto `tiles` without overwriting interior room floors.
    ///
    /// # Arguments
    ///
    /// - `&mut [BspTileKind]` - Row-major tile buffer.
    /// - `usize` - Grid width.
    /// - `usize` - Grid height.
    /// - `GridCoord` - Segment start tile.
    /// - `GridCoord` - Segment end tile.
    /// - `usize` - Corridor tile width.
    fn carve_segment(
        tiles: &mut [BspTileKind],
        width: usize,
        height: usize,
        start: GridCoord,
        end: GridCoord,
        corridor_width: usize,
    ) {
        let half: isize = (corridor_width.max(1) / 2) as isize;
        let span: isize = corridor_width.max(1) as isize;
        let x0: usize = start.get_x().min(end.get_x());
        let x1: usize = start.get_x().max(end.get_x());
        let y0: usize = start.get_y().min(end.get_y());
        let y1: usize = start.get_y().max(end.get_y());
        for ty in y0..=y1 {
            for tx in x0..=x1 {
                for dy in 0..span {
                    for dx in 0..span {
                        let px: isize = (tx as isize) + dx - half;
                        let py: isize = (ty as isize) + dy - half;
                        if px >= 1
                            && py >= 1
                            && px < (width as isize) - 1
                            && py < (height as isize) - 1
                        {
                            let idx: usize = (py as usize) * width + (px as usize);
                            if tiles[idx] == BspTileKind::Wall {
                                tiles[idx] = BspTileKind::Corridor;
                            }
                        }
                    }
                }
            }
        }
    }

    /// Generates a fully connected procedural BSP dungeon with rooms, corridors, and doorways.
    ///
    /// # Arguments
    ///
    /// - `u64` - Deterministic generation seed.
    ///
    /// # Returns
    ///
    /// - `BspDungeonMap` - Generated dungeon layout with guaranteed room-to-room connectivity.
    #[must_use]
    pub fn generate(&self, seed: u64) -> BspDungeonMap {
        let cfg: BspDungeonConfig = self.get_config();
        let width: usize = cfg.get_width().max(8);
        let height: usize = cfg.get_height().max(8);
        let pad: usize = cfg.get_room_padding().max(1);
        let min_room: usize = cfg.get_min_room_size().max(2);
        let corr_w: usize = cfg.get_corridor_width().max(1);
        let mut rng: DeterministicRng = DeterministicRng::new(seed);
        let mut nodes: Vec<BspLeafNode> = vec![BspLeafNode {
            x: 1,
            y: 1,
            width: width - 2,
            height: height - 2,
            left: usize::MAX,
            right: usize::MAX,
            room_index: usize::MAX,
        }];
        Self::split_node(&mut nodes, 0, cfg, &mut rng);
        let mut tiles: Vec<BspTileKind> = vec![BspTileKind::Wall; width * height];
        let mut rooms: Vec<BspRoomRect> = Vec::new();
        for node in &mut nodes {
            if node.left != usize::MAX || node.right != usize::MAX {
                continue;
            }
            let max_rw: usize = node
                .width
                .saturating_sub(pad * 2)
                .max(min_room)
                .min(node.width);
            let max_rh: usize = node
                .height
                .saturating_sub(pad * 2)
                .max(min_room)
                .min(node.height);
            let min_rw: usize = min_room.min(max_rw);
            let min_rh: usize = min_room.min(max_rh);
            let rw: usize = rng.next_range_usize(min_rw, max_rw + 1).max(1);
            let rh: usize = rng.next_range_usize(min_rh, max_rh + 1).max(1);
            let max_ox: usize = node.width.saturating_sub(rw);
            let max_oy: usize = node.height.saturating_sub(rh);
            let ox: usize = rng.next_range_usize(0, max_ox + 1);
            let oy: usize = rng.next_range_usize(0, max_oy + 1);
            let room: BspRoomRect = BspRoomRect::new(node.x + ox, node.y + oy, rw, rh);
            let room_idx: usize = rooms.len();
            rooms.push(room);
            node.room_index = room_idx;
            for ry in room.get_y()..(room.get_y() + room.get_height()) {
                for rx in room.get_x()..(room.get_x() + room.get_width()) {
                    if rx < width && ry < height {
                        tiles[ry * width + rx] = BspTileKind::Floor;
                    }
                }
            }
        }
        let mut corridors: Vec<BspCorridorSegment> = Vec::new();
        let mut left_rooms: Vec<usize> = Vec::new();
        let mut right_rooms: Vec<usize> = Vec::new();
        for node_idx in (0..nodes.len()).rev() {
            let left: usize = nodes[node_idx].left;
            let right: usize = nodes[node_idx].right;
            if left == usize::MAX || right == usize::MAX {
                continue;
            }
            left_rooms.clear();
            right_rooms.clear();
            Self::collect_subtree_rooms(&nodes, left, &mut left_rooms);
            Self::collect_subtree_rooms(&nodes, right, &mut right_rooms);
            if left_rooms.is_empty() || right_rooms.is_empty() {
                continue;
            }
            let mut best_pair: (usize, usize) = (left_rooms[0], right_rooms[0]);
            let mut best_dist: usize = usize::MAX;
            for &lr in &left_rooms {
                let lc: GridCoord = rooms[lr].center();
                for &rr in &right_rooms {
                    let rc: GridCoord = rooms[rr].center();
                    let d: usize =
                        lc.get_x().abs_diff(rc.get_x()) + lc.get_y().abs_diff(rc.get_y());
                    if d < best_dist {
                        best_dist = d;
                        best_pair = (lr, rr);
                    }
                }
            }
            let c_a: GridCoord = rooms[best_pair.0].center();
            let c_b: GridCoord = rooms[best_pair.1].center();
            let elbow: GridCoord = if rng.next_f32() < 0.5 {
                GridCoord::new(c_b.get_x(), c_a.get_y())
            } else {
                GridCoord::new(c_a.get_x(), c_b.get_y())
            };
            Self::carve_segment(&mut tiles, width, height, c_a, elbow, corr_w);
            Self::carve_segment(&mut tiles, width, height, elbow, c_b, corr_w);
            corridors.push(BspCorridorSegment::new(c_a, elbow, corr_w));
            corridors.push(BspCorridorSegment::new(elbow, c_b, corr_w));
        }
        let mut doors: Vec<BspDoorway> = Vec::new();
        let dirs: [(isize, isize); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        for y in 1..(height - 1) {
            for x in 1..(width - 1) {
                if tiles[y * width + x] != BspTileKind::Corridor {
                    continue;
                }
                let mut touched_room: Option<usize> = None;
                for &(dx, dy) in &dirs {
                    let nx: usize = ((x as isize) + dx) as usize;
                    let ny: usize = ((y as isize) + dy) as usize;
                    if tiles[ny * width + nx] == BspTileKind::Floor {
                        for (r_idx, room) in rooms.iter().enumerate() {
                            if room.contains(nx, ny) {
                                touched_room = Some(r_idx);
                                break;
                            }
                        }
                    }
                    if touched_room.is_some() {
                        break;
                    }
                }
                if let Some(r_idx) = touched_room {
                    tiles[y * width + x] = BspTileKind::Door;
                    doors.push(BspDoorway::new(GridCoord::new(x, y), r_idx));
                }
            }
        }
        BspDungeonMap {
            width,
            height,
            tiles,
            rooms,
            corridors,
            doors,
        }
    }
}
