# icon-probe.ps1: which icon techniques does this terminal really draw? docs/windows-icons-plan.md says how to
# read the answers.
#
# Run it once inside each terminal (Windows Terminal, WezTerm, VS Code, the classic console host), from the
# repository root:
#     pwsh -NoProfile -ExecutionPolicy Bypass -File .\scripts\icon-probe.ps1
#     powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\icon-probe.ps1
# Run it from a shell that the tabsmith wrapper does not wrap: a tab whose own command line is pwsh -NoProfile. A
# shell started from a wrapped shell is still behind the wrapper, where the output crosses a second ConPTY that can
# strip pictures the terminal itself would draw.
# It writes to the screen and reads the terminal's replies. Beyond that it reads the environment and one registry
# key (the Windows build), and switches the console output encoding to UTF-8 until it ends. It installs nothing,
# uses no network and writes no file.
# Two things outlast the run: line 9 loads a soft font of two glyphs, which the terminal keeps until the tab is
# closed, and the last line (4f) is drawn on the bottom row of the window, so the prompt comes back on that row.
# Pure ASCII, for Windows PowerShell 5.1 and pwsh 7+: every other character is built from its code point.

$E = [string][char]27
$CSI = $E + '['        # control sequence introducer
$ST = $E + '\'         # string terminator
$KITTY = $E + '_G'     # opens a kitty graphics command
$SAVE = $E + '7'       # DECSC, save the cursor
$RESTORE = $E + '8'    # DECRC, restore it
$RESET = $CSI + '0m'
$UPPER = [string][char]0x2580                  # upper half block
$RIGHT = [string][char]0x2590                  # right half block
$SEXTANT = [char]::ConvertFromUtf32(0x1FB0C)   # block sextant-134

# The icon every picture test draws: git.png, 32x32 RGBA, 1210 bytes, in base64 (one kitty chunk).
$PNG = @'
iVBORw0KGgoAAAANSUhEUgAAACAAAAAgCAYAAABzenr0AAAEgUlEQVRYhb1XfWhWZRT/nee+993m25ZLa+3DRjWKooxIrZVBEaH0
gRubRIVBGpUoCEmLEW2ROdT9UTCWVghGGobbdFGwJOgP9b+0nEVBZokbMqtFc/P9vM+Jc5979267r3vvW7MDF+7z+fs95znnPOcQ
M2OmjDxQEy1S1GATNViEegKqCIgGJs4iDIxrYMhhfJthPpjU3F9xbCg1c0WAwB/LFzWWKNphE+osIijyJhaCbgi4ohlwmJFmnI5r
fm3h0XN9U+cp/+fMfdXWn8sXbY9Z1FekqM5WBIsAipWCOvcCty4uiAB5n+whe8meMYt6BUOwAgRiFnUUK2qxyQP2B97oApY8CLz7
KVD/SIF6yJJxiRBBMARrGoGz9dXNRS44poOLfNwFjP0FFM8D3v4QWLXmP5KAaKNFMN3+U0srowts9UuZpWqKPbUHpOZGYPtHQFWt
Gdm/C/hgG5DDgPOJw0BCM8YcPTya1jfRT8sqn73GtvaWWu49Xd7Y5i8AOnYDt91t2ufOAKXzjbl9sR/Y8w6QSeclIJSTmnHRYYym
nTXWppqytpii26Pu6WchkIgDXx0Cam8BauuAq8uB4hJzNYuXAbYNHD8aSgviGRkGkgxWClhKlLXaWSWZAN5cD6SSwVlPPBMK3McR
TAUsESO8PtTKSfpObgIRu6BtPKkUAkUFL/uyJ9hnR4H7Hy10p6gKMSkouzqAvj3ZbtFIJAJseR9oeK6grf4dAbH2rvZse90KYPg3
QFnApi3Ay6+bS75iBGbK0K/AhkbghxNm4KkXgbZuIJr/dueGgMjfo8Dmp4EjA6b90OPAviPAZyeB/u+ADW05DXXuCMBz0/b1QM9u
015YYYJVWTnQvA54/pUrTECENdD9FpCMB8eeDMaKuSfgSzpHWKYg3JUjkCtWHO4NdEUKf89CisQKOfHKZjN/oAfYuTWwln6+t4rL
IwpXWYTobK9hLvn6rOl8uDb0EjlwSjMm5DXMaCjJ1/SUHO7/EMFyYHJFlWZczDC7iYIOy0L8Wfzal43toR8jk6TKc8zyJKdUSvN5
UUnaJcHhNPFSq/FrX5rWAms3513G8DNkdq8hqfm8SmgejJuGpM4uw7wkVjQF+/LkA+ydXjAESzATmr9Rcc2HLjnGKCRXS3nXUbBN
qMt7NHu5oOyd8AxQMAVbNHBg3OGhcYcx7mh3wNWGzhIJkDncF0SZ4fc8BTjtafiSh2GweFiwrX0jE86POzuHGFgtyRLP2EB7qvON
x/1OHANiZVA33AykU3A+/wSZ97bCcZzsHC/vc1XORuWSiMo35mhMaH7hscELg5Ol2cBdFTvmKXo1ZpEUKShRJi5EpFBB6Oc9qwE2
rpbxDC7uqd5Vv+bOlSdHWmRexF8Q17rVYSpJM21MareCcQmYYoUKjtl60uJN4ElkDa87xdzqzwsUp/13XtcUVdhmE9X5ZZqAZ4vU
2VXhO7J7bb4NGNc7ndJoXXXqwjRjyVme995xbdQiWm0RGhVwDwHVRHAjTVgC3uGHNXDcYRx0mA80ff/79PIcwD8w3ytu64Y87AAA
AABJRU5ErkJggg==
'@
$PNG = $PNG -replace '\s', ''

