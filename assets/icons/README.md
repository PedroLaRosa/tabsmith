# Row icons

## Amazon Q icons

The 41 PNGs not listed in `simple-icons.txt`, `option.png` aside, are the autocomplete icons of
[aws/amazon-q-developer-cli-autocomplete](https://github.com/aws/amazon-q-developer-cli-autocomplete), used under its
Apache-2.0 licence (<https://www.apache.org/licenses/LICENSE-2.0>).

Changes made to them: `file` and `folder` are resized to 32×32 with `sips`. `template.rgba` is `template.png` decoded
to 32×32 RGBA8, so the tint can be applied in code.

## The option flag

`option.png`, the icon of option rows, replaces the Amazon Q `option` icon (a question mark on green). It is
`template.png` (Amazon Q, Apache-2.0) tinted purple, `5C3BA6`, with tabsmith's own flag glyph from `option.svg` (drawn
for tabsmith, MIT OR Apache-2.0) centred on it in white: 8.1:1 on the purple, WCAG AAA.
`just brand-icons` draws it as it draws a brand icon below (`OWN_ICONS` in `tools/brand-icons/src/main.rs`), and the
tests of that tool fail when the PNG and its glyph differ or when its glyph is below 7:1 on its square.

## Brand icons from simple-icons

The PNGs listed in `simple-icons.txt` are drawn by `just brand-icons` (`scripts/brand-icons.sh`, `tools/brand-icons`)
from [simple-icons](https://simple-icons.org) 16.38.1, whose icons are CC0-1.0
(<https://creativecommons.org/publicdomain/zero/1.0/>) unless its data file gives one a licence of its own. Each one is
`template.png` tinted with the brand's colour, as tabsmith tints badges, with the simple-icons glyph centred on it in
white, or in black on a light colour.

Apart from the brands drawn against their terms (below), only plain CC0 entries are drawn. The tool refuses an entry
with a licence of its own: attribution licences (MIT, Apache-2.0, BSD, CC-BY) ask for notices that tabsmith's binary
does not ship, and share-alike, copyleft, non-commercial, no-derivatives and custom terms do not allow this use. It
also refuses an entry whose brand has guidelines of its own until they have been read and the manifest line ends in
`guidelines-ok`. These were read and allow a row icon:

- `dotnet`: <https://github.com/dotnet/brand/blob/c7d0f51b8ec59531332d05fb27a5b758a7a3d689/dotnet-styleGuide-2024.pdf>
- `expo`: <https://expo.dev/brand/>
- `gatsby`: <https://www.gatsbyjs.com/guidelines/logo>
- `jupyter`: <https://github.com/jupyter/design>
- `nodedotjs`: <https://nodejs.org/en/about/branding>
- `nuxt`: <https://nuxt.com/design-kit>
- `rancher`: <https://rancher.com/brand-guidelines/>
- `streamlit`: <https://www.streamlit.io/brand>
- `tailwindcss`: <https://tailwindcss.com/brand>
- `typescript`: <https://www.typescriptlang.org/branding>
- `typst`: <https://typst.app/legal/brand>

Some owners publish terms that simple-icons does not link, so the tool cannot see them. Before a brand is added, its
owner's terms are looked for anyway. These were read twice and allow a row icon:

- `cursor`: <https://cursor.com/brand>
- `django`: <https://www.djangoproject.com/trademarks/> (section 1, service identification)
- `oxc`: <https://github.com/voidzero-dev/community-design-resources> (non-commercial community use)
- `reactrouter`: <https://reactrouter.com/brand>
- `zedindustries`: <https://zed.dev/brand>

To add a brand: add `<slug> <colour>` (plus `guidelines-ok` once its guidelines are read) to `simple-icons.txt` and run
`just brand-icons`; then append the slug at the end of `ICON_NAMES` (`src/modules/dropdown/domain/value_objects/icon_id.rs`)
and of `PNGS` (`src/modules/terminal_session/infrastructure/adapters/icon_assets.rs`), add its colour to `PALETTE`
(`icon_palette.rs`), and map its commands in `BRANDS` (`brand_catalog.rs`). To drop one, delete its line and its PNG
and remove it from those four tables.

## Brands drawn against their terms

The 9 brands below are drawn although their logo licence or their brand terms do not allow this use. That is the
project owner's decision, taken knowing the risk; no permission is claimed for any of them. Their lines in
`simple-icons.txt` end in `against-terms`, so the tool skips its licence and guidelines checks for them (it still
checks the slug and the colour). Any of them is removed as soon as its owner asks: delete its line and its PNG and
remove it from `ICON_NAMES`, `PNGS`, `PALETTE` and `BRANDS`, and its commands get their kind icons back.

Logo licence not plain CC0 (1), credited here with the licence simple-icons 16.38.1 records and the source it gives:

- `rust` (Rust), CC-BY-SA-4.0, from <https://www.rust-lang.org>

Brand guidelines that ask for written permission, allow the name only in words, or forbid recolouring the mark or
placing it on a tile (6): `cloudflare`, `go`, `goland`, `swift`, `symfony`, `terraform`.

Owner's own terms that refuse this use or leave it unclear (2): `mongodb`, `nextdotjs`.

Other brands refused on these grounds are left out, and their commands keep their kind icons: logos under a licence
of their own (neovim, php, ruby, deno and others), brands whose guidelines refuse a row icon (python, postgresql, the
other JetBrains IDEs and others) and those whose owner's terms do (anaconda, llvm, postman, planetscale, react,
subversion and others).

## Trademarks

The brand logos (`git`, `docker`, `aws`, `pnpm`, `typescript`, …) are trademarks of their owners. They are included
only to identify each tool on its row, not to suggest any endorsement. In particular: Node.js® is a registered
trademark and the Node.js logo is a trademark of the OpenJS Foundation; "Jupyter" and the Jupyter logos are trademarks
or registered trademarks of LF Charities; Rancher and the cow logo are registered trademarks or trademarks of Rancher
Labs, Inc. (now SUSE) in the United States and other countries; Tailwind CSS and the Tailwind logo are trademarks of
Tailwind Labs Inc.; Cursor is a trademark of Anysphere, Inc.; Django is a registered trademark of the Django Software
Foundation (<https://www.djangoproject.com/>); Oxc and its logo are trademarks of VoidZero Inc.; the React Router
name and logos are trademarks of Shopify Inc.; the Zed name and logos are trademarks of Zed Industries, Inc. None of
these owners is affiliated with tabsmith or endorses it.

Every logo drawn against its terms (above) is likewise a trademark of its owner, included only to identify the tool on
its row. Its owner is not affiliated with tabsmith and does not endorse it, and no permission from it is claimed.
