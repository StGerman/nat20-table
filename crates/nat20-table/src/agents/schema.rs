//! A seat tool's input shape (TS `seatTool`'s zod shape): the JSON Schema the request lists, as
//! zod's `toJSONSchema` writes it, and the check of a call's arguments against it, with zod's
//! `prettifyError` words, so the model reads the same refusal from either table.

use serde_json::{Map, Value, json};

use crate::responses::FunctionTool;

/// JavaScript's largest safe integer: zod's bound on an `int()`.
const SAFE: i64 = 9_007_199_254_740_991;

/// What a value must be.
#[derive(Debug, Clone, PartialEq)]
enum Kind {
    Str,
    /// An integer at least `min` (none: no bound but zod's), or above 0 when `positive`.
    Int {
        min: Option<i64>,
        positive: bool,
    },
    Num,
    Bool,
    Enum(Vec<String>),
    Array(Box<Prop>),
    Object(Shape),
}

/// One property, or an array's items.
#[derive(Debug, Clone, PartialEq)]
pub struct Prop {
    kind: Kind,
    optional: bool,
    nullable: bool,
    description: Option<String>,
}

/// An object's properties, in order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Shape(Vec<(String, Prop)>);

impl Shape {
    /// An object of `fields`, in order.
    pub fn new(fields: Vec<(&str, Prop)>) -> Self {
        Shape(
            fields
                .into_iter()
                .map(|(k, p)| (k.to_string(), p))
                .collect(),
        )
    }

    /// The shape with no properties.
    pub fn empty() -> Self {
        Shape::default()
    }

    /// The shape and `more`.
    #[must_use]
    pub fn and(mut self, more: Vec<(&str, Prop)>) -> Self {
        self.0
            .extend(more.into_iter().map(|(k, p)| (k.to_string(), p)));
        self
    }

    /// As zod's `toJSONSchema(z.object(shape))` writes it, without `$schema`.
    pub fn schema(&self) -> Value {
        let mut properties = Map::new();
        let mut required = Vec::new();
        for (name, prop) in &self.0 {
            properties.insert(name.clone(), prop.schema());
            if !prop.optional {
                required.push(json!(name));
            }
        }
        let mut out = Map::new();
        out.insert("type".into(), json!("object"));
        out.insert("properties".into(), Value::Object(properties));
        if !required.is_empty() {
            out.insert("required".into(), Value::Array(required));
        }
        out.insert("additionalProperties".into(), json!(false));
        Value::Object(out)
    }

    /// A call's arguments checked against the shape: its own properties only (zod strips the
    /// rest), or zod's `prettifyError` text for what is wrong.
    pub fn parse(&self, args: &Value) -> Result<Value, String> {
        let mut issues = Vec::new();
        let parsed = check_object(self, args, "", &mut issues);
        if issues.is_empty() {
            Ok(parsed)
        } else {
            Err(issues.join("\n"))
        }
    }
}

/// One seat tool (TS `SeatTool` without its handler): name, what it does, and its input's shape.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolDef {
    /// The bare name the model calls.
    pub name: &'static str,
    /// What it does, for the model.
    pub description: String,
    /// Its input.
    pub shape: Shape,
}

impl ToolDef {
    /// The tool as the request lists it (TS `functionTool`).
    pub fn function_tool(&self) -> FunctionTool {
        FunctionTool {
            name: self.name.into(),
            description: self.description.clone(),
            parameters: self.shape.schema(),
        }
    }
}

/// A seat tool.
pub fn tool(name: &'static str, description: impl Into<String>, shape: Shape) -> ToolDef {
    ToolDef {
        name,
        description: description.into(),
        shape,
    }
}

/// A string.
pub fn string() -> Prop {
    Prop::of(Kind::Str)
}

/// An integer.
pub fn int() -> Prop {
    Prop::of(Kind::Int {
        min: None,
        positive: false,
    })
}

