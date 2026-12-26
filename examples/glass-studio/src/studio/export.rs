//! Glass Studio settings as Rust: `glass_theme.rs`, with a `material()` and
//! a `theme()` to drop into a project, and the way back from such a file.
//!
//! Every value that matches the preset or `Theme::default()` is left out,
//! so the file shows only what was changed.

use rust_glass::prelude::*;
use syn::spanned::Spanned;
use syn::{Expr, ExprLit, Item, Lit, Member, Stmt, UnOp};

/// One number of a [`Material`]: its Rust name, its label in the studio, the
/// range of its slider, and how to read and write it. Pairs such as
/// `light_range` appear as two fields, `light_range.0` and `light_range.1`.
pub struct Field {
    pub name: &'static str,
    pub label: &'static str,
    pub range: (f32, f32),
    pub get: fn(&Material) -> f32,
    pub set: fn(&mut Material, f32),
}

macro_rules! fields {
    ($($label:literal $first:ident $(. $rest:tt)? => $lo:literal..$hi:literal),* $(,)?) => {
        &[$(Field {
            name: concat!(stringify!($first) $(, ".", stringify!($rest))?),
            label: $label,
            range: ($lo, $hi),
            get: |m| m.$first $(. $rest)?,
            set: |m, v| m.$first $(. $rest)? = v,
        }),*]
    };
}

/// Every number of a material, in groups for the studio.
pub const GROUPS: &[(&str, &[Field])] = &[
    (
        "Bend",
        fields![
            "Refraction" refraction => 0.0..80.0,
            "Depth" depth => 1.0..60.0,
            "Outer ring" outer_refraction => 0.0..20.0,
            "Outer width" outer_depth => 0.5..20.0,
            "Pinch" pinch => 0.0..30.0,
            "Pinch width" pinch_width => 2.0..60.0,
            "Sideways" sideways => 0.0..1.0,
            "Dispersion" dispersion => 0.0..1.5,
            "Corner color" corner_dispersion => 0.0..1.0,
            "Color along edge" across_dispersion => 0.0..1.0,
            "Magnify" magnify => 0.6..2.0,
        ],
    ),
    (
        "Frost",
        fields![
            "Blur" blur => 0.0..24.0,
            "Haze" haze => 0.0..1.0,
            "Haze radius" haze_radius => 0.0..60.0,
            "Saturation" saturation => 0.0..2.5,
            "Light floor" light_range.0 => 0.0..1.0,
            "Light ceiling" light_range.1 => 0.0..1.0,
            "Dark floor" dark_range.0 => 0.0..1.0,
            "Dark ceiling" dark_range.1 => 0.0..1.0,
            "Light slope" range_slope.0 => 0.0..2.0,
            "Dark slope" range_slope.1 => 0.0..2.0,
            "Tint follows" tint_follow => 0.0..1.0,
            "Tint setting" glass_tint_response => 0.0..1.0,
        ],
    ),
    (
        "Edge",
        fields![
            "Rim" rim => 0.0..1.0,
            "Rim width" rim_width => 0.3..4.0,
            "Rim all round" rim_base => 0.0..1.0,
            "Dark edge" dark_edge => 0.0..1.0,
            "Edge on sides" edge_sides => 0.0..1.0,
            "Light spill" light_spill => 0.0..1.0,
            "Inner glow" inner_glow => 0.0..1.0,
            "Inner shade" inner_shadow => 0.0..0.5,
        ],
    ),
    (
        "Shadow",
        fields![
            "Shadow" shadow => 0.0..0.6,
            "Size" shadow_radius => 2.0..60.0,
            "Offset" shadow_y => 0.0..30.0,
            "Color" shadow_tint => 0.0..1.0,
            "Hollow shadow" shadow_hollow => 0.0..1.0,
        ],
    ),
    ("Motion", fields!["Liquidity" liquidity => 0.0..1.0]),
];

/// The materials of the theme the studio edits: the name of the field in
/// [`Theme`], the name of the preset and the preset.
pub const MATERIALS: [(&str, &str, Material); 4] = [
    ("regular", "REGULAR", Material::REGULAR),
    ("clear", "CLEAR", Material::CLEAR),
    ("thick", "THICK", Material::THICK),
    ("lens", "LENS", Material::LENS),
];

