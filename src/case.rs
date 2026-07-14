/// Copies `s` into `buf` and returns an exclusive reference to `buf` as a `str`.
#[doc(hidden)]
pub const fn make_mut_str<'a, const LEN: usize>(s: &str, buf: &'a mut [u8; LEN]) -> &'a mut str {
    assert!(s.len() == LEN, "LEN did not match s.len()");
    buf.copy_from_slice(s.as_bytes());
    let Ok(exclusive) = core::str::from_utf8_mut(buf) else {
        panic!("unreachable: we know its identitcal to S");
    };

    exclusive
}

macro_rules! helper {
    {$(
        $(#[doc = $doc:literal])*
        macro_rules! $macro_name:ident { $fn_name:expr }
    )*} => {$(

        $(#[doc = $doc])*
        #[macro_export]
        macro_rules! $macro_name {
            ($s:expr) => {
                const {
                    const S: &str = $s;
                    // inner const prevents dangling reference
                    let shared: &[u8] = &const {
                        let mut buf = [0; S.len()];
                        $fn_name($crate::case::make_mut_str(S, &mut buf));
                        buf
                    };
                    let Ok(shared): Result<&str, _> = ::core::str::from_utf8(shared) else {
                        panic!("unreachable: we know its identical to S");
                    };

                    shared
                }
            };
        }
    )*};
}

helper! {
    /// Converts any const str string into its ascii uppercase representation.
    ///
    /// # Comparision to stdlib
    ///
    /// - Unlike `str::to_ascii_uppercase`, this works in const contexts and without
    ///   `alloc`.
    /// - Unlike [`str::make_ascii_uppercase`], this works on shared references and string
    ///   literals.
    ///
    /// # Example
    /// ```
    /// # use const_str_safe::ascii_uppercase;
    /// const LOWER: &str = "foobar";
    /// const UPPER: &str = ascii_uppercase!(LOWER);
    /// assert_eq!(UPPER, "FOOBAR");
    /// ```
    macro_rules! ascii_uppercase { str::make_ascii_uppercase }

    /// Converts any const str string into its ascii lowercase representation.
    ///
    /// # Comparision to stdlib
    ///
    /// - Unlike `str::to_ascii_lowercase`, this works in const contexts and without
    ///   `alloc`.
    /// - Unlike [`str::make_ascii_lowercase`], this works on shared references and string
    ///   literals.
    ///
    /// # Example
    /// ```
    /// # use const_str_safe::ascii_lowercase;
    /// const UPPER: &str = "FOOBAR";
    /// const LOWER: &str = ascii_lowercase!(UPPER);
    /// assert_eq!(LOWER, "foobar");
    /// ```
    macro_rules! ascii_lowercase { str::make_ascii_lowercase }
}

#[cfg(test)]
mod test {
    #[test]
    fn uppercase() {
        const APPLE_ORIG: &str = "aPplE";
        const APPLE_FINAL: &str = ascii_uppercase!(APPLE_ORIG);

        assert_eq!(APPLE_FINAL, "APPLE");
        assert_eq!(APPLE_FINAL, ascii_uppercase!("apple"));
        assert_eq!(APPLE_FINAL, ascii_uppercase!("APPLE"));
    }

    #[test]
    fn lowercase() {
        const APPLE_ORIG: &str = "aPplE";
        const APPLE_FINAL: &str = ascii_lowercase!(APPLE_ORIG);

        assert_eq!(APPLE_FINAL, "apple");
        assert_eq!(APPLE_FINAL, ascii_lowercase!("apple"));
        assert_eq!(APPLE_FINAL, ascii_lowercase!("APPLE"));
    }
}
