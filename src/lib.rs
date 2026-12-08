#![forbid(unsafe_code)]
//! SigmaOS-api-documentation — OpenAPI/Swagger spec parser & linter.
//!
//! Dependency-free: parses openapi.json / swagger.json into paths,
//! operations, parameters, and validates required fields.

use std::collections::BTreeMap;

/// Minimal JSON value for spec parsing.
#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(BTreeMap<String, Json>),
}

impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        if let Json::Obj(m) = self {
            m.get(key)
        } else {
            None
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        if let Json::Str(s) = self {
            Some(s)
        } else {
            None
        }
    }
    pub fn as_arr(&self) -> Option<&[Json]> {
        if let Json::Arr(a) = self {
            Some(a)
        } else {
            None
        }
    }
    pub fn as_obj(&self) -> Option<&BTreeMap<String, Json>> {
        if let Json::Obj(o) = self {
            Some(o)
        } else {
            None
        }
    }
    pub fn as_f64(&self) -> Option<f64> {
        if let Json::Num(n) = self {
            Some(*n)
        } else {
            None
        }
    }
}

/// Parse a JSON document (strings, numbers, bools, null, arrays, objects).
pub fn parse_json(text: &str) -> Result<Json, String> {
    let b = text.as_bytes();
    let mut i = 0usize;
    fn ws(b: &[u8], i: &mut usize) {
        while *i < b.len() && (b[*i] as char).is_whitespace() {
            *i += 1;
        }
    }
    fn parse_value(b: &[u8], i: &mut usize) -> Result<Json, String> {
        ws(b, i);
        if *i >= b.len() {
            return Err("unexpected end".into());
        }
        match b[*i] {
            b'{' => {
                *i += 1;
                let mut m = BTreeMap::new();
                ws(b, i);
                if *i < b.len() && b[*i] == b'}' {
                    *i += 1;
                    return Ok(Json::Obj(m));
                }
                loop {
                    ws(b, i);
                    let k = parse_value(b, i)?;
                    let key = k.as_str().ok_or("object key must be string")?.to_string();
                    ws(b, i);
                    if *i >= b.len() || b[*i] != b':' {
                        return Err("expected ':'".into());
                    }
                    *i += 1;
                    let v = parse_value(b, i)?;
                    m.insert(key, v);
                    ws(b, i);
                    match b.get(*i) {
                        Some(b',') => {
                            *i += 1;
                        }
                        Some(b'}') => {
                            *i += 1;
                            return Ok(Json::Obj(m));
                        }
                        _ => return Err("expected ',' or '}'".into()),
                    }
                }
            }
            b'[' => {
                *i += 1;
                let mut a = Vec::new();
                ws(b, i);
                if *i < b.len() && b[*i] == b']' {
                    *i += 1;
                    return Ok(Json::Arr(a));
                }
                loop {
                    a.push(parse_value(b, i)?);
                    ws(b, i);
                    match b.get(*i) {
                        Some(b',') => {
                            *i += 1;
                        }
                        Some(b']') => {
                            *i += 1;
                            return Ok(Json::Arr(a));
                        }
                        _ => return Err("expected ',' or ']'".into()),
                    }
                }
            }
            b'"' => {
                *i += 1;
                let mut s = String::new();
                while *i < b.len() {
                    match b[*i] {
                        b'"' => {
                            *i += 1;
                            return Ok(Json::Str(s));
                        }
                        b'\\' => {
                            *i += 1;
                            match b.get(*i) {
                                Some(b'n') => {
                                    s.push('\n');
                                    *i += 1;
                                }
                                Some(b't') => {
                                    s.push('\t');
                                    *i += 1;
                                }
                                Some(b'r') => {
                                    s.push('\r');
                                    *i += 1;
                                }
                                Some(b'\\') => {
                                    s.push('\\');
                                    *i += 1;
                                }
                                Some(b'/') => {
                                    s.push('/');
                                    *i += 1;
                                }
                                Some(b'"') => {
                                    s.push('"');
                                    *i += 1;
                                }
                                Some(b'b') => {
                                    s.push('\u{8}');
                                    *i += 1;
                                }
                                Some(b'f') => {
                                    s.push('\u{c}');
                                    *i += 1;
                                }
                                Some(b'u') => {
                                    if *i + 4 < b.len() {
                                        let hex =
                                            std::str::from_utf8(&b[*i + 1..*i + 5]).unwrap_or("");
                                        if let Ok(cp) = u32::from_str_radix(hex, 16) {
                                            if let Some(c) = char::from_u32(cp) {
                                                s.push(c);
                                            }
                                        }
                                        *i += 5;
                                    } else {
                                        return Err("bad unicode escape".into());
                                    }
                                }
                                _ => return Err("bad escape".into()),
                            }
                        }
                        c => {
                            s.push(c as char);
                            *i += 1;
                        }
                    }
                }
                Err("unterminated string".into())
            }
            b't' => {
                if b[*i..].starts_with(b"true") {
                    *i += 4;
                    Ok(Json::Bool(true))
                } else {
                    Err("bad literal".into())
                }
            }
            b'f' => {
                if b[*i..].starts_with(b"false") {
                    *i += 5;
                    Ok(Json::Bool(false))
                } else {
                    Err("bad literal".into())
                }
            }
            b'n' => {
                if b[*i..].starts_with(b"null") {
                    *i += 4;
                    Ok(Json::Null)
                } else {
                    Err("bad literal".into())
                }
            }
            _ => {
                let start = *i;
                while *i < b.len()
                    && (b[*i].is_ascii_digit() || matches!(b[*i], b'-' | b'+' | b'.' | b'e' | b'E'))
                {
                    *i += 1;
                }
                let s = std::str::from_utf8(&b[start..*i]).map_err(|_| "bad number")?;
                s.parse::<f64>()
                    .map(Json::Num)
                    .map_err(|e| format!("bad number: {e}"))
            }
        }
    }
    let v = parse_value(b, &mut i)?;
    ws(b, &mut i);
    if i != b.len() {
        return Err(format!("trailing data at byte {i}"));
    }
    Ok(v)
}