/// What the studio exports: the theme, and which of its materials
/// `material()` returns.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings {
    pub theme_material: usize,
    pub dark: bool,
    pub accent: Color,
    pub glass_tint: f32,
    pub reduce_transparency: bool,
    pub reduce_motion: bool,
    pub increase_contrast: bool,
    pub materials: [Material; 4],
}

impl Default for Settings {
    fn default() -> Self {
        let t = Theme::default();
        Self {
            theme_material: 0,
            dark: t.dark,
            accent: t.accent,
            glass_tint: t.glass_tint,
            reduce_transparency: t.reduce_transparency,
            reduce_motion: t.reduce_motion,
            increase_contrast: t.increase_contrast,
            materials: MATERIALS.map(|m| m.2),
        }
    }
}

impl Settings {
    /// Takes the settings of `theme`.
    pub fn from_theme(theme: &Theme, theme_material: usize) -> Self {
        Self {
            theme_material,
            dark: theme.dark,
            accent: theme.accent,
            glass_tint: theme.glass_tint,
            reduce_transparency: theme.reduce_transparency,
            reduce_motion: theme.reduce_motion,
            increase_contrast: theme.increase_contrast,
            materials: [theme.regular, theme.clear, theme.thick, theme.lens],
        }
    }

    /// Puts the settings into `theme`.
    pub fn apply(&self, theme: &mut Theme) {
        theme.dark = self.dark;
        theme.accent = self.accent;
        theme.glass_tint = self.glass_tint;
        theme.reduce_transparency = self.reduce_transparency;
        theme.reduce_motion = self.reduce_motion;
        theme.increase_contrast = self.increase_contrast;
        [theme.regular, theme.clear, theme.thick, theme.lens] = self.materials;
    }
}

fn color(c: Color) -> String {
    format!("Color::rgba({:?}, {:?}, {:?}, {:?})", c.r, c.g, c.b, c.a)
}

/// The fields of `m` that differ from `preset`, one `name: value,` line
/// each, indented by `indent`.
fn material_lines(m: &Material, preset: &Material, indent: &str) -> String {
    let mut out = String::new();
    let fields = || GROUPS.iter().flat_map(|g| g.1.iter());
    let mut pairs_done: Vec<&str> = Vec::new();
    for f in fields() {
        match f.name.split_once('.') {
            Some((pair, _)) => {
                if pairs_done.contains(&pair) {
                    continue;
                }
                pairs_done.push(pair);
                let both: Vec<&Field> =
                    fields().filter(|g| g.name.starts_with(pair) && g.name.contains('.')).collect();
                if both.iter().any(|g| (g.get)(m) != (g.get)(preset)) {
                    let (a, b) = ((both[0].get)(m), (both[1].get)(m));
                    out += &format!("{indent}{pair}: ({a:?}, {b:?}),\n");
                }
            }
            None => {
                if (f.get)(m) != (f.get)(preset) {
                    out += &format!("{indent}{}: {:?},\n", f.name, (f.get)(m));
                }
            }
        }
    }
    if m.tint != preset.tint {
        match m.tint {
            Some(c) => out += &format!("{indent}tint: Some({}),\n", color(c)),
            None => out += &format!("{indent}tint: None,\n"),
        }
    }
    out
}

/// A material as an expression: the preset with the changed fields.
fn material_expr(m: &Material, which: usize, indent: &str) -> String {
    let (_, preset_name, preset) = &MATERIALS[which];
    let lines = material_lines(m, preset, &format!("{indent}    "));
    if lines.is_empty() {
        format!("Material::{preset_name}")
    } else {
        format!("Material {{\n{lines}{indent}    ..Material::{preset_name}\n{indent}}}")
    }
}

