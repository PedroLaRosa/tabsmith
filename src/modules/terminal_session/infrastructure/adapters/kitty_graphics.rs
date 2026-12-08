//! The kitty graphics protocol (SPEC §7.4.2): which terminals take it, and the escape sequences that send, place and
//! clear row icons.

use std::fmt::Write;

use crate::modules::dropdown::domain::value_objects::graphics_support::GraphicsSupport;
use crate::modules::dropdown::domain::value_objects::icon_id::IconId;

/// Base64 payload per kitty chunk (a multiple of 4, the protocol's limit).
const CHUNK: usize = 4096;

/// What a kitty placement shows.
pub(crate) struct KittyImage {
    pub(crate) id: u32,
    pub(crate) src: KittyPixels,
}

pub(crate) enum KittyPixels {
    Png(&'static [u8]),
    /// 32×32 RGBA8.
    Rgba(Vec<u8>),
}

/// Kitty graphics protocol is used for kitty, Ghostty, Rex, iTerm2 3.6 or later and WezTerm. Inside tmux only tmux is
/// trusted (it overwrites `TERM_PROGRAM` and keeps a stale `KITTY_WINDOW_ID` from the server's start): it tells the
/// outer terminal and whether it passes sequences through (`allow-passthrough`, off by default).
pub(crate) fn detect() -> GraphicsSupport {
    let var = |k: &str| std::env::var(k).ok();
    if var("TMUX").is_none() {
        return direct_graphics(var, cfg!(windows));
    }
    let mut cmd = std::process::Command::new("tmux");
    cmd.args(["display", "-p"]);
    if let Some(pane) = var("TMUX_PANE") {
        cmd.args(["-t", &pane]);
    }
    let out = cmd
        .arg("#{allow-passthrough} #{client_termname} #{client_termtype}")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
    tmux_graphics(&out)
}

/// Outside tmux, from the terminal's variables (`var` looks one up): Direct for kitty (`KITTY_WINDOW_ID` or
/// `TERM=xterm-kitty`), Ghostty, Rex (libghostty underneath) and WezTerm (`TERM_PROGRAM`), and iTerm2 whose `TERM_PROGRAM_VERSION` is 3.6 or later.
/// WezTerm on Windows stays Off: ConPTY sits between tabsmith and WezTerm there, and nobody has checked that it passes
/// the kitty sequences through.
fn direct_graphics(var: impl Fn(&str) -> Option<String>, on_windows: bool) -> GraphicsSupport {
    let on = var("KITTY_WINDOW_ID").is_some()
        || var("TERM").as_deref() == Some("xterm-kitty")
        || match var("TERM_PROGRAM").as_deref() {
            Some("ghostty" | "rex") => true,
            Some("WezTerm") => !on_windows,
            Some("iTerm.app") => {
                var("TERM_PROGRAM_VERSION").is_some_and(|v| iterm2_has_kitty_graphics(&v))
            }
            _ => false,
        };
    if on {
        GraphicsSupport::Direct
    } else {
        GraphicsSupport::Off
    }
}

/// iTerm2 takes the kitty protocol from 3.6. Its version is compared as numbers on major and minor, since a part can
/// reach two digits (`3.10` would sort before `3.6` as text); the patch and any suffix are ignored (`3.6.0beta1`,
/// `3.7.20261127-nightly`).
fn iterm2_has_kitty_graphics(version: &str) -> bool {
    let mut parts = version.split('.').map(leading_number);
    match (parts.next().flatten(), parts.next().flatten()) {
        (Some(major), Some(minor)) => (major, minor) >= (3, 6),
        _ => false,
    }
}

/// The number `part` starts with: `6beta1` → 6, `beta` → none.
fn leading_number(part: &str) -> Option<u32> {
    part.split(|c: char| !c.is_ascii_digit())
        .next()?
        .parse()
        .ok()
}

/// `allow-passthrough client_termname client_termtype` → Tmux when passthrough is on and the client is kitty or
/// Ghostty (by `TERM` or by its XTVERSION reply, e.g. `kitty(0.47.1)`). iTerm2 and WezTerm clients stay Off: this path
/// needs kitty Unicode placeholders, which WezTerm does not parse and which nobody has checked in iTerm2.
fn tmux_graphics(out: &str) -> GraphicsSupport {
    match out.trim().split_once(' ') {
        Some((pass, client))
            if matches!(pass, "on" | "all")
                && (client.contains("kitty") || client.contains("ghostty")) =>
        {
            GraphicsSupport::Tmux
        }
        _ => GraphicsSupport::Off,
    }
}

/// Kitty graphics: transmit `img` as image `id` without displaying it. `q=2` keeps the terminal from answering on
/// stdin. Payloads go in 4096-byte base64 chunks, `m=1` while more follow. Behind tmux each chunk goes through the
/// passthrough, and the first one also makes the slot-sized virtual placement the placeholders show (`U=1`).
pub(crate) fn transmit(img: &KittyImage, g: GraphicsSupport) -> String {
    let (format, data) = match &img.src {
        KittyPixels::Png(b) => ("f=100", *b),
        KittyPixels::Rgba(b) => ("f=32,s=32,v=32", b.as_slice()),
    };
    let enc = base64(data);
    let mut out = String::new();
    for (k, chunk) in enc.as_bytes().chunks(CHUNK).enumerate() {
        let more = u8::from((k + 1) * CHUNK < enc.len());
        let chunk = std::str::from_utf8(chunk).unwrap_or_default();
        let apc = if k == 0 {
            let action = if g == GraphicsSupport::Tmux {
                "a=T,U=1,c=2,r=1"
            } else {
                "a=t"
            };
            format!(
                "\x1b_G{action},i={},{format},q=2,m={more};{chunk}\x1b\\",
                img.id
            )
        } else {
            format!("\x1b_Gm={more};{chunk}\x1b\\")
        };
        if g == GraphicsSupport::Tmux {
            let _ = write!(out, "\x1bPtmux;{}\x1b\\", apc.replace('\x1b', "\x1b\x1b"));
        } else {
            out += &apc;
        }
    }
    out
}

/// Kitty graphics: show `icon` at the cursor, one cell row by two columns, under the text (`z=-1`). `p` tells the
/// placements of one frame apart; `C=1` keeps the cursor where it is.
pub(crate) fn place(icon: IconId, p: usize) -> String {
    format!(
        "\x1b_Ga=p,i={},p={p},c=2,r=1,C=1,z=-1,q=2\x1b\\",
        icon.value()
    )
}

/// Kitty graphics: remove every placement on screen. Image data stays, so it is not sent again.
pub(crate) const CLEAR_PLACEMENTS: &str = "\x1b_Ga=d,d=a,q=2\x1b\\";

fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = u32::from(c[0]) << 16
            | u32::from(c.get(1).copied().unwrap_or(0)) << 8
            | u32::from(c.get(2).copied().unwrap_or(0));
        for i in 0..4 {
            if i <= c.len() {
                out.push(T[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_rfc4648() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"M"), "TQ==");
        assert_eq!(base64(b"Ma"), "TWE=");
        assert_eq!(base64(b"Man"), "TWFu");
    }

    #[test]
    fn transmit_chunks() {
        let small = transmit(
            &KittyImage {
                id: 7,
                src: KittyPixels::Png(b"Man"),
            },
            GraphicsSupport::Direct,
        );
        assert_eq!(small, "\x1b_Ga=t,i=7,f=100,q=2,m=0;TWFu\x1b\\");
        // 3072 bytes → 4096 base64 chars: one chunk; 4000 bytes → 5336 chars: two chunks.
        let big = transmit(
            &KittyImage {
                id: 1,
                src: KittyPixels::Rgba(vec![0; 4000]),
            },
            GraphicsSupport::Direct,
        );
        let parts: Vec<&str> = big.split("\x1b\\").filter(|s| !s.is_empty()).collect();
        assert_eq!(parts.len(), 2);
        assert!(
            parts[0].starts_with("\x1b_Ga=t,i=1,f=32,s=32,v=32,q=2,m=1;"),
            "{}",
            &parts[0][..40]
        );
        assert!(parts[1].starts_with("\x1b_Gm=0;"));
    }

    #[test]
    fn tmux_uses_placeholders_passthrough() {
        // Every chunk is wrapped for tmux, ESC doubled inside.
        let t = transmit(
            &KittyImage {
                id: 7,
                src: KittyPixels::Png(b"Man"),
            },
            GraphicsSupport::Tmux,
        );
        assert_eq!(
            t,
            "\x1bPtmux;\x1b\x1b_Ga=T,U=1,c=2,r=1,i=7,f=100,q=2,m=0;TWFu\x1b\x1b\\\x1b\\"
        );
        // Detection from `tmux display`.
        assert_eq!(
            tmux_graphics("all xterm-kitty kitty(0.47.1)\n"),
            GraphicsSupport::Tmux
        );
        assert_eq!(
            tmux_graphics("on tmux-256color ghostty 1.1.3\n"),
            GraphicsSupport::Tmux
        );
        assert_eq!(
            tmux_graphics("off xterm-kitty kitty(0.47.1)\n"),
            GraphicsSupport::Off
        );
        assert_eq!(
            tmux_graphics(" xterm-256color iTerm2 3.5\n"),
            GraphicsSupport::Off
        );
        assert_eq!(tmux_graphics(""), GraphicsSupport::Off);
    }

    fn env_with<'a>(vars: &'a [(&str, &str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |name| {
            vars.iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.to_string())
        }
    }

    #[test]
    fn should_send_images_directly_to_kitty_by_its_window_id() {
        let var = env_with(&[("KITTY_WINDOW_ID", "1"), ("TERM", "xterm-256color")]);

        assert_eq!(direct_graphics(var, false), GraphicsSupport::Direct);
    }

    #[test]
    fn should_send_images_directly_to_kitty_by_its_term() {
        let var = env_with(&[("TERM", "xterm-kitty")]);

        assert_eq!(direct_graphics(var, false), GraphicsSupport::Direct);
    }

    #[test]
    fn should_send_images_directly_to_ghostty() {
        let var = env_with(&[("TERM_PROGRAM", "ghostty"), ("TERM", "xterm-ghostty")]);

        assert_eq!(direct_graphics(var, false), GraphicsSupport::Direct);
    }

    #[test]
    fn should_send_images_directly_to_rex() {
        let var = env_with(&[
            ("TERM_PROGRAM", "rex"),
            ("TERM_PROGRAM_VERSION", "1.0.1"),
            ("TERM", "xterm-256color"),
        ]);

        assert_eq!(direct_graphics(var, false), GraphicsSupport::Direct);
    }

    #[test]
    fn should_send_images_directly_to_wezterm() {
        let var = env_with(&[
            ("TERM_PROGRAM", "WezTerm"),
            ("TERM_PROGRAM_VERSION", "20240203-110809-5046fc22"),
            ("TERM", "xterm-256color"),
        ]);

        assert_eq!(direct_graphics(var, false), GraphicsSupport::Direct);
    }

    #[test]
    fn should_send_no_images_to_wezterm_on_windows_where_conpty_sits_in_between() {
        let var = env_with(&[
            ("TERM_PROGRAM", "WezTerm"),
            ("TERM_PROGRAM_VERSION", "20240203-110809-5046fc22"),
        ]);

        assert_eq!(direct_graphics(var, true), GraphicsSupport::Off);
    }

    #[test]
    fn should_send_images_directly_to_iterm2_3_6_or_later() {
        let var = env_with(&[
            ("TERM_PROGRAM", "iTerm.app"),
            ("TERM_PROGRAM_VERSION", "3.7.9"),
            ("TERM", "xterm-256color"),
        ]);

        assert_eq!(direct_graphics(var, false), GraphicsSupport::Direct);
    }

    #[test]
    fn should_send_no_images_to_iterm2_older_than_3_6() {
        let var = env_with(&[
            ("TERM_PROGRAM", "iTerm.app"),
            ("TERM_PROGRAM_VERSION", "3.5.14"),
        ]);

        assert_eq!(direct_graphics(var, false), GraphicsSupport::Off);
    }

    #[test]
    fn should_send_images_directly_to_iterm2_3_6_or_later_whatever_its_patch_or_suffix() {
        let versions = [
            "3.6.6",
            "3.6.11",
            "3.6.0beta1",
            "3.7.10beta1",
            "3.7.20261127-nightly",
            "3.10.0",
        ];

        let support = versions.map(|v| iterm2_graphics(Some(v)));

        assert_eq!(support, [GraphicsSupport::Direct; 6]);
    }

    #[test]
    fn should_send_no_images_to_iterm2_whose_version_is_older_missing_or_unreadable() {
        let versions = [
            Some("3.5.0beta3"),
            Some("2.9.20160313-nightly"),
            None,
            Some(""),
            Some("3"),
        ];

        let support = versions.map(iterm2_graphics);

        assert_eq!(support, [GraphicsSupport::Off; 5]);
    }

    #[test]
    fn should_read_an_iterm2_minor_by_its_leading_digits() {
        let version = Some("3.6beta1");

        let support = iterm2_graphics(version);

        assert_eq!(support, GraphicsSupport::Direct);
    }

    fn iterm2_graphics(version: Option<&str>) -> GraphicsSupport {
        let iterm2 = ("TERM_PROGRAM", "iTerm.app");
        match version {
            Some(v) => direct_graphics(env_with(&[iterm2, ("TERM_PROGRAM_VERSION", v)]), false),
            None => direct_graphics(env_with(&[iterm2]), false),
        }
    }

    #[test]
    fn should_send_no_images_to_a_terminal_it_does_not_know() {
        let var = env_with(&[
            ("TERM_PROGRAM", "Apple_Terminal"),
            ("TERM", "xterm-256color"),
        ]);

        assert_eq!(direct_graphics(var, false), GraphicsSupport::Off);
    }

    #[test]
    fn should_send_images_through_tmux_to_a_kitty_or_ghostty_client_named_only_by_its_term() {
        let outs = ["on xterm-kitty \n", "on xterm-ghostty \n"];

        let support = outs.map(tmux_graphics);

        assert_eq!(support, [GraphicsSupport::Tmux; 2]);
    }

    #[test]
    fn should_send_no_images_through_tmux_to_an_iterm2_or_wezterm_client_even_with_passthrough_on()
    {
        let outs = [
            "on xterm-256color iTerm2 3.7.9\n",
            "all xterm-256color WezTerm 20240203-110809-5046fc22\n",
        ];

        let support = outs.map(tmux_graphics);

        assert_eq!(support, [GraphicsSupport::Off; 2]);
    }
}
