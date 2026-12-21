# Environments

Panoramas from [Poly Haven](https://polyhaven.com), released under
[CC0](https://polyhaven.com/license): free to use for any purpose, with no
credit required.

| Folder | Poly Haven asset |
| --- | --- |
| `modern-bathroom` | [Modern Bathroom](https://polyhaven.com/a/modern_bathroom) |

Each folder holds an equirectangular panorama prefiltered from Poly Haven's
2k HDR file for image-based lighting:

- `reflection-0.webp` to `reflection-4.webp`: the panorama blurred by the GGX
  lobe for roughness 0, 0.25, 0.5, 0.75 and 1, from 1024 pixels wide down to
  64, halving each level. The shader loads them as one texture's mip levels.
- `irradiance.webp`: cosine-weighted mean radiance, 64 pixels wide, for
  diffuse light.

WebGL reads images as 8 bits per channel, so each channel stores
`log2(radiance)` mapped from [-10, 7] onto 0 to 255, dithered and saved as
lossless WebP. The range is fixed in the material shader.