/// An integer above 0.
pub fn positive_int() -> Prop {
    Prop::of(Kind::Int {
        min: None,
        positive: true,
    })
}

/// An integer of 0 or more.
pub fn nonnegative_int() -> Prop {
    Prop::of(Kind::Int {
        min: Some(0),
        positive: false,
    })
}

/// A number.
pub fn number() -> Prop {
    Prop::of(Kind::Num)
}

/// A boolean.
pub fn boolean() -> Prop {
    Prop::of(Kind::Bool)
}

/// One of `values`.
pub fn one_of(values: &[&str]) -> Prop {
    Prop::of(Kind::Enum(values.iter().map(|v| v.to_string()).collect()))
}

/// An array of `items`.
pub fn array(items: Prop) -> Prop {
    Prop::of(Kind::Array(Box::new(items)))
}

/// An object of `fields`.
pub fn object(fields: Vec<(&str, Prop)>) -> Prop {
    Prop::of(Kind::Object(Shape::new(fields)))
}

impl Prop {
    fn of(kind: Kind) -> Self {
        Prop {
            kind,
            optional: false,
            nullable: false,
            description: None,
        }
    }

    /// zod's `.optional()`.
    #[must_use]
    pub fn optional(mut self) -> Self {
        self.optional = true;
        self
    }

    /// zod's `.nullable()`.
    #[must_use]
    pub fn nullable(mut self) -> Self {
        self.nullable = true;
        self
    }

    /// zod's `.nullish()`.
    #[must_use]
    pub fn nullish(self) -> Self {
        self.nullable().optional()
    }

    /// zod's `.describe()`.
    #[must_use]
    pub fn describe(mut self, text: &str) -> Self {
        self.description = Some(text.into());
        self
    }

    fn schema(&self) -> Value {
        let mut out = match &self.kind {
            Kind::Str => json!({"type": "string"}),
            Kind::Int { min, positive } => {
                if *positive {
                    json!({"type": "integer", "exclusiveMinimum": 0, "maximum": SAFE})
                } else {
                    json!({"type": "integer", "minimum": min.unwrap_or(-SAFE), "maximum": SAFE})
                }
            }
            Kind::Num => json!({"type": "number"}),
            Kind::Bool => json!({"type": "boolean"}),
            Kind::Enum(values) => json!({"type": "string", "enum": values}),
            Kind::Array(items) => json!({"type": "array", "items": items.schema()}),
            Kind::Object(shape) => shape.schema(),
        };
        if self.nullable {
            // zod writes a bare type with nothing else as a list of types, and any other as anyOf.
            out = match out.as_object() {
                Some(o) if o.len() == 1 && o["type"].is_string() => {
                    json!({"type": [o["type"].clone(), "null"]})
                }
                _ => json!({"anyOf": [out, {"type": "null"}]}),
            };
        }
        if let (Some(d), Some(o)) = (&self.description, out.as_object_mut()) {
            o.insert("description".into(), json!(d));
        }
        out
    }
}

/// What zod calls a value's type in an issue.
fn received(value: Option<&Value>) -> &'static str {
    match value {
        None => "undefined",
        Some(Value::Null) => "null",
        Some(Value::Bool(_)) => "boolean",
        Some(Value::Number(_)) => "number",
        Some(Value::String(_)) => "string",
        Some(Value::Array(_)) => "array",
        Some(Value::Object(_)) => "object",
    }
}

/// One issue as `prettifyError` writes it.
fn issue(message: &str, path: &str) -> String {
    if path.is_empty() {
        format!("✖ {message}")
    } else {
        format!("✖ {message}\n  → at {path}")
    }
}