/// The settings as the Rust source of `glass_theme.rs`.
pub fn to_rust(s: &Settings) -> String {
    let which = s.theme_material;
    let field = MATERIALS[which].0;
    let mut out = String::from(
        "//! Glass settings exported from the rust-glass Glass Studio.\n\nuse rust_glass::prelude::*;\n\n",
    );
    out += &format!("/// The `{field}` material of the theme.\npub fn material() -> Material {{\n");
    out += &format!("    {}\n}}\n\n", material_expr(&s.materials[which], which, "    "));
    out +=
        "/// The theme, with `material()` and every other change.\npub fn theme() -> Theme {\n    Theme {\n";
    let d = Settings::default();
    out += &format!("        {field}: material(),\n");
    for (i, (name, _, preset)) in MATERIALS.iter().enumerate() {
        if i != which && s.materials[i] != *preset {
            out += &format!("        {name}: {},\n", material_expr(&s.materials[i], i, "        "));
        }
    }
    if s.dark != d.dark {
        out += &format!("        dark: {},\n", s.dark);
    }
    if s.accent != d.accent {
        out += &format!("        accent: {},\n", color(s.accent));
    }
    if s.glass_tint != d.glass_tint {
        out += &format!("        glass_tint: {:?},\n", s.glass_tint);
    }
    for (name, on, default) in [
        ("reduce_transparency", s.reduce_transparency, d.reduce_transparency),
        ("reduce_motion", s.reduce_motion, d.reduce_motion),
        ("increase_contrast", s.increase_contrast, d.increase_contrast),
    ] {
        if on != default {
            out += &format!("        {name}: {on},\n");
        }
    }
    out += "        ..Theme::default()\n    }\n}\n";
    out
}

/// The settings read from a file.
#[derive(Debug, PartialEq)]
pub struct Loaded {
    pub settings: Settings,
    /// Fields of the theme that the studio does not edit, such as
    /// `body_size`. They are left at their default.
    pub skipped: Vec<String>,
}

/// Reads the settings of a file that [`to_rust`] wrote, also after rustfmt
/// or a person changed it. A value that cannot be read is an error with its
/// line, so nothing is lost without a word.
pub fn from_rust(source: &str) -> Result<Loaded, String> {
    let file = syn::parse_file(source).map_err(|e| {
        let at = e.span().start();
        let mut why = e.to_string();
        // What the tokenizer says about an unclosed bracket or quote.
        if why == "cannot parse string into token stream" || why == "lex error" {
            why = "a bracket or a quote is missing here or before".into();
        }
        format!("It is not valid Rust. Line {}, column {}: {why}.", at.line, at.column + 1)
    })?;
    let body = |name: &str| {
        file.items.iter().find_map(|item| match item {
            Item::Fn(f) if f.sig.ident == name && f.sig.inputs.is_empty() => Some(f.block.as_ref()),
            _ => None,
        })
    };
    let material = body("material").map(|b| result(b).and_then(material)).transpose()?;
    let theme = body("theme").map(result).transpose()?;
    let mut s = Settings::default();
    let mut skipped = Vec::new();
    match (theme, material) {
        (None, None) => {
            return Err("It has no material() or theme() function, so it is not a theme from \
                        Glass Studio."
                .into());
        }
        (None, Some((preset, m))) => {
            s.theme_material = preset;
            s.materials[preset] = m;
        }
        (Some(theme), material) => read_theme(theme, material.map(|m| m.1), &mut s, &mut skipped)?,
    }
    Ok(Loaded { settings: s, skipped })
}

/// An error at `at` in the file.
fn wrong(at: &impl Spanned, message: impl std::fmt::Display) -> String {
    format!("Line {}: {message}.", at.span().start().line)
}

/// The value a function returns: the expression at its end.
fn result(block: &syn::Block) -> Result<&Expr, String> {
    match block.stmts.as_slice() {
        [Stmt::Expr(e, None)] => Ok(e),
        [Stmt::Expr(Expr::Return(r), _)] if r.expr.is_some() => Ok(r.expr.as_deref().unwrap()),
        _ => Err(wrong(block, "the function has to be a single value, such as Material { .. }")),
    }
}

/// `Type::NAME` as its two parts.
fn path(e: &Expr) -> Option<(String, String)> {
    let Expr::Path(p) = e else { return None };
    let mut parts = p.path.segments.iter().rev().map(|s| s.ident.to_string());
    let last = parts.next()?;
    Some((parts.next()?, last))
}

/// `Type::name(arguments)` or `name(arguments)`.
fn call(e: &Expr) -> Option<(String, Vec<&Expr>)> {
    let Expr::Call(c) = e else { return None };
    let Expr::Path(p) = c.func.as_ref() else { return None };
    let names: Vec<String> = p.path.segments.iter().map(|s| s.ident.to_string()).collect();
    let name = names[names.len().saturating_sub(2)..].join("::");
    Some((name, c.args.iter().collect()))
}

fn preset(e: &Expr) -> Option<usize> {
    let (of, name) = path(e)?;
    MATERIALS.iter().position(|m| of == "Material" && m.1 == name)
}

