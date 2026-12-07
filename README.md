# Cylinder seam at 180° fails `SmCylinder::Test #2 Domain Max`

Reproduction for tangency-labs/solidcore#3556.

`cylinder_seam_180.step` is a closed cylinder (radius 10, height 15, axis +Z) whose seam vertices are at (−10, 0, z), that is at 180° of the cylinder's placement. `cylinder_seam_0.step` is the same file with the seam at (10, 0, z), the control.

`src/main.rs` reads the file with `topology::read_solids`, runs `Brep::validate`, builds the body with `Body::from_record`, and prints the kernel's own geometry check. It uses only `solidcore-step` and `solidcore-ops`, pinned in `Cargo.toml`.

```sh
cargo run --release -- cylinder_seam_180.step
cargo run --release -- cylinder_seam_0.step
```

Output at `b71f0220e` (upstream main, 2026-12-07):

```
$ cargo run --release -- cylinder_seam_180.step
valid=false failures=1
SmCylinder::Test #2 Domain Max: Analytic U Direction Max Domain larger than +360 (offset=   180, tolerance=0.0001) [owner SmCylinder]

$ cargo run --release -- cylinder_seam_0.step
valid=true failures=0
```

To try another revision, change `rev` for both crates in `Cargo.toml` and run `cargo update -p solidcore-step -p solidcore-ops`.
