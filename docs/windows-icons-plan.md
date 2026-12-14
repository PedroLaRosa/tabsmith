# Real icons in the dropdown on Windows

Handoff plan for an agent session on a Windows machine, with the user beside it. Read `AGENTS.md` first: load the
`xp-tdd`, `testing-standard`, `coding-standards` and `hexagonal-architecture` skills before touching code, and commit
after each task. `main` is protected, so each PR below is its own branch and pull request. `AGENTS.md` points at
`docs/git-convention.md`, which is not in the repo: follow "Commits and pull requests" in `CONTRIBUTING.md`.

The plan comes from an exploration on 2026-12-03, not from an interview. Nothing in it is a decision of the user. It
holds what was found, a recommended order, the checks that gate each piece of work, and the work itself. The research
notes are not in the repository: every fact a step rests on is repeated here with its source.

**How to read this file.** It is longer than one read of the agent's file tool: read it to its end, in parts. The
first day needs only "Where this stands", Step 0, Step 1 and Step 2. "Context", "Routes" and "Sources" are reference
for Step 3: read them before the pull request they concern.

## Where this stands

- **What was asked.** Can the dropdown show real icons instead of letter tiles when the shell is PowerShell, above
  all on Windows?
- **What the exploration did.** On 2026-12-03, on a Mac, it read source code, release notes and issue threads, in two
  rounds. It wrote `scripts/icon-probe.ps1`, which draws every candidate in a terminal so that a person can say what
  they see. It added a CI step that parses every `scripts/*.ps1` under Windows PowerShell 5.1 and PowerShell 7
  (`.github/workflows/ci.yml`).
- **How the facts were checked.** Each topic was checked by a second, adversarial review. Where the two disagreed the
  review won, and this plan carries the corrected version. The code references in this file were opened and checked
  in the repository on the same day.
- **Caveat 1: nothing was observed on Windows.** No terminal was opened there and no byte was sent. Every statement
  about a Windows terminal is read from source, read from a release note, or reported by somebody else.
- **Caveat 2: the probe was never run by a real PowerShell, and no terminal has drawn its pictures.** CI parses it,
  and a parse is not a run. Its first run is Step 1. If it stops with an error, fix the script first, in its own
  commit. A "blank" on a picture line can mean a wrong payload as well as a terminal that cannot draw: the control
  the research asked for, one run under PowerShell 7 in a terminal off Windows that draws these pictures, was not
  done. For Sixel, lines 4a to 4c of run A are the control. For kitty graphics Windows has none before run H, and
  the replies of section 1 have none at all: see G2 and G5.
- **Nothing is decided.** The order under "Routes", the verdicts under "Not recommended" and every "parked" are the
  exploration's recommendations. Step 2 puts each decision to the user.

## Context

Each fact carries one of four marks:

- **(source)**: read in source code or in a release note, at the version named.
- **(reported)**: somebody said so in an issue thread. The exploration did not see it.
- **(inferred)**: follows from the sources, but no source says it outright.
- **(observe)**: unknown until somebody looks on Windows. Step 1 is where that happens.

Sources are numbered `S1` to `S66` and listed at the end. A repository path is its own source.

Ids. `Q2`, `Q3`, `Q6`, `Q9` and `B4.3`, and a `P…` or `PR …` that is named together with
`docs/brand-icons-plan.md`, belong to that file. `G1` to `G7`, `W…`, `S…`, "question 1" to "question 7", and a bare
`P…` or `PR …` belong to this one.

### What tabsmith does today

- **The icon slot is two columns wide and one row high.** `icon_resolver::slot(it, command, g)`
  (`src/modules/dropdown/domain/services/icon_resolver.rs`) fills it from the row and the graphics support
  (`GraphicsSupport`: `Off`, `Direct`, `Tmux`). With `Off` the slot is a tile: a space and the kind character (`>`,
  `-`, `*`, `f`, `d`, `h`, `@`, `↪`), bold, on the icon's colour. With `Direct` the slot text is two spaces and a PNG
  is placed on it. With `Tmux` the slot is kitty Unicode placeholders.
- **Graphics support comes from the environment, once, at launch.** `kitty_graphics::detect`
  (`src/modules/terminal_session/infrastructure/adapters/kitty_graphics.rs`) is called from `session_launcher.rs`
  (line 77) and not again. It does not look at the shell. So PowerShell on macOS or Linux inside kitty, Ghostty,
  WezTerm or iTerm2 3.6+ already gets the PNG icons. That is read in code and was never run. The gap is the Windows
  terminals.
- **WezTerm on Windows is switched off by hand.** `direct_graphics` has `Some("WezTerm") => !on_windows` (line 54),
  and the test `should_send_no_images_to_wezterm_on_windows_where_conpty_sits_in_between` pins it. The reason in the
  code: nobody had checked that ConPTY passes the kitty sequences through.
- **What goes out for a PNG icon.** One transmission per icon (`a=t`, in base64 chunks of 4096 characters), then for
  every drawn row a placement `a=p,i=…,p=…,c=2,r=1,C=1,z=-1,q=2`, and `a=d,d=a,q=2` to clear. `q=2` keeps the
  terminal from answering. `OverlayRenderer::compose` (`overlay_renderer.rs`, same folder) writes the row text first
  and the placement after it, inside synchronised output (`ESC[?2026h` … `ESC[?2026l`), with an absolute cursor move
  before each.
- **One terminal query exists.** `PROBE` in `src/modules/terminal_session/infrastructure/pty/terminal_probe.rs` is
  OSC 11 followed by `CSI 6 n`. `probe_terminal` waits up to 300 ms and stops at the first cursor report. Bytes it
  cannot parse are handed to the wrapped shell as if typed. A reply that comes later is dropped for 3 seconds only,
  and only when no cursor report had arrived (`LATE_PROBE` in
  `src/modules/terminal_session/domain/entities/terminal_session.rs`). Outside that window an unknown reply such as
  `ESC [ ? … c` is forwarded to the shell untouched (SPEC §7.2.1).
- **On Windows the wrapper sets the console up itself.** `enter()` in
  `src/modules/terminal_session/infrastructure/pty/platform_windows.rs` turns on
  `ENABLE_VIRTUAL_TERMINAL_PROCESSING` and sets both console code pages to 65001. It does not check what
  `SetConsoleOutputCP` returns, and it does not set `ENABLE_PROCESSED_OUTPUT`: it keeps what it inherited.
  `spawn_resize` asks the console for its size every 250 ms.
- **A frame is one write.** `stdout_terminal_writer.rs` writes the whole frame with one `write_all`. Rust's standard
  library then decides how it reaches the console: with code page 65001 it writes the bytes as they are, otherwise
  it converts to UTF-16 and writes pieces of at most 4096 units **(source: S52, lines 101 to 117 at rustc
  1.95.0)**. Release builds use whatever stable toolchain is current
  (`rustup toolchain install stable` in `.github/workflows`), so a shipped binary may behave differently: on
  Windows, read the same file in the toolchain that builds there (Step 0.1).
- **No setting touches icons.** `settings_catalog.rs` has 29 settings. None turns images off or picks how the slot is
  drawn (`docs/brand-icons-plan.md`, P3).
- **The diagnostic report cannot tell one terminal build from another.** `tabsmith diagnostic` prints `terminal`
  (`TERM_PROGRAM`, else "Windows Terminal" when `WT_SESSION` is set, else `TERM`). It prints neither
  `TERM_PROGRAM_VERSION` nor the graphics support
  (`src/modules/diagnostics/application/collect_diagnostic_report_use_case.rs`).
- **The icons.** `ICON_NAMES` has 161 names, each a PNG in `assets/icons`. 160 are 32×32 and `okteto.png` is 21×21.
  120 have an SVG source (119 icon lines in `assets/icons/simple-icons.txt`, plus `option.svg`); the 41 Amazon Q icons
  are PNG only. `BRANDS` maps 177 commands to 137 brand icons.

### The path of the bytes on Windows

- **Two ConPTYs sit around tabsmith, and icons cross only one.** The first belongs to the terminal: it sits between
  tabsmith's output and the terminal's screen. The overlay, and so every icon byte, crosses this one and no other.
  The second is opened by tabsmith through portable-pty, between tabsmith and the wrapped shell. Only the shell's
  output crosses it ("portable-pty uses the system ConPTY", SPEC §11). So what matters for icons is the ConPTY the
  *terminal* brings, not the one in Windows.
- **The old ConPTY drops image sequences.** Up to Windows Terminal 1.21 it throws away DCS (Sixel) and APC (kitty
  graphics), and lets an OSC it does not know through **(source: S1, S2)**. A WezTerm maintainer said the same of
  APC on 2022-02-28 **(reported: S41)**.
- **The rewritten ConPTY forwards what it does not know.** Pull request 17510, merged 2024-08-01, first shipped in
  Windows Terminal Preview 1.22.2362.0 and stable 1.22.10352.0 **(source: S3, S4, S17, S18)**. It forwards only when
  the console mode has both `ENABLE_VIRTUAL_TERMINAL_PROCESSING` and `ENABLE_PROCESSED_OUTPUT` **(source: S5)**.
  tabsmith sets the first and inherits the second.
- **No released Windows is known to carry the rewritten ConPTY itself** **(inferred: S11, S12)**. A terminal has it
  only when it ships its own copy: Windows Terminal runs its own `OpenConsole.exe` **(source: S13)**, and WezTerm
  loads a `conpty.dll` that sits next to its executable **(source: S38)**.
- **From Windows Terminal Preview 1.25.923.0 an unknown sequence sets off a cursor query.** After each sequence it
  does not know, the next call that asks the console for its size or cursor sends `ESC[6n` to the terminal and waits
  up to about 500 ms **(source: S6, S7)**. tabsmith's 250 ms size poll is such a call. An open issue asks that
  nothing be injected while a long sequence passes **(reported: S8)**. The behaviour is in Windows Terminal Preview
  1.25.923.0 and later and in the ConPTY packages 1.25.260930003 and 1.25.261109001. The 1.22, 1.23 and 1.24 tags do
  not have it. Nor does the package 1.25.260303002, which VS Code bundles: by its number it is older than the change
  **(inferred)**. Whether the query can cut one of tabsmith's sequences in two is **(observe)**. Windows Terminal
  stable 1.25.3131.0, the Sixel target, has the query too. A Sixel should not set it off there: that parser handles
  Sixel as a DCS it knows and takes the unknown-sequence path only in its default case **(inferred from one
  function, `ActionDcsDispatch` in `OutputStateMachineEngine.cpp`, at S21)**.
- **Replies travel another way.** Up to Windows Terminal 1.26.3133.0 the rewritten ConPTY drops an APC that comes
  from the terminal, so a program never receives the answer to a kitty graphics query **(reported: S10)**. A change
  merged to `main` on 2026-11-30 forwards it; no release has it **(source: S9)**. The rewritten ConPTY also keeps
  the first device attributes (DA1) reply for itself and passes later ones on **(source: S21, file
  `src/terminal/parser/InputStateMachineEngine.cpp`)**.

### What each terminal draws

| Terminal on Windows | ConPTY it brings | Kitty graphics | Sixel | Notes |
|---|---|---|---|---|
| Windows Terminal 1.21 or older | old | no | no | |
| Windows Terminal 1.22 or later. Stable 1.25.3131.0 and Preview 1.26.3133.0 were current on 2026-11-11. | rewritten, its own | No: it ignores APC (source: S14). The request is open (S15). Pull request 20872 is open since 2026-10-30, in review, with no date (S16). | Yes (source: S17, S18) | No OSC 1337. No Nerd Font unless the user installs one (source: S28, S29). |
| WezTerm stable `20240203-110809-5046fc22`, still the latest release on 2026-12-03 | old, bundled, from terminal sources of 2023-05-18 | No: the APC does not arrive (source: S1 and S2, the same code at the revision WezTerm bundles) | No: the DCS does not arrive (source: S1, S2, as before) | OSC 1337 arrives (source: S1, S2, as before). Where it draws and how it is erased: (observe). Built-in Nerd Font 3.1.1. |
| WezTerm nightly from commit `4accc37` (2025-02-08) on | 1.22.250204002, bundled (source: S39) | Two user reports: one with a program run in WSL (reported: S41), one that does not name the program (reported: S40). None with a native Windows program under PowerShell: (observe). | Reported to arrive, once with `pwsh.exe` as the shell (reported: S40). Not proposed as a target: WezTerm sizes Sixel in device pixels, so the fixed form below does not fit. It answers DA1 with attribute 4 all the same. | Built-in Nerd Font 3.3.0 from commit `874750e` (2025-02-10) on (source: S45). |
| Classic console host (`conhost.exe` of Windows) | none of its own; old behaviour (inferred) | no | no | Colour emoji are not expected: its GDI renderer has no font fallback (source: S66, a Microsoft post of 2018). Line 7a of run E shows it. Whether it prints image bytes as text: (observe). |
| VS Code 1.121.0 or later | bundled `conpty.dll` 1.25.260303002, used by default from 1.121.0 (source: S46). By its number it is older than the cursor query (inferred). | Only with `terminal.integrated.enableImages`, which is off by default. tabsmith's draw loop fails there by source reading. | Not documented on Windows: the setting's text names only kitty there. Unconfirmed. | Not proposed as a target. |
| Rio 0.5.32 or later (2026-11-15) | 1.25.261109001, bundled (source: S47, S48) | Untested. tabsmith's detection does not list Rio. | | Parked (P4). |
| Tabby 1.0.237 or later (2026-09-25) | bundled, through node-pty (source: S64) | No: its xterm.js image add-on has none (source: S64) | By inference only: the add-on is loaded by default and draws Sixel, and nothing confirms it on Windows. It would answer DA1 with attribute 4 and size Sixel in real pixels, so it must fail the 10×20 test of PR 6. | Sets `TERM_PROGRAM=Tabby` and no version. |
| Alacritty, Warp | | no | no | Warp: S49. |