fn read_theme(
    e: &Expr,
    own: Option<Material>,
    s: &mut Settings,
    skipped: &mut Vec<String>,
) -> Result<(), String> {
    let theme = match e {
        Expr::Struct(t) if t.path.segments.last().is_some_and(|p| p.ident == "Theme") => t,
        _ => return Err(wrong(e, "theme() has to return Theme { .. }")),
    };
    if let Some(rest) = &theme.rest
        && call(rest).is_none_or(|(name, _)| name != "Theme::default")
    {
        return Err(wrong(rest, "the theme has to end with ..Theme::default()"));
    }
    for field in &theme.fields {
        let Member::Named(name) = &field.member else { continue };
        let (name, value) = (name.to_string(), &field.expr);
        if let Some(i) = MATERIALS.iter().position(|m| m.0 == name) {
            s.materials[i] = if call(value).is_some_and(|(f, a)| f == "material" && a.is_empty()) {
                s.theme_material = i;
                own.ok_or_else(|| wrong(value, "the file has no material() function"))?
            } else {
                material(value)?.1
            };
            continue;
        }
        match name.as_str() {
            "dark" => s.dark = switch(value)?,
            "reduce_transparency" => s.reduce_transparency = switch(value)?,
            "reduce_motion" => s.reduce_motion = switch(value)?,
            "increase_contrast" => s.increase_contrast = switch(value)?,
            "glass_tint" => s.glass_tint = number(value)?,
            "accent" => s.accent = read_color(value)?,
            _ => skipped.push(name),
        }
    }
    Ok(())
}

/// Reads `Material::PRESET` or `Material { .., ..Material::PRESET }`, and
/// says which preset it starts from.
fn material(e: &Expr) -> Result<(usize, Material), String> {
    if let Some(i) = preset(e) {
        return Ok((i, MATERIALS[i].2));
    }
    let known = "a material has to start from Material::REGULAR, CLEAR, THICK or LENS";
    let Expr::Struct(given) = e else { return Err(wrong(e, known)) };
    if given.path.segments.last().is_none_or(|p| p.ident != "Material") {
        return Err(wrong(e, known));
    }
    let base = given.rest.as_deref().and_then(preset).ok_or_else(|| wrong(e, known))?;
    let mut m = MATERIALS[base].2;
    for field in &given.fields {
        let Member::Named(name) = &field.member else { continue };
        set_material_field(&mut m, &name.to_string(), &field.expr)?;
    }
    Ok((base, m))
}

fn set_material_field(m: &mut Material, name: &str, value: &Expr) -> Result<(), String> {
    if name == "tint" {
        m.tint = match (value, call(value)) {
            (_, Some((some, args))) if some.ends_with("Some") && args.len() == 1 => {
                Some(read_color(args[0])?)
            }
            (Expr::Path(p), _) if p.path.is_ident("None") => None,
            _ => return Err(wrong(value, "tint has to be None or Some(Color::rgba(..))")),
        };
        return Ok(());
    }
    let field = |path: &str| GROUPS.iter().flat_map(|g| g.1.iter()).find(|f| f.name == path);
    if let Some(f) = field(name) {
        (f.set)(m, number(value)?);
        return Ok(());
    }
    let pair = (field(&format!("{name}.0")), field(&format!("{name}.1")));
    let (Some(first), Some(second)) = pair else {
        return Err(wrong(value, format_args!("Material has no field {name}")));
    };
    let Expr::Tuple(t) = value else {
        return Err(wrong(value, format_args!("{name} has to be two numbers, such as (0.0, 1.0)")));
    };
    if t.elems.len() != 2 {
        return Err(wrong(value, format_args!("{name} has to be two numbers, such as (0.0, 1.0)")));
    }
    (first.set)(m, number(&t.elems[0])?);
    (second.set)(m, number(&t.elems[1])?);
    Ok(())
}

fn switch(e: &Expr) -> Result<bool, String> {
    match e {
        Expr::Lit(ExprLit { lit: Lit::Bool(b), .. }) => Ok(b.value),
        _ => Err(wrong(e, "expected true or false")),
    }
}

