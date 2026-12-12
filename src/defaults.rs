//! Which language to assume when the detection strategies leave several.

use crate::DetectedLanguage;

/// Languages to prefer when a file is still ambiguous, most preferred first.
///
/// This is not upstream data: upstream settles these cases with a classifier trained on
/// sample files, which this crate doesn't have. A language only needs to be listed if it
/// should come before another that shares one of its extensions or filenames. Since listed
/// languages come before all others, adding one can change the result for each of its
/// extensions, not just the one it is being added for.
///
/// This is only used once the heuristics have failed to match, so a language whose heuristic
/// recognizes nearly all of its files is a poor default, however common it is. For example,
/// PHP's matches any .inc file with a `<?` tag, so one that is left over is likelier C++.
pub(crate) const DEFAULT_LANGUAGES: &[&str] = &[
    // Less common languages that are still the better guess for one of their extensions. Most
    // need to be above a more common language further down.
    "AL",                 // .al, over Perl
    "D",                  // .d, over Makefile
    "Hosts File",         // hosts, over INI
    "JSON with Comments", // .eslintrc, over YAML
    "Java Properties",    // .properties, over INI
    "NCL",                // .ncl, over Text
    "QMake",              // .pro, over INI
    "RPM Spec",           // .spec, over Python and Ruby
    "Reason",             // .re, over C++
    "ShaderLab",          // .shader, over GLSL
    "Slice",              // .ice, over JSON
    "Tact",               // .tact, over JSON
    "Yacc",               // .yy, over JSON
    // Common languages.
    "C",
    "C#",
    "F#",
    "JavaScript",
    "GLSL",
    "JSON",
    "Scala",
    "SuperCollider", // .scd, over Markdown, but not .sc, over Scala
    "Markdown",
    "Perl",
    "C++",
    "PHP",
    "Objective-C",
    "Objective-C++",
    "Rust",
    "SQL",
    "HTML",
    "TypeScript",
    "TSX",
    "YAML",
    "Wolfram Language", // .nb, over Text, but not .m, over Objective-C
    "Text",
    // Less common languages that are still the likeliest for their extensions.
    "AsciiDoc",
    "Fortran",
    "FreeMarker",
    "GDScript",
    "Glimmer TS",
    "HLSL",
    "INI",
    "jq",
    "Lean 4",
    "Lex",
    "MQL5",
    "Nushell",
    "Odin",
    "pkg-config",
    "Protocol Buffer Text Format",
    "Puppet",
    "Smarty",
    "Solidity",
    "Starlark",
    "SubRip Text",
    "TypeSpec",
    "vCard",
    "Verilog",
    "XML Property List",
];

/// Moves the languages in [`DEFAULT_LANGUAGES`] to the front, in the order they are listed
/// there. The rest keep their existing order.
pub(crate) fn sort_by_default(languages: &mut [DetectedLanguage]) {
    languages.sort_by_key(|language| {
        DEFAULT_LANGUAGES
            .iter()
            .position(|&name| name == language.name)
            .unwrap_or(DEFAULT_LANGUAGES.len())
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definitions::LANGUAGES;
    use std::collections::HashSet;

    /// Catches typos, and languages that an upstream sync renames or removes.
    #[test]
    fn default_languages_exist_and_are_unique() {
        let mut seen = HashSet::new();
        for &name in DEFAULT_LANGUAGES {
            assert!(LANGUAGES.contains_key(name), "unknown language '{name}'");
            assert!(seen.insert(name), "'{name}' is listed twice");
        }
    }
}
