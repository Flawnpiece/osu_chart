# osu_chart

osu_chart is a simple Rust script that creates an Obsidian chart to track osu! rank progression.

# Installation

1. Install [Rust](https://rust-lang.org/tools/install/).
2. In the command line, run `cargo build --release`.
3. Under the newly created `target` folder, look for the `release` folder and move the `osu_chart.exe` that is inside to the same level as the `config.toml`.

# Usage

In the `config.toml`, set your `osu_path`, the name of the targeted collection (the one you wish to create a chart for), the mods you want to be included, and the Obsidian path for your `.md` file containing the chart.

# Chart

I am using the [Charts](https://community.obsidian.md/plugins/obsidian-charts) plugin, which you can then customize the colors for in the Obsidian chart settings.

<img width="818" height="445" alt="Image" src="https://github.com/user-attachments/assets/50580249-aa0e-442e-b66a-3046a179aff2" />

Here is the CSS I am using for the charts:

```css
:root {
  /* Base ranks */
  --chart-color-1: #f6d965; /* S */
  --chart-color-2: #5ac98a; /* A */
  --chart-color-3: #5b9ee1; /* B */
  --chart-color-4: #a96ad9; /* C */
  --chart-color-5: #d96565; /* D */

  /* Plus variants */
  --chart-color-6: #e6bf1d; /* S+ */
  --chart-color-7: #16b36f; /* A+ */
  --chart-color-8: #177fc8; /* B+ */
  --chart-color-9: #8f48cb; /* C+ */
  --chart-color-10: #bf4444; /* D+ */

  /* fallback */
  --chart-color-x: #b5b5b5;
}
```

# Grading

This was mainly done for osu!ctb. The grading is done via accuracy thresholds (e.g., >98% is an S rank). I've also added subgrades (if an A is >94%, there is now an A+, which is >96%). The graphs show both rankings, but the collection has the subdivisions in it.

# Project status

This was a small script I wrote mainly for myself. I'm uploading it in case someone is interested in a similar way of tracking their progression. If you do try it out and would like new features, simply let me know.