# Sixel bodies: raster attributes "1;1;width;height (square pixels), a palette in percent, then bands of six rows.
$SIXEL_SHAPE = '"1;1;16;12#0;2;100;25;12#1;2;100;100;100#2;2;100;85;0#0~~~^NFFBBFFN^~~~$#1???_owWKKWwo_???$#2!6?_oo_!6?-#0~~~}{wwooww{}~~~$#1???@BFEKKEFB@???$#2!6?@BB@!6?'
$SIXEL_ICON = '"1;1;20;18#0;2;95;24;11#1;2;100;39;28#2;2;100;69;64#3;2;100;91;89#0w{}}~xpbBFFF!4~}}{w$#1!6?GOC??G!8?$#2!5?EAC?GG!9?$#3!6?CGwooo!8?-#0!8~}??{w_@@Bb~~$#1!8?@??ACXaa_S??$#2!9?}}?@!4?G??$#3!9?@@@AE[[[???-#0FN^^!4~!4o!4~^^NF$#1!8?H??H!8?$#2!9?GG!9?$#3!8?EFFE!8?'

# The Sixel form for Windows Terminal. P1=9: square pixels from the first band on. P2=1: pixels that are not painted
# keep what is under them. The icon is 20x18 px in three bands and no "-" follows the last band, so the picture stays
# inside the 10x20 px of one row and the cursor stays where it was (SixelParser.cpp, Windows Terminal 1.25.3131.0).
$SIXEL_SHIP = $E + 'P9;1q' + $SIXEL_ICON + $ST

# Soft font (DECDLD): the white drawing of git.png as 20x20 pixels of one colour, cut into two glyphs of 10x20, the
# left cell and the right cell. A glyph is four bands of ten characters: a character is "?" plus the six pixel rows
# of one column (the top row is bit 0), "/" starts the next band.
$SOFT_LEFT = '?????CK[wo/????????@~/????????[^/??????????'
$SOFT_RIGHT = 'oo????????/~BEK{wwO??/~[???@????/??????????'

function Say([string]$text) { [Console]::Out.WriteLine($text) }

# One sample, shaped like a menu row: "|" + a slot of two columns + " " + a word + "|".
function Sample([string]$slot, [string]$word) { Say ('   |' + $slot + ' ' + $word + '|') }