Only these terminals were looked at. Bobcat, mintty, Contour, Hyper, Wave and Konsole were not, and neither were the
JetBrains terminal, ConEmu and Cmder, forks of VS Code, and Windows reached over SSH (Parked, P14).

Kitty graphics in WezTerm, read in source:

- `enable_kitty_graphics` is on by default **(source: S42)**. A placement with `z=-1` goes under the text, and
  `a=d,d=a` removes placements and keeps the image data. Those are the sequences tabsmith sends.
- Known limits: a delete after a resize can leave images behind (WezTerm issue 2422, open), a placement that moves
  can glitch (WezTerm issue 5892, open), and there are no Unicode placeholders **(reported: S44)**.
- Signs of trouble on the nightly path **(reported)**: the first reporter's kitty picture came out black in a later
  screenshot, and no issue followed (S40). A nightly that does not start after the ConPTY update: WezTerm issue
  6732, open, one reporter. Rio's README says of the same ConPTY family that early 1.22 builds did not restore the
  main screen when a full-screen program exited, and repainted stale content on resize.

Sixel in Windows Terminal, read in source:

- **The cell is always 10×20 pixels for Sixel**, whatever the font **(source: S19)**. The slot is then 20×20, and a
  picture of 20×18 leaves two pixel rows of row background under it. WinGet draws its icon the same way: two columns,
  one row, 20×18 **(source: S34, S35)**. This fixed cell holds for Windows Terminal only.
- **Text erases the picture.** The picture is stored with the text row and painted over the row's text. Writing text
  into a cell removes the picture there, and so do the erase commands **(source: S21, file
  `src/buffer/out/textBuffer.cpp`)**. No command deletes a Sixel.
- **Transparency is one bit.** With the form `ESC P 9;1 q` unset pixels keep the row's colour; a Windows Terminal
  maintainer recommends that form **(reported: S22)**. An opaque picture is filled with colour 0, not the row colour.
- **Three bands keep the cursor in place.** A picture of three six-pixel bands, with no `-` after the last, leaves
  the cursor where it was. A fourth band or a closing `-` on the last row of the scroll region scrolls one line
  **(inferred from source; S23)**.
- **Synchronised output** (mode 2026) is in stable 1.23.20211.0 and Preview 1.24.2372.0 and later. No 1.22 build has
  it **(source: S24, S25)**.
- **The picture data must hold no line feed** **(source: S3; where `DISABLE_NEWLINE_AUTO_RETURN` is not set, a line
  feed becomes CR LF on the way)**.
- **How readable it is** was only simulated, on a Mac, judged by a model, on the dark theme: at 20×18 on a cell of
  exactly 10×20, 139 of the 161 icons are recognisable, 20 doubtful and 2 unreadable (`podman` and `rich`), give or
  take 10. Today's tile shows no brand shape at all. The costs: the icon is squashed by about 10 %, corners are
  stepped, and a 2-pixel strip of row colour shows under it. On another cell size Windows Terminal scales the
  picture, with linear filtering in its Direct3D renderer **(source: S21, file
  `src/renderer/atlas/BackendD3D.cpp`)**; the filter of its Direct2D renderer was not read. On the simulated sheet a
  picture at 200 % with that filter was soft and readable. How it looks on a real screen is **(observe)**: judge it
  by eye in run A (G3).

Nerd Font characters, read in source:

- They are private-use code points. A font has them or the terminal draws a box. Windows Terminal's default font,
  Cascadia Mono, has none **(source: S28)**. `Cascadia Mono NF` exists since Cascadia Code 2404.23 and holds the
  Nerd Fonts 3.1.x set **(source: S55)**.
- **Windows Terminal 1.21 and later never draws U+EF20 to U+EF7F from a font.** It keeps that range for soft fonts
  **(source: S30; reported on 1.24.11911.0: S31; a fix was closed unmerged: S32)**.
- **The set changed in Nerd Fonts 3.3.0** (2024-11-18). Nine code points tabsmith would use draw another brand on
  3.2.1 and older: U+E723 is ansible from 3.3.0 and BlackBerry before **(source: S54)**.
- **20 brand logos are the same on every 3.x** and all sit in the basic plane: android U+E70E, apple U+E711, aws
  U+E7AD, clojure U+E768, dart U+E798, django U+E71D, docker U+E7B0, dotnet U+E77F, firebase U+E787, git U+E702,
  github U+E709, heroku U+E77B, ionic U+E7A9, laravel U+E73F, meteor U+E7A5, nodedotjs U+E719, npm U+E71E, sqlite
  U+E7C4, sublimetext U+E7AA, vim U+E7C5 **(source: S53)**. All 20 names are in `ICON_NAMES`.
- **Every row kind has a character on every 3.x**: subcommand U+EA85, option U+F024, argument U+EB29, file U+EA7B,
  folder U+EA83, history U+EA82, shortcut U+EA61, special U+EA9C, auto-execute U+EB2C **(source: S53)**.
- **Width.** tabsmith counts a private-use character as one column. The ink of a plain Nerd Font can be up to 1.88
  cells wide; a "Mono" variant stays within one. A character followed by a space fits the slot. Windows Terminal
  draws ink that leaves its cell and colours it with the next cell's foreground **(reported: S65)**. So the
  character and the space after it are drawn with one pen. With Windows Terminal's `compatibility.ambiguousWidth`
  set to `wide` (from 1.25, S33) each takes two cells: **(observe: the manual check of PR 4)**. Windows Terminal's
  source gives such a character one cell by default, but an open, unexplained report shows them two cells wide on
  Preview 1.26.2734.0 **(reported: S60)**. If that is real, a slot is three cells wide there and the row tears:
  **(observe: run D3)**.

### What can and cannot be detected

- **WezTerm.** It sets `TERM_PROGRAM=WezTerm` and `TERM_PROGRAM_VERSION` **(source: S43)**. The version is the date
  and time of the build's commit and then its short hash, for example `20240203-110809-5046fc22`
  **(source: S59)**. Two nightly versions quoted in the reports have that form (S40, S41); what the nightly on the
  desk prints is **(observe: probe line 0)**. Both variables are inherited by every program started from a WezTerm
  shell, another terminal included. The version cannot tell whether somebody replaced or removed `conpty.dll`.
- **Windows Terminal.** It sets `WT_SESSION` and `WT_PROFILE_ID` only. A version variable was refused
  **(source: S26)**, and it does not answer XTVERSION. `WT_SESSION` is missing when Windows Terminal takes over a
  console that was started elsewhere **(reported: S27, open)**, and children inherit it.
- **Sixel can be asked for, with care.** A DA1 reply (`CSI c`) with attribute 4 means Sixel arrives
  **(source: S20)**. Windows Terminal 1.25 answers `?61;4;6;7;14;21;22;23;24;28;32;42c` **(source: S21, file
  `src/terminal/adapter/adaptDispatch.cpp`)**; the old ConPTY answered for itself, without the 4. Attribute 4 does
  not prove Windows Terminal or its fixed cell: WezTerm and xterm.js report 4 too **(source: S63, S62)**. Use the
  20×18 form only where the cell size query `CSI 16 t` answers 10 wide and 20 high. Windows Terminal answers that
  query with its virtual cell **(source: S21, file `src/terminal/adapter/adaptDispatch.cpp`)**, so the reply
  expected is `ESC [ 6 ; 20 ; 10 t`: **(observe: probe line 1c)**. WinGet detects Sixel by DA1 and still asks for a
  setting **(source: S36, S37)**.
- **Kitty graphics cannot be asked for** through ConPTY: the reply is dropped (see above).
- **A font cannot be detected.** WezTerm's built-in font is the one case where the font is known.
- **VS Code's image setting cannot be read** from the environment.

## Routes

| Route | Expected to draw on Windows in (by reading; none seen) | How tabsmith would know | Size of the change | Main catch |
|---|---|---|---|---|
| **K. Kitty graphics**, today's `Direct` path | WezTerm nightly builds from 2025-02-08 on (reported, never for a native Windows program under PowerShell). Not Windows Terminal, not WezTerm stable. | `TERM_PROGRAM=WezTerm` and a build date of 20250211 or later in `TERM_PROGRAM_VERSION`. | Small: one match arm, a date parser, tests. PR 3. | No WezTerm release has it, only nightlies. A wrong guess leaves the slot empty. |
| **S. Sixel** | Windows Terminal 1.22 or later. | An opt-in setting; or a start-up query (DA1 with attribute 4, and a cell of 10×20). | Large: a new graphics support, an encoder in the icon tool, 161 new assets, new drawing rules. PRs 5 and 6. | Reverses Q2 of `docs/brand-icons-plan.md`. Never seen. A new query can type its reply into the shell. Windows Terminal may get kitty graphics instead (S16). |
| **N. Nerd Font characters** | Any terminal whose font has them: Windows Terminal once the user installs a Nerd Font, WezTerm always (built in). | It cannot. Opt-in setting only. | Small to medium: a table of code points, one more setting value. PR 4. | One colour. A box without the font. The wrong logo on an older font, outside the 20 safe brands. |
| **I. iTerm2 inline images (OSC 1337)** | WezTerm stable, whose old ConPTY lets an unknown OSC through. | `TERM_PROGRAM=WezTerm` and an older build date. | Medium: a second image protocol with no image id, so the whole file again for every row drawn. Not in this plan (P5). | Placement and erasing unknown. Serves only a build that the next WezTerm release replaces. |

### Recommended order

This is the exploration's recommendation, not a decision.

1. Run the probe on Windows (Step 1). Nothing else is worth starting before it.
2. Sixel for Windows Terminal, if G3 holds (probe lines 4c to 4e; 4f only decides one rule). Read pull request 20872
   first (S16): if kitty graphics ship in Windows Terminal, today's path covers it and the Sixel work is not needed.
3. The date-gated kitty path for WezTerm nightly, if probe line 3a passes.
4. Opt-in Nerd Font characters, only if something is wanted for WezTerm stable now.

The numbers of the pull requests further down are labels, given by size and risk. They are not the build order.
Build PR 1 and PR 2 first. After them the order is the one above, as far as the gates and the user's answers allow:
PR 5, then PR 3, then PR 4 if it is wanted, and PR 6 last. The questions in Step 2 follow the same order. PRs 3 to 6
lean on PR 2 for a way back (W3.5, W6.7).

PR 3 is small and does not depend on PR 5. If G2 holds before the Sixel questions are settled, building PR 3 first
is fine: it also tries the build, install and manual-check loop on Windows with a change of one match arm.

### Not recommended

The exploration's verdicts, each with its reason. None is a decision: the user may reopen any of them.

- **DEC soft fonts.** Same reach as Sixel once detection is safe, one colour, and less readable: 112 of 161
  recognisable against 139, in the simulation. Blank on Windows Terminal's Direct2D renderer, which cannot be
  detected. One shared buffer of 96 glyphs, so 48 icons, left loaded in the pane.
- **The Glyph Protocol.** Only Rio draws it. Windows Terminal declined it on 2026-11-18 (S50). Its handshake needs
  an APC reply that ConPTY drops. It takes vectors only, and 41 icons have none.
- **Block mosaics** (half blocks, sextants). A slot gives 2×2 to 4×4 dots: no logo fits.
- **Reading Windows Terminal's `settings.json`** to guess the font. Several locations, comments in the JSON,
  fragments: brittle.
- **VS Code.** Images are off by default, the setting cannot be detected, and tabsmith's draw loop fails there by
  source reading: `d=a` frees the image data, and the picture hides behind the row's background.
- **A kitty graphics query** to detect support. The reply does not pass ConPTY.
- **Sending image bytes without evidence** of the terminal. An older console may print them as text.
- **A letter tile under a Sixel**, as a fallback when the picture does not draw. Refuted: the tile shows through the
  transparent pixels and in the two pixel rows under the picture.

## How this meets the earlier decisions

`docs/brand-icons-plan.md` is the decision record for icons. A Windows machine changes the ground under three of its
entries. Changing any of them is the user's call: Step 2 asks.

- **Q2, "Images use the kitty graphics protocol only."** Its reason: "Sixel for Windows Terminal was chosen, then
  dropped: nobody here can see it on its target." With Windows Terminal 1.22 or later on the desk, that reason is
  gone. PRs 5 and 6 reverse Q2. Its out-of-scope entry, "Sixel and Windows Terminal images (Q2, dropped): needs a
  Windows Terminal 1.22+ to test on", falls with it.
- **Q6, "The kitty path also serves iTerm2 3.6+ and WezTerm, each only if its manual check passes."** PR 3 applies
  Q6 as written to one more place. Scenario B4.3 left Windows out only because "nobody can check it here". The same
  nine-step manual check gates it, and "A terminal that draws or clears wrongly stays on the fallback" still holds.
- **Out of scope, "Nerd Font glyphs: tabsmith cannot detect the font, so it could only be opt-in."** Still true.
  PR 4 is exactly that opt-in. Taking it into scope is a new decision.
- **Out of scope, "iTerm2's own inline-image protocol".** This plan leaves it out (route I, P5).
- **Parked P3 of that file, "A setting to turn row images off. None exists today." Default: not added.** PR 2 adds
  one. The reason is new: a gate by version or variable can be wrong on Windows (inherited variables, a replaced
  `conpty.dll`), and the failure is an empty slot.
- **Q3 and Q9, the tiles.** No pull request here removes the tile: it stays the fallback. PR 4 and question 7 would
  change what a tile shows, each only if the user says yes.

## Step 0 · Set up the Windows machine

