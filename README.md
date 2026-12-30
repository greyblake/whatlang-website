# Whatlang website

Website for [whatlang](https://github.com/greyblake/whatlang-rs) Rust library.

It is built with [Seed](https://github.com/seed-rs/seed) and [Tailwind CSS](https://tailwindcss.com/).

## To build new version run

```
make
```

This will compile WASM and styles, and will place all necessary files into `/public` dir.
It needs [cargo-make](https://github.com/sagiegurari/cargo-make), which installs the other tools on the first run. Node.js is not needed.

## Test

```
cargo test
```

## Design

The languages on the page, their number and the version all come from the `whatlang` dependency.
When it gets a new language, add a sample text to `src/samples.tsv`, `cargo test` tells if one is missing.

* `styles/site.css` - colors, fonts and the few styles that are not utility classes
* `assets/icons.svg` - all icons in one file
* `src/view/` - the views
