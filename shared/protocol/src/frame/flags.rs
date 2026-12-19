//! Envelope flag bits.

/// Bit flags stored in the envelope header.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Flags(u8);

impl Flags {
    pub const KEYFRAME: u8 = 1 << 0;
    pub const STALE: u8 = 1 << 1;
    pub const PRIVACY_APPLIED: u8 = 1 << 2;

    pub const fn empty() -> Self {
        Self(0)
    }

    pub const fn from_bits(bits: u8) -> Self {
        Self(bits)
    }

    pub const fn bits(self) -> u8 {
        self.0
    }

    pub const fn contains(self, mask: u8) -> bool {
        self.0 & mask == mask
    }

    pub const fn with(self, mask: u8) -> Self {
        Self(self.0 | mask)
    }

    pub const fn is_keyframe(self) -> bool {
        self.contains(Self::KEYFRAME)
    }

    pub const fn is_stale(self) -> bool {
        self.contains(Self::STALE)
    }

    pub const fn privacy_applied(self) -> bool {
        self.contains(Self::PRIVACY_APPLIED)
    }
}
