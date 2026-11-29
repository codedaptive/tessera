//! `SymbolAnswer::to_json`: one A1 symbol as its JSON object.

use super::symbol_answer::SymbolAnswer;
use ::serde_json::{Map, Value};

impl SymbolAnswer {
    /// An object keyed, in order, id, name, kind, file, start_line, end_line, start_byte, end_byte, hash, stale,
    /// source. The byte offsets and `source` are left out when absent, and `stale` appears only when true.
    pub fn to_json(&self) -> Value {
        let mut object = Map::new();
        object.insert("id".into(), self.id.clone().into());
        object.insert("name".into(), self.name.clone().into());
        object.insert("kind".into(), self.kind.clone().into());
        object.insert("file".into(), self.file.clone().into());
        object.insert("start_line".into(), self.start_line.into());
        object.insert("end_line".into(), self.end_line.into());
        if let Some(start_byte) = self.start_byte {
            object.insert("start_byte".into(), start_byte.into());
        }
        if let Some(end_byte) = self.end_byte {
            object.insert("end_byte".into(), end_byte.into());
        }
        object.insert("hash".into(), self.hash.clone().into());
        if self.stale {
            object.insert("stale".into(), true.into());
        }
        if let Some(source) = &self.source {
            object.insert("source".into(), source.clone().into());
        }
        Value::Object(object)
    }
}
