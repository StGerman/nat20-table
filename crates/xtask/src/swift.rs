//! The Swift emitter (CON-48, design §5.1): `Wire.generated.swift` for the Fine Print app, made from
//! `nat20-seat-contract`'s JSON Schema, so the app never writes a seat or relay message by hand.
//!
//! It knows only the shapes the crate's schema uses, and fails on any other, so a new shape is a
//! change here, not a silently wrong type:
//! - a string newtype (`Handle`) → `typealias`;
//! - a unit enum (`oneOf` of string `const`s) → an `enum` with `rawValue` and `unknown(String)` for
//!   a value this build does not know (CLAUDE.md Rule 2);
//! - a struct → a `struct` with a public memberwise `init`; an optional or nullable field is `T?`,
//!   left out when `nil`;
//! - a tagged enum (`oneOf` of objects, each with one string `const` property, the tag) → an `enum`
//!   with one case per tag carrying its fields as a nested struct, and `unknown(String)` for a tag
//!   this build does not know (CLAUDE.md Rule 2); a variant with no fields has no payload. A
//!   payload struct is named after its tag with `Body` (`PlayerIntent.TextBody`), so it never hides
//!   a top-level type or a framework's (`Text`);
//! - a struct that flattens a tagged enum (`Event`: `properties` and `oneOf` together) → a struct
//!   with its own fields and `kind: <Name>Kind`, the enum read from the same object.
//!
//! Only the types the seat wire's two roots reach are emitted: `HostMessage` and `PageMessage`. The
//! relay wire's messages stay the app's own: a `call`'s body must reach OpenAI byte for byte, which a
//! decoded JSON value would not keep. Field names become camelCase, with `CodingKeys` for the wire's.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use serde_json::{Map, Value};

/// The roots the app speaks.
const ROOTS: [&str; 2] = ["HostMessage", "PageMessage"];

/// The `/admin` wire's roots, for the Mac's table launcher (CON-106): what it sends and reads.
pub const ADMIN_ROOTS: [&str; 8] = [
    "NewTable",
    "TableOpened",
    "TableList",
    "TableStopped",
    "AdminError",
    "ServerFile",
    "AdventureList",
    "HeroList",
];

/// The lobby's roots, for the app's sign-up and its stories in the cloud (CON-73, CON-80).
pub const LOBBY_ROOTS: [&str; 12] = [
    "SignUpNonce",
    "SignUp",
    "SignedUp",
    "OfferList",
    "OwnHeroList",
    "StoryList",
    "OpenQuery",
    "OpenStory",
    "StoryOpened",
    "StoryDeleted",
    "AccountDeleted",
    "LobbyError",
];

/// One Swift file: the roots its types are reached from, and the `public enum` that holds them.
pub struct Target<'a> {
    /// The definitions whose types, and every type they reach, are emitted.
    pub roots: &'a [&'a str],
    /// The enum's name: `Wire`, `Admin`, `Lobby`.
    pub name: &'a str,
    /// The enum's doc line.
    pub doc: &'a str,
}

/// The seat wire's file, `Wire.generated.swift`.
pub const WIRE: Target<'static> = Target {
    roots: &ROOTS,
    name: "Wire",
    doc: "The seat wire this app is built for (nat20-seat-contract): its version, its hash and its types.",
};

const KEYWORDS: &[&str] = &[
    "Any",
    "Self",
    "Type",
    "_",
    "as",
    "associatedtype",
    "break",
    "case",
    "catch",
    "class",
    "continue",
    "default",
    "defer",
    "deinit",
    "do",
    "else",
    "enum",
    "extension",
    "fallthrough",
    "false",
    "fileprivate",
    "for",
    "func",
    "guard",
    "if",
    "import",
    "in",
    "init",
    "inout",
    "internal",
    "is",
    "let",
    "nil",
    "open",
    "operator",
    "precedencegroup",
    "private",
    "protocol",
    "public",
    "repeat",
    "rethrows",
    "return",
    "self",
    "static",
    "struct",
    "subscript",
    "super",
    "switch",
    "throw",
    "throws",
    "true",
    "try",
    "typealias",
    "var",
    "where",
    "while",
];

