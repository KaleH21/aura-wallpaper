use crate::{error::Result, library::Library};
use image::{Rgb, RgbImage};
use std::path::Path;

struct Palette {
    name: &'static str,
    category: &'static str,
    sky: [f64; 3],
    light: [f64; 3],
    ground: [f64; 3],
    seed: f64,
}

const PALETTES: &[Palette] = &[
    Palette {
        name: "Violet Divide",
        category: "landscape",
        sky: [10., 14., 43.],
        light: [131., 106., 226.],
        ground: [17., 24., 66.],
        seed: 1.,
    },
    Palette {
        name: "Emerald Tide",
        category: "nature",
        sky: [8., 32., 49.],
        light: [62., 176., 150.],
        ground: [5., 31., 47.],
        seed: 2.,
    },
    Palette {
        name: "Ember Horizon",
        category: "minimalist",
        sky: [41., 13., 36.],
        light: [231., 111., 82.],
        ground: [62., 18., 44.],
        seed: 3.,
    },
    Palette {
        name: "Glacier Quiet",
        category: "landscape",
        sky: [15., 36., 74.],
        light: [87., 163., 209.],
        ground: [12., 34., 67.],
        seed: 4.,
    },
];

pub fn seed(library: &Library, directory: &Path) -> Result<()> {
    let seeded = library.setting("samples_v1")?.is_some();
    for palette in PALETTES {
        if seeded && !library.sample_needs_repair(palette.name)? {
            continue;
        }
        let image = RgbImage::from_fn(1600, 900, |x, y| {
            let u = f64::from(x) / 1600.;
            let v = f64::from(y) / 900.;
            let glow =
                (1. - ((u - 0.62).powi(2) * 2. + (v - 0.47).powi(2) * 4.).sqrt()).clamp(0., 1.);
            let ridge = |layer: f64| {
                let a = u * (7. + layer) + palette.seed;
                0.48 + layer * 0.088
                    + a.sin() * 0.095
                    + (a * 2.07 + layer).sin() * 0.052
                    + (a * 4.41).sin() * 0.022
            };
            let depth = (0..5).rev().find(|layer| v > ridge(f64::from(*layer)));
            let star = if v < 0.5 && (x.wrapping_mul(29_719) ^ y.wrapping_mul(51_401)) % 8507 == 0 {
                36.
            } else {
                0.
            };
            Rgb(std::array::from_fn(|i| {
                let value = if let Some(layer) = depth {
                    let shade = (5. - f64::from(layer)) * 0.125 + glow * 0.17;
                    palette.ground[i] * (1. - shade) + palette.light[i] * shade
                } else {
                    let light = glow.powf(2.1);
                    palette.sky[i] * (1. - light) + palette.light[i] * light + star
                };
                value.clamp(0., 255.) as u8
            }))
        });
        let path = directory.join("sample-source.png");
        image.save(&path)?;
        let result = library.import_named(&path, palette.name, Some(palette.category));
        let _ = std::fs::remove_file(path);
        result?;
    }
    if !seeded {
        library.put_setting("samples_v1", "1")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repairs_missing_sample_files_without_losing_favorites() -> Result<()> {
        let root =
            std::env::temp_dir().join(format!("aurawallpaper-samples-{}", std::process::id()));
        let library = Library::open(root.clone(), root.join("tools"))?;

        let result = (|| -> Result<()> {
            seed(&library, &root)?;
            let items = library.list("", "all", "", 0, "name")?;
            assert_eq!(items.len(), PALETTES.len());
            let damaged = &items[0];
            library.favorite(damaged.id, true)?;
            std::fs::remove_file(&damaged.file_path)?;
            std::fs::remove_file(&damaged.thumbnail_path)?;
            std::fs::remove_file(library.fallback(damaged.id)?)?;

            seed(&library, &root)?;
            let restored = library.get(damaged.id)?;
            assert!(restored.favorite);
            assert!(restored.file_path.is_file());
            assert_eq!(
                image::image_dimensions(&restored.thumbnail_path)?,
                (640, 360)
            );
            assert_eq!(
                image::image_dimensions(library.fallback(damaged.id)?)?,
                (1600, 900)
            );
            assert_eq!(
                library.list("", "all", "", 0, "name")?.len(),
                PALETTES.len()
            );
            Ok(())
        })();
        drop(library);
        let _ = std::fs::remove_dir_all(root);
        result
    }
}
