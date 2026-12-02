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

The 76 brands below are drawn although their logo licence or their brand terms do not allow this use. That is the
project owner's decision, taken knowing the risk; no permission is claimed for any of them. Their lines in
`simple-icons.txt` end in `against-terms`, so the tool skips its licence and guidelines checks for them (it still
checks the slug and the colour). Any of them is removed as soon as its owner asks: delete its line and its PNG and
remove it from `ICON_NAMES`, `PNGS`, `PALETTE` and `BRANDS`, and its commands get their kind icons back.

Logo licence not plain CC0 (22), credited here with the licence simple-icons 16.38.1 records and the source it gives:

- `rust` (Rust), CC-BY-SA-4.0, from <https://www.rust-lang.org>
- `neovim` (Neovim), CC-BY-SA-3.0, from <https://neovim.io>
- `fishshell` (fish shell), GPL-2.0-only, from <https://github.com/fish-shell/fish-site/blob/1364b2e794c9aba7492c8962bae0f7fbe4886317/artwork/ascii%20fish.eps>
- `kitty` (kitty), GPL-3.0-only, from <https://sw.kovidgoyal.net/kitty>
- `rubocop` (RuboCop), CC-BY-NC-4.0, from <https://github.com/rubocop-semver/rubocop-ruby2_0/blob/5302f93058f7b739a73a7a6c11c566a2b196b96e/docs/images/logo/rubocop-light.svg>
- `webpack` (Webpack), custom licence <https://js.foundation/about/governance/trademark-policy>, from <https://webpack.js.org/branding>
- `quasar` (Quasar), custom licence <https://github.com/quasarframework/quasar-art/blob/6300e95687a923cd027dc4b8c356dd4e0cea618f/LICENSE>, from <https://github.com/quasarframework/quasar-art/blob/6300e95687a923cd027dc4b8c356dd4e0cea618f/Brand/Logo/RGB/Icon/Monochrome/Cold%20Black/QUASAR_icon_mono_cold_black_RGB.svg>
- `php` (PHP), CC-BY-SA-4.0, from <https://php.net/download-logos.php>
- `zig` (Zig), CC-BY-SA-4.0, from <https://github.com/ziglang/logo/blob/6446ba8e37a0651da720d8869e1ce9264fa0c0b9/zig-mark.svg>
- `r` (R), CC-BY-SA-4.0, from <https://www.r-project.org/logo/>
- `pandoc` (Pandoc), CC-BY-SA-4.0, from <https://github.com/tarleb/pandoc-logo/blob/1c547bbfaefa7e842c67e617775a44bc2342db8e/pandoc.svg>
- `sidekiq` (Sidekiq), CC-BY-SA-4.0, from <https://sidekiq.org/about.html>
- `ruby` (Ruby), CC-BY-SA-2.5, from <https://www.ruby-lang.org/en/about/logo/>
- `cocoapods` (CocoaPods), CC-BY-NC-4.0, from <https://github.com/CocoaPods/shared_resources/tree/3125baf19976bd240c86459645f45b68d2facd10>
- `apachemaven` (Apache Maven), Apache-2.0, from <https://apache.org/logos>
- `deno` (Deno), MIT, from <https://github.com/denoland/docs/blob/5dee713844c7447f80acd4093caa9d350d80bf36/static/img/logo.svg>
- `exercism` (Exercism), CC-BY-3.0, from <https://github.com/exercism/website-icons/blob/2ad12baa465acfaa74efc5da27a6a12f8b05e3d0/exercism/logo-icon.svg>
- `gnubash` (GNU Bash), MIT, from <https://github.com/odb/official-bash-logo/tree/61eff022f2dad3c7468f5deb4f06652d15f2c143>
- `openjdk` (OpenJDK), BSD-3-Clause, from <https://hg.openjdk.java.net/duke/duke/file/ca00f100dafc/vector/Agent.svg>
- `sanity` (Sanity), MIT, from <https://github.com/sanity-io/logos/blob/e298a1ac2757c83910fe08b496a115bc9aef06bd/src/sanityMonogram.tsx>
- `typeorm` (TypeORM), MIT, from <https://github.com/typeorm/typeorm/blob/e7649d2746f907ff36b1efb600402dedd5f5a499/resources/logo_big.png>
- `v` (V), MIT, from <https://github.com/vlang/v-logo/blob/eec050c901ed3afefce8cbe56092d55ed6770706/dist/v-logo.svg>

Brand guidelines that ask for written permission, allow the name only in words, or forbid recolouring the mark or
placing it on a tile (28): `appwrite`, `cloudflare`, `elixir`, `firefoxbrowser`, `flutter`, `flydotio`, `go`, `mysql`,
`nginx`, `okta`, `postgresql`, `pulumi`, `python`, `clion`, `goland`, `phpstorm`, `pycharm`, `rubymine`, `webstorm`,
`shopify`, `spotify`, `swift`, `symfony`, `terraform`, `vault`, `trivy`, `turborepo`, `zapier`.

Owner's own terms that refuse this use or leave it unclear (26): `mongodb`, `cloudfoundry`, `kotlin`, `intellijidea`,
`digitalocean`, `1password`, `bitwarden`, `lastpass`, `wordpress`, `rubyonrails`, `nextdotjs`, `redwoodjs`, `tekton`,
`ubuntu`, `vultr`, `arduino`, `archlinux`, `yubico`, `anaconda`, `llvm`, `cplusplus`, `postman`, `planetscale`,
`react`, `subversion`, `homebridge`.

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
