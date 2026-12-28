use std::fmt;

/// An integer type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum IntType {
    /// `int8`
    I8,
    /// `int16`
    I16,
    /// `int32`, also written `int`.
    I32,
    /// `int64`
    I64,
    /// `uint8`
    U8,
    /// `uint16`
    U16,
    /// `uint32`, also written `uint`.
    U32,
    /// `uint64`
    U64,
}

impl IntType {
    /// Every integer type.
    pub const ALL: [Self; 8] = [
        Self::I8,
        Self::I16,
        Self::I32,
        Self::I64,
        Self::U8,
        Self::U16,
        Self::U32,
        Self::U64,
    ];
    /// The type of an integer literal without a suffix.
    pub const DEFAULT: Self = Self::I32;

    /// Returns the number of bits of the type.
    pub fn bits(self) -> u32 {
        match self {
            Self::I8 | Self::U8 => 8,
            Self::I16 | Self::U16 => 16,
            Self::I32 | Self::U32 => 32,
            Self::I64 | Self::U64 => 64,
        }
    }

    /// Returns whether the type can hold negative values.
    pub fn is_signed(self) -> bool {
        matches!(self, Self::I8 | Self::I16 | Self::I32 | Self::I64)
    }

    /// Returns the smallest value of the type.
    pub fn min(self) -> i128 {
        if self.is_signed() {
            -(1_i128 << (self.bits() - 1))
        } else {
            0
        }
    }

    /// Returns the largest value of the type.
    pub fn max(self) -> i128 {
        if self.is_signed() {
            (1_i128 << (self.bits() - 1)) - 1
        } else {
            (1_i128 << self.bits()) - 1
        }
    }

    /// Returns whether `value` is a value of the type.
    pub fn contains(self, value: i128) -> bool {
        (self.min()..=self.max()).contains(&value)
    }

    /// Returns `value` reduced to the range of the type, the way an
    /// operation that overflows wraps around.
    pub fn wrap(self, value: i128) -> i128 {
        let modulus = 1_i128 << self.bits();
        let reduced = value.rem_euclid(modulus);
        if reduced > self.max() {
            reduced - modulus
        } else {
            reduced
        }
    }

    /// Returns the name of the type in Belcantok source code.
    pub fn name(self) -> &'static str {
        match self {
            Self::I8 => "int8",
            Self::I16 => "int16",
            Self::I32 => "int",
            Self::I64 => "int64",
            Self::U8 => "uint8",
            Self::U16 => "uint16",
            Self::U32 => "uint",
            Self::U64 => "uint64",
        }
    }

    /// Returns the suffix that gives the type to an integer literal.
    pub fn suffix(self) -> &'static str {
        match self {
            Self::I8 => "i8",
            Self::I16 => "i16",
            Self::I32 => "i32",
            Self::I64 => "i64",
            Self::U8 => "u8",
            Self::U16 => "u16",
            Self::U32 => "u32",
            Self::U64 => "u64",
        }
    }

    /// Returns the type a literal suffix stands for.
    pub fn from_suffix(suffix: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|ty| ty.suffix() == suffix)
    }
}

/// The type of a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Type {
    /// An integer type.
    Int(IntType),
    /// `bool`
    Bool,
}

impl Type {
    /// Returns the name of the type in Belcantok source code.
    pub fn name(self) -> &'static str {
        match self {
            Self::Int(ty) => ty.name(),
            Self::Bool => "bool",
        }
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_the_range_of_every_type() {
        assert_eq!(IntType::I8.min(), -128);
        assert_eq!(IntType::I8.max(), 127);
        assert_eq!(IntType::U8.min(), 0);
        assert_eq!(IntType::U8.max(), 255);
        assert_eq!(IntType::I64.min(), i128::from(i64::MIN));
        assert_eq!(IntType::I64.max(), i128::from(i64::MAX));
        assert_eq!(IntType::U64.max(), i128::from(u64::MAX));
    }

    #[test]
    fn wraps_values_around() {
        assert_eq!(IntType::I8.wrap(128), -128);
        assert_eq!(IntType::I8.wrap(-129), 127);
        assert_eq!(IntType::U8.wrap(300), 44);
        assert_eq!(IntType::U8.wrap(-1), 255);
        assert_eq!(IntType::I32.wrap(7), 7);
    }

    #[test]
    fn maps_suffixes_to_types() {
        assert_eq!(IntType::from_suffix("i8"), Some(IntType::I8));
        assert_eq!(IntType::from_suffix("u64"), Some(IntType::U64));
        assert_eq!(IntType::from_suffix("int"), None);
    }
}