/// The Swift source for the schema bundle `bundle`: `import Foundation` and `public enum Wire`
/// holding `constants` (whole lines) and every type, so no generated name meets an app's or a
/// framework's at the top level (`Wire.TableEvent`, `Wire.Sheet`). Headed by `header` comment lines.
pub fn emit(bundle: &Value, header: &[&str], constants: &[String]) -> Result<String, String> {
    emit_target(bundle, &WIRE, header, constants)
}

/// As [`emit`], for any [`Target`]: `Admin.generated.swift` is the `/admin` wire's.
pub fn emit_target(
    bundle: &Value,
    target: &Target<'_>,
    header: &[&str],
    constants: &[String],
) -> Result<String, String> {
    let defs = bundle["$defs"]
        .as_object()
        .ok_or("the bundle has no $defs")?;
    let mut reached = BTreeSet::new();
    for root in target.roots {
        reach(defs, root, &mut reached)?;
    }
    let emitter = Emitter { defs };
    let mut types = String::new();
    for name in &reached {
        types.push('\n');
        emitter.def(&mut types, name, &defs[name.as_str()])?;
    }
    let mut out = String::new();
    for line in header {
        writeln!(out, "// {line}").unwrap();
    }
    out.push_str("\nimport Foundation\n\n");
    writeln!(out, "/// {}", target.doc).unwrap();
    writeln!(out, "public enum {} {{", target.name).unwrap();
    for line in constants {
        writeln!(out, "    {line}").unwrap();
    }
    for line in types.lines() {
        if line.is_empty() {
            out.push('\n');
        } else {
            writeln!(out, "    {line}").unwrap();
        }
    }
    out.push_str("}\n");
    Ok(out)
}

/// Adds `name` and every definition it refers to.
fn reach(defs: &Map<String, Value>, name: &str, seen: &mut BTreeSet<String>) -> Result<(), String> {
    if !seen.insert(name.to_owned()) {
        return Ok(());
    }
    let def = defs
        .get(name)
        .ok_or_else(|| format!("no definition {name}"))?;
    let mut refs = Vec::new();
    collect_refs(def, &mut refs);
    for r in refs {
        reach(defs, &r, seen)?;
    }
    Ok(())
}

fn collect_refs(value: &Value, out: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            if let Some(Value::String(r)) = map.get("$ref") {
                out.push(r.trim_start_matches("#/$defs/").to_owned());
            }
            map.values().for_each(|v| collect_refs(v, out));
        }
        Value::Array(items) => items.iter().for_each(|v| collect_refs(v, out)),
        _ => {}
    }
}

struct Emitter<'a> {
    defs: &'a Map<String, Value>,
}

/// One field of a struct.
struct Field {
    wire: String,
    swift: String,
    ty: String,
    optional: bool,
    doc: Option<String>,
}