Everything in Step 0 that changes the machine is proposed to the user first, one item at a time: an install
(`winget`, `rustup`, a terminal, a font), a change to `$PROFILE` (`integrations install` and `uninstall`), a
terminal profile or setting, the display scale. The user may prefer to do it by hand.

Every command below is PowerShell. If the agent's shell tool is Git Bash, wrap a command as
`pwsh -NoProfile -Command '<command>'`. A line that sets `$env:PATH` works only inside the command that needs it:
wrapped alone, it sets the path of a shell that then exits. So first run `where.exe bash`, in whichever shell the
tool is. If the first line is under `C:\Program Files\Git`, nothing more is needed. If it is
`C:\Windows\System32\bash.exe`, that is the WSL launcher (the reason CI sets the path, `.github/workflows/ci.yml`):
write `$env:PATH = "C:\Program Files\Git\bin;$env:PATH"; cargo test --locked` as one command.

### 0.1 Tools

From `CONTRIBUTING.md` and `README.md`:

- Windows 10 or later, x64 or arm64.
- Rust 1.85 or later, through `rustup`. CI builds with the latest stable. The repository does not say how to install
  `rustup` itself: `winget install Rustlang.Rustup` (from memory, not checked: confirm with `winget search rustup`),
  or the installer from rustup.rs.
- A C toolchain: the Visual Studio C++ Build Tools (the MSVC linker and C compiler), which the `rustup` installer
  offers to install. `rquickjs`, `zstd` and `ring` (`Cargo.toml`) compile C code. The repository does not list this
  and the exploration did not check it: CI's Windows runner brings the tools.
- Git, with Git Bash first on `PATH` for the shell integration tests.
- PowerShell 7 (`pwsh`). Windows PowerShell 5.1 (`powershell.exe`) is already part of Windows.
- `just` is optional: the commands below are what its recipes run.
- GitHub CLI (`gh`), signed in by the user, to open pull requests (Step 3). The repository does not list it.
- For the agent's own session: `.claude/settings.json` runs `bash .claude/hooks/block-dangerous-git.sh` before
  every shell command of the agent, as a guard against destructive git commands. Do not count on it. Checked on the
  Mac on 2026-12-03: the script reads a top-level `command` key, Claude Code hands a hook the command under
  `tool_input`, and so the script lets every command through. Fed by hand, it blocks the first shape and passes the
  second, and in that session a command whose text matched one of its patterns was not blocked. The fix is not part
  of this plan: tell the user. Until it is fixed, run none of the commands on the script's list (`git reset --hard`,
  a forced push, `git clean`, `git branch -D` and the others), whatever a task says. Once fixed, the guard needs Git
  Bash first on `PATH` for the whole session and a working `python3`: on Windows a bare `python3` is often the
  Microsoft Store alias, which runs no Python (from memory, not checked), and without Python the script passes
  everything, without a message.

```powershell
winget install Microsoft.PowerShell
rustup toolchain install stable
rustc --version
# lasts only for the shell it is typed in: see the top of Step 0
$env:PATH = "C:\Program Files\Git\bin;$env:PATH"
```

