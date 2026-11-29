//! Draws the brand icons listed in `assets/icons/simple-icons.txt` from a simple-icons package, in the style of the
//! Amazon Q icons next to them, and tabsmith's own icons (`OWN_ICONS`) the same way. Run it through
//! `scripts/brand-icons.sh` (`just brand-icons`), which pins the version.
//!
//! Usage: brand-icons <simple-icons package dir> <manifest> <template.rgba> <output dir>

mod catalogue;
mod colour;
mod icon;
mod manifest;

use catalogue::Catalogue;
use colour::Rgb;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

/// tabsmith's own icons, drawn like a brand from their glyph in the output dir, `<name>.svg` (drawn for tabsmith, so
/// under its licence): (name, colour, ink), both chosen for WCAG AAA contrast (7:1). `option` is a white flag on purple,
/// 8.1:1.
const OWN_ICONS: &[(&str, Rgb, Rgb)] = &[("option", Rgb(0x5C, 0x3B, 0xA6), Rgb(0xFF, 0xFF, 0xFF))];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [package, manifest, template, out] = &args[..] else {
        eprintln!(
            "usage: brand-icons <simple-icons package dir> <manifest> <template.rgba> <output dir>"
        );
        return ExitCode::from(2);
    };
    match run(
        Path::new(package),
        Path::new(manifest),
        Path::new(template),
        Path::new(out),
    ) {
        Ok(count) => {
            println!("drew {count} icons into {out}");
            ExitCode::SUCCESS
        }
        Err(problem) => {
            eprintln!("brand-icons: {problem}");
            ExitCode::FAILURE
        }
    }
}

/// Checks every manifest entry, then draws every icon in memory before writing any, so a bad entry or glyph writes
/// nothing. Writes only `<name>.png` files.
fn run(package: &Path, manifest: &Path, template: &Path, out: &Path) -> Result<usize, String> {
    let entries =
        manifest::parse(&read(manifest)?).map_err(|e| format!("{}: {e}", manifest.display()))?;
    let catalogue = Catalogue::from_json(&read(&package.join("data/simple-icons.json"))?)?;
    let problems: Vec<String> = entries
        .iter()
        .filter_map(|entry| catalogue.check(entry).err())
        .collect();
    if !problems.is_empty() {
        return Err(problems.join("\n"));
    }
    let template = fs::read(template).map_err(|e| format!("{}: {e}", template.display()))?;
    let brands = entries.iter().map(|entry| {
        (
            entry.slug.as_str(),
            package.join(format!("icons/{}.svg", entry.slug)),
            entry.colour,
            entry.colour.ink(),
        )
    });
    let own = OWN_ICONS
        .iter()
        .map(|&(name, colour, ink)| (name, out.join(format!("{name}.svg")), colour, ink));
    let pngs = brands
        .chain(own)
        .map(|(name, svg, colour, ink)| {
            let png = icon::drawn(&read(&svg)?, colour, ink, &template)
                .map_err(|e| format!("{name}: {e}"))?;
            Ok((name, png))
        })
        .collect::<Result<Vec<_>, String>>()?;
    for (name, png) in &pngs {
        let path = out.join(format!("{name}.png"));
        fs::write(&path, png).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(pngs.len())
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_have_drawn_the_committed_own_icons_from_their_glyphs() {
        let icons = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/icons");
        let template = fs::read(icons.join("template.rgba")).unwrap();

        let stale: Vec<&str> = OWN_ICONS
            .iter()
            .filter(|&&(name, colour, ink)| {
                let glyph = fs::read_to_string(icons.join(format!("{name}.svg"))).ok();
                let drawn = glyph.and_then(|svg| icon::drawn(&svg, colour, ink, &template).ok());
                drawn != fs::read(icons.join(format!("{name}.png"))).ok()
            })
            .map(|&(name, ..)| name)
            .collect();

        assert_eq!(
            stale,
            Vec::<&str>::new(),
            "redraw them with `just brand-icons`"
        );
    }
}