impl Emitter<'_> {
    fn def(&self, out: &mut String, name: &str, def: &Value) -> Result<(), String> {
        doc(out, "", def);
        let ty = def.get("type").and_then(Value::as_str);
        match (def.get("oneOf"), def.get("properties"), ty) {
            (Some(Value::Array(variants)), None, _) if variants.iter().all(is_const) => {
                self.unit_enum(out, name, variants)
            }
            (Some(Value::Array(variants)), None, _) => self.tagged_enum(out, name, variants, ""),
            (Some(Value::Array(variants)), Some(_), Some("object")) => {
                self.flattened(out, name, def, variants)
            }
            (None, _, Some("object"))
                if def
                    .get("additionalProperties")
                    .is_none_or(|a| a == &Value::Bool(false)) =>
            {
                self.structure(out, name, def, None, "")
            }
            (None, None, Some("string"))
                if def
                    .as_object()
                    .is_some_and(|m| m.keys().all(|k| k == "type" || k == "description")) =>
            {
                writeln!(out, "public typealias {name} = String").unwrap();
                Ok(())
            }
            _ => Err(format!("{name}: a shape the Swift emitter does not know")),
        }
    }

    fn unit_enum(&self, out: &mut String, name: &str, variants: &[Value]) -> Result<(), String> {
        let mut cases = Vec::new();
        for v in variants {
            let raw = v["const"]
                .as_str()
                .ok_or("a unit variant without a const")?;
            if raw == "unknown" {
                return Err(format!(
                    "{name}: a value named unknown collides with the fallback"
                ));
            }
            cases.push((raw, ident(&camel(raw)), v));
        }
        writeln!(out, "public enum {name}: Hashable, Sendable, Codable {{").unwrap();
        for (_, case, v) in &cases {
            doc(out, "    ", v);
            writeln!(out, "    case {case}").unwrap();
        }
        out.push_str("    /// A value this build does not know: kept as sent, never made here.\n");
        out.push_str("    case unknown(String)\n\n");
        out.push_str("    /// The value as the wire spells it.\n");
        out.push_str("    public var rawValue: String {\n        switch self {\n");
        for (raw, case, _) in &cases {
            writeln!(out, "        case .{}: \"{raw}\"", case.trim_matches('`')).unwrap();
        }
        out.push_str("        case .unknown(let raw): raw\n        }\n    }\n\n");
        out.push_str("    /// The value from its wire spelling.\n");
        out.push_str("    public init(rawValue: String) {\n        switch rawValue {\n");
        for (raw, case, _) in &cases {
            writeln!(
                out,
                "        case \"{raw}\": self = .{}",
                case.trim_matches('`')
            )
            .unwrap();
        }
        out.push_str("        default: self = .unknown(rawValue)\n        }\n    }\n\n");
        out.push_str("    public init(from decoder: Decoder) throws {\n");
        out.push_str("        self.init(rawValue: try decoder.singleValueContainer().decode(String.self))\n    }\n\n");
        out.push_str("    public func encode(to encoder: Encoder) throws {\n");
        out.push_str("        var container = encoder.singleValueContainer()\n        try container.encode(rawValue)\n    }\n}\n");
        Ok(())
    }

    /// The fields of an object schema, with `skip` (a tag) left out.
    fn fields(&self, owner: &str, def: &Value, skip: Option<&str>) -> Result<Vec<Field>, String> {
        let props = def
            .get("properties")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        let required: BTreeSet<&str> = def
            .get("required")
            .and_then(Value::as_array)
            .map(|r| r.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        let mut out = Vec::new();
        for (wire, schema) in &props {
            if Some(wire.as_str()) == skip {
                continue;
            }
            let (ty, nullable) = self
                .ty(schema)
                .map_err(|e| format!("{owner}.{wire}: {e}"))?;
            out.push(Field {
                wire: wire.clone(),
                swift: camel(wire),
                ty,
                optional: nullable || !required.contains(wire.as_str()),
                doc: schema
                    .get("description")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
            });
        }
        Ok(out)
    }

    /// A field's Swift type, and whether the schema lets it be `null`.
    fn ty(&self, schema: &Value) -> Result<(String, bool), String> {
        if let Some(Value::String(r)) = schema.get("$ref") {
            return Ok((r.trim_start_matches("#/$defs/").to_owned(), false));
        }
        if let Some(Value::Array(any)) = schema.get("anyOf") {
            let non_null: Vec<_> = any
                .iter()
                .filter(|s| s.get("type").and_then(Value::as_str) != Some("null"))
                .collect();
            if non_null.len() == 1 && any.len() == 2 {
                return Ok((self.ty(non_null[0])?.0, true));
            }
            return Err("an anyOf other than T or null".into());
        }
        let (base, nullable) = match schema.get("type") {
            Some(Value::String(t)) => (t.as_str(), false),
            Some(Value::Array(ts)) => {
                let names: Vec<_> = ts.iter().filter_map(Value::as_str).collect();
                match names.as_slice() {
                    [t, "null"] | ["null", t] => (*t, true),
                    _ => return Err(format!("type {names:?}")),
                }
            }
            _ => return Err("no type".into()),
        };
        if schema.get("enum").is_some() || schema.get("const").is_some() {
            return Err("an inline enum or const".into());
        }
        let ty = match base {
            "string" => "String".to_owned(),
            "boolean" => "Bool".to_owned(),
            "integer" => "Int".to_owned(),
            "number" => "Double".to_owned(),
            "array" => {
                let items = schema.get("items").ok_or("an array without items")?;
                format!("[{}]", self.ty(items)?.0)
            }
            "object" => match schema.get("additionalProperties") {
                Some(values @ Value::Object(_)) => format!("[String: {}]", self.ty(values)?.0),
                _ => return Err("an inline or untyped object".into()),
            },
            other => return Err(format!("type {other}")),
        };
        Ok((ty, nullable))
    }

    fn structure(
        &self,
        out: &mut String,
        name: &str,
        def: &Value,
        skip: Option<&str>,
        indent: &str,
    ) -> Result<(), String> {
        let fields = self.fields(name, def, skip)?;
        writeln!(
            out,
            "{indent}public struct {name}: Equatable, Sendable, Codable {{"
        )
        .unwrap();
        self.members(out, &fields, &format!("{indent}    "));
        writeln!(out, "{indent}}}").unwrap();
        Ok(())
    }

    /// A struct's stored fields, its memberwise `init` and its `CodingKeys`.
    fn members(&self, out: &mut String, fields: &[Field], indent: &str) {
        for f in fields {
            if let Some(d) = &f.doc {
                for line in d.lines() {
                    writeln!(out, "{indent}/// {line}").unwrap();
                }
            }
            let opt = if f.optional { "?" } else { "" };
            writeln!(out, "{indent}public let {}: {}{opt}", ident(&f.swift), f.ty).unwrap();
        }
        if !fields.is_empty() {
            out.push('\n');
        }
        let params: Vec<String> = fields
            .iter()
            .map(|f| {
                let default = if f.optional { " = nil" } else { "" };
                let opt = if f.optional { "?" } else { "" };
                format!("{}: {}{opt}{default}", ident(&f.swift), f.ty)
            })
            .collect();
        writeln!(out, "{indent}public init({}) {{", params.join(", ")).unwrap();
        for f in fields {
            let n = ident(&f.swift);
            writeln!(out, "{indent}    self.{} = {n}", n.trim_matches('`')).unwrap();
        }
        writeln!(out, "{indent}}}").unwrap();
        if fields.iter().any(|f| f.swift != f.wire) {
            writeln!(
                out,
                "\n{indent}private enum CodingKeys: String, CodingKey {{"
            )
            .unwrap();
            for f in fields {
                let n = ident(&f.swift);
                if f.swift == f.wire {
                    writeln!(out, "{indent}    case {n}").unwrap();
                } else {
                    writeln!(out, "{indent}    case {n} = \"{}\"", f.wire).unwrap();
                }
            }
            writeln!(out, "{indent}}}").unwrap();
        }
    }

    fn tagged_enum(
        &self,
        out: &mut String,
        name: &str,
        variants: &[Value],
        indent: &str,
    ) -> Result<(), String> {
        let tag = tag_of(name, variants)?;
        let cases = cases_of(name, &tag, variants)?;
        writeln!(
            out,
            "{indent}public enum {name}: Equatable, Sendable, Codable {{"
        )
        .unwrap();
        let inner = format!("{indent}    ");
        for Case {
            name,
            payload,
            shape,
            ..
        } in &cases
        {
            doc(out, &inner, shape);
            match payload {
                Some(p) => writeln!(out, "{inner}case {name}({p})").unwrap(),
                None => writeln!(out, "{inner}case {name}").unwrap(),
            }
        }
        writeln!(
            out,
            "{inner}/// A `{tag}` this build does not know: skipped by a reader, never sent."
        )
        .unwrap();
        writeln!(out, "{inner}case unknown(String)").unwrap();
        for Case { payload, shape, .. } in &cases {
            if let Some(p) = payload {
                out.push('\n');
                doc(out, &inner, shape);
                self.structure(out, p, shape, Some(&tag), &inner)?;
            }
        }
        let key = ident(&camel(&tag));
        writeln!(out, "\n{inner}private enum TagKey: String, CodingKey {{").unwrap();
        writeln!(out, "{inner}    case {key} = \"{tag}\"").unwrap();
        writeln!(out, "{inner}}}").unwrap();
        let key = key.trim_matches('`');
        decoder(out, &inner, key, &cases);
        encoder(out, &inner, key, &cases);
        writeln!(out, "{indent}}}").unwrap();
        Ok(())
    }

    /// A struct that flattens a tagged enum: its own fields, and `kind` read from the same object.
    fn flattened(
        &self,
        out: &mut String,
        name: &str,
        def: &Value,
        variants: &[Value],
    ) -> Result<(), String> {
        let kind_name = format!("{name}Kind");
        if self.defs.contains_key(&kind_name) {
            return Err(format!("{kind_name} is already a type"));
        }
        let fields = self.fields(name, def, None)?;
        let tag = tag_of(&kind_name, variants)?;
        if fields.iter().any(|f| f.swift == "kind" || f.wire == tag) {
            return Err(format!(
                "{name}: a field named kind or {tag} clashes with the flattened enum"
            ));
        }
        writeln!(out, "public struct {name}: Equatable, Sendable, Codable {{").unwrap();
        for f in &fields {
            if let Some(d) = &f.doc {
                for line in d.lines() {
                    writeln!(out, "    /// {line}").unwrap();
                }
            }
            let opt = if f.optional { "?" } else { "" };
            writeln!(out, "    public let {}: {}{opt}", ident(&f.swift), f.ty).unwrap();
        }
        writeln!(out, "    /// What happened, tagged in the same object.").unwrap();
        writeln!(out, "    public let kind: {kind_name}\n").unwrap();
        let mut params: Vec<String> = fields
            .iter()
            .map(|f| {
                let (opt, default) = if f.optional {
                    ("?", " = nil")
                } else {
                    ("", "")
                };
                format!("{}: {}{opt}{default}", ident(&f.swift), f.ty)
            })
            .collect();
        params.push(format!("kind: {kind_name}"));
        writeln!(out, "    public init({}) {{", params.join(", ")).unwrap();
        for f in &fields {
            let n = ident(&f.swift);
            writeln!(out, "        self.{} = {n}", n.trim_matches('`')).unwrap();
        }
        writeln!(out, "        self.kind = kind\n    }}").unwrap();
        writeln!(out, "\n    private enum CodingKeys: String, CodingKey {{").unwrap();
        for f in &fields {
            writeln!(out, "        case {} = \"{}\"", ident(&f.swift), f.wire).unwrap();
        }
        writeln!(out, "    }}").unwrap();
        writeln!(out, "\n    public init(from decoder: Decoder) throws {{").unwrap();
        writeln!(
            out,
            "        let container = try decoder.container(keyedBy: CodingKeys.self)"
        )
        .unwrap();
        for f in &fields {
            let n = ident(&f.swift).trim_matches('`').to_owned();
            let method = if f.optional {
                "decodeIfPresent"
            } else {
                "decode"
            };
            writeln!(
                out,
                "        self.{n} = try container.{method}({}.self, forKey: .{})",
                f.ty,
                ident(&f.swift)
            )
            .unwrap();
        }
        writeln!(
            out,
            "        self.kind = try {kind_name}(from: decoder)\n    }}"
        )
        .unwrap();
        writeln!(
            out,
            "\n    public func encode(to encoder: Encoder) throws {{"
        )
        .unwrap();
        writeln!(
            out,
            "        var container = encoder.container(keyedBy: CodingKeys.self)"
        )
        .unwrap();
        for f in &fields {
            let n = ident(&f.swift);
            let method = if f.optional {
                "encodeIfPresent"
            } else {
                "encode"
            };
            writeln!(out, "        try container.{method}({n}, forKey: .{n})").unwrap();
        }
        writeln!(out, "        try kind.encode(to: encoder)\n    }}").unwrap();
        out.push_str("}\n\n");
        writeln!(
            out,
            "/// What happened in an `{name}`, tagged by its own field."
        )
        .unwrap();
        self.tagged_enum(out, &kind_name, variants, "")
    }
}