fn check_object(shape: &Shape, value: &Value, path: &str, issues: &mut Vec<String>) -> Value {
    let Some(given) = value.as_object() else {
        let message = format!(
            "Invalid input: expected object, received {}",
            received(Some(value))
        );
        issues.push(issue(&message, path));
        return Value::Null;
    };
    let mut out = Map::new();
    for (name, prop) in &shape.0 {
        let at = if path.is_empty() {
            name.clone()
        } else {
            format!("{path}.{name}")
        };
        match given.get(name) {
            None if prop.optional => {}
            Some(Value::Null) if prop.nullable => {
                out.insert(name.clone(), Value::Null);
            }
            v => {
                if let Some(checked) = check(prop, v, &at, issues) {
                    out.insert(name.clone(), checked);
                }
            }
        }
    }
    Value::Object(out)
}

fn check(
    prop: &Prop,
    value: Option<&Value>,
    path: &str,
    issues: &mut Vec<String>,
) -> Option<Value> {
    let wrong = |expected: &str, issues: &mut Vec<String>| {
        let message = format!(
            "Invalid input: expected {expected}, received {}",
            received(value)
        );
        issues.push(issue(&message, path));
        None
    };
    let v = match value {
        Some(Value::Null) if prop.nullable => return Some(Value::Null),
        Some(v) => v,
        None => {
            let expected = match &prop.kind {
                Kind::Str | Kind::Enum(_) => "string",
                Kind::Int { .. } | Kind::Num => "number",
                Kind::Bool => "boolean",
                Kind::Array(_) => "array",
                Kind::Object(_) => "object",
            };
            return wrong(expected, issues);
        }
    };
    match &prop.kind {
        Kind::Str => v
            .is_string()
            .then(|| v.clone())
            .or_else(|| wrong("string", issues)),
        Kind::Bool => v
            .is_boolean()
            .then(|| v.clone())
            .or_else(|| wrong("boolean", issues)),
        Kind::Num => v
            .is_number()
            .then(|| v.clone())
            .or_else(|| wrong("number", issues)),
        Kind::Int { min, positive } => {
            let Some(n) = v.as_f64() else {
                return wrong("number", issues);
            };
            if n.fract() != 0.0 || n.abs() > SAFE as f64 {
                return wrong("int", issues);
            }
            if *positive && n <= 0.0 {
                issues.push(issue("Too small: expected number to be >0", path));
                return None;
            }
            if let Some(min) = min
                && n < *min as f64
            {
                issues.push(issue(
                    &format!("Too small: expected number to be >={min}"),
                    path,
                ));
                return None;
            }
            // JS has one number type, so zod takes `1.0` as an int; the tools read an integer.
            #[allow(clippy::cast_possible_truncation)]
            Some(Value::from(n as i64))
        }
        Kind::Enum(values) => {
            if v.as_str().is_some_and(|s| values.iter().any(|e| e == s)) {
                return Some(v.clone());
            }
            let listed: Vec<String> = values.iter().map(|e| format!("\"{e}\"")).collect();
            let message = format!("Invalid option: expected one of {}", listed.join("|"));
            issues.push(issue(&message, path));
            None
        }
        Kind::Array(items) => {
            let Some(list) = v.as_array() else {
                return wrong("array", issues);
            };
            let before = issues.len();
            let out: Vec<Value> = list
                .iter()
                .enumerate()
                .filter_map(|(i, item)| check(items, Some(item), &format!("{path}[{i}]"), issues))
                .collect();
            (issues.len() == before).then_some(Value::Array(out))
        }
        Kind::Object(shape) => {
            let before = issues.len();
            let out = check_object(shape, v, path, issues);
            (issues.len() == before).then_some(out)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn handle() -> Prop {
        string().describe("A creature's handle, such as goblin_1.")
    }

    #[test]
    fn the_schema_is_zods() {
        let shape = Shape::new(vec![
            ("a", string()),
            ("d", handle().optional()),
            ("n", int()),
            ("p", positive_int()),
            ("nn", int().nullable()),
            ("t", one_of(&["a", "b"]).optional().describe("d")),
            (
                "b",
                array(object(vec![
                    ("handle", handle()),
                    ("count", positive_int()),
                ]))
                .optional(),
            ),
            (
                "m",
                object(vec![("f", string().nullish().describe("f"))]).optional(),
            ),
            (
                "c",
                object(vec![("cp", nonnegative_int().optional())])
                    .describe("Coins")
                    .optional(),
            ),
        ]);
        let expected: Value = serde_json::from_str(r#"{"type":"object","properties":{"a":{"type":"string"},"d":{"type":"string","description":"A creature's handle, such as goblin_1."},"n":{"type":"integer","minimum":-9007199254740991,"maximum":9007199254740991},"p":{"type":"integer","exclusiveMinimum":0,"maximum":9007199254740991},"nn":{"anyOf":[{"type":"integer","minimum":-9007199254740991,"maximum":9007199254740991},{"type":"null"}]},"t":{"description":"d","type":"string","enum":["a","b"]},"b":{"type":"array","items":{"type":"object","properties":{"handle":{"type":"string","description":"A creature's handle, such as goblin_1."},"count":{"type":"integer","exclusiveMinimum":0,"maximum":9007199254740991}},"required":["handle","count"],"additionalProperties":false}},"m":{"type":"object","properties":{"f":{"description":"f","type":["string","null"]}},"additionalProperties":false},"c":{"type":"object","properties":{"cp":{"type":"integer","minimum":0,"maximum":9007199254740991}},"additionalProperties":false,"description":"Coins"}},"required":["a","n","p","nn"],"additionalProperties":false}"#).unwrap();
        assert_eq!(shape.schema(), expected);
        assert_eq!(
            Shape::empty().schema(),
            json!({"type": "object", "properties": {}, "additionalProperties": false})
        );
    }

    #[test]
    fn arguments_are_checked_with_zods_words() {
        let shape = Shape::new(vec![
            ("text", string()),
            ("n", int().optional()),
            ("e", one_of(&["a", "b"]).optional()),
            ("p", positive_int().optional()),
            ("arr", array(string()).optional()),
            (
                "o",
                object(vec![("k", string()), ("f", string().nullish())]).optional(),
            ),
            ("c", int().nullable().optional()),
        ]);
        let cases = [
            (
                json!({}),
                "✖ Invalid input: expected string, received undefined\n  → at text",
            ),
            (
                json!({"text": 1}),
                "✖ Invalid input: expected string, received number\n  → at text",
            ),
            (
                json!({"text": "x", "n": 1.5}),
                "✖ Invalid input: expected int, received number\n  → at n",
            ),
            (
                json!({"text": "x", "e": "c"}),
                "✖ Invalid option: expected one of \"a\"|\"b\"\n  → at e",
            ),
            (
                json!({"text": "x", "p": 0}),
                "✖ Too small: expected number to be >0\n  → at p",
            ),
            (
                json!({"text": "x", "arr": [1]}),
                "✖ Invalid input: expected string, received number\n  → at arr[0]",
            ),
            (
                json!({"text": "x", "o": {}}),
                "✖ Invalid input: expected string, received undefined\n  → at o.k",
            ),
            (
                json!({"text": "x", "n": "2"}),
                "✖ Invalid input: expected number, received string\n  → at n",
            ),
            (
                json!({"text": null, "n": null}),
                "✖ Invalid input: expected string, received null\n  → at text\n✖ Invalid input: expected number, received null\n  → at n",
            ),
        ];
        for (args, said) in cases {
            assert_eq!(shape.parse(&args), Err(said.to_string()), "{args}");
        }
        assert_eq!(
            shape.parse(&json!({"text": "x", "c": null, "extra": 1})),
            Ok(json!({"text": "x", "c": null}))
        );
        // An integral float passes as zod's int does, and reaches the tools as an integer.
        let parsed = shape
            .parse(&json!({"text": "x", "n": 15.0}))
            .expect("parsed");
        assert_eq!(parsed["n"].as_i64(), Some(15));
    }
}