fn number(e: &Expr) -> Result<f32, String> {
    let read = match e {
        Expr::Lit(ExprLit { lit: Lit::Float(f), .. }) => f.base10_parse::<f32>().ok(),
        Expr::Lit(ExprLit { lit: Lit::Int(i), .. }) => i.base10_parse::<f32>().ok(),
        Expr::Unary(u) if matches!(u.op, UnOp::Neg(_)) => Some(-number(&u.expr)?),
        Expr::Paren(p) => Some(number(&p.expr)?),
        _ => None,
    };
    read.filter(|v| v.is_finite()).ok_or_else(|| wrong(e, "expected a number"))
}

/// Reads a color written with one of the constructors of [`Color`], or by
/// its name.
fn read_color(e: &Expr) -> Result<Color, String> {
    const NAMED: [(&str, Color); 12] = [
        ("RED", Color::RED),
        ("ORANGE", Color::ORANGE),
        ("YELLOW", Color::YELLOW),
        ("GREEN", Color::GREEN),
        ("TEAL", Color::TEAL),
        ("BLUE", Color::BLUE),
        ("INDIGO", Color::INDIGO),
        ("PURPLE", Color::PURPLE),
        ("PINK", Color::PINK),
        ("WHITE", Color::WHITE),
        ("BLACK", Color::BLACK),
        ("TRANSPARENT", Color::TRANSPARENT),
    ];
    if let Some((of, name)) = path(e)
        && of == "Color"
        && let Some((_, color)) = NAMED.iter().find(|n| n.0 == name)
    {
        return Ok(*color);
    }
    if let Some((name, args)) = call(e) {
        if name == "Color::hex"
            && let [Expr::Lit(ExprLit { lit: Lit::Int(i), .. })] = args.as_slice()
            && let Ok(v) = i.base10_parse::<u32>()
        {
            return Ok(Color::hex(v));
        }
        if matches!(name.as_str(), "Color::rgb" | "Color::rgba") {
            let n = args.iter().map(|a| number(a)).collect::<Result<Vec<f32>, String>>()?;
            match (name.as_str(), n.as_slice()) {
                ("Color::rgba", &[r, g, b, a]) => return Ok(Color::rgba(r, g, b, a)),
                ("Color::rgb", &[r, g, b]) => return Ok(Color::rgb(r, g, b)),
                _ => {}
            }
        }
    }
    Err(wrong(e, "expected a color, such as Color::rgba(0.0, 0.5, 1.0, 1.0)"))
}

/// An exported file, compiled here so an export always builds. It stays
/// as the studio writes it.
#[cfg(test)]
#[rustfmt::skip]
#[path = "export_example.rs"]
mod example;

#[cfg(test)]
mod tests {
    use super::*;

    /// The settings that `export_example.rs` was exported from.
    fn sample() -> Settings {
        let mut s = Settings { theme_material: 0, glass_tint: 0.6, dark: true, ..Settings::default() };
        s.materials[0].refraction = 22.5;
        s.materials[0].light_range = (0.5, 1.0);
        s.materials[0].tint = Some(Color::rgba(0.2, 0.4, 1.0, 0.3));
        s.materials[2].blur = 14.0;
        s.accent = Color::rgba(1.0, 0.5, 0.0, 1.0);
        s.reduce_motion = true;
        s
    }

    #[test]
    fn an_export_compiles_and_matches_the_example() {
        assert_eq!(to_rust(&sample()), include_str!("export_example.rs"));
        // The example builds, and gives the theme the studio showed.
        let theme = example::theme();
        assert_eq!(Settings::from_theme(&theme, 0), sample());
        assert_eq!(example::material(), sample().materials[0]);
    }

    #[test]
    fn an_export_loads_back() {
        for s in [sample(), Settings::default(), Settings { theme_material: 3, ..sample() }] {
            let loaded = from_rust(&to_rust(&s)).unwrap();
            assert_eq!(loaded, Loaded { settings: s, skipped: vec![] });
        }
    }

