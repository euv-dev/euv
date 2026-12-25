use super::*;

/// Built-in and custom sound cue categories dispatched by `AudioBus`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum SoundCue {
    /// Weapon fire or laser pulse.
    Laser,
    /// Impact explosion or enemy destroyed.
    Explosion,
    /// Collectible pickup or score increment.
    Pickup,
    /// Elastic physics bounce or wall hit.
    Bounce,
    /// Player jump or dash impulse.
    Dash,
    /// UI interaction click inside game HUD.
    UiClick,
    /// Sequential gearbox clutch snap and brief exhaust blip during 3D racing shifts.
    GearShift,
    /// High-RPM exhaust overrun crackle and pop on throttle lift or upshift.
    ExhaustBackfire,
    /// Turbocharger spool-up whine and nitrous boost ignition whoosh.
    TurboBoost,
    /// Short sharp tire/pad brake bite during hard deceleration.
    BrakeScreech,
    /// Heavy chassis thud and metallic crunch on barrier or curb impact.
    CarCollision,
    /// Crisp ascending dual-tone harmonic chime on lap or sector checkpoint.
    Checkpoint,
    /// Bubble-modulated liquid splash triggered by wave impulse or heavy stir.
    WaterSplash,
    /// Upward-chirped resonant water droplet plink triggered by ripples or bubbles.
    WaterDroplet,
    /// Bandpass liquid slosh swish triggered by rapid vessel tilt acceleration.
    WaterSlosh,
    /// Ascending harmonic combo chime scaled in pitch by active streak or wave.
    ComboChime,
    /// Three-note major fanfare arpeggio played when clearing an arcade wave.
    WaveClear,
    /// Descending minor cadence played on round defeat or game over.
    GameOver,
    /// Bright triumphant major fanfare played on stage victory.
    Victory,
    /// Application-defined custom sound identifier.
    Custom(u32),
}

/// Procedural oscillator waveform synthesized by [`ToneCommand`] and [`AudioBus::play_tone`].
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum ToneWave {
    /// Smooth pure sine oscillator.
    #[default]
    Sine,
    /// Retro chiptune square wave oscillator.
    Square,
    /// Soft hollow triangle wave oscillator.
    Triangle,
    /// Bright harmonic sawtooth wave oscillator.
    Saw,
}
