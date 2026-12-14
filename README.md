# Gemstone Rendering in a Rust Ray Tracer

## Overview
Extends the ray tracer to model and render cut and cabochon gemstones with refraction, total internal reflection (TIR), Schlick Fresnel blending, and Beer–Lambert absorption across three stones:
- **Sapphire:** IOR = 1.77
- **Emerald-Cut Stone:** IOR = 2.417
- **Cabochon:** IOR = 1.58

## Lectures & Code Locations
- **Lectures Built On:** Refraction and Fresnel, Meshes and Mesh Rendering (plus earlier ray tracing, shading, and shadow fundamentals)
- **Key Files:**
  - `src/gemstone.rs` — procedural `PolyMesh` gemstone construction and floor posing (`pose_on_floor`)
  - `src/render.rs` — recursive ray traversal (`trace_ray`), Beer–Lambert absorption, Snell's law, TIR, Schlick Fresnel (`shade_gemstone`), and shading (`shade_pixel`)
  - `src/main.rs` — scene setup, lighting, camera configuration, and render execution

## Build & Run
From a clean clone in the repository root:
```bash
cargo run --release
```

## Video & Poster
- **Demo & Presentation Video:** [Watch the video on Canvas](https://sjsu.instructure.com/courses/1629277/assignments/7941849/submissions/4618097?download=90442539)
- **Poster PDF:** Included in the repository (exported from the instructor's poster template) and uploaded to Canvas.

## Measurement (`release` profile)
- **Resolution:** 1280 x 720
- **Samples:** 2x2 (4 spp)
- **Max Depth:** 8
- **Triangle Count:** 752
- **Threads:** 1
- **Hardware:** AMD Ryzen 7 8840HS w/ Radeon 780M Graphics (3.30 GHz), 16.0 GB RAM (13.8 GB usable), Windows build 26300.10248
- **Render Times:** 141.597s (hero), 91.901s (before), 87.319s (bug)

## References
- **Whitted (1980)** — *Comm. ACM*, 23(6), 343–349 (recursive ray tracing for reflection, refraction, and shadow rays).
- **Schlick (1994)** — *Comput. Graph. Forum*, 13(3), 233–246 (Schlick Fresnel reflectance approximation).
- **Shirley & Marschner** — *Fundamentals of Computer Graphics* (ray–surface intersection, refraction/TIR, and mesh foundations).

## Acknowledgements & Credits
- Thank you to Professor Smith for support and guidance throughout this project
