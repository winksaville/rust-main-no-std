# rust main no std

A rust app that uses no standard library that runs
on Linux. I was wondering how small a rust app could
be and run on Linux. I figured it could be done using
no_std and with guideance from the bot we succeeded:
  https://chatgpt.com/share/69004c48-9808-800c-8856-4c9d5298981f 

The code is 1040 bytes:
```
$ ls -l target/x86_64-unknown-linux-gnu/release/rust-main-no-std
-rwxr-xr-x 2 wink users 1040 Oct 27 21:44 target/x86_64-unknown-linux-gnu/release/rust-main-no-std
```

## Build

Build and emit assembler, useful for seeing the code and debugging
```
$ cargo rustc --release -- emit asm
```

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall
be dual licensed as above, without any additional terms or conditions.
