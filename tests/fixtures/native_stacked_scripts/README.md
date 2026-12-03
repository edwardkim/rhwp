# Tibetan and Myanmar shaping witnesses

These one-page HWPX files use 48 pt text, or 64 px at 96 DPI. The colored lines isolate the ink of a base, a stacked consonant, and a stack with a vowel. The fourth line is a contrasting base/vowel pair. The documents request their respective RHWP subset by family name.

| Font | Red | Green | Blue | Purple |
| --- | --- | --- | --- | --- |
| RHWP Tibetan Stack | ཀ | ཀྲ | ཀྲི | ཀི |
| RHWP Myanmar Stack | က | က္က | က္ကေ | ကေ |

The test fonts are SIL OFL subsets of Noto Serif Tibetan Regular 2.001 and Noto Sans Myanmar Regular 2.001 from the [Debian fonts-noto-core 20201225-1 package](https://deb.debian.org/debian/pool/main/f/fonts-noto/fonts-noto-core_20201225-1_all.deb) (package SHA-256 `58f4f0bb6720f919f92096b3508e1412a0f1544424ade6c5b5bf1eb694dd64ba`). FontTools retained all layout features and the glyph closure for the four lines above. The subsets use distinct family, full, PostScript and unique names. See [OFL.txt](OFL.txt) for the copyright and terms.

| Original | SHA-256 |
| --- | --- |
| NotoSerifTibetan-Regular.ttf | `5893c1e0aefb250bcbeff5c0f8ee4bb27cd3dc19b47d14954b154b094e10ee63` |
| NotoSansMyanmar-Regular.ttf | `3fe9a4babc12081adc979e0313433e6ec85bb3ad069681c23ee8d8ea8b91332b` |

To reproduce the independent ink dimensions, draw each line at 64 px with Pillow's RAQM layout engine, anchored at the left baseline of an unclipped grayscale surface. Threshold the mask at 128 and measure its bounding box. This uses HarfBuzz's substitutions and positioning followed by FreeType rasterization. The original fonts and their subsets give the same masks for the test strings.