# An image protocol leaves the cursor where it likes. So Room keeps three free rows below (an image must not scroll
# the screen), and Picture draws from a saved cursor, comes back and steps over the two columns of the slot.
function Room { [Console]::Out.Write(([Environment]::NewLine * 3) + $CSI + '3A') }
function Picture([string]$sequence) { $SAVE + $sequence + $RESTORE + $CSI + '2C' }

# One cell in 24-bit colours ("R;G;B").
function Cell([string]$fg, [string]$bg, [string]$glyph) { $CSI + '38;2;' + $fg + ';48;2;' + $bg + 'm' + $glyph }

# Control characters made readable: ESC as \e, the others as \xNN.
function Visible([string]$text) {
    $shown = ''
    foreach ($one in $text.ToCharArray()) {
        $code = [int]$one
        if ($code -eq 27) { $shown += '\e' }
        elseif ($code -lt 32 -or $code -eq 127) { $shown += '\x{0:x2}' -f $code }
        else { $shown += $one }
    }
    $shown
}

# Sends a query and prints what the terminal types back, until $done matches or 400 ms have passed.
function Ask([string]$label, [string]$query, [string]$done) {
    [Console]::Out.Write(('   {0,-33} ' -f $label) + $query)
    $reply = ''
    $clock = [System.Diagnostics.Stopwatch]::StartNew()
    while ($clock.ElapsedMilliseconds -lt 400 -and $reply -notmatch $done) {
        if ([Console]::KeyAvailable) {
            $reply += [Console]::ReadKey($true).KeyChar
        } else {
            Start-Sleep -Milliseconds 10
        }
    }
    if ($reply -eq '') { $reply = '(no reply)' }
    Say (Visible $reply)
}

