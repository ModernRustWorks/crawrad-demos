# CrawRAD demos

Finished programs made in [CrawRAD](https://github.com/ModernRustWorks/crawrad), the
visual IDE for Rust. Each one went from **New Project** to a program you can install,
and is here to be opened, run, read and changed.

## Games

| Demo | What it is |
|---|---|
| [Dusk Drive](games/dusk_drive/) | An arcade race through four regions, with traffic, weather and sound, all of it drawn and heard from code |
| [Pong](games/pong/) | A small game as a flow of scenes: the best one to start reading |

## Desktop

| Demo | What it is |
|---|---|
| [Home budget](desktop/home_budget/) | What came into the house and what went out, month by month, with a chart |
| [Time sheet](desktop/time_sheet/) | A clock for the work being done, the entries of the week and the hours of each project |

## Mobile

| Demo | What it is |
|---|---|
| [Time sheet for the phone](mobile/time_sheet_phone/) | The same clock, week and projects in the hand, on a phone or a tablet, with its database there |

## Run one

1. Clone this repository, or download it as a ZIP file.
2. In CrawRAD, **File › Open Project…** and choose the folder of the demo.
3. Press **Run**.

Without the IDE, with [Rust](https://rustup.rs) installed:

```sh
cargo run --release --manifest-path desktop/time_sheet/Cargo.toml
```

## Which version

This page always has the demos of the newest CrawRAD. Each release has a tag here
with the same name: with CrawRAD 1.0, choose the tag `v1.0`. The address never changes.

## License

[Apache 2.0](LICENSE). Take what you need for your own programs.
