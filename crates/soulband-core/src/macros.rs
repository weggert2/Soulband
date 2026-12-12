//! Macros used across the crate
//!
//! Declared first in `lib.rs` with `#[macro_use]`, so every module can use them.

/// Defines an enum whose values have names, as written in data files and messages: each value
/// gets its name, and the enum gets `ALL` (every value, in declaration order) and `name()`.
/// Writing each name once keeps serde (reading data files) and `name()` from disagreeing.
///
/// The declaration order is the order of `ALL` and of the derived `Ord`, so enums whose order
/// means something (body parts, equipment slots) say so in their doc.
macro_rules! data_enum {
    (
        $(#[$meta:meta])*
        pub enum $name:ident {
            $( $(#[$vmeta:meta])* $variant:ident => $text:literal, )*
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, serde::Deserialize)]
        pub enum $name {
            $( $(#[$vmeta])* #[serde(rename = $text)] $variant, )*
        }

        impl $name {
            /// Every value, in declaration order
            pub const ALL: &'static [$name] = &[ $( $name::$variant, )* ];

            /// Returns the name as written in data files
            pub fn name(self) -> &'static str {
                match self {
                    $( $name::$variant => $text, )*
                }
            }
        }
    };
}
