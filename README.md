# egui-font

This repository is for using [Sarasa Gothic UI](https://github.com/be5invis/Sarasa-Gothic) in [egui](https://github.com/emilk/egui).

This project currently uses Sarasa Gothic v1.0.30.

> [!NOTE]
> This subset doesn't include 漢字(Chinese character, Kanji, Hanja).

## Usage

In your Cargo project `Cargo.toml`, declare `egui` dependency like this:

```toml
[dependencies]
egui-font = { git = "https://github.com/TetraTheta/egui-font.git", branch = "main" }
egui = { version = "^0.31", default-features = false } # You don't need to use default font embedded by egui
```

## Font Build

Here is how I've created subset font of Sarasa Gothic UI.

### Download Sarasa Gothic UI K

Download `SarasaUiK-TTF-<version>.7z` file from 'Single Family & Language TTF Package'.<br>
I recommand to use hinted version.

I use `SarasaUiK-Regular.ttf`, so extract it from the archive file.

### Download `glyphs.txt` and `ttf2otf.py`

Download both files.

- [`glyphs.txt`](https://github.com/TetraTheta/webfont-subset-glyph/blob/main/glyphs.txt)
- [`ttf2otf.py`](https://github.com/fonttools/fonttools/blob/main/Snippets/ttf2otf.py)

### Install Python dependencies

I use `fonttools` for creating subset font.

```bash
# Create Python virtual environment
python -m venv venv
# Activate Python virtual environment
source ./venv/Scripts/activate # In Command Prompt: call .\venv\Scripts\activate.bat
# Install Python dependencies
pip install fonttools skia-pathops cffsubr
```

### Create TTF subset font

```bash
pyftsubset "SarasaUiK-Regular.ttf" --text-file="glyphs.txt" --glyph-names --layout-features="*" --legacy-cmap --name-IDs="*" --name-languages="*" --name-legacy --notdef-glyph --notdef-outline --recommended-glyphs --symbol-cmap
```

This will create `SarasaUiK-Regular.subset.ttf` file.

### Convert TTF to OTF

In general, OTF file has smaller file size than TTF file.

- Original TTF: 22.8MB
- Subset TTF: 1.23MB (5% of Original TTF)
- Subset OTF: 513KB (41% of Subset TTF)

```bash
python ttf2otf.py SarasaUiK-Regular.subset.ttf
```
