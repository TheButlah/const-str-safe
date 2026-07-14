/// Concatenates strings at compile-time.
///
/// # Comparision to stdlib
///
/// - Unlike [`core::concat!()`], arguments can be full expressions rather than only
/// string literals.
///
/// # Example
///
/// ```
/// # use const_str_safe::const_concat;
/// const FOO: &str = "foo";
/// const S: &str = const_concat!(FOO, "bar", "baz");
/// assert_eq!(S, "foobarbaz");
///
/// ```
#[macro_export]
macro_rules! const_concat {
    // Recursive case
    ($a:expr, $b:expr, $($tail:expr),+ $(,)?) => {
        $crate::const_concat!($crate::const_concat!($a, $b), $($tail),+)
    };
    // Base case
    ($a:expr, $b:expr $(,)?) => {
        const {
            let Ok(s) = ::core::str::from_utf8(
                // using const block prevents dangling reference
                &const { $crate::concat::concat_strs::<{$a.len() + $b.len()}>($a, $b, [0; _]) },
            ) else {
                panic!("not utf8");
            };
            s
        }
    };
}

#[doc(hidden)]
pub const fn concat_strs<const BUF_SIZE: usize>(
	a: &'static str,
	b: &'static str,
	mut buf: [u8; BUF_SIZE],
) -> [u8; BUF_SIZE] {
	assert!(a.len() + b.len() == BUF_SIZE);
	let (a_region, b_region) = buf.split_at_mut(a.len());
	a_region.copy_from_slice(a.as_bytes());
	b_region.copy_from_slice(b.as_bytes());

	buf
}

#[cfg(test)]
mod test {

	#[test]
	fn test_const_concat() {
		const FOO: &str = "foo";
		const BAR: &str = "bar";
		const BAZ: &str = "baz";

		const FOOBAR: &str = const_concat!(FOO, BAR);
		assert_eq!(FOOBAR, "foobar");

		const FOOBARBAZ: &str = const_concat!(FOO, BAR, BAZ);
		assert_eq!(FOOBARBAZ, "foobarbaz");

		const FOOBARBAZ_COMMA: &str = const_concat!(FOO, BAR, BAZ,);
		assert_eq!(FOOBARBAZ_COMMA, "foobarbaz");

		const FOOBAR_LITERAL: &str = const_concat!("FOO", "BAR");
		assert_eq!(FOOBAR_LITERAL, "FOOBAR");
	}
}