/// One case of a tagged enum: its tag's value, its Swift name, the type of its body when it has
/// one, and its schema.
struct Case<'a> {
    raw: String,
    name: String,
    payload: Option<String>,
    shape: &'a Value,
}

/// The cases of a tagged enum, without the contract's own catch-all.
fn cases_of<'a>(name: &str, tag: &str, variants: &'a [Value]) -> Result<Vec<Case<'a>>, String> {
    let mut cases = Vec::new();
    for v in variants {
        let raw = v["properties"][tag]["const"]
            .as_str()
            .ok_or_else(|| format!("{name}: a variant without its tag"))?;
        let others = v
            .get("properties")
            .and_then(Value::as_object)
            .is_some_and(|p| p.len() > 1);
        if raw == "unknown" {
            // The contract's own catch-all (`#[serde(other)]`): the fallback below is it.
            if others {
                return Err(format!(
                    "{name}: a variant named unknown collides with the fallback"
                ));
            }
            continue;
        }
        let payload = format!("{}Body", pascal(raw));
        cases.push(Case {
            raw: raw.to_owned(),
            name: ident(&camel(raw)),
            payload: others.then_some(payload),
            shape: v,
        });
    }
    Ok(cases)
}

/// `init(from:)`: the case the tag names, or `unknown` for a tag this build does not know.
fn decoder(out: &mut String, inner: &str, key: &str, cases: &[Case]) {
    writeln!(out, "\n{inner}public init(from decoder: Decoder) throws {{").unwrap();
    writeln!(
        out,
        "{inner}    let tag = try decoder.container(keyedBy: TagKey.self).decode(String.self, forKey: .{})",
        key
    )
    .unwrap();
    writeln!(out, "{inner}    switch tag {{").unwrap();
    for Case {
        raw, name, payload, ..
    } in cases
    {
        match payload {
            Some(p) => writeln!(
                out,
                "{inner}    case \"{raw}\": self = .{name}(try {p}(from: decoder))"
            )
            .unwrap(),
            None => writeln!(out, "{inner}    case \"{raw}\": self = .{name}").unwrap(),
        }
    }
    writeln!(out, "{inner}    default: self = .unknown(tag)").unwrap();
    writeln!(out, "{inner}    }}\n{inner}}}").unwrap();
}