    #[test]
    fn a_reformatted_or_edited_file_loads() {
        // As rustfmt and people write it: on one line, with whole numbers,
        // signs, comments, other colors and fields the studio does not know.
        let text = r#"
            use rust_glass::prelude::*;
            pub fn theme() -> Theme {
                // My theme.
                Theme { regular: material(), thick: Material { blur: 14, ..Material::THICK },
                    lens: Material::CLEAR, accent: Color::ORANGE, body_size: 18.0, dark: true, ..Theme::default() }
            }
            pub fn material() -> Material {
                return Material { shadow_y: -(2.0), tint: Some(Color::hex(0x3366FF)), ..Material::REGULAR };
            }
        "#;
        let loaded = from_rust(text).unwrap();
        let s = loaded.settings;
        assert_eq!(loaded.skipped, ["body_size"]);
        assert_eq!((s.materials[2].blur, s.materials[0].shadow_y), (14.0, -2.0));
        assert_eq!(s.materials[0].tint, Some(Color::hex(0x3366FF)));
        assert_eq!((s.materials[3], s.accent, s.dark), (Material::CLEAR, Color::ORANGE, true));
        assert_eq!(s.theme_material, 0);
    }

    #[test]
    fn a_material_alone_loads() {
        let text = "pub fn material() -> Material { Material { rim: 0.5, ..Material::LENS } }";
        let s = from_rust(text).unwrap().settings;
        assert_eq!((s.theme_material, s.materials[3].rim), (3, 0.5));
    }

    #[test]
    fn a_file_that_cannot_be_read_says_why() {
        let theme = |fields: &str| {
            format!("fn material() -> Material {{\n    Material {{ {fields} ..Material::REGULAR }}\n}}")
        };
        for (text, wants) in [
            ("fn material( {", "not valid Rust. Line 1"),
            ("Hello, this is a letter.", "not valid Rust. Line 1"),
            ("fn main() {}", "not a theme from Glass Studio"),
            ("", "not a theme from Glass Studio"),
            (&theme("blur: wide(),"), "Line 2: expected a number"),
            (&theme("blur: 1e99,"), "Line 2: expected a number"),
            (&theme("sparkle: 1.0,"), "Line 2: Material has no field sparkle"),
            (&theme("light_range: 1.0,"), "Line 2: light_range has to be two numbers"),
            (&theme("tint: Some(blue),"), "Line 2: expected a color"),
            ("fn material() -> Material {\n    let m = 1;\n    m\n}", "single value"),
            ("fn theme() -> Theme { Theme { regular: material(), ..Theme::default() } }", "no material()"),
            ("fn theme() -> Theme { Theme { dark: 1, ..Theme::default() } }", "true or false"),
            ("fn theme() -> Theme { make() }", "has to return Theme { .. }"),
        ] {
            let error = from_rust(text).unwrap_err();
            assert!(error.contains(wants), "{text:?} gives {error:?}");
        }
    }

    #[test]
    fn defaults_are_left_out() {
        let text = to_rust(&Settings::default());
        assert!(text.contains("    Material::REGULAR\n"), "{text}");
        assert!(text.contains("        regular: material(),\n        ..Theme::default()"), "{text}");
    }

    #[test]
    fn every_field_of_a_material_has_a_slider() {
        // A material with every number changed exports every one of them.
        let mut m = Material::REGULAR;
        for f in GROUPS.iter().flat_map(|g| g.1.iter()) {
            let v = (f.get)(&m) + 0.25;
            (f.set)(&mut m, v);
        }
        let lines = material_lines(&m, &Material::REGULAR, "");
        // The three pairs come out as one line each, and the tint is left.
        let numbers = GROUPS.iter().map(|g| g.1.len()).sum::<usize>() - 3;
        assert_eq!(lines.lines().count(), numbers);
        // Every field is named here, so a new one does not compile until it
        // has a slider above and a line in this list.
        let Material {
            refraction: _,
            depth: _,
            outer_refraction: _,
            outer_depth: _,
            pinch: _,
            pinch_width: _,
            sideways: _,
            dispersion: _,
            corner_dispersion: _,
            across_dispersion: _,
            blur: _,
            haze: _,
            haze_radius: _,
            magnify: _,
            light_range: _,
            dark_range: _,
            range_slope: _,
            saturation: _,
            rim: _,
            rim_width: _,
            rim_base: _,
            dark_edge: _,
            edge_sides: _,
            light_spill: _,
            inner_glow: _,
            inner_shadow: _,
            shadow: _,
            shadow_radius: _,
            shadow_y: _,
            shadow_tint: _,
            shadow_hollow: _,
            tint: _,
            tint_follow: _,
            glass_tint_response: _,
            liquidity: _,
        } = m;
        // 35 fields: 31 numbers, three pairs and the tint.
        assert_eq!(numbers, 34);
    }
}
