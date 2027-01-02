use super::*;

/// Enumeration and string helpers for `DesignScheme`.
impl DesignScheme {
    /// Returns all 17 built-in design schemes in canonical order.
    ///
    /// # Returns
    ///
    /// - `[Self; 17]` - Complete array of supported design schemes.
    #[must_use]
    pub const fn all() -> [Self; 17] {
        [
            Self::Shadcn,
            Self::Cupertino,
            Self::Material,
            Self::Fluent,
            Self::AntDesign,
            Self::Bootstrap,
            Self::DaisyUi,
            Self::Geist,
            Self::HeroUi,
            Self::Linear,
            Self::Mantine,
            Self::Monochrome,
            Self::Notion,
            Self::Park,
            Self::Radix,
            Self::Stripe,
            Self::Supabase,
        ]
    }

    /// Returns the canonical lowercase identifier for this design scheme.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Design scheme variant.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Scheme identifier string.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match *self {
            Self::Shadcn => SCHEME_NAME_SHADCN,
            Self::Cupertino => SCHEME_NAME_CUPERTINO,
            Self::Material => SCHEME_NAME_MATERIAL,
            Self::Fluent => SCHEME_NAME_FLUENT,
            Self::AntDesign => SCHEME_NAME_ANTDESIGN,
            Self::Bootstrap => SCHEME_NAME_BOOTSTRAP,
            Self::DaisyUi => SCHEME_NAME_DAISYUI,
            Self::Geist => SCHEME_NAME_GEIST,
            Self::HeroUi => SCHEME_NAME_HEROUI,
            Self::Linear => SCHEME_NAME_LINEAR,
            Self::Mantine => SCHEME_NAME_MANTINE,
            Self::Monochrome => SCHEME_NAME_MONOCHROME,
            Self::Notion => SCHEME_NAME_NOTION,
            Self::Park => SCHEME_NAME_PARK,
            Self::Radix => SCHEME_NAME_RADIX,
            Self::Stripe => SCHEME_NAME_STRIPE,
            Self::Supabase => SCHEME_NAME_SUPABASE,
            Self::Custom(_) => SCHEME_NAME_CUSTOM,
        }
    }

    /// Returns the human-readable display title for this design scheme shown in theme selectors.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Design scheme variant.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Clean human-readable scheme label.
    #[must_use]
    pub const fn display_label(&self) -> &'static str {
        match *self {
            Self::Shadcn => "Shadcn",
            Self::Cupertino => "Cupertino",
            Self::Material => "Material",
            Self::Fluent => "Fluent",
            Self::AntDesign => "Ant Design",
            Self::Bootstrap => "Bootstrap",
            Self::DaisyUi => "DaisyUI",
            Self::Geist => "Geist",
            Self::HeroUi => "HeroUI",
            Self::Linear => "Linear",
            Self::Mantine => "Mantine",
            Self::Monochrome => "Monochrome",
            Self::Notion => "Notion",
            Self::Park => "Park UI",
            Self::Radix => "Radix",
            Self::Stripe => "Stripe",
            Self::Supabase => "Supabase",
            Self::Custom(_) => SCHEME_LABEL_CUSTOM,
        }
    }

    /// Returns the canonical persistence identifier string, encoding `Custom(id)` as `"custom:<id>"`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Design scheme variant.
    ///
    /// # Returns
    ///
    /// - `Cow<'static, str>` - Borrowed built-in identifier or owned `"custom:<id>"` string.
    #[must_use]
    pub fn persisted_id(&self) -> Cow<'static, str> {
        match *self {
            Self::Custom(id) => Cow::Owned(format!("{SCHEME_CUSTOM_PREFIX}{id}")),
            other => Cow::Borrowed(other.as_str()),
        }
    }

    /// Registers a new `CustomDesignScheme` in the thread-safe global registry and returns its `DesignScheme::Custom(id)` handle.
    ///
    /// # Arguments
    ///
    /// - `CustomDesignScheme` - Custom Light/Dark palette and geometry bundle.
    ///
    /// # Returns
    ///
    /// - `Self` - Newly allocated `DesignScheme::Custom(id)` handle.
    #[must_use]
    pub fn register_custom(spec: CustomDesignScheme) -> Self {
        let lock: &RwLock<CustomSchemeRegistry> =
            CUSTOM_DESIGN_SCHEMES.get_or_init(|| RwLock::new(CustomSchemeRegistry::default()));
        #[cfg(target_arch = "wasm32")]
        let Ok(mut guard) = lock.try_write() else {
            return Self::Custom(1);
        };
        #[cfg(not(target_arch = "wasm32"))]
        let Ok(mut guard) = lock.write() else {
            return Self::Custom(1);
        };
        let mut candidate: u16 = guard.get_next_id().saturating_add(1);
        if candidate == 0 || candidate > SCHEME_CUSTOM_MAX_ID {
            candidate = 1;
        }
        while guard.get_entries().contains_key(&candidate) && candidate < SCHEME_CUSTOM_MAX_ID {
            candidate += 1;
        }
        let _: &mut CustomSchemeRegistry = guard.set_next_id(candidate);
        let _: Option<CustomDesignScheme> = guard.get_mut_entries().insert(candidate, spec);
        Self::Custom(candidate)
    }

    /// Replaces the `CustomDesignScheme` registered under `id` if it already exists.
    ///
    /// # Arguments
    ///
    /// - `u16` - Registered custom design scheme identifier.
    /// - `CustomDesignScheme` - Replacement Light/Dark palette and geometry bundle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `id` existed and was updated; `false` otherwise.
    pub fn update_custom(id: u16, spec: CustomDesignScheme) -> bool {
        let Some(lock) = CUSTOM_DESIGN_SCHEMES.get() else {
            return false;
        };
        #[cfg(target_arch = "wasm32")]
        let Ok(mut guard) = lock.try_write() else {
            return false;
        };
        #[cfg(not(target_arch = "wasm32"))]
        let Ok(mut guard) = lock.write() else {
            return false;
        };
        if let Some(slot) = guard.get_mut_entries().get_mut(&id) {
            *slot = spec;
            true
        } else {
            false
        }
    }

    /// Looks up a previously registered `CustomDesignScheme` by its runtime identifier.
    ///
    /// # Arguments
    ///
    /// - `u16` - Custom design scheme identifier.
    ///
    /// # Returns
    ///
    /// - `Option<CustomDesignScheme>` - Cloned custom scheme specification when registered.
    #[must_use]
    pub fn custom_spec(id: u16) -> Option<CustomDesignScheme> {
        let lock: &RwLock<CustomSchemeRegistry> = CUSTOM_DESIGN_SCHEMES.get()?;
        #[cfg(target_arch = "wasm32")]
        let guard: RwLockReadGuard<'_, CustomSchemeRegistry> = lock.try_read().ok()?;
        #[cfg(not(target_arch = "wasm32"))]
        let guard: RwLockReadGuard<'_, CustomSchemeRegistry> = lock.read().ok()?;
        guard.get_entries().get(&id).cloned()
    }

    /// Resolves a `DesignScheme` from its canonical lowercase identifier (case-insensitive, whitespace-trimmed).
    ///
    /// # Arguments
    ///
    /// - `&str` - Serialized scheme identifier such as `"shadcn"`, `"cupertino"`, or `"custom:1"`.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Matching design scheme when recognized; `None` otherwise.
    #[must_use]
    pub fn from_str_id(raw: &str) -> Option<Self> {
        let normalized: String = raw.trim().to_ascii_lowercase();
        if let Some(id_str) = normalized.strip_prefix(SCHEME_CUSTOM_PREFIX) {
            return id_str.parse::<u16>().ok().map(Self::Custom);
        }
        Self::all()
            .into_iter()
            .find(|scheme: &Self| scheme.as_str() == normalized.as_str())
    }

    /// Constructs the compact `ThemeKey` pairing this design scheme with `mode`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Target design scheme.
    /// - `ThemeMode` - Light or Dark appearance mode.
    ///
    /// # Returns
    ///
    /// - `ThemeKey` - Compact 2-byte lookup key.
    #[must_use]
    pub const fn theme_key(self, mode: ThemeMode) -> ThemeKey {
        ThemeKey::new(self, mode)
    }
}