The repository is on the machine already if you are reading this. This file and the probe come with the pull
request of branch `docs/windows-icons-plan`: if `main` does not have them yet, start PR 1's branch from that branch
and tell the user: there is no need to wait for the merge. To clone again, type the clone line of `README.md` ("From
source") as two lines: it joins two commands with `&&`, which Windows PowerShell 5.1 does not accept. From the
repository's root:

```powershell
cargo build --locked
cargo test --locked
```

Write the output of `rustc --version` next to the results in Step 1: how the frame reaches the console depends on
the standard library. The file to read is `library\std\src\sys\stdio\windows.rs`, under `lib\rustlib\src\rust` in
the folder that `rustc --print sysroot` names, once `rustup component add rust-src` has put the source there (S52).

### 0.2 Terminals

| Terminal | Version to have | What it is for |
|---|---|---|
| Windows Terminal, stable | 1.22 or later. 1.25.3131.0 was current on 2026-11-11. | The Sixel target. |
| Windows Terminal Preview | 1.26.3133.0 was current on 2026-11-11. | Whether kitty graphics have arrived (S16). |
| WezTerm, stable | `20240203-110809-5046fc22` | The latest release. Expected to draw no picture. |
| WezTerm, nightly | build date 20250211 or later | The kitty target. |
| Classic console host | the `conhost.exe` of this Windows | What a console without the rewritten ConPTY does with the bytes. |
| VS Code | 1.121.0 or later, only if it is already installed | Optional. |

How to install Windows Terminal Preview and a WezTerm nightly was not researched: the agent looks it up on the two
projects' install pages and proposes it to the user. From memory, not checked:
`winget install Microsoft.WindowsTerminal.Preview` puts Preview beside the stable build, and WezTerm's nightly also
comes as a zip that runs from its folder without an installer, beside an installed stable build. One build after
the other is enough.

WezTerm opens `cmd.exe` unless it is told otherwise: `README.md`, "WezTerm on Windows", has the configuration that
makes it open `pwsh.exe`.

### 0.3 A Nerd Font for Windows Terminal

This step serves runs D1 to D3 only, and they serve PR 4 only: ask question 6 first (default: no), and skip the step
on a no.

Windows Terminal brings none. Install `Cascadia Mono NF` from the Cascadia Code release (S55, S56) and make a profile
that uses it as its font, in the stable build and, for run D3, in Preview: they are separate packages with separate
settings (from memory, not checked). From 1.21 a profile's `font.face` takes a list of fonts (S58). If time allows,
also install one plain Nerd Font that is not a "Mono" variant (S57): its wider ink is the harder case for line 6c.
WezTerm needs nothing: its Nerd Font is built in.

### 0.4 How tabsmith hooks into PowerShell

Read this before installing anything, because it decides where the probe may run.

- `tabsmith setup` (or `tabsmith integrations install dotfiles pwsh`) adds a block to `$PROFILE` that dot-sources
  `~/.tabsmith/shell/profile.pre.ps1` and `profile.post.ps1` when they exist (SPEC §5.5).
- The pre script runs only in an interactive shell that was started with interactive switches and no redirection
  (`shell/pre.ps1`). It starts `tabsmith _ pty`, which opens a second ConPTY and runs a new `pwsh` inside it. The
  outer shell then exits with the wrapper's exit code. So the prompt the user sees belongs to a shell *inside*
  tabsmith.
- The wrapper sets `TABSMITH_TERM` for that inner shell. An empty `$env:TABSMITH_TERM` means the shell is not
  wrapped.
- The script files hold the absolute path of the binary that installed them. `tabsmith doctor` reports when they
  point at another binary, and `tabsmith integrations install dotfiles` repairs it.

### 0.5 A shell that tabsmith does not wrap

The probe must not run behind tabsmith's own ConPTY. Starting `pwsh -NoProfile` from a wrapped shell is not enough:
the new shell is still a child of the wrapper.

- **Simplest: run Step 1 before tabsmith is set up on the machine.**
- If tabsmith is already set up, take the hook out, open new tabs, and put it back after Step 1:

  ```powershell
  tabsmith integrations uninstall dotfiles pwsh
  # open a new tab, then check that this prints nothing:
  $env:TABSMITH_TERM
  # after Step 1:
  tabsmith integrations install dotfiles pwsh
  ```

- Or give the terminal a profile whose command line is `pwsh.exe -NoProfile` (and, for the optional run B, one with
  `powershell.exe -NoProfile`). The hook lives in `$PROFILE`, so such a tab is never wrapped.
- Classic console host: from the Run dialog (Win+R), `conhost.exe pwsh.exe -NoProfile` (and, for the optional run
  F, `conhost.exe powershell.exe -NoProfile`). Not tried: if a Windows Terminal window opens instead, the default
  terminal took the console over; tell the user.
- WezTerm: its default `cmd.exe` is not wrapped. The probe commands of Step 1 run from `cmd.exe` as they are.

The probe prints a warning when `TABSMITH_TERM` is set. A run with that warning does not count.

### 0.6 A development build

Needed from Step 3 on, for the manual checks. Do it after Step 1.

```powershell
cargo install --path . --locked
Get-Command tabsmith | Select-Object -ExpandProperty Source
& "$HOME\.cargo\bin\tabsmith.exe" integrations install dotfiles pwsh
& "$HOME\.cargo\bin\tabsmith.exe" doctor
```

- This installs to `~/.cargo/bin`. That copy does not update itself (`README.md`). A copy in `~/.local/bin` is the
  native install and does. The second line shows which copy a bare `tabsmith` runs. If it is the native one, a bare
  `tabsmith setup` would be run by that copy and write its own path into the scripts (SPEC D53), and the manual
  checks would then test the release build. So the last two lines call the development build by its path. Do the
  same in every later command of this plan, or ask the user to take the native copy off `PATH` for the duration.
- `integrations install dotfiles pwsh` stands in for `tabsmith setup`, which asks a question that an agent's tool
  cannot answer (SPEC §2.9).
- If no menu appears in a wrapped `pwsh`, look at PSReadLine before anything else: the menu stays hidden while its
  ListView predictions show under a line that is not empty (`shell/post.ps1`, SPEC §7.5.1).
  `(Get-PSReadLineOption).PredictionViewStyle` says which view is on, and
  `Set-PSReadLineOption -PredictionViewStyle InlineView` switches it for that shell.
- A running `tabsmith.exe` cannot be replaced (SPEC §11). Close every wrapped shell, and run `cargo install` from a
  shell that is not wrapped. That counts for the agent's own session: once the hook is installed, a session started
  from a wrapped tab holds the development build open, and `cargo install` fails. Ask the user to start the agent
  from a tab that is not wrapped (Step 0.5).
- For a quick look without installing, from a shell that is not wrapped:

  ```powershell
  cargo build --locked
  .\target\debug\tabsmith.exe debug shell pwsh
  ```

  `debug shell` runs the wrapper with the post integration only (SPEC §2.10). It is in the SPEC and was not tried
  on Windows.
- `tabsmith diagnostic` and `tabsmith debug logs` are what to attach when something misbehaves.

## Step 1 · Run the probe

The user types the probe's command in the window of each terminal of the run list, from the repository root, in a
shell that tabsmith does not wrap, and says what is on the screen. The agent does not run the probe through its own
shell tool: there the output is captured as text, nobody sees a picture, and section 1 is skipped because the input
is redirected.

**How the answers reach this file.** For each run the user selects lines 0 and 1 in the terminal, copies them and
pastes them to the agent as text, and takes screenshots of the rest: the output is longer than one window. The user
saves the screenshots in a folder outside the repository and gives the agent the path. The agent opens them with its
file tool, fills in the column of that run, and reads the column back to the user, who corrects it. An answer the
agent is not sure of is asked, not guessed.

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File .\scripts\icon-probe.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\icon-probe.ps1
```

The first line runs it under PowerShell 7. The second runs it under Windows PowerShell 5.1 and is for the optional
runs B and F only. Neither edition has run the script yet.

What it does to the machine: it writes to the screen and reads the terminal's replies. It reads the Windows build
from the registry (`HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion`), and it switches the console's output
encoding to UTF-8 for the run and puts it back at the end. It installs nothing, writes no file and uses no network.
Its other side effects:

- Line 9 loads a soft font of two glyphs. In Windows Terminal it stays at U+EF21 and U+EF22 until the tab is closed.
  By the review's reading of the source, every cell in U+EF20 to U+EF7F then shows the soft font, the U+EF3B on
  line 6b included. Read line 6b with that in mind, and close the tab after each run.
- With Windows Terminal's `compatibility.ambiguousWidth` set to `wide`, lines 6a to 6c and 9b shift. Leave that
  setting at its default for the runs: the manual check of PR 4 looks at `wide` once.
- Line 4f is drawn last, on the bottom row of the screen, so the prompt comes back on that row.
- Each query waits at most 400 ms. A reply that comes later is typed into the prompt. Note it: it is a finding for
  PR 6. Clear the line before typing.
- Behind an old console, lines 5a to 5c can show "blank" or "garbage" for a reason that has nothing to do with the
  terminal: PowerShell 7 writes to the console in pieces of 256 characters (source: `WriteBufferSize` in .NET's
  `Console.cs`, not seen; Windows PowerShell 5.1 was not checked), while tabsmith hands over a frame in one write,
  which the standard library may still split ("A frame is one write"). Such an answer there settles nothing.

What the probe cannot show: tabsmith's frame loop. It sends one small picture once. tabsmith sends chunked pictures,
clears them and redraws on every key. A "picture" on line 3a is needed, and it is not enough: the manual checks of
each PR are the real test.

### The runs

| Run | Terminal | PowerShell | Notes |
|---|---|---|---|
| A | Windows Terminal stable, default font | 7 | Judge 4c and 4d at the display scale and font size the user works at, and once more at 150 or 200 %. |
| B | Windows Terminal stable, default font | 5.1 | Optional: see "Order of the runs". |
| C | Windows Terminal Preview, default font | 7 | |
| D1 | Windows Terminal stable, profile with `Cascadia Mono NF` | 7 | |
| D2 | Windows Terminal stable, profile with the plain Nerd Font, if one is installed | 7 | The harder case for line 6c. |
| D3 | Windows Terminal Preview, profile with `Cascadia Mono NF` | 7 | Lines 6a and 6c against line 8: the check of the two-cell report (S60). |
| E | Classic console host | 7 | |
| F | Classic console host | 5.1 | Optional, as run B. |
| G | WezTerm stable | 7 | |
| H | WezTerm nightly | 7 | If it does not start, that is WezTerm issue 6732: record it and tell the user. |
| I | VS Code terminal, only if cheap | 7 | Needs `terminal.integrated.enableImages` on and `terminal.integrated.gpuAcceleration` not `off`. |
| J | `pwsh -NoProfile` started from the Run dialog while Windows Terminal is the default terminal | 7 | The whole probe runs; only lines 0, 1a, 1c and 4c are read. First check that Windows Terminal is the default terminal: in its settings, under Startup, "Default terminal application" (from memory, not checked). The window does not open in the repository: `cd` there first. |

**Order of the runs.** Do run A first and read G1 at once: if the probe stops with a PowerShell error, fix it before
the user does another run. Then G and H: with A they feed G1, G2 and G3, the gates of the first pull requests. Then
C, E and J: C completes G6, which PR 5 waits for, and J completes G5. Runs D1 to D3 and Step 0.3 serve PR 4 only: ask
question 6 (default: no) before installing a font, and skip them on a no. Skip run I unless the user asks for it.

Runs B and F, under Windows PowerShell 5.1, are optional: do them only if they are cheap. tabsmith integrates with
PowerShell 7 only (`README.md`, "Supported platforms" and "WezTerm on Windows"; SPEC F25 has Windows PowerShell 5.1
as SHOULD). A terminal draws the same whichever edition writes the bytes, and tabsmith writes its own frames. So
those two runs only show that the script itself is portable, and how that edition writes to the console.

A run whose terminal is not on the machine stays empty in the tables. A gate that needs it stays open, the pull
requests behind that gate wait, and the rest goes on.

| Gate | Runs it needs |
|---|---|
| G1 | A |
| G2 | H, and G as the counter-check |
| G3 | A |
| G4 | D1, D3 and G; D2 if a plain Nerd Font is installed |
| G5 | A, C and J, and B and D1 to D3 if they were run; E, G and H as "another terminal" |
| G6 | A and C, and B if it was run |
| G7 | E, and F if it was run |

Where each run's terminal version is read: Windows Terminal, in its About dialog (the environment does not carry
it); WezTerm and VS Code, `TERM_PROGRAM_VERSION` on line 0; the classic console host, the Windows build on line 0.
The font and its size are read in the terminal's settings, the display scale in the settings of Windows.

### What each line shows

| Line | What it shows | What its answer feeds |
|---|---|---|
| 0 | PowerShell edition and version, Windows build, console encoding, VT support, and the terminal's variables (`TERM_PROGRAM`, `TERM_PROGRAM_VERSION`, `WT_SESSION` and others) | Names the run. Shows what detection could read: G2 (the WezTerm version), G5 (`WT_SESSION`). |
| 1a | The reply to DA1 (`CSI c`) | G5. Attribute 4 means Sixel arrives. A reply with both 4 and 7 was not written by the old ConPTY, which answers in the terminal's place without the 4. It does not name Windows Terminal: mlterm, which has a Windows build, reports both (source: S61). |
| 1b | The reply to XTVERSION | Whether a terminal gives its name when asked. Nothing is expected from Windows Terminal. |
| 1c | The reply to `CSI 16 t`, the cell size in pixels | G5. 10 wide and 20 high marks Windows Terminal's fixed cell. |
| 1d | The reply to `CSI 14 t`, the window size in pixels | Context for 1c. |
| 1e | A kitty graphics query, then DA1 | Whether a kitty reply reaches a program. On Windows a missing reply is not a "no". |
| 2 | One kitty command that sends and draws | Kitty graphics drawn at all. |
| 3a | Kitty in tabsmith's order: row text first, picture after | G2. Today's path works unchanged. |
| 3b | Kitty in the other order | Matters only if 3a fails. |
| 4a, 4b | Sixel in its plain form: a 16×12 shape, then the 20×18 git icon | Sixel drawn at all. |
| 4c | Sixel in the form for Windows Terminal (`ESC P 9;1 q`) | G3. The icon fills the slot and the word after it stays in its column. |
| 4d | 4c on the selected-row colour | G3. "clean" means one picture serves every row colour. |
| 4e | 4c, then two spaces written over it | G3. "empty" means text erases the picture, the only way to remove one. |
| 4f | 4c on the bottom row of the screen | G3. "one row" means a picture on the last row does not scroll the screen. |
| 5a | An OSC 1337 picture, plain | Route I drawn at all. |
| 5b | OSC 1337 in the form tabsmith would send | Route I fills the slot. |
| 5c | 5b without saving and restoring the cursor | Route I: whether `doNotMoveCursor=1`, a WezTerm extension (S51), is honoured. |
| 6a | Nerd Font characters, one or more from each icon set | G4. A Nerd Font is present, and which sets. |
| 6b | Characters that exist only from a given Nerd Fonts version | G4. The font's version, and the reserved range. |
| 6c | A font character as the tile | G4. Character and space fit two columns. |
| 7a | Wide emoji | Emoji rows keep their width. Feeds question 7 (Parked, P15). |
| 7b, 7c | Half blocks, sextants | Only checks a "not recommended" verdict. |
| 8 | Today's tile | The baseline, and the reference column for every other line. |
| 9, 9a, 9b | A soft font download, then two ways to show it | Only checks a "not recommended" verdict. |

### What the research expects

These are expectations from reading, not observations. A result that differs is a finding: stop, write it down, and
tell the user before building on the part of this plan it touches.

- **How the probe prints.** Line 0 shows each variable as a name and a value in two columns, with `(unset)` for one
  that is not set. Section 1 shows ESC as `\e`.
- **Runs A and C, and B if it was run.** 1a holds `;4;`. 1c is `\e[6;20;10t`. 4a to 4c are "picture". 2, 3a, 3b
  and 5a to 5c are "blank", not "garbage". 6a shows a box or an empty cell for each character. 7a shows colour
  emoji. In run C a "picture" on line 2 or 3a means kitty graphics have arrived (G6).
- **Runs D1 to D3.** 6a shows the characters of the older sets. 6b never shows U+EF3B from the font. 6c is "tile",
  with the word after it in line 8's column. In D3 that column is the open point: one report has every such
  character two cells wide on Preview 1.26 (S60). In D2 the plain font may cut 6c off or shift it.
- **Run E, and F if it was run.** 1a has no `;4;`. Whether lines 2 to 5 leave nothing or print text is the point
  of the run. 7a shows boxes or plain outlines, not colour emoji (S66).
- **Run G.** Line 0 shows `TERM_PROGRAM` as `WezTerm` and `TERM_PROGRAM_VERSION` as `20240203-110809-5046fc22`. 2,
  3a, 3b and 4a to 4c are "blank". 6a shows characters from the built-in font. 5a to 5c: unknown.
- **Run H.** 2 and 3a are "picture", and in 3a the picture sits under the text. Write down the colours too: the
  icon is a white mark on an orange-red square, and one reporter's picture came out black. 3b may be "blank": in
  WezTerm, text written into a cell should replace the picture there (inferred from source), and 3b writes two
  spaces over the placed picture. That agrees with the reading and does not count against PR 3. 1a holds `;4;`, and
  1c reports the real cell, 10 by 20 only by chance; 4a to 4c may draw, at the wrong size. This would be the first
  time kitty graphics from a native Windows program under PowerShell are seen in WezTerm.
- **Run J.** `WT_SESSION` shows `(unset)` on line 0, while 1a holds `;4;` and 4c is "picture".

### Results

Fill these in and commit this file (PR 1). Use the probe's own answer words. Everywhere, add a note when a picture
is drawn outside its slot, or when the word after the slot does not start in the column where line 8 has its `git`:
the "Notes" block below has a line for each run. A screenshot of the whole output is the easiest record to work
from; by default screenshots are not committed, because they can show paths and names; the user may decide
otherwise. A run that was not done (B or F, D1 to D3 after a no to question 6, I) keeps its empty column.

`rustc --version`: _to fill in_

| Run | Terminal version | Font and size | Display scale | Windows build | PowerShell version | Date |
|---|---|---|---|---|---|---|
| A | | | | | | |
| B | | | | | | |
| C | | | | | | |
| D1 | | | | | | |
| D2 | | | | | | |
| D3 | | | | | | |
| E | | | | | | |
| F | | | | | | |
| G | | | | | | |
| H | | | | | | |
| I | | | | | | |
| J | | | | | | |

Lines 0 and 1a to 1e are copied as printed, one block per run, below the table. Before a block is pasted here, cut
every path out of a `VSCODE_` or `WEZTERM_` value: WezTerm's variables hold the paths of its executable, its
configuration file and its socket, under the user's profile (from memory, not checked: the probe prints whatever is
set). Leave out anything else that names a person or a machine, and search each block for `\Users\` once more before
the commit.

| Line | Answer words | A | B | C | D1 | D2 | D3 | E | F | G | H | I | J |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 | picture / blank / garbage | | | | | | | | | | | | - |
| 3a | picture / blank / garbage | | | | | | | | | | | | - |
| 3b | picture / blank / garbage | | | | | | | | | | | | - |
| 4a | picture / blank / garbage | | | | | | | | | | | | - |
| 4b | picture / blank / garbage | | | | | | | | | | | | - |
| 4c | picture / blank / garbage | | | | | | | | | | | | |
| 4d | clean / boxed / blank / garbage | | | | | | | | | | | | - |
| 4e | empty / picture (counts only where 4c is "picture") | | | | | | | | | | | | - |
| 4f | one row / split (counts only where 4c is "picture") | | | | | | | | | | | | - |
| 5a | picture / blank / garbage | | | | | | | | | | | | - |
| 5b | picture / blank / garbage | | | | | | | | | | | | - |
| 5c | in place / moved (counts only where 5b is "picture") | | | | | | | | | | | | - |
| 6a | per character: glyph / blank / garbage | | | | | | | | | | | | - |
| 6b | per character: glyph / blank / garbage; for U+E723 say which logo | | | | | | | | | | | | - |
| 6c | tile, or say what is cut off or shifted | | | | | | | | | | | | - |
| 7a | glyph / blank / garbage | | | | | | | | | | | | - |
| 7b | glyph / blank / garbage | | | | | | | | | | | | - |
| 7c | glyph / blank / garbage | | | | | | | | | | | | - |
| 8 | glyph / blank / garbage | | | | | | | | | | | | - |
| 9, the heading | clean / characters after it | | | | | | | | | | | | - |
| 9a | drawing / red / ascii / blank / garbage | | | | | | | | | | | | - |
| 9b | drawing / red / ascii / blank / garbage | | | | | | | | | | | | - |
| A reply typed at the prompt | no / after which line | | | | | | | | | | | | |

Notes, one line per run: a picture outside its slot, a shifted word, the colours of a picture, and for run A how
4c and 4d look at the second display scale.

```text
Run A:
Run B:
Run C:
Run D1:
Run D2:
Run D3:
Run E:
Run F:
Run G:
Run H:
Run I:
Run J:
```

Lines 0 and 1, as printed:

```text
Run A:

Run B:

Run C:

Run D1:

Run D2:

Run D3:

Run E:

Run F:

Run G:

Run H:

Run I:

Run J:
```

## Step 2 · Decide

### Gates

- **G1, the probe runs.** Read this gate right after run A, before any other run. If the probe ends without a
  PowerShell error in run A, go on. Only a run in a terminal window counts, one in which each of lines 1a to 1e
  printed a reply or "(no reply)": a run through a tool prints "skipped: input is redirected" there and never runs
  the code that reads replies. Otherwise fix `scripts/icon-probe.ps1`, commit, and run it again: no other gate
  counts before that. An error under Windows PowerShell 5.1 (runs B and F, if they were run) is fixed in its own
  commit and holds up nothing else.
- **G2, kitty graphics in WezTerm.** If line 3a says "picture" in run H, and line 0 of run H shows `TERM_PROGRAM`
  as `WezTerm` with a `TERM_PROGRAM_VERSION` that starts with a date of 20250211 or later, then PR 3 may go to its
  manual check. If 3a says "picture" and the version has another form, stop and show the user line 0 before
  choosing how to gate. If 3a says "blank" and 3b says "picture", stop and tell the user: the order of text and
  picture would have to change for every terminal. If line 2 or 3a says "blank" otherwise, that is inconclusive,
  not a "no": no terminal has drawn the probe's kitty lines yet, so the payload can be at fault as well as the
  terminal. Do not build PR 3 on it and do not drop it either: tell the user. One run of the probe under
  PowerShell 7 in WezTerm or kitty on macOS or Linux, where kitty graphics are known to draw, tells the two apart.
  On Windows, if WSL is installed, a kitty picture sent from a Linux shell in the same WezTerm nightly window is
  the one case with a report (S41): a picture there, with "blank" on lines 2 and 3a, clears the terminal and points
  at the probe or at the path of a native program. The plan has no tested command for it. If any of 2, 3a or 3b
  says "picture" in run G, the research is wrong about WezTerm stable: tell the user before choosing a date. Any
  other answer, "garbage" included: the gate is not met. Record it, do not build PR 3, and tell the user.
- **G3, Sixel can be drawn.** If in run A line 4c says "picture" inside its slot with the next word in line 8's
  column, 4d says "clean" and 4e says "empty", then PR 5 can be built as written. Judge 4c and 4d twice: at the
  display scale and font size the user works at, and at 150 or 200 %. The readability numbers hold for a cell of
  exactly 10×20 pixels, so write down for both whether the icon still reads or smears. If 4d says "boxed",
  transparency failed and every row colour needs its own picture: ask the user whether Sixel is still wanted. If
  4e says "picture", nothing removes a Sixel: stop, the route is closed. If 4f says "split", PR 5 keeps its rule
  that an icon is never drawn on the last screen row; if it says "one row", that rule may go. Lines 4a to 4c are
  also the control for the Sixel payload: if all three are "blank" in a Windows Terminal 1.22 or later, suspect
  the probe before the terminal. Any other answer (4c "blank" or "garbage", 4c "picture" outside its slot, 4d
  "blank" or "garbage"): the gate is not met. Record it, do not build PR 5, and tell the user.
- **G4, Nerd Font characters fit.** If line 6a shows glyphs and 6c says "tile", with the word after it in line 8's
  column, in runs D1, D3 and G, PR 4 can be built as written. D3 checks the report that Windows Terminal Preview
  1.26 draws these characters two cells wide (S60): if the word is shifted there and not in D1, tell the user
  before building PR 4. If 6a is "blank" in D1, the profile does not use the font: correct the profile and run
  again. If 6c is cut off or shifted in D2 only, with the plain Nerd Font, PR 4 may still ship and its
  documentation asks for a "Mono" variant. If 6c fails in D1 too, do not build PR 4. If Windows Terminal passes and
  WezTerm fails, or the reverse, tell the user: PR 4 would then serve one terminal only. Any other answer: the
  gate is not met. Record it, do not build PR 4, and tell the user.
- **G5, Sixel can be detected.** If in every Windows Terminal run (A, C and J, and B and D1 to D3 if they were run)
  line 1a holds attribute 4 and line 1c reports a cell 10 wide and 20 high (`\e[6;20;10t`), and in no run of another
  terminal both are true, then PR 6 has what it needs. Otherwise the gate is not met: record which run broke it, do
  not build PR 6, and tell the user. PR 5, the opt-in, does not depend on it. Lines 1a to 1d have no control of
  their own: the probe reads a reply as key presses (`Ask`), and that was never tried. If 1a says "(no reply)" in
  run A while 4c says "picture", suspect the reader before the terminal: Windows Terminal 1.25 answers DA1 by source
  (S21). Look for the reply at the next prompt, and fix the probe before reading this gate. If run J shows
  `WT_SESSION` as `(unset)` with 4c "picture", detection by `WT_SESSION` is ruled out for good. If a reply was typed
  into the prompt in any run, write down which in the results table: PR 6 has to survive that terminal.
- **G6, kitty graphics in Windows Terminal.** If line 2 or 3a says "picture" in run A or C (or in B, if it was run),
  stop all Sixel work and tell the user: kitty graphics have arrived there, and the question becomes how to
  recognise that build. Whatever the probe says, read pull request 20872 (S16) again before PR 5.
- **G7, the classic console.** If lines 2 to 5 say "garbage" in run E (or in F, if it was run), the rule "never send
  image bytes without evidence of the terminal" is confirmed, and every PR keeps `Off` as the answer for an unknown
  terminal. Otherwise nothing changes: this plan sends none either way.
- **Route I.** If line 5b says "picture" in its slot and 5c says "in place" in run G, write it into "Parked" as
  drawable once. The plan keeps it parked, because how to erase it is still unknown. Tell the user what was seen.

### Questions for the user

Ask one at a time, in this order, which is the recommended order. Each default is the exploration's suggestion.
Write each answer into the table under "Decisions".

Question 6 is asked earlier, before Step 0.3: its answer decides whether runs D1 to D3 are done.

1. Should `tabsmith diagnostic` report the terminal's version and how the session draws the icon slot (the code
   part of PR 1)? **Default: yes.**
2. Should tabsmith get a setting for how the icon slot is drawn, named `autocomplete.icons`, with the values
   `"auto"` and `"tiles"` (PR 2)? It changes P3 of `docs/brand-icons-plan.md`. Say when asking: a no closes PR 4 and
   PR 5 (and PR 6 with PR 5), which are further values of that setting, and leaves PR 3 with no way back to tiles.
   **Default: yes, before any route ships.**
3. Should Q2 of `docs/brand-icons-plan.md` ("Images use the kitty graphics protocol only") be reopened, so that
   Windows Terminal gets icons through Sixel? **Default: yes, if G3 holds and G6 does not stop it.**
4. If yes to 3: should Sixel stay opt-in, or should tabsmith also find it with a start-up query? **Default: opt-in
   first (PR 5). PR 6 only after PR 5 has been used, and only if G5 holds.**
5. Should WezTerm on Windows get the PNG icons behind a build-date gate? Ask P17 with it: a guard against inherited
   variables. **Default: yes, if G2 holds and the manual check of PR 3 passes.**
6. Should Nerd Font characters come into scope, as an opt-in? **Default: no, unless something is wanted now for
   WezTerm stable or for Windows Terminal without Sixel.**
7. Where no picture can be drawn, should a row show a colour emoji for its kind instead of the letter? Ask after
   line 7a of run A has been read. It is the one route that changes what a Windows Terminal user with the
   default font sees with no protocol, no query and no font. It shows row kinds only, never a brand, and the
   classic console is not expected to draw colour emoji (S66). **No default: the research left it as a product
   decision (Parked, P15).**

### Decisions

Fill this in as the gates are read and the questions are answered, and commit it with the results (PR 1). A build
that fails a step of a manual check is recorded here too, with the step.

| Item | Verdict or answer | Date | Notes |
|---|---|---|---|
| G1 | | | |
| G2 | | | |
| G3 | | | |
| G4 | | | |
| G5 | | | |
| G6 | | | |
| G7 | | | |
| Route I | | | |
| Question 1 | | | |
| Question 2 | | | |
| Question 3 | | | |
| Question 4 | | | |
| Question 5 | | | |
| Question 6 | | | |
| Question 7 | | | |
| Manual checks: the pull request, the build, the step that failed | | | |

### Progress

One line per pull request, changed in the commit that changes its state, so that a new session knows where to go on.

| PR | Branch | Pull request | State: not started, open, merged, or dropped (with the reason) |
|---|---|---|---|
| 1 | | | |
| 2 | | | |
| 3 | | | |
| 4 | | | |
| 5 | | | |
| 6 | | | |

## Step 3 onward · The work, as six pull requests

Each PR is its own branch from `main`, named `<type>/<short-description>` (PR 1 from `docs/windows-icons-plan` if
that pull request is not merged yet: Step 0.1). The numbers are labels: the build order is under "Recommended
order". Each updates SPEC §7.4.2 and `docs/ubiquitous-language.md` for what it changes. The layer rules are checked
by `src/architecture_tests.rs`: domain and application code may use the standard library and `unicode_width` only.
Scenario ids (`W3.1`) are for naming tests. Test names below follow the existing style, `should_<behaviour>`; they
are proposals.

**Pull requests.** The agent pushes the branch and opens the pull request with `gh pr create` (GitHub CLI: it is
not in the repository's tool list, and the user signs it in; check with `gh auth status`). The agent does not merge
unless the user says so: the user merges once CI is green. Where a gate says "PR 2 merged" and it is not, start the
next branch from that branch, name it as the base (`gh pr create --base <branch>`), and say so in the description.
Before each push run what CI runs: `cargo build --locked`, `cargo test --locked` and
`cargo test --locked --release -- --ignored all_bundle_modules`. Keep the table under "Progress" (Step 2) up to
date.

Line numbers in this file are those of `main` at commit `370528f`. PR 1 and PR 2 move them (`session_launcher.rs`,
`docs/SPEC.md`): from then on find the place by the name or the quoted text, not by the number.

### PR 1 · Probe results, the ConPTY line that does not say which ConPTY, two more facts in the diagnostic report

**Goal.** Record what Step 1 found, make the one SPEC line that says "ConPTY" say which of the two it means, and
make a bug report from Windows name the terminal build and how the icon slot is drawn.

**Gate.** G1 for the results. The SPEC line waits for one picture seen on Windows (line 4c of run A, or line 3a of
run H). Without one, write the sentence about forwarding as "by source reading (S3), not seen", as §11 does for its
other unverified points. The code part (W1.1 to W1.3) also waits for the user's answer to question 1.

**Behaviour.**

- **W1.1 The terminal's version is reported**
  - **Given** `TERM_PROGRAM_VERSION` is `20240203-110809-5046fc22`
  - **When** the diagnostic report is collected
  - **Then** `[environment]` has a `terminal-version` row with that value, right after `terminal`
- **W1.2 No version**
  - **Given** no `TERM_PROGRAM_VERSION`
  - **When** the diagnostic report is collected
  - **Then** the `terminal-version` value is missing, as `shell-version` is when there is no shell
- **W1.3 The session says how it draws the icon slot**
  - **Given** a wrapped session whose graphics support is `Direct`
  - **When** the diagnostic report is collected in that session's shell
  - **Then** `[env-vars]` has `TABSMITH_GRAPHICS` with the value `kitty` (`tmux` for `Tmux`, `off` for `Off`)

**Changes by layer.**

- Application: `src/modules/diagnostics/application/collect_diagnostic_report_use_case.rs`, in
  `environment_section`. W1.1 and W1.2 need only `self.host.non_empty_env`.
- W1.3 needs no code in diagnostics, and must not get any. `tabsmith diagnostic` is another process than the
  wrapper that draws: a row worked out there from `kitty_graphics::detect` would say what the environment allows,
  not what the session draws, and it would be wrong from PR 2 on (`"tiles"`, later the probe's answers, which only
  the wrapper holds). No diagnostics file may import another module's infrastructure either
  (`crosses_module_boundary` in `src/architecture_tests.rs`). The wrapper tells its child instead, as it does with
  `TABSMITH_TERM`, and the report already prints every `TABSMITH_` variable (`REPORTED_PREFIX`).
- Domain: `src/modules/terminal_session/domain/value_objects/wrapped_shell_command.rs`. `in_session` sets one more
  variable, from the graphics support it is given. The name `TABSMITH_GRAPHICS` is a proposal.
- Infrastructure: `session_launcher.rs` keeps the graphics support it hands the renderer (line 77) and passes it to
  `in_session` (line 102). From PR 2 on that is the support after the setting was applied. A later PR that adds a
  variant to `GraphicsSupport` adds its word here.

**Tests first.** In `collect_diagnostic_report_use_case.rs`, with `InMemoryDiagnosticHost::default().with_env(…)`:
`should_report_the_terminal_version_after_the_terminal`,
`should_report_a_missing_terminal_version_without_term_program_version`. Update
`should_list_the_environment_rows_in_the_order_of_the_report`, which pins the row keys. In
`wrapped_shell_command.rs`: `should_tell_the_child_the_graphics_support_of_the_session`, and update the two tests
of `in_session` that list the variables.

**Manual check.** `tabsmith diagnostic` in a wrapped shell, in WezTerm and in Windows Terminal. `terminal-version`
is true in WezTerm and missing in Windows Terminal, which sets no version. `[env-vars]` shows `TABSMITH_GRAPHICS`,
and its value agrees with what the rows show: `off` where they show tiles.

**Docs.**

- This file: the results of Step 1.
- SPEC §11, "ConPTY re-rendering" (line 2906). It speaks of one ConPTY. Say which: the system ConPTY behind
  portable-pty, between tabsmith and the shell, which repaints from its own buffer on every released Windows as far
  as is known. Add that tabsmith's own output crosses the *terminal's* ConPTY, and that from ConPTY 1.22 that one
  forwards what it does not know instead of repainting (S3): seen or not seen, as the gate says. The side-loaded
  `conpty.dll` fallback concerns only the ConPTY between tabsmith and the shell.
- SPEC §2.10, the `diagnostic` entry: the new row. SPEC §3.4 and §4.4 step 6: the new variable.

### PR 2 · A setting for how the icon slot is drawn

**Goal.** One string setting that gives every later route an opt-in and a way back. This PR brings two values:
`"auto"` (today's behaviour) and `"tiles"`.

**Gate.** The user's answer to question 2. Needed before PR 4 and PR 5, which are values of this setting. PR 3
works without it, but then has no way back (see its gate).

**Behaviour.**

- **W2.1 Auto is the default and changes nothing**
  - **Given** no `autocomplete.icons` in the settings
  - **When** a session starts
  - **Then** graphics support is what detection says, as today
- **W2.2 Tiles everywhere**
  - **Given** `autocomplete.icons` is `"tiles"`, in a terminal where detection says `Direct` or `Tmux`
  - **When** a session starts
  - **Then** graphics support is `Off`, rows show tiles, and no kitty graphics byte is sent
- **W2.3 A value it does not know**
  - **Given** `autocomplete.icons` holds any other text
  - **When** a session starts
  - **Then** it behaves as `"auto"`
- **W2.4 The catalog lists it**
  - **Given** the settings catalog
  - **When** every definition is listed
  - **Then** there are 30, and `autocomplete.icons` is one of them, with default `"auto"`
- **W2.5 It is read at launch**
  - **Given** a running session
  - **When** the setting changes
  - **Then** that session keeps its graphics support; a new shell uses the new value (see Parked, P2)

**Changes by layer.**

- Domain, settings: `src/modules/settings/domain/services/settings_catalog.rs`: one constant next to
  `AUTOCOMPLETE_THEME` and one row in `CATALOG`.
- Domain, the choice: "a setting and what detection found give what the dropdown draws" is a pure rule, and the
  repository keeps its twin for the theme in `src/modules/dropdown/domain/services/theme_resolver.rs`
  (`resolve_theme`, with `ThemeChoice` parsed from the setting). Put the choice next to it: a service that takes
  `&Settings` and the detected `GraphicsSupport` and returns the `GraphicsSupport` to draw with, and a value object
  parsed from the setting as `ThemeChoice` is. Its tests sit in the same file and build `Settings` from JSON, as
  those of `theme_resolver.rs` do, so W2.1 to W2.3 need no terminal. PRs 4, 5 and 6 extend this service and put
  their tests "for the choice" in its file.
- Application: no new code. `src/modules/settings/application/list_setting_definitions_use_case.rs` has a test that
  counts 29.
- Infrastructure: `src/modules/terminal_session/infrastructure/pty/session_launcher.rs`, where `settings` is in
  scope and `.with_images(kitty_graphics::detect())` is called (line 77), only calls the service.

**Tests first.** `should_default_the_icons_to_auto` (the model is `should_default_the_theme_to_dark`). Update
`should_list_every_documented_setting_in_catalog_order` to 30. For the choice, in the new service's file:
`should_keep_the_detected_graphics_support_when_icons_are_auto`,
`should_draw_tiles_when_icons_are_tiles_whatever_the_terminal`,
`should_treat_an_unknown_icons_value_as_auto`.

**Manual check.** On any machine with kitty or Ghostty, or in WezTerm after PR 3: set
`tabsmith settings autocomplete.icons tiles`, open a new shell, rows show tiles. Set it to `auto`, open a new shell,
PNG icons are back. On Windows no terminal is `Direct` before PR 3, so `"tiles"` changes nothing that can be seen
there: merge this PR on its tests, and run this check in the manual check of PR 3 (W3.5) or of PR 5, whichever is
built first, or on a Mac.

**Docs.** SPEC §3.3 (the catalog table, near the `autocomplete.theme` row). `README.md`, the settings highlights.
`docs/ubiquitous-language.md`, where `SettingsCatalog` says "The 29 definitions". `docs/brand-icons-plan.md` P3: a
dated note that it was added, and why.

### PR 3 · Kitty graphics in WezTerm on Windows, behind a build-date gate

**Goal.** WezTerm builds on Windows that bundle the rewritten ConPTY get the PNG icons. Older builds keep the tiles.

**Gate.** G2, the user's answer to question 5, and PR 2 merged. If the user declined the setting (question 2), this
PR can still be built, without W3.5: tell the user first that a WezTerm user then has no way back to tiles, and
say so in the pull request. The date gate is required, never a plain removal of `!on_windows`: with WezTerm stable
the slot would be two empty cells, since the slot text under a PNG is two spaces.

**Why 20250211.** The commit that bundles ConPTY 1.22.250204002 is dated 2025-02-08 23:01 UTC (S39), so 20250209
would do for ConPTY alone. 20250211 also lies after the commit that brought the 3.3.0 font (2025-02-10), so one date
serves this PR and any later use of the built-in font.

**Behaviour.**

- **W3.1 A build with the rewritten ConPTY**
  - **Given** WezTerm on Windows, outside tmux, whose `TERM_PROGRAM_VERSION` starts with a date of 20250211 or later
  - **When** graphics support is detected
  - **Then** it is `Direct`
- **W3.2 An older build**
  - **Given** WezTerm on Windows with `TERM_PROGRAM_VERSION` `20240203-110809-5046fc22`
  - **When** graphics support is detected
  - **Then** it is `Off`, and rows show tiles
- **W3.3 No version, or one it cannot read**
  - **Given** WezTerm on Windows with no `TERM_PROGRAM_VERSION`, or one that does not start with eight digits
  - **When** graphics support is detected
  - **Then** it is `Off`
- **W3.4 Off Windows nothing changes**
  - **Given** WezTerm on macOS or Linux, whatever its version
  - **When** graphics support is detected
  - **Then** it is `Direct`, as today
- **W3.5 The way back**
  - **Given** W3.1 and `autocomplete.icons` is `"tiles"`
  - **When** a session starts
  - **Then** graphics support is `Off` (W2.2)

**Changes by layer.**

- Infrastructure only: `src/modules/terminal_session/infrastructure/adapters/kitty_graphics.rs`. In
  `direct_graphics`, the arm `Some("WezTerm") => !on_windows` becomes: true off Windows, and on Windows true only
  when the version passes the date. Write the date check like `iterm2_has_kitty_graphics` and `leading_number`
  just below it. Rewrite the doc comment above `direct_graphics` (lines 45 to 48).
- Before writing the parser, read the real value on line 0 of run H. The form is read in source (S59) and quoted
  in reports for two nightlies; nobody on this project has seen a nightly print it.

**Tests first.** In `kitty_graphics.rs`, with `env_with` and `direct_graphics(var, true)`. Replace
`should_send_no_images_to_wezterm_on_windows_where_conpty_sits_in_between` by
`should_send_images_directly_to_wezterm_on_windows_from_the_20250211_build`,
`should_send_no_images_to_wezterm_on_windows_older_than_the_20250211_build`,
`should_send_no_images_to_wezterm_on_windows_without_a_version` and
`should_send_no_images_to_wezterm_on_windows_with_a_version_it_cannot_read`.
`should_send_images_directly_to_wezterm` stays as it is.

**Manual check, with the user watching.** In WezTerm nightly, in a wrapped `pwsh` 7, with the development build.
These are the nine steps of `docs/brand-icons-plan.md`, PR 4:

1. Icons appear in the slot on the first menu, aligned with the row.
2. Row text is not covered: the picture sits under the text.
3. Moving the selection up and down leaves no stale icon (WezTerm issue 5892 is about a placement that moves).
4. Scrolling a long list updates the icons (the same issue).
5. Esc removes every icon.
6. A menu drawn above the cursor, at the bottom of the screen, looks the same.
7. Resizing the window leaves no stray icon (WezTerm issue 2422 is about exactly this).
8. `vim` then quit, and `clear`, leave no icon behind.
9. A tinted badge row (a shortcut row) draws.

And for Windows: type twenty characters fast, hold an arrow key through the rows, resize while the menu is open.
Look for base64 text or a reply at the prompt, for flicker, and for lag. Then open WezTerm stable: rows show tiles.
Then, in the nightly, set `autocomplete.icons` to `tiles` and open a new shell: rows show tiles, and with `auto`
the PNG icons are back (W3.5, which is also the manual check of PR 2).

If no menu appears at all, see the PSReadLine note in Step 0.6. If step 7 or step 8 fails, do the same thing (the
resize, or starting and leaving a full-screen program) in a shell that tabsmith does not wrap, before blaming
tabsmith: early builds of ConPTY 1.22 are said to repaint stale content on resize and not to restore the screen
when such a program exits (the signs of trouble under "What each terminal draws").

If the menu appears and the icon slots are empty, although the probe drew the picture in the same terminal (line 3a
of run H), look in this order:

1. `tabsmith diagnostic` in that shell. If PR 1 added `TABSMITH_GRAPHICS`, it says what the session thinks it draws:
   `off` points at detection or at the setting, not at the terminal.
2. The console mode. The rewritten ConPTY forwards only with `ENABLE_PROCESSED_OUTPUT`, which tabsmith inherits and
   never sets (`enter()` in `platform_windows.rs`).
3. The write path. With a code page other than 65001 the frame leaves in UTF-16 pieces, which can cut a sequence
   (Parked, P13).

Tell the user what was found before changing `enter()` or the writer: neither change is in this plan.

A build that fails any step stays `Off`. Record the build and the step under "Decisions" in this file and in the
SPEC.

**Docs.** `README.md` line 116 ("Row icons appear as text tiles in WezTerm on Windows."). SPEC §7.4.2 (line 2352)
and the manual checklist in SPEC §10. `docs/brand-icons-plan.md` B4.3: a dated note, not a rewrite.

### PR 4 · Nerd Font characters, opt-in

**Goal.** With `autocomplete.icons` set to `"nerd-font"`, the tile shows a font character instead of a letter: the
brand's logo for the 20 safe brands, else the row kind's symbol. One colour, on the tile's colour.

**Gate.** G4 and the user's answer to question 6. PR 2 merged.

**Behaviour.**

- **W4.1 The kind's character**
  - **Given** `autocomplete.icons` is `"nerd-font"` and a subcommand row with no brand
  - **When** the slot is resolved
  - **Then** the slot text is U+EA85 followed by a space, on the kind's tile colour
- **W4.2 Every kind has one**
  - **Given** the same setting
  - **When** a row of each of the nine kinds is resolved
  - **Then** each shows its character from the list in "Context", followed by a space
- **W4.3 A safe brand**
  - **Given** the same setting and a `git` subcommand row
  - **When** the slot is resolved
  - **Then** the slot text is U+E702 followed by a space, on git's colour
- **W4.4 A brand outside the safe set**
  - **Given** the same setting and a row whose brand is not one of the 20
  - **When** the slot is resolved
  - **Then** the slot shows the kind's character on the brand's colour
- **W4.5 Only safe code points**
  - **Given** the table of font characters
  - **When** every entry is checked
  - **Then** each is in the basic plane, none is in U+EF20 to U+EF7F, and each brand name is in `ICON_NAMES`
- **W4.6 The slot keeps its width**
  - **Given** the same setting
  - **When** a row of each kind is resolved
  - **Then** the slot text is two columns wide
- **W4.7 Never by itself**
  - **Given** `autocomplete.icons` is `"auto"`, in any terminal
  - **When** the slot is resolved
  - **Then** no font character is used

**Changes by layer.**

- Domain: a constant table next to `src/modules/dropdown/domain/services/icon_palette.rs`, like `PALETTE`: row kind
  to character, icon name to character. `icon_resolver.rs`: `tile_slot` writes the character first and the space
  after it. Today's tile is the other way round (space, then mark); `pad2` already has the order needed. The
  resolver must learn that the tile carries font characters: one more variant of `GraphicsSupport` or a flag beside
  it, the implementer's choice.
- Domain, settings and the choice: one more value in the `autocomplete.icons` row, and the service of PR 2 learns
  `"nerd-font"`.
- Application: none.
- Infrastructure: `session_launcher.rs` passes the choice on. `overlay_renderer.rs`, `list_row`: the tile pen is
  bold (`;1`). A bold face may come from another font than the regular one: probe line 6c draws the bold case, so
  let its answer decide whether font characters are drawn bold.
- The characters live in Rust source as escapes. Never put them in a shell script: Windows PowerShell 5.1 reads a
  script without a byte order mark as ANSI.
- Check each of the 20 code points against `glyphnames.json` (S53) before the table is committed.

**Tests first.** In `icon_resolver.rs`: `should_show_the_kind_character_of_the_font_and_then_a_space`,
`should_show_the_brand_character_of_the_font_on_the_brand_colour`,
`should_show_the_kind_character_of_the_font_for_a_brand_without_a_safe_one`, and the new mode in the width loop of
`resolves_like_q`. For the table, modelled on `should_give_every_icon_a_colour`:
`should_keep_every_font_character_in_the_basic_plane_and_out_of_the_soft_font_range`,
`should_name_only_icons_that_exist_in_the_font_table`. In `overlay_renderer/tests.rs`, next to
`should_draw_the_brand_tile_in_bold_ink_without_images`: one test for the pen of a font tile. For the choice, in
the file of PR 2's service: `should_draw_font_characters_when_icons_are_nerd_font`,
`should_use_no_font_character_when_icons_are_auto`.

**Manual check.** With the setting on: Windows Terminal with `Cascadia Mono NF`, Windows Terminal Preview with
`Cascadia Mono NF` (the two-cell report, S60), Windows Terminal with the plain Nerd Font, Windows Terminal with the
default font (boxes are expected: that is the cost of opting in without the font), WezTerm stable. In each: the
text after the slot starts in the same column as with tiles, on a selected row too, and the git logo is the git
logo.

In each terminal also: a row of every kind shows its symbol (the probe drew only U+EA85), and each of the 20 brands
whose command is at hand shows its own logo (the probe drew only git). Then once, in Windows Terminal stable with
`Cascadia Mono NF`: set `compatibility.ambiguousWidth` to `wide`, open a new tab, and write down what the rows do.
The research expects a slot three cells wide and a torn row (inferred), and `README.md` must say so. Set it back.

**Docs.** `README.md`: the setting, which fonts, and that a "Mono" variant is the safe choice. SPEC §3.3 (the values
of `autocomplete.icons`) and §7.4.2. `docs/brand-icons-plan.md`, out of scope: a dated note.

### PR 5 · Sixel in Windows Terminal, opt-in

**Goal.** With `autocomplete.icons` set to `"sixel"`, rows in Windows Terminal 1.22 or later show the 161 icons as
20×18 pictures. Nothing is detected in this PR.

**Gate.** G3, G6, the user's answer to question 3, and PR 2 merged.

**Behaviour.**

- **W5.1 The setting turns it on**
  - **Given** `autocomplete.icons` is `"sixel"`
  - **When** a session starts
  - **Then** graphics support is `Sixel`
- **W5.2 A PNG icon**
  - **Given** graphics support `Sixel` and a row whose icon is one of the 161 PNGs
  - **When** the slot is resolved
  - **Then** the slot text is two spaces and the slot carries the icon, as with `Direct`
- **W5.3 A badge**
  - **Given** graphics support `Sixel` and a badge row (special, shortcut)
  - **When** the slot is resolved
  - **Then** the slot is its text alone, with no picture, as with `Tmux`
- **W5.4 The order of the bytes**
  - **Given** a frame that holds a row with an icon
  - **When** the frame is composed
  - **Then** the row's bytes are: cursor move, row text, cursor move to the slot, the icon's Sixel; all of it between
    `ESC[?2026h` and `ESC[?2026l`
- **W5.5 The shape of every Sixel**
  - **Given** the Sixel of any of the 161 icons
  - **When** its bytes are read
  - **Then** it starts with `ESC P 9;1 q` and the raster `"1;1;20;18`, has three bands, has no `-` after the last
    band, holds no line feed, and ends with `ESC \`
- **W5.6 Every emitted frame carries every picture**
  - **Given** a menu on screen
  - **When** the selection moves
  - **Then** the bytes are the clear, which restores every covered cell and so erases every picture, and then the
    frame with the Sixel of every visible icon row; a frame equal to the last one sends nothing
- **W5.7 Closing needs no extra byte**
  - **Given** a menu with icons on screen
  - **When** it closes
  - **Then** the frame restores the cells and holds no image command: the restored text erases the pictures
- **W5.8 No kitty bytes**
  - **Given** graphics support `Sixel`
  - **When** any frame is composed
  - **Then** it holds no APC
- **W5.9 Never on the last screen row**
  - **Given** any screen size and cursor row
  - **When** the menu is laid out
  - **Then** no list row is the last row of the screen
- **W5.10 The fallback**
  - **Given** `autocomplete.icons` is `"auto"` or `"tiles"`
  - **When** a session starts in Windows Terminal
  - **Then** graphics support is `Off` and rows show tiles, as today
- **W5.11 A tinted icon without a badge**
  - **Given** graphics support `Sixel` and a row whose spec icon is `fig://template?color=<hex>` with no badge
  - **When** the slot is resolved
  - **Then** the slot is the tile of that colour, as with `Off`

**Changes by layer.**

- Domain: `src/modules/dropdown/domain/value_objects/graphics_support.rs`: a `Sixel` variant.
  `src/modules/dropdown/domain/services/icon_resolver.rs`: `slot` compares `g` on lines 23 and 26; `Sixel` goes the
  way of `Direct` for a PNG icon and the way of `Tmux` for a badge. A third kind of slot needs its own rule: the
  tinted template without a badge (`IconId::Tinted`). It is made at run time, so it is none of the 161 PNGs and
  has no embedded Sixel. The way of `Direct` would leave its slot empty, and the way of `Tmux` would give it kitty
  placeholders. It goes the way of `Off` (W5.11): `tile_slot` and `tile_color` already serve any icon id.
- Domain, layout: W5.9 holds today by `menu_layout_calculator.rs` (the description row is under the list rows on
  either side of the cursor). Its test pins behaviour that exists: it is green on its first run, has no red step,
  and goes in alone as a `test:` commit. Write it only if probe line 4f said "split": with "one row" the rule may
  go (G3).
- Domain, settings and the choice: one more value in the `autocomplete.icons` row, and the service of PR 2 maps
  `"sixel"` to `Sixel`. If PR 1 added `TABSMITH_GRAPHICS`, `in_session` gets the word `sixel`.
- Application: none expected.
- Infrastructure, the encoder: in `tools/brand-icons`, its own crate, which already has `png` and `resvg`. It reads
  the 161 committed PNGs, scales each to 20×18 (`okteto.png` is 21×21, the rest 32×32), picks a palette, and writes
  one Sixel per icon. The rules of the PNGs apply: the output is committed, a second run changes nothing, there is
  no new runtime dependency and no build-time step. `scripts/brand-icons.sh` is a POSIX script that downloads
  simple-icons; the Sixel step needs no download, so give it a way to run alone, also on Windows. Start from the
  recipe behind the readability numbers: scale with Lanczos on premultiplied alpha, cut alpha at 50 % to one bit,
  keep at most 256 colours (Windows Terminal's limit: `MAX_COLORS` in `SixelParser.hpp`, next to S19), round each
  channel to Sixel's steps of 0 to 100. With another recipe the numbers under "Sixel in Windows Terminal" no longer
  hold: say so in the pull request and look at all 161 icons. `$SIXEL_SHIP` in `scripts/icon-probe.ps1` is a worked
  example of the form in W5.5.
- Infrastructure, the assets: `src/modules/terminal_session/infrastructure/adapters/icon_assets.rs` embeds the
  PNGs in `ICON_NAMES` order (`PNGS`); embed the Sixels the same way.
- Infrastructure, the sequences: a new adapter next to `kitty_graphics.rs`, with its line in `adapters/mod.rs`.
- Infrastructure, drawing: `overlay_renderer.rs`. In `compose`, the image block (lines 212 to 224) sends each image
  once and, for `Direct`, places it. For `Sixel` there is no transmission: after the row text, move to the slot and
  write the Sixel. `full_repaint` and the clear path send `CLEAR_PLACEMENTS` for `Direct` only; `Sixel` sends
  nothing there. On the clear path `restore_cells` writes a character into every covered cell, and that erases the
  pictures. `full_repaint` is different: it erases each row with `ESC[2K` and writes again only up to the last cell
  that is not blank, so a picture over blank cells goes away only if the erase command removes it. The source says
  it does ("Sixel in Windows Terminal"), but probe line 4e writes spaces, so G3 never sees the erase command: step
  7 of the manual check (resize) is its first observation. If anything is cached per theme, `set_theme` must drop
  it. A Sixel drawn over an older one replaces only the pixels it paints **(source: S19)**. So the slot's two spaces
  are written before every Sixel, on every frame: never skip the row text of a row that did not change.
- Infrastructure, what a frame costs: `frame()` sends nothing when the frame equals the last one. Otherwise it
  sends the cached clear and then the whole frame, each as its own synchronised block (`ESC[?2026h` to
  `ESC[?2026l`). So every changed frame carries the Sixel of every visible icon row, and the pictures are erased in
  one block and drawn again in the next.
- Infrastructure, launch: `session_launcher.rs` does not change: it draws with what the service of PR 2 returns.

**Tests first.**

- `icon_resolver.rs`: `should_fill_the_slot_with_the_png_icon_for_sixel`,
  `should_show_a_badge_as_text_alone_for_sixel`, `should_draw_a_tile_for_a_tinted_icon_without_a_badge_for_sixel`,
  and `Sixel` in the width loop of `resolves_like_q`.
- The file of PR 2's service: `should_draw_sixel_when_icons_are_sixel`.
- `menu_layout_calculator.rs`: `should_never_put_a_list_row_on_the_last_screen_row`, green from its first run and
  only if 4f said "split" (see "Changes by layer").
- `icon_assets.rs`, modelled on `should_embed_the_png_assets_in_the_order_of_the_icon_ids`:
  `should_embed_a_sixel_for_every_png_icon_in_the_order_of_the_icon_ids`,
  `should_start_every_sixel_with_the_transparent_form_and_the_20_by_18_raster`,
  `should_keep_line_feeds_out_of_every_sixel`, `should_end_every_sixel_without_a_new_line_command`.
- `overlay_renderer/tests.rs`, modelled on `images_fill_the_icon_slot`: `sixel_images_follow_the_row_text`,
  `should_send_the_sixel_of_every_visible_icon_row_with_every_emitted_frame`, `should_send_no_kitty_bytes_for_sixel`,
  `should_erase_sixel_icons_by_restoring_the_cells`. `should_draw_the_overlay_bytes_it_drew_at_the_phase_8_start`
  must stay green: the bytes for `Off`, `Direct` and `Tmux` do not change.
- In `tools/brand-icons`: the encoder's own tests, and "a second run changes nothing".

**Manual check, with the user watching.** Windows Terminal stable, wrapped `pwsh` 7, the setting on. If no menu
appears at all, see the PSReadLine note in Step 0.6. The nine steps of PR 3, read for Sixel: in step 2 the picture
is *over* the slot's two spaces and must not cover the row text. Then:

- The selected row: the row colour shows around the icon, with no box.
- A light theme: the icons still read.
- At the display scale and font size the user works at, and at 150 or 200 %: the icons still read (G3).
- Type fast and hold an arrow key: look for flicker and for icons left behind. Each key costs the visible rows
  times the size of one Sixel, and the erase and the redraw are two synchronised blocks: if icons flicker, look
  there first.
- Windows Terminal Preview 1.25.923.0 or later, while typing: no lag and no stray reply at the prompt. Its ConPTY
  has the cursor query, and a Sixel should not set it off (inferred: "The path of the bytes on Windows").
- A menu at the bottom of the screen: nothing scrolls.
- Windows Terminal Preview: the same.
- Windows Terminal 1.22, if one is at hand: it has no synchronised output, so look for flicker there.
- Turn the setting on in WezTerm and in the classic console host, and write down what happens. That is what a user
  who opts in on the wrong terminal gets, and the documentation must say it. On Windows Terminal 1.21 or older the
  research expects an empty slot, not text: its ConPTY throws the DCS away (source: S1, S2; not seen). The
  documentation must say that too.
- Set the setting to `tiles`, then to `auto`, with a new shell each time: rows show tiles both times (W5.10). If
  PR 5 is built before PR 3, this is the first time PR 2's setting is seen at work on Windows.

If the menu appears and the icon slots are empty, although the probe drew the picture in the same terminal (line 4c
of run A), look in the three places that the manual check of PR 3 names, in its order: `tabsmith diagnostic`, the
console mode, the write path. Tell the user what was found before changing `enter()` or the writer.

**Docs.** SPEC §3.3 (the values of `autocomplete.icons`), §3.4 (the new word of `TABSMITH_GRAPHICS`, if PR 1 added
the variable), §4.1 (it names the adapter files and the assets), §7.4.2 (line 2379 lists Windows Terminal among the
terminals without images), §7.5.2 for the frame bytes, §10 (the manual checklist names the terminals with row
images), §11. `README.md`. `docs/ubiquitous-language.md` (`GraphicsSupport` reads "kitty / tmux / off").
`assets/icons/README.md`: the new files and how they are made. `CONTRIBUTING.md`, if the Sixel step gets its own
`just` recipe. `docs/brand-icons-plan.md`: a dated note at Q2 and at its "Out of scope" entry for Sixel.

### PR 6 · Sixel in Windows Terminal, found by a start-up query

**Goal.** With `"auto"`, tabsmith finds Windows Terminal 1.22 or later by itself and draws Sixel there.

**Gate.** G5, the user's answer to question 4, and PR 5 in use without trouble.

**The risk, in plain words.** Today's start-up probe asks two things. This PR adds two more, on every session start
on Windows, in every terminal. A reply that the probe does not catch is typed into the user's shell as text. The
probe stops at the first cursor report, so anything that arrives after it is at risk, and the 3-second safety net
(`LATE_PROBE`) opens only when no cursor report came. Lines 1a and 1c of every run in Step 1 show what each
terminal sends back within 400 ms. The probe measures no time, and tabsmith's own wait (`PROBE_TIMEOUT`) is 300 ms:
whether a reply comes before or after the cursor report stays unknown until the tests and the manual check of this
PR.

**Behaviour.** W5.10 changes with this PR: its `"auto"` half becomes W6.1 to W6.3. Its `"tiles"` half stays (W6.7).

- **W6.1 Windows Terminal is found**
  - **Given** Windows, `autocomplete.icons` is `"auto"`, kitty detection says `Off`, and the terminal answers the
    probe with a device attributes reply that holds 4 and a cell size of 10 by 20
  - **When** a session starts
  - **Then** graphics support is `Sixel`
- **W6.2 Sixel without the fixed cell**
  - **Given** the same, but the cell size is another one, or there is no cell size reply
  - **When** a session starts
  - **Then** graphics support is `Off`
- **W6.3 No answer**
  - **Given** the same, but no device attributes reply before the probe ends
  - **When** a session starts
  - **Then** graphics support is `Off`, and the session starts no later than today
- **W6.4 Nothing is typed**
  - **Given** replies to the new queries, in time or late, before or after the cursor report
  - **When** they arrive
  - **Then** no byte of them reaches the shell
- **W6.5 Keys still pass**
  - **Given** keys typed while the probe waits
  - **When** the probe ends
  - **Then** they reach the shell, as today
- **W6.6 Other systems are untouched**
  - **Given** macOS or Linux
  - **When** a session starts
  - **Then** the probe bytes are today's
- **W6.7 The way back**
  - **Given** W6.1 and `autocomplete.icons` is `"tiles"`
  - **When** a session starts
  - **Then** graphics support is `Off`

**Changes by layer.**

- Infrastructure: `src/modules/terminal_session/infrastructure/pty/terminal_probe.rs`. On Windows `PROBE` becomes
  OSC 11, DA1 (`ESC [ c`), the cell size query (`ESC [ 16 t`), and `ESC [ 6 n` last: the probe stops at the cursor
  report, so the new queries must come before it. `parse_probe` learns the two replies (`ESC [ ? … c` and
  `ESC [ 6 ; height ; width t`) and keeps them out of `rest`. `probe_terminal` returns them.
- Infrastructure: `src/modules/terminal_session/infrastructure/pty/session_runner.rs`, `on_input`, already runs
  `parse_probe` on late input while the late window is open. `session_launcher.rs` opens that window (line 65, and
  lines 163 to 165) only when no cursor report came: open it whenever one of the new queries is still unanswered,
  too.
- The closing rule changes with it. Today the first late cursor report closes the window (`probe_cursor_reported`,
  called on lines 201 to 203 of `session_runner.rs`). With more replies expected that is too early: close the
  window when every expected reply has come, and otherwise at the end of the 3 seconds. The cost: in a terminal
  that leaves one of the new queries unanswered, the window stays open for the full 3 seconds of every session
  start, and `parse_probe` runs over everything typed in that time. W6.5 must hold there too.
- Infrastructure: `session_launcher.rs` (line 63 calls `probe_terminal`) hands the answers to the service of PR 2.
- Domain: `terminal_session.rs` holds the late window (`expect_late_probe_reply`, `late_probe_open`,
  `probe_cursor_reported`): the new rules for opening and closing it go there.
- Application: none expected.

**Tests first.** In `terminal_probe.rs`, next to `probe_replies` and `should_return_the_keys_typed_while_probing`:
`should_read_sixel_from_a_device_attributes_reply`, `should_read_the_cell_size_reply`,
`should_keep_a_device_attributes_reply_out_of_the_typed_keys`,
`should_keep_a_cell_size_reply_out_of_the_typed_keys`,
`should_send_the_new_queries_before_the_cursor_query`, `should_send_the_same_probe_as_today_off_windows`.
`should_write_the_probe_query_before_reading` pins today's bytes: on Windows it changes with them. For the choice,
in the file of PR 2's service:
`should_draw_sixel_when_the_terminal_reports_sixel_and_a_10_by_20_cell`,
`should_draw_tiles_when_the_terminal_reports_sixel_with_another_cell`,
`should_draw_tiles_when_the_terminal_sends_no_device_attributes_reply`,
`should_draw_tiles_when_the_terminal_sends_no_cell_size_reply`,
`should_draw_tiles_when_icons_are_tiles_whatever_the_probe_says`. For late replies, in the tests of
`session_runner.rs`, next to `late_probe_reply_is_not_typed`:
`should_drop_a_device_attributes_reply_that_arrives_after_the_cursor_report`,
`should_drop_a_cell_size_reply_that_arrives_after_the_cursor_report`,
`should_pass_the_keys_typed_while_the_late_window_is_open`. In the tests of `terminal_session.rs`,
`should_open_the_late_probe_window_until_a_cursor_report_closes_it` changes with the closing rule.

**Manual check.** Open a new wrapped shell twenty times in each terminal of the run list, the classic console host
and VS Code included. Not one stray character may appear at the prompt. In Windows Terminal icons draw without the
setting. Start `pwsh` from the Run dialog with Windows Terminal as the default terminal (run J): icons draw there
too. Over a slow link, if one is at hand (SSH into the machine): still no stray character.

**Docs.** SPEC §4.4 (the start-up probe), §7.2.1 (the key table row for late replies), §7.4.2, §10 (the test table,
lines 2816 and 2817, names the probe tests), §11. `README.md`.

## Parked

Not settled by the exploration. Defaults are suggestions; ask the user before building on one that matters.

| # | Open item | Default used by this plan | What would settle it |
|---|---|---|---|
| P1 | The name and the values of the setting. | `autocomplete.icons`, with `"auto"` and `"tiles"`, then `"nerd-font"` and `"sixel"` as their PRs land. | The user's answer to question 2. |
| P2 | When a change of the setting takes effect. Graphics support is fixed at launch today. | A new shell. The setting's description says so. | A user who expects it to apply at once, as the theme does. |
| P3 | A value that forces the kitty path, for a WezTerm stable whose `conpty.dll` was replaced by hand. | Not added. | Somebody asking for it. |
| P4 | Rio 0.5.32 or later in the kitty detection. It bundles ConPTY 1.25.261109001, which has the cursor query. | Not added. | Rio on the desk: probe line 3a, then the nine steps. |
| P5 | Route I, OSC 1337 for WezTerm stable. | Not built. | Probe lines 5b and 5c in run G, a way to erase the picture, and no WezTerm release in sight. |
| P6 | Shielding a long sequence from the cursor query that ConPTY has from Windows Terminal Preview 1.25.923.0 on: one console write per sequence, or no size poll while a frame is written. | Nothing. WezTerm nightly bundles 1.22. | A target whose ConPTY has the query: Rio, or WezTerm once its bundle moves on. Its open pull request 7775 brings 1.24.260402001: the 1.24 tags have no query, but that package was not checked. Its open pull request 8326 brings automatic updates of the bundle. |
| P7 | A wider Nerd Font brand set: 69 brands are right from 3.3.0 on, 82 in the basic plane on 3.5.x. It needs the user to say which font version they have. | The 20 safe brands only. | Demand. The table must be worked out again from `glyphnames.json` (S53) at each tag. |
| P8 | Font characters by default in WezTerm stable on Windows, where the built-in font (3.1.1) is known. | No: opt-in only. | The user, after seeing PR 4 in WezTerm stable. |
| P9 | Whether showing a font's logo is acceptable for brands tabsmith keeps out because of their brand rules (python, go and terraform are named in `assets/icons/README.md`). Not examined. | The font table holds only brands that are in `BRANDS` today. | Reading those rules for this use. |
| P10 | Sixel on Windows Terminal 1.22, which has no synchronised output. | Accepted as it is. | Looking at a 1.22 build. |
| P11 | Sixel on a light theme. Only the dark theme was simulated. | Same pictures for both. | The manual check of PR 5. |
| P12 | How to install Windows Terminal Preview and a WezTerm nightly beside the stable builds. | The agent looks it up and proposes it to the user (Step 0.2). | Not a design question. |
| P13 | Which write path a release binary takes (raw bytes or UTF-16 pieces), since the release toolchain is not pinned and the result of `SetConsoleOutputCP` is not checked. | Nothing. | PR 3's manual check with a release build, or pinning the toolchain. |
| P14 | Terminals not looked at: Bobcat, mintty, Contour, Hyper, Wave, Konsole, the JetBrains terminal, ConEmu and Cmder, forks of VS Code, and Windows reached over SSH. | `Off`, as today. | Somebody asking. |
| P15 | Colour emoji for the row kinds (file, folder, option), where no picture can be drawn. A product decision, not a technical one. | Not built. | Probe line 7a in run A, then the user's answer to question 7. It would be one more value of the setting. |
| P16 | A Linux build of tabsmith inside WSL, under WezTerm for Windows. The guard is `cfg!(windows)`, fixed at compile time, so a Linux build does not have it: if `TERM_PROGRAM` reaches the WSL shell, tabsmith takes the kitty path there, also in WezTerm stable, where slots would be empty. Not checked. | Nothing. | In WezTerm stable open WSL and print `$TERM_PROGRAM`. If it is set, run a Linux build there and look at the slots. Tell the user what shows. |
| P17 | A guard for PR 3 against inherited variables: with `TERM_PROGRAM=WezTerm` and `WT_SESSION` both set, answer `Off`. A Windows Terminal started from a WezTerm shell then keeps its tiles instead of empty slots. A WezTerm started from a Windows Terminal shell loses its icons, which is the safe side. Both cases are inferred. | Not added: PR 3 follows the version alone, and the setting of PR 2 is the way back. | The user, asked together with question 5. It is one more scenario and one more test in PR 3. |

## Risks

Each risk is stated where it bites: caveats 1 and 2 (nothing seen, the probe never run), Step 1 (the probe is not
the frame loop), "What can and cannot be detected" (inherited variables, a replaced `conpty.dll`), the gate of PR 3
(a wrong gate leaves empty slots), PR 6 (a query that types into the shell), P6 (the cursor query), G6 (kitty
graphics in Windows Terminal), G3 (Sixel has no delete), "Nerd Font characters" and P7 (a font that draws another
brand), the manual check of PR 3 (WezTerm's known limits), "How readable it is" (simulated numbers). Do not skip a
gate because the sources sound sure. Two risks have no other home:

- **`ENABLE_PROCESSED_OUTPUT` is inherited, not set.** If the console lacks it, the rewritten ConPTY does not
  forward, and pictures vanish without an error. The manual checks of PR 3 and PR 5 say where to look.
- **Windows Terminal may change how Sixel behaves** between the day of this plan and the day of the work. The source
  was read at stable 1.25.3131.0: read G3, and do the manual check of PR 5, on the build that is on the desk.

## Sources

Windows Terminal and ConPTY:

- S1 https://github.com/microsoft/terminal/blob/v1.21.3231.0/src/host/_stream.cpp#L313-L320
- S2 https://github.com/microsoft/terminal/blob/v1.21.3231.0/src/terminal/parser/stateMachine.cpp#L1824-L1828
- S3 https://github.com/microsoft/terminal/pull/17510
- S4 https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/host/_stream.cpp#L391-L464
- S5 https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/host/_stream.cpp#L486-L497
- S6 https://github.com/microsoft/terminal/pull/20009
- S7 https://github.com/microsoft/terminal/releases/tag/v1.25.923.0
- S8 https://github.com/microsoft/terminal/issues/19621
- S9 https://github.com/microsoft/terminal/pull/20953
- S10 https://github.com/microsoft/terminal/issues/20952
- S11 https://github.com/microsoft/terminal/issues/7019
- S12 https://blogs.windows.com/windows-insider/2026/03/30/announcing-windows-11-insider-preview-build-for-canary-channel-29558-1000/
- S13 https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/winconpty/winconpty.cpp#L57-L92
- S14 https://github.com/microsoft/terminal/blob/v1.26.3133.0/src/terminal/parser/stateMachine.cpp#L1823-L1831
- S15 https://github.com/microsoft/terminal/issues/8389
- S16 https://github.com/microsoft/terminal/pull/20872
- S17 https://github.com/microsoft/terminal/releases/tag/v1.22.2362.0
- S18 https://github.com/microsoft/terminal/releases/tag/v1.22.10352.0
- S19 https://raw.githubusercontent.com/microsoft/terminal/v1.25.3131.0/src/terminal/adapter/SixelParser.cpp
- S20 https://github.com/microsoft/terminal/issues/1040
- S21 https://github.com/microsoft/terminal/blob/v1.25.3131.0/ (the tree at that tag; the file is named where cited)
- S22 https://github.com/microsoft/terminal/issues/18460
- S23 https://github.com/microsoft/terminal/issues/18134
- S24 https://github.com/microsoft/terminal/releases/tag/v1.23.20211.0
- S25 https://github.com/microsoft/terminal/releases/tag/v1.24.2372.0
- S26 https://github.com/microsoft/terminal/issues/6798
- S27 https://github.com/microsoft/terminal/issues/13006
- S28 https://raw.githubusercontent.com/microsoft/terminal/main/src/inc/DefaultSettings.h
- S29 https://github.com/microsoft/terminal/issues/18528
- S30 https://raw.githubusercontent.com/microsoft/terminal/main/src/renderer/atlas/BuiltinGlyphs.h
- S31 https://github.com/microsoft/terminal/issues/20503
- S32 https://github.com/microsoft/terminal/pull/20501
- S33 https://github.com/microsoft/terminal/pull/19864
- S60 https://github.com/microsoft/terminal/issues/20830
- S65 https://github.com/microsoft/terminal/issues/19664
- S66 https://devblogs.microsoft.com/commandline/windows-command-line-unicode-and-utf-8-output-text-buffer/ (a
  Microsoft post of 2018-11-15: the console draws its text with GDI, which has no font fallback)

WinGet, the precedent for a 20×18 Sixel icon:

- S34 https://github.com/microsoft/winget-cli/blob/master/src/AppInstallerCLICore/ExecutionProgress.cpp
- S35 https://github.com/microsoft/winget-cli/blob/master/src/AppInstallerCLICore/Sixel.cpp
- S36 https://github.com/microsoft/winget-cli/blob/master/src/AppInstallerCLICore/VTSupport.cpp
- S37 https://github.com/microsoft/winget-cli/blob/master/doc/Settings.md

WezTerm:

- S38 https://github.com/wezterm/wezterm/blob/main/pty/src/win/pseudocon.rs
- S39 https://github.com/wezterm/wezterm/commit/4accc376f3411f2cbf4f92ca46f79f7bc47688a1
- S40 https://github.com/wezterm/wezterm/issues/1236
- S41 https://github.com/wezterm/wezterm/issues/1673
- S42 https://github.com/wezterm/wezterm/blob/20240203-110809-5046fc22/config/src/config.rs#L235-L236
- S43 https://github.com/wezterm/wezterm/blob/main/config/src/config.rs#L1619-L1622
- S44 https://github.com/wezterm/wezterm/issues/986
- S45 https://raw.githubusercontent.com/wezterm/wezterm/main/wezterm-gui/Cargo.toml
- S59 https://raw.githubusercontent.com/wezterm/wezterm/main/ci/tag-name.sh

Other terminals and tools:

- S46 https://github.com/microsoft/vscode/blob/1.149.0/src/vs/workbench/contrib/terminal/common/terminalConfiguration.ts
- S47 https://github.com/raphamorim/rio/blob/main/CHANGELOG.md
- S48 https://github.com/raphamorim/rio/blob/main/misc/windows/conhost/README.md
- S49 https://github.com/warpdotdev/Warp/issues/6412
- S50 https://github.com/microsoft/terminal/issues/20920
- S51 https://github.com/wezterm/wezterm/blob/main/docs/imgcat.md
- S52 https://raw.githubusercontent.com/rust-lang/rust/master/library/std/src/sys/stdio/windows.rs (the lines cited
  are 101 to 117 of that file at rustc 1.95.0; `master` may have moved since. The same file at the tag, not fetched:
  https://github.com/rust-lang/rust/blob/1.95.0/library/std/src/sys/stdio/windows.rs)
- S61 https://github.com/arakiken/mlterm/blob/master/vtemu/vt_parser.c#L4626
- S62 https://github.com/xtermjs/xterm.js/blob/master/addons/addon-image/src/ImageAddon.ts (its DA1 reply holds 4)
- S63 https://github.com/wezterm/wezterm/blob/main/term/src/terminalstate/mod.rs (its DA1 reply holds 4)
- S64 https://github.com/Eugeny/tabby/blob/master/tabby-terminal/src/config.ts (the image add-on is on by default;
  in the same repository `tabby-terminal/package.json` names the add-on's version, and `tabby-local/src/session.ts`
  has the ConPTY and the variables)

Nerd Fonts:

- S53 https://raw.githubusercontent.com/ryanoasis/nerd-fonts/master/glyphnames.json
- S54 https://raw.githubusercontent.com/ryanoasis/nerd-fonts/master/changelog.md
- S55 https://github.com/microsoft/cascadia-code/releases/tag/v2404.23
- S56 https://github.com/microsoft/cascadia-code/releases/download/v2407.24/CascadiaCode-2407.24.zip
- S57 https://github.com/ryanoasis/nerd-fonts/releases
- S58 https://github.com/microsoft/terminal/releases/tag/v1.21.1272.0

WezTerm issues 2422, 5892 and 6732 and WezTerm pull requests 7775 and 8326 are named by number: the research gave
no link for them. It quotes "Rio's README" without naming the file: S48 is the Rio README it fetched. .NET's
`Console.cs` is named by file for the same reason: the research read it in the `dotnet/runtime` repository, at
`src/libraries/System.Console/src/System/Console.cs`.