$before = [Console]::OutputEncoding
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding $false
try {
    Say '0. Environment'
    $os = [Environment]::OSVersion.VersionString
    if ($env:OS -eq 'Windows_NT') {
        $windows = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
        $os = $os + ' (' + $windows.DisplayVersion + ', build ' + $windows.CurrentBuild + '.' + $windows.UBR + ')'
    }
    Say ('   PowerShell             ' + $PSVersionTable.PSVersion + ' ' + $PSVersionTable.PSEdition + ', host ' + $Host.Name)
    Say ('   OS                     ' + $os)
    Say ('   Console encoding       ' + $before.WebName + ' (code page ' + $before.CodePage + '), utf-8 during this run')
    Say ('   VT in this host        ' + $Host.UI.SupportsVirtualTerminal)
    $names = @('TERM', 'COLORTERM', 'TERM_PROGRAM', 'TERM_PROGRAM_VERSION', 'WT_SESSION', 'WT_PROFILE_ID')
    $names += @(Get-ChildItem Env: | Where-Object { $_.Name -match '^(WEZTERM|VSCODE)_' } | ForEach-Object { $_.Name })
    $names += 'ConEmuANSI', 'TABSMITH_TERM'
    foreach ($name in $names) {
        $value = [Environment]::GetEnvironmentVariable($name)
        if ($null -eq $value) { $value = '(unset)' }
        Say ('   {0,-22} {1}' -f $name, $value)
    }

    Say '1. Terminal replies (each waits at most 400 ms; ESC is shown as \e)'
    if ([Console]::IsInputRedirected) {
        Say '   skipped: input is redirected'
    } else {
        $da1 = '\[\?[0-9;]*c$'
        Ask '1a DA1 (ESC [ c)' ($CSI + 'c') $da1
        Ask '1b XTVERSION (ESC [ > q)' ($CSI + '>q') '\x1b\\$'
        Ask '1c cell size in px (ESC [ 16 t)' ($CSI + '16t') 't$'
        Ask '1d text area in px (ESC [ 14 t)' ($CSI + '14t') 't$'
        Ask '1e kitty graphics query, then DA1' ($KITTY + 'i=31,s=1,v=1,a=q,t=d,f=24;AAAA' + $ST + $CSI + 'c') $da1
    }

    Say '2. Kitty graphics in one command (a=T,f=100,c=2,r=1,q=2)'
    Room
    Sample (Picture ($KITTY + 'a=T,f=100,c=2,r=1,q=2;' + $PNG + $ST)) 'git'

    Say '3. Kitty graphics the way the tool sends them (a=t once, then a=p,c=2,r=1,C=1,z=-1 on the slot)'
    [Console]::Out.Write($KITTY + 'a=t,i=900,f=100,q=2,m=0;' + $PNG + $ST)
    Say '   3a the order of the tool: the row on its background first, the image placed over the slot after'
    Room
    $row = $CSI + '0;38;2;180;180;180;48;2;48;48;48m'
    [Console]::Out.Write('   |' + $SAVE + $row + '   git' + $RESET + '|' + $RESTORE)
    Say ($KITTY + 'a=p,i=900,p=1,c=2,r=1,C=1,z=-1,q=2' + $ST)
    Say '   3b the other order: the image placed first, two spaces and the text written over it after'
    Room
    Sample ($KITTY + 'a=p,i=900,p=2,c=2,r=1,C=1,z=-1,q=2' + $ST + '  ') 'git'

    Say '4. Sixel (Windows Terminal counts 10x20 sixel pixels per cell, whatever the font: see line 1c)'
    Say '   4a 16x12 px: a red box, a white diamond, a yellow centre'
    Room
    Sample (Picture ($E + 'P0;1;0q' + $SIXEL_SHAPE + $ST)) 'shape'
    Say '   4b 20x18 px: the git icon in 4 colours'
    Room
    Sample (Picture ($E + 'P0;1;0q' + $SIXEL_ICON + $ST)) 'git'
    Say '   4c the form for Windows Terminal: ESC P 9;1 q, the same icon, three bands and no "-" after the last one'
    Room
    Sample (Picture $SIXEL_SHIP) 'git'
    Say '   4d 4c on the colour of the selected row: the row first, the picture over the slot after'
    Room
    $selected = $CSI + '0;38;2;253;253;253;48;2;30;90;199m'
    [Console]::Out.Write('   |' + $SAVE + $selected + '   git' + $RESET + '|' + $RESTORE)
    Say ($SIXEL_SHIP + $RESTORE)
    Say '   4e 4c drawn, then two spaces written over it: the slot must end up empty'
    Room
    Sample ($SAVE + $SIXEL_SHIP + $RESTORE + '  ') 'empty'
    Say '   4f 4c on the bottom row of the window: it is the last line of this output'

    Say '5. iTerm2 inline image (OSC 1337 File, width=2 and height=1 in cells)'
    # size= is optional for iTerm2, but xterm.js up to 6.0.0 drops the image without it.
    $size = [Convert]::FromBase64String($PNG).Length
    $file = 'File=inline=1;size=' + $size + ';width=2;height=1;preserveAspectRatio='
    Say '   5a preserveAspectRatio=1'
    Room
    Sample (Picture ($E + ']1337;' + $file + '1:' + $PNG + [char]7)) 'git'
    Say '   5b the form the tool would send: preserveAspectRatio=0;doNotMoveCursor=1'
    Room
    $inline = $E + ']1337;' + $file + '0;doNotMoveCursor=1:' + $PNG + [char]7
    Sample (Picture $inline) 'git'
    Say '   5c 5b without saving and restoring the cursor: the word stays in place only if doNotMoveCursor=1 works'
    Room
    Sample ($inline + $CSI + '2C') 'git'

    Say '6. Nerd Font glyphs (names and code points from glyphnames.json 3.5.1)'
    Say '   6a one glyph or more from each icon set'
    $glyphs = 'nf-dev-git E702', 'nf-fa-folder F07B', 'nf-oct-git_branch F418', 'nf-cod-terminal EA85',
        'nf-seti-powershell E683', 'nf-pl-left_hard_divider E0B0', 'nf-linux-tux F31A',
        'nf-md-git F02A2', 'nf-md-folder F024B', 'nf-md-docker F0868', 'nf-md-kubernetes F10FE'
    foreach ($entry in $glyphs) {
        $name, $hex = $entry -split ' '
        Sample ([char]::ConvertFromUtf32([Convert]::ToInt32($hex, 16)) + ' ') ($name + '  U+' + $hex)
    }
    Say '   6b the version of the font: each glyph with the first Nerd Fonts release that has it'
    $marks = 'nf-fa-carrot EF3B 3.2.0, but never in Windows Terminal: see 6b at the end',
        'nf-dev-kubernetes E81D 3.3.0',
        'nf-cod-claude EC82 3.5.0',
        'nf-dev-ansible E723 3.3.0, older fonts have the BlackBerry logo here'
    foreach ($entry in $marks) {
        $name, $hex, $since = $entry -split ' ', 3
        Sample ([char]::ConvertFromUtf32([Convert]::ToInt32($hex, 16)) + ' ') ($name + '  U+' + $hex + '  ' + $since)
    }
    Say '   6c a glyph as the tile: nf-dev-git and a space, both in bold white on the git red'
    Sample ($CSI + '0;38;2;255;255;255;48;2;255;64;30;1m' + [char]0xE702 + ' ' + $RESET) 'git'

    Say '7. Baselines'
    Say '   7a the wide emoji the tool already draws as text'
    foreach ($entry in 'books 1F4DA', 'light-bulb 1F4A1', 'star 2B50') {
        $name, $hex = $entry -split ' '
        Sample ([char]::ConvertFromUtf32([Convert]::ToInt32($hex, 16))) $name
    }
    Say '   7b the git icon as half blocks: 2x2 pixels in the two cells'
    Sample ((Cell '252;90;62' '240;77;48' $UPPER) + (Cell '252;96;69' '240;93;67' $UPPER) + $RESET) 'git'
    Say '   7c the git icon as sextants: 4x3 pixels, two colours per cell'
    Sample ((Cell '249;102;76' '242;60;28' $RIGHT) + (Cell '252;113;88' '239;71;41' $SEXTANT) + $RESET) 'git'

    Say '8. The tile drawn today: " >" in bold white on the git red'
    Sample ($CSI + '0;38;2;255;255;255;48;2;255;64;30;1m >' + $RESET) 'git'

    # DECDLD: font 1, first glyph at position 2/1, erase only the glyphs sent, 10 px wide, 80 columns, full cell,
    # 20 px high, a set of 94 characters, named " @". 10x20 is the cell of a VT340 (a VT510 stops at 16 rows; Windows
    # Terminal takes up to 16x32). In a set of 94, position 2/0 stays a space, so the glyphs are ! and ", or U+EF21
    # and U+EF22. The download ends the heading: a terminal that prints it instead of loading it spoils that line only.
    $font = $E + 'P1;1;1;10;0;2;20;0{ @' + $SOFT_LEFT + ';' + $SOFT_RIGHT + $ST
    Say ('9. DEC soft font (DECDLD): the git drawing as two downloaded glyphs of 10x20 px, white on the git red' + $font)
    $tile = $CSI + '0;38;2;255;255;255;48;2;255;64;30m'
    Say '   9a the set designated as G0 (ESC ( SP @), the characters ! and " printed, ASCII designated again (ESC ( B)'
    Sample ($tile + $E + '( @' + '!"' + $E + '(B' + $RESET) 'git'
    Say '   9b no designation: U+EF21 and U+EF22, the code points where Windows Terminal keeps the two glyphs'
    Sample ($tile + [char]0xEF21 + [char]0xEF22 + $RESET) 'git'

    Say ''
    Say 'Report back, with the name and version of the terminal and its font:'
    Say '   0 and 1           copy the lines as they are (cut any path out of a VSCODE_ or WEZTERM_ value)'
    Say '   1a                in the DA1 reply a 4 stands for Sixel and a 7 for soft fonts, but an old ConPTY in front'
    Say '                     of the terminal answers in its place. Lines 4 and 9 decide.'
    Say '   1e                on Windows a missing \e_G...OK reply does not mean "no kitty graphics": ConPTY can swallow'
    Say '                     that reply before the shell reads it. Lines 2, 3a and 3b decide.'
    Say '   2 3a 3b 4a 4b 4c  "picture" (the icon is drawn), "blank" (an empty slot) or "garbage" (stray characters)'
    Say '   5a 5b             the same three words. 4c and 5b are the forms the tool would send; in 5b the icon fills'
    Say '                     the slot exactly.'
    Say '   4d                "clean" (the blue of the row shows at the four corners of the picture and in a thin line'
    Say '                     under it), "boxed" (the picture sits on a black or other rectangle), "blank" or "garbage"'
    Say '   4e                "empty" (right: text written over a picture removes it) or "picture" (it stays)'
    Say '   4f                the last line of this output; the two answers stand above it'
    Say '   5c                "in place" (the word starts in the usual column: doNotMoveCursor=1 works) or "moved"'
    Say '   4e 4f 5c          count only where 4c (for 5c: 5b) is "picture": a terminal that draws no picture shows'
    Say '                     "empty", "one row" and "in place" as well'
    Say '   6a, per glyph     "glyph" (the icon its name says), "blank" (a box, a question mark, nothing)'
    Say '                     or "garbage" (some other symbol)'
    Say '   6b                the same words per glyph; for U+E723 say which logo. The glyphs that show give the Nerd'
    Say '                     Fonts version of the font. U+EF3B is special: Windows Terminal 1.21+ never takes U+EF20 to'
    Say '                     U+EF7F from a font. It shows nothing there, or a mirrored question mark once line 9 has'
    Say '                     loaded its soft font. A carrot: this terminal draws that range from the font.'
    Say '   6c                "tile" (the logo on a red tile two columns wide), or say what is cut off or shifted'
    Say '   7a 7b 7c 8        "glyph", "blank" or "garbage"'
    Say '   9a 9b             "drawing" (the git logo in white on a red tile; say so if it is blurred or split in the'
    Say '                     middle), "red" (an empty red tile: Windows Terminal kept the cells for a soft font and'
    Say '                     drew nothing), "ascii" (9a shows !" on red), "blank" or "garbage" (9b shows a box or some'
    Say '                     icon of the font). Red in 9a and in 9b: the font was loaded and the renderer does not'
    Say '                     draw it (in Windows Terminal that is Direct2D, the renderer used without a GPU). Ascii'
    Say '                     in 9a: the font was not loaded, or the terminal has no soft fonts. Characters after the'
    Say '                     heading of 9: the terminal printed the font instead of loading it.'
    Say '   everywhere        say so when a picture is drawn outside its slot, or the word after the slot does not start'
    Say '                     in the column where line 8 has its "git"'
    Say 'VS Code draws images only with terminal.integrated.enableImages turned on (it is off by default) and'
    Say 'terminal.integrated.gpuAcceleration not turned off.'
    Say 'Line 9 leaves its two glyphs in the terminal, at U+EF21 and U+EF22, until the tab is closed.'
    Say 'Screenshots of the whole output are the easiest report: it is longer than one window, so scroll back.'
    if ($null -ne [Environment]::GetEnvironmentVariable('TABSMITH_TERM')) {
        Say ''
        Say 'WARNING: TABSMITH_TERM is set. If this shell runs inside the tabsmith wrapper, a second ConPTY sits between'
        Say 'this script and the terminal and can strip pictures that the terminal would draw: the results above are'
        Say 'then not about the terminal. Run the script again in a tab whose command is pwsh -NoProfile (no wrapper).'
    }

    # No Room and no line end here: on the bottom row a picture that needs more room scrolls the window.
    Say ''
    Say '4f The picture of 4c on the bottom row of the window, with no free rows under it. Look at the last rows:'
    Say '   "one row"  the bar, the picture and "git|" stand on one row, like 4c, and the prompt follows them: right'
    Say '   "split"    the bar and the picture stand one row above " git|": the picture scrolled the window'
    [Console]::Out.Write($CSI + '999;1H' + '   |' + (Picture $SIXEL_SHIP) + ' git|')
} finally {
    [Console]::OutputEncoding = $before
}
