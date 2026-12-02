# Mobile palette contrast

Ratios use the WCAG relative-luminance formula implemented by
`fsociety_theme::Rgb::contrast_ratio`. All checked foreground/background pairs
meet the 4.5:1 AA threshold for normal text.

| Foreground | Background | Ratio |
| --- | --- | ---: |
| Paper `#EDEDE8` | Void `#0B0B0E` | 16.73:1 |
| Steel `#9DA3B4` | Void `#0B0B0E` | 7.80:1 |
| Signal `#FF2E43` | Void `#0B0B0E` | 5.36:1 |
| Void `#0B0B0E` | Signal `#FF2E43` | 5.36:1 |
| Paper `#EDEDE8` | Signal dim `#7A1420` | 9.18:1 |
| Steel `#9DA3B4` | Panel `#17181C` | 7.04:1 |

These checks cover the palette pairs currently used for text, labels, and
buttons. They do not replace an on-device review of every screen, image overlay,
disabled state, or system contrast setting.