/// `encode(to:)`: the tag, then the body's own fields.
fn encoder(out: &mut String, inner: &str, key: &str, cases: &[Case]) {
    writeln!(
        out,
        "\n{inner}public func encode(to encoder: Encoder) throws {{"
    )
    .unwrap();
    writeln!(
        out,
        "{inner}    var container = encoder.container(keyedBy: TagKey.self)"
    )
    .unwrap();
    writeln!(out, "{inner}    switch self {{").unwrap();
    for Case {
        raw, name, payload, ..
    } in cases
    {
        match payload {
            Some(_) => writeln!(
                out,
                "{inner}    case .{name}(let body):\n{inner}        try container.encode(\"{raw}\", forKey: .{key})\n{inner}        try body.encode(to: encoder)"
            )
            .unwrap(),
            None => writeln!(
                out,
                "{inner}    case .{name}: try container.encode(\"{raw}\", forKey: .{key})"
            )
            .unwrap(),
        }
    }
    writeln!(
        out,
        "{inner}    case .unknown(let tag): try container.encode(tag, forKey: .{key})"
    )
    .unwrap();
    writeln!(out, "{inner}    }}\n{inner}}}").unwrap();
}

fn is_const(v: &Value) -> bool {
    v.get("type").and_then(Value::as_str) == Some("string") && v.get("const").is_some()
}

