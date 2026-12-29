# Time sheet for the phone

The time sheet of the desktop, in the hand: a clock for the work being done, the
entries of the week and the hours of each project. Made in CrawRAD from **New
Project**, with the Mobile template.

![The time sheet on a phone: the week, an entry and the projects](time_sheet_phone.jpg)

## Run it

Open this folder in CrawRAD with **File › Open Project…**, choose **Mobile** and the
phone in the toolbar and press **Run**. What the phone needs (Android's tools and an
emulator, if you have no phone at hand) is in **Help › Check Environment**.

The same program opens in a window, which is the quickest way to read and change it:

```sh
cargo run --release --manifest-path mobile/time_sheet_phone/Cargo.toml
```

There is no database to install. The first start creates `time_sheet.db`, with three
projects, in the program's own folder on the phone.

## Use it

- Say what you are doing, choose the project and touch **Start**. The clock goes on
  even if the phone closes the program; **Stop** writes the entry.
- **New entry** writes down work already done. A time may be typed `1:30` or `1.5`.
- Touch a row to change or delete it. `<` and `>` go to another week.
- **Projects** has the name, the hours planned for a week and the colour in the chart.

## What it shows

| In the form | What it teaches |
|---|---|
| `form_entry`, `form_projects` | Screens opened over the first, closed by the Back of the phone |
| Anchors | The same form on a phone and on a tablet |
| `OnResize` | On a tablet that lies down, the chart and the list side by side |
| `ds_entries`, `ds_projects` | A SQLite database that lives in the phone |
| `pbx_days` | A chart of the week drawn in `OnPaint` |
| `tmr_clock` | A clock counted from the hour it began, not from the ticks |

The code is short, and each file does one thing:

| File | What it has |
|---|---|
| `form_main.rs`, `form_entry.rs`, `form_projects.rs` | The events, one call each |
| `form_*/view.rs` | What the screens show and do |
| `form_main/sheet.rs` | Days, weeks and times, with their tests in `src/test/sheet/` |
| `form_main/store.rs` | The database: where it is and how it is created |
