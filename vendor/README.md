# Security backports

## glib 0.18.5

GTK 3 requires glib 0.18. This copy contains the library, licenses and
manifest from [crates.io](https://crates.io/crates/glib/0.18.5)
(SHA-256 `233daaf6e83ae6a12a52055f568f9d7cf4671dabb78ff9560ab6da230ce00ee5`).
Test and benchmark targets outside the library are omitted. The only
library change is the [upstream fix](https://github.com/gtk-rs/gtk-rs-core/commit/44ff04449535135aa82507ff492883bba77a9b75)
for GHSA-wrw7-89jp-8q8g in `src/variant_iter.rs`.

Remove this copy and the Cargo patch when the GTK stack accepts a fixed
glib release. Keep new upstream code and local fixes in separate commits.
