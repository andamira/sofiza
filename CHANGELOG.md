# Changelog

## [0.4.0-wip] - Unreleased

- Raise the minimum supported Rust version to 1.100 for the devela text scanner.
- Update dependencies and remove `never` and the `anyhow` dev-dependency.
- Refresh the example, README and license files.
- update the CI and tests.
- Scan signed decimals, sharp notes and paths with spaces, and skip line comments.

## [0.3.1] - 2022-09-30

- fix: f32 does not implement `Eq` trait #6
- replace custom `println` logging with `log::{debug, trace}`.

## [0.3.0] - 2022-09-30

- now all opcodes can be parsed in the same line. (#4)
- now both midi note names and numbers can be parsed. (#5)  thanks to @deermichel for both PRs!
- renamed `from_str` to `from_name` method in `trigger`, `loop_mode` and `fil_type` enums.
- misc. warning fixes & doc updates.
- derived several more std traits.
- updated dependencies.

## [0.2.3] - 2022-09-30

- update rust edition to 2021.
- update dependencies.
- fix clippy warnings.
- misc. refactorings.

## [0.2.2] - 2021-04-19

- fix incorrect group increment in parser.
- fix incorrect region count reset in parser.
- allow multiple opcodes per line, except for `sample`.
- add bend_down & bend_up opcodes.

## [0.2.1] - 2021-04-18

- make the Instrument.default_path field also public.

## [0.2.0] - 2021-04-18

- make the fields public for Instrument, Global and Region structs.
- made error module public and the rest of modules private.
- add a custom Result type.
- update dependencies.

## [0.1.3] - 2021-01-11

## [0.1.2] - 2020-09-12

## [0.1.1] - 2020-09-12

## [0.1.0] - 2020-09-12

## [0.0.0] - 2020-08-29

[unreleased]: https://github.com/andamira/sofiza/compare/v0.3.1...HEAD
[0.3.1]: https://github.com/andamira/sofiza/releases/tag/v0.3.1
[0.3.0]: https://github.com/andamira/sofiza/releases/tag/v0.3.0
[0.2.3]: https://github.com/andamira/sofiza/releases/tag/v0.2.3
[0.2.2]: https://github.com/andamira/sofiza/releases/tag/v0.2.2
[0.2.1]: https://github.com/andamira/sofiza/releases/tag/v0.2.1
[0.2.0]: https://github.com/andamira/sofiza/releases/tag/v0.2.0
[0.1.3]: https://github.com/andamira/sofiza/releases/tag/v0.1.3
[0.1.2]: https://github.com/andamira/sofiza/releases/tag/v0.1.2
[0.1.1]: https://github.com/andamira/sofiza/releases/tag/v0.1.1
[0.1.0]: https://github.com/andamira/sofiza/releases/tag/v0.1.0
[0.0.0]: https://github.com/andamira/sofiza/releases/tag/v0.0.0