/// An API operation (method + path).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Operation {
    pub method: String,
    pub path: String,
    pub operation_id: Option<String>,
    pub summary: Option<String>,
    pub deprecated: bool,
    pub tags: Vec<String>,
}

/// Parsed OpenAPI document summary.
#[derive(Debug, Default)]
pub struct Spec {
    pub version: Option<String>, // "3.0.3" / "2.0"
    pub title: Option<String>,
    pub servers: Vec<String>,
    pub operations: Vec<Operation>,
    pub security_schemes: Vec<String>,
    pub component_schemas: usize,
}

const METHODS: [&str; 8] = [
    "get", "put", "post", "delete", "options", "head", "patch", "trace",
];

/// Parse an OpenAPI/Swagger JSON document.
pub fn parse_spec(text: &str) -> Result<Spec, String> {
    let json = parse_json(text)?;
    let mut spec = Spec::default();
    if let Some(o) = json.get("openapi").and_then(|v| v.as_str()) {
        spec.version = Some(o.to_string());
    } else if let Some(s) = json.get("swagger").and_then(|v| v.as_str()) {
        spec.version = Some(s.to_string());
    }
    if let Some(info) = json.get("info") {
        spec.title = info.get("title").and_then(|v| v.as_str()).map(String::from);
    }
    if let Some(srvs) = json.get("servers").and_then(|v| v.as_arr()) {
        for s in srvs {
            if let Some(u) = s.get("url").and_then(|v| v.as_str()) {
                spec.servers.push(u.to_string());
            }
        }
    }
    if let Some(sec) = json
        .get("components")
        .and_then(|c| c.get("securitySchemes"))
        .and_then(|v| v.as_obj())
    {
        spec.security_schemes = sec.keys().cloned().collect();
    }
    if let Some(schemas) = json
        .get("components")
        .and_then(|c| c.get("schemas"))
        .and_then(|v| v.as_obj())
    {
        spec.component_schemas = schemas.len();
    }
    // Swagger 2.0 puts securityDefinitions at top level
    if let Some(sec) = json.get("securityDefinitions").and_then(|v| v.as_obj()) {
        spec.security_schemes.extend(sec.keys().cloned());
    }
    if let Some(defs) = json.get("definitions").and_then(|v| v.as_obj()) {
        spec.component_schemas = spec.component_schemas.max(defs.len());
    }
    if let Some(paths) = json.get("paths").and_then(|v| v.as_obj()) {
        for (path, item) in paths {
            for m in METHODS {
                if let Some(op) = item.get(m) {
                    spec.operations.push(Operation {
                        method: m.to_uppercase(),
                        path: path.clone(),
                        operation_id: op
                            .get("operationId")
                            .and_then(|v| v.as_str())
                            .map(String::from),
                        summary: op.get("summary").and_then(|v| v.as_str()).map(String::from),
                        deprecated: op
                            .get("deprecated")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(false),
                        tags: op
                            .get("tags")
                            .and_then(|v| v.as_arr())
                            .map(|a| {
                                a.iter()
                                    .filter_map(|t| t.as_str().map(String::from))
                                    .collect()
                            })
                            .unwrap_or_default(),
                    });
                }
            }
        }
    }
    Ok(spec)
}