/// The one property every variant holds as a string `const`.
fn tag_of(name: &str, variants: &[Value]) -> Result<String, String> {
    let mut tags: Option<BTreeSet<String>> = None;
    for v in variants {
        let consts: BTreeSet<String> = v
            .get("properties")
            .and_then(Value::as_object)
            .map(|p| {
                p.iter()
                    .filter(|(_, s)| s.get("const").is_some())
                    .map(|(k, _)| k.clone())
                    .collect()
            })
            .unwrap_or_default();
        tags = Some(match tags {
            None => consts,
            Some(t) => t.intersection(&consts).cloned().collect(),
        });
    }
    let tags = tags.unwrap_or_default();
    match tags.len() {
        1 => Ok(tags.into_iter().next().unwrap()),
        _ => Err(format!(
            "{name}: not one tag across its variants ({tags:?})"
        )),
    }
}

fn doc(out: &mut String, indent: &str, schema: &Value) {
    if let Some(d) = schema.get("description").and_then(Value::as_str) {
        for line in d.lines() {
            writeln!(out, "{indent}/// {line}").unwrap();
        }
    }
}

/// `snake_case` to `camelCase`; a name already in camelCase stays.
fn camel(s: &str) -> String {
    let mut out = String::new();
    let mut up = false;
    for c in s.chars() {
        if c == '_' {
            up = true;
        } else if up {
            out.extend(c.to_uppercase());
            up = false;
        } else {
            out.push(c);
        }
    }
    out
}

