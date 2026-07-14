# const-str-safe

Compile-time string utilities in `#![no_std]` and `#![forbid(unsafe_code)]` Rust with
zero dependencies.

Current list of functionality:
* `const_concat!()` - concatenate strings at compile time.
* `ascii_uppercase!()` - convert string slice to ascii uppercase at compile time.
* `ascii_lowercase!()` - like `ascii_uppercase!()`, but lowercase.

## License

Unless otherwise specified, all code in this repository is dual-licensed under
either:

- MIT-0 License ([LICENSE-MIT-0](LICENSE-MIT-0))
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))

at your option. This means you can select the license you prefer!

Any contribution intentionally submitted for inclusion in the work by you, shall be
dual licensed as above, without any additional terms or conditions.