impl Json {
    fn as_bool(&self) -> Option<bool> {
        if let Json::Bool(b) = self {
            Some(*b)
        } else {
            None
        }
    }
}

/// Lint findings for a spec.
pub fn lint(spec: &Spec) -> Vec<String> {
    let mut out = Vec::new();
    if spec.version.is_none() {
        out.push("missing openapi/swagger version".into());
    }
    if spec.title.is_none() {
        out.push("missing info.title".into());
    }
    if spec.operations.is_empty() {
        out.push("no operations defined".into());
    }
    for op in &spec.operations {
        if op.operation_id.is_none() {
            out.push(format!("{} {}: missing operationId", op.method, op.path));
        }
        if op.summary.is_none() {
            out.push(format!("{} {}: missing summary", op.method, op.path));
        }
    }
    out
}

/// Render endpoint table.
pub fn render_table(spec: &Spec) -> String {
    let mut out = String::new();
    for op in &spec.operations {
        let sum = op.summary.as_deref().unwrap_or("-");
        let dep = if op.deprecated { " [deprecated]" } else { "" };
        out.push_str(&format!(
            "{:<7} {:<40} {}{}\n",
            op.method, op.path, sum, dep
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_json_basic() {
        let j = parse_json(r#"{"a":1,"b":[true,null,"x"],"c":{"d":2.5}}"#).unwrap();
        assert_eq!(j.get("a").unwrap().as_f64(), Some(1.0));
        assert_eq!(j.get("b").unwrap().as_arr().unwrap().len(), 3);
        assert_eq!(j.get("c").unwrap().get("d").unwrap().as_f64(), Some(2.5));
    }

    #[test]
    fn parse_openapi() {
        let doc = r#"{
            "openapi": "3.0.3",
            "info": {"title": "Pet API", "version": "1.0"},
            "servers": [{"url": "https://api.example.com"}],
            "paths": {
                "/pets": {
                    "get": {"operationId": "listPets", "summary": "List pets", "tags": ["pets"]},
                    "post": {"operationId": "createPet", "summary": "Create pet"}
                },
                "/pets/{id}": {
                    "get": {"operationId": "getPet", "summary": "Get pet", "deprecated": true}
                }
            },
            "components": {"securitySchemes": {"bearer": {"type": "http"}}, "schemas": {"Pet": {}}}
        }"#;
        let s = parse_spec(doc).unwrap();
        assert_eq!(s.version.as_deref(), Some("3.0.3"));
        assert_eq!(s.title.as_deref(), Some("Pet API"));
        assert_eq!(s.operations.len(), 3);
        assert!(s
            .operations
            .iter()
            .any(|o| o.path == "/pets/{id}" && o.deprecated));
        assert_eq!(s.security_schemes, vec!["bearer"]);
        assert_eq!(s.component_schemas, 1);
        assert!(lint(&s).is_empty());
    }

    #[test]
    fn lint_missing_fields() {
        let doc = r#"{"openapi":"3.0.0","info":{"title":"x"},"paths":{"/a":{"get":{}}}}"#;
        let s = parse_spec(doc).unwrap();
        let l = lint(&s);
        assert!(l.iter().any(|x| x.contains("operationId")));
        assert!(l.iter().any(|x| x.contains("summary")));
    }

    #[test]
    fn bad_json_err() {
        assert!(parse_json("{bad").is_err());
    }
}