fn pascal(s: &str) -> String {
    let c = camel(s);
    let mut chars = c.chars();
    chars
        .next()
        .map(|f| f.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// A Swift identifier: a keyword in backticks.
fn ident(s: &str) -> String {
    if KEYWORDS.contains(&s) {
        format!("`{s}`")
    } else {
        s.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn names_become_swift() {
        assert_eq!(camel("position_ft"), "positionFt");
        assert_eq!(camel("concentrationName"), "concentrationName");
        assert_eq!(pascal("combat_turn"), "CombatTurn");
        assert_eq!(ident("where"), "`where`");
    }

    #[test]
    fn an_unknown_shape_is_refused() {
        let bundle = json!({"$defs": {
            "HostMessage": {"type": "integer"},
            "PageMessage": {"type": "string"},
        }});
        assert!(emit(&bundle, &[], &[]).unwrap_err().contains("HostMessage"));
    }

    #[test]
    fn a_tagged_enum_keeps_its_tag_and_an_unknown_case() {
        let variant = |tag: &str| json!({"type": "object", "properties": {"type": {"type": "string", "const": tag}, "n": {"type": "integer"}}, "required": ["type", "n"]});
        let bundle = json!({"$defs": {
            "HostMessage": {"oneOf": [variant("one"), {"type": "object", "properties": {"type": {"type": "string", "const": "two"}}, "required": ["type"]}]},
            "PageMessage": {"type": "string"},
        }});
        let swift = emit(&bundle, &[], &[]).unwrap();
        assert!(swift.contains("case one(OneBody)"), "{swift}");
        assert!(swift.contains("case two\n"), "{swift}");
        assert!(swift.contains("case unknown(String)"), "{swift}");
        assert!(
            swift.contains("case \"one\": self = .one(try OneBody(from: decoder))"),
            "{swift}"
        );
    }

    #[test]
    fn a_unit_enum_keeps_a_value_it_does_not_know() {
        let unit = |c: &str| json!({"type": "string", "const": c});
        let bundle = json!({"$defs": {
            "HostMessage": {"oneOf": [unit("dex_save"), unit("where")]},
            "PageMessage": {"type": "string"},
        }});
        let swift = emit(&bundle, &[], &[]).unwrap();
        assert!(swift.contains("case dexSave\n"), "{swift}");
        assert!(swift.contains("case `where`\n"), "{swift}");
        assert!(swift.contains("case \"where\": self = .where"), "{swift}");
        assert!(
            swift.contains("default: self = .unknown(rawValue)"),
            "{swift}"
        );
    }

    #[test]
    fn a_string_enum_without_docs_is_refused_not_aliased() {
        let bundle = json!({"$defs": {
            "HostMessage": {"type": "string", "enum": ["a", "b"]},
            "PageMessage": {"type": "string"},
        }});
        assert!(emit(&bundle, &[], &[]).is_err());
    }
}
