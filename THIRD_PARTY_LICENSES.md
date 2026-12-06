# Third-party licenses

This project ports and redistributes parts of the Gravity UI ecosystem. The original licenses
apply to the redistributed material:

## Gravity UI (`@gravity-ui/uikit` v8.3.0)

* Source: https://github.com/gravity-ui/uikit
* License: MIT
* Redistributed material:
  * `assets/gravity/theme-default.generated.css`, `assets/gravity/theme-hc.generated.css` —
    verbatim copies of the generated design-token stylesheets (used as the input of
    `scripts/generate_theme.py`).
  * Ported component implementations, stylesheet metrics and documentation are derivative works
    of the original React/SCSS sources.

## Gravity UI Icons (`@gravity-ui/icons` v2.23)

* Source: https://github.com/gravity-ui/icons
* License: MIT (see `assets/icons/LICENSE`)
* Redistributed material: all SVG files under `assets/icons/`.

## Inter font

* Source: https://github.com/rsms/inter (v4.1, static TTFs from the official release)
* License: SIL Open Font License 1.1 (see `assets/fonts/LICENSE.txt`)
* Redistributed material: `assets/fonts/Inter-*.ttf`.

## Chroma.js v3.2.0

* Source: https://github.com/gka/chroma.js
* License: BSD-3-Clause (see `assets/gravity/chroma-js-LICENSE.txt`).
* Derived material: the Branding stories' color parsing, named colors, and palette interpolation.

## GPUI

* Source: https://github.com/zed-industries/zed (crate `gpui` v0.2.2)
* License: Apache-2.0 / GPL-3.0 (dual, see the crate)
* Used as a dependency, not redistributed in source form.
