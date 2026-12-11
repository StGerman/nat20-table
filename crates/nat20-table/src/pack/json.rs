// DEPRECATED(CON-56): replace with serde_json::Value: key order is kept only for byte-equal output
// (N02 dropped by Stas, 2026-12-11).
//! A JSON value that keeps its objects' keys in the order they were read, as JavaScript does
//! (`JSON.parse`, the `yaml` package). The pack files' free parts (a text scene's typed checks, a
//! campaign's `world` block) are copied into files and prompts as they were written; `serde_json`'s
//! own `Value` sorts its keys, and turning on its `preserve_order` for the whole workspace would
//! reorder the generated schema bundles the wire hashes are taken from (design §7.3).

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use yaml_rust2::Yaml;

/// A JSON value whose objects keep their key order. Two values are equal when they hold the same
/// keys and values, in any order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Json {
    /// `null`.
    Null,
    /// `true` or `false`.
    Bool(bool),
    /// A number, as `serde_json` reads it.
    Number(serde_json::Number),
    /// A string.
    String(String),
    /// An array.
    Array(Vec<Json>),
    /// An object, in the order its keys were read.
    Object(IndexMap<String, Json>),
}

impl Json {
    /// The value's object, if it is one.
    pub fn as_object(&self) -> Option<&IndexMap<String, Json>> {
        match self {
            Json::Object(map) => Some(map),
            _ => None,
        }
    }

    /// The value's string, if it is one.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::String(text) => Some(text),
            _ => None,
        }
    }

    /// The object's value at `key`, if this is an object that has it.
    pub fn get(&self, key: &str) -> Option<&Json> {
        self.as_object().and_then(|map| map.get(key))
    }

    /// Calls `visit` on every object in the value, this one first, then each one inside it.
    pub fn walk(&self, visit: &mut dyn FnMut(&IndexMap<String, Json>)) {
        match self {
            Json::Array(items) => items.iter().for_each(|item| item.walk(visit)),
            Json::Object(map) => {
                visit(map);
                map.values().for_each(|item| item.walk(visit));
            }
            _ => {}
        }
    }

    /// The value as `serde_json` holds it, its keys sorted.
    pub fn to_value(&self) -> serde_json::Value {
        serde_json::to_value(self).unwrap_or(serde_json::Value::Null)
    }

    /// A YAML document's value as the `yaml` package reads it under the core schema: a mapping is
    /// an object in its order, a key that is not a string is written as one, and a number that is
    /// not finite has no JSON form and reads as `null`, as `JSON.stringify` writes it.
    pub fn from_yaml(yaml: &Yaml) -> Json {
        match yaml {
            Yaml::Null | Yaml::BadValue | Yaml::Alias(_) => Json::Null,
            Yaml::Boolean(value) => Json::Bool(*value),
            Yaml::Integer(value) => Json::Number((*value).into()),
            Yaml::Real(text) => match yaml.as_f64() {
                Some(number) => {
                    serde_json::Number::from_f64(number).map_or(Json::Null, Json::Number)
                }
                None => Json::String(text.clone()),
            },
            Yaml::String(text) => Json::String(text.clone()),
            Yaml::Array(items) => Json::Array(items.iter().map(Json::from_yaml).collect()),
            Yaml::Hash(map) => Json::Object(
                map.iter()
                    .map(|(key, value)| (yaml_key(key), Json::from_yaml(value)))
                    .collect(),
            ),
        }
    }
}

/// A mapping key as a JavaScript object's key.
fn yaml_key(key: &Yaml) -> String {
    match key {
        Yaml::String(text) | Yaml::Real(text) => text.clone(),
        Yaml::Integer(value) => value.to_string(),
        Yaml::Boolean(value) => value.to_string(),
        Yaml::Null | Yaml::BadValue | Yaml::Alias(_) => "null".into(),
        Yaml::Array(_) | Yaml::Hash(_) => "[object Object]".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_object_keeps_the_order_it_was_read_in() {
        let read: Json = serde_json::from_str(r#"{"b":1,"a":{"d":true,"c":null}}"#).unwrap();
        assert_eq!(
            serde_json::to_string(&read).unwrap(),
            r#"{"b":1,"a":{"d":true,"c":null}}"#
        );
        let other: Json = serde_json::from_str(r#"{"a":{"c":null,"d":true},"b":1}"#).unwrap();
        assert_eq!(read, other, "equal in any order");
    }

    #[test]
    fn yaml_reads_as_the_core_schema_does() {
        let docs = yaml_rust2::YamlLoader::load_from_str(
            "place: mill_yard\nn: 25\nf: 1.5\nok: true\nnone: ~\nlater: [snitt]\n",
        )
        .unwrap();
        let json = Json::from_yaml(&docs[0]);
        assert_eq!(
            serde_json::to_string(&json).unwrap(),
            r#"{"place":"mill_yard","n":25,"f":1.5,"ok":true,"none":null,"later":["snitt"]}"#
        );
    }
}
