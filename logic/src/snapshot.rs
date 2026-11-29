//! The version-1 sketch snapshot: its parser, checks and canonical writer (TECHNICAL 1.1).
//! Pasted text is untrusted input data (TECHNICAL 4): it is bounded before it is parsed, and every
//! key and value is checked before anything is stored.

use serde::de::{self, Deserializer, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Serialize};
use std::fmt;

/// The limit of an exported snapshot and of a pasted input, in bytes of UTF-8 (TECHNICAL 1.1).
pub const LIMIT: usize = 32_768;

/// The only snapshot version.
pub const VERSION: u32 = 1;

/// The keys of a snapshot, in table order.
const KEYS: [&str; 9] = [
    "version",
    "project",
    "slice",
    "plan_revision",
    "base",
    "branch",
    "scope",
    "acceptance",
    "decisions",
];

/// The keys of a decision.
const DECISION_KEYS: [&str; 2] = ["status", "text"];

/// The fields of a snapshot, in table order, as the JSON of TECHNICAL 1.1.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    pub version: u32,
    pub project: String,
    pub slice: String,
    pub plan_revision: String,
    pub base: String,
    pub branch: String,
    pub scope: String,
    pub acceptance: Vec<String>,
    pub decisions: Vec<Decision>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decision {
    pub status: DecisionStatus,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DecisionStatus {
    Settled,
    Open,
}

/// Why a snapshot was refused: a stable code and a message for Alice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub code: String,
    pub message: String,
}

impl Problem {
    fn new(code: &str, message: impl Into<String>) -> Self {
        Problem {
            code: code.into(),
            message: message.into(),
        }
    }
    pub(crate) fn invalid(field: &str, why: &str) -> Self {
        Problem::new("invalid-field", format!("`{field}` {why}"))
    }
}

impl Snapshot {
    /// An empty draft: version 1, every text and list empty.
    pub fn empty() -> Self {
        Snapshot {
            version: VERSION,
            ..Default::default()
        }
    }

    /// How many decisions are open.
    pub fn open_decisions(&self) -> usize {
        self.decisions
            .iter()
            .filter(|d| d.status == DecisionStatus::Open)
            .count()
    }
}

/// Parses pasted text: the size first, then the JSON, the version, the keys and each value in
/// table order. The first problem is the answer.
pub fn parse(text: &str) -> Result<Snapshot, Problem> {
    if text.len() > LIMIT {
        return Err(too_large(text.len()));
    }
    let tree: Json = serde_json::from_str(text)
        .map_err(|e| Problem::new("malformed", format!("the text is not JSON: {e}")))?;
    let Json::Object(entries) = tree else {
        return Err(Problem::new(
            "malformed",
            "the snapshot must be one JSON object",
        ));
    };
    match entries.iter().find(|(k, _)| k == "version") {
        None => return Err(Problem::new("missing-field", "`version` is missing")),
        Some((_, Json::Number(n))) if n.as_u64() == Some(u64::from(VERSION)) => {}
        Some((_, v)) => {
            return Err(unsupported(&v.show()));
        }
    }
    let fields = fields(&entries, &KEYS, "")?;
    let get = |key: &str| fields[KEYS.iter().position(|k| *k == key).expect("a known key")];
    let snapshot = Snapshot {
        version: VERSION,
        project: string(get("project"), "project")?,
        slice: string(get("slice"), "slice")?,
        plan_revision: string(get("plan_revision"), "plan_revision")?,
        base: string(get("base"), "base")?,
        branch: string(get("branch"), "branch")?,
        scope: string(get("scope"), "scope")?,
        acceptance: strings(get("acceptance"), "acceptance")?,
        decisions: decisions(get("decisions"))?,
    };
    check(&snapshot)
}

/// Checks the values of a snapshot (a parsed one, or Planning's draft) and gives it normalized:
/// object IDs in lowercase.
pub fn check(s: &Snapshot) -> Result<Snapshot, Problem> {
    if s.version != VERSION {
        return Err(unsupported(&s.version.to_string()));
    }
    project(&s.project, "project")?;
    nonempty(&s.slice, "slice")?;
    let plan_revision = object_id(&s.plan_revision, "plan_revision")?;
    let base = object_id(&s.base, "base")?;
    if plan_revision.len() != base.len() {
        return Err(Problem::invalid(
            "base",
            "must use the same object format as `plan_revision` (both 40 or both 64 digits)",
        ));
    }
    branch(&s.branch, "branch")?;
    nonempty(&s.scope, "scope")?;
    if s.acceptance.is_empty() {
        return Err(Problem::invalid(
            "acceptance",
            "needs at least one criterion",
        ));
    }
    for (i, c) in s.acceptance.iter().enumerate() {
        nonempty(c, &format!("acceptance[{}]", i + 1))?;
    }
    for (i, d) in s.decisions.iter().enumerate() {
        nonempty(&d.text, &format!("decisions[{}].text", i + 1))?;
    }
    Ok(Snapshot {
        version: VERSION,
        plan_revision,
        base,
        ..s.clone()
    })
}

/// The canonical text of a snapshot: its fields in table order, as pretty JSON.
pub fn write(s: &Snapshot) -> Result<String, Problem> {
    let text = serde_json::to_string_pretty(s).expect("a snapshot always encodes");
    if text.len() > LIMIT {
        return Err(too_large(text.len()));
    }
    Ok(text)
}

fn unsupported(version: &str) -> Problem {
    Problem::new(
        "unsupported-version",
        format!("version {version} is not supported; this factory reads version 1"),
    )
}

fn too_large(len: usize) -> Problem {
    Problem::new(
        "too-large",
        format!("the snapshot is {len} bytes; the limit is {LIMIT} bytes (32 KiB)"),
    )
}

/// The values of `keys` in that order, refusing a duplicate, unknown or missing key.
fn fields<'a>(
    entries: &'a [(String, Json)],
    keys: &[&str],
    at: &str,
) -> Result<Vec<&'a Json>, Problem> {
    for (i, (k, _)) in entries.iter().enumerate() {
        if entries[..i].iter().any(|(seen, _)| seen == k) {
            return Err(Problem::new(
                "duplicate-key",
                format!("`{at}{k}` appears more than once"),
            ));
        }
    }
    if let Some((k, _)) = entries.iter().find(|(k, _)| !keys.contains(&k.as_str())) {
        return Err(Problem::new(
            "unknown-key",
            format!("`{at}{k}` is not a snapshot field"),
        ));
    }
    keys.iter()
        .map(|key| {
            entries
                .iter()
                .find(|(k, _)| k == key)
                .map(|(_, v)| v)
                .ok_or_else(|| Problem::new("missing-field", format!("`{at}{key}` is missing")))
        })
        .collect()
}

fn string(v: &Json, field: &str) -> Result<String, Problem> {
    match v {
        Json::String(s) => Ok(s.clone()),
        _ => Err(Problem::invalid(field, "must be a string")),
    }
}

fn strings(v: &Json, field: &str) -> Result<Vec<String>, Problem> {
    let Json::Array(items) = v else {
        return Err(Problem::invalid(field, "must be an array of strings"));
    };
    items
        .iter()
        .enumerate()
        .map(|(i, item)| string(item, &format!("{field}[{}]", i + 1)))
        .collect()
}

fn decisions(v: &Json) -> Result<Vec<Decision>, Problem> {
    let Json::Array(items) = v else {
        return Err(Problem::invalid("decisions", "must be an array of objects"));
    };
    let mut out = Vec::new();
    for (i, item) in items.iter().enumerate() {
        let at = format!("decisions[{}]", i + 1);
        let Json::Object(entries) = item else {
            return Err(Problem::invalid(
                &at,
                "must be an object with `status` and `text`",
            ));
        };
        let f = fields(entries, &DECISION_KEYS, &format!("{at}."))?;
        let status = match f[0] {
            Json::String(s) if s == "settled" => DecisionStatus::Settled,
            Json::String(s) if s == "open" => DecisionStatus::Open,
            _ => {
                return Err(Problem::invalid(
                    &format!("{at}.status"),
                    "must be \"settled\" or \"open\"",
                ));
            }
        };
        out.push(Decision {
            status,
            text: string(f[1], &format!("{at}.text"))?,
        });
    }
    Ok(out)
}

fn nonempty(s: &str, field: &str) -> Result<(), Problem> {
    if s.trim().is_empty() {
        Err(Problem::invalid(field, "must not be empty"))
    } else {
        Ok(())
    }
}

/// `https://github.com/<owner>/<repo>`: no credentials, port, query, fragment, trailing slash or `.git`.
pub(crate) fn project(p: &str, field: &str) -> Result<(), Problem> {
    const PREFIX: &str = "https://github.com/";
    let why = "must be https://github.com/<owner>/<repo>, without credentials, query, fragment, trailing slash or .git";
    let bad = || Problem::invalid(field, why);
    let Some(rest) = p.strip_prefix(PREFIX) else {
        // `HTTPS://` or `GitHub.com`: say the prefix must be lowercase (#24); still refused.
        let lowercase = p.get(..PREFIX.len()).is_some_and(|h| h.eq_ignore_ascii_case(PREFIX));
        return Err(if lowercase {
            Problem::invalid(field, "must start with https://github.com/ in lowercase")
        } else {
            bad()
        });
    };
    let (owner, repo) = rest.split_once('/').ok_or_else(bad)?;
    let owner_ok = (1..=39).contains(&owner.len())
        && owner
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        && !owner.starts_with('-')
        && !owner.ends_with('-');
    let repo_ok = (1..=100).contains(&repo.len())
        && repo
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-._".contains(&b))
        && repo != "."
        && repo != ".."
        && !repo.to_ascii_lowercase().ends_with(".git");
    if owner_ok && repo_ok {
        Ok(())
    } else {
        Err(bad())
    }
}

/// A full Git object ID: 40 or 64 hexadecimal digits, given back in lowercase.
pub(crate) fn object_id(id: &str, field: &str) -> Result<String, Problem> {
    if (id.len() == 40 || id.len() == 64) && id.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(id.to_ascii_lowercase())
    } else {
        Err(Problem::invalid(
            field,
            "must be a full commit object ID (40 or 64 hexadecimal digits)",
        ))
    }
}

/// A short branch name as `git check-ref-format --branch` accepts it.
pub(crate) fn branch(b: &str, field: &str) -> Result<(), Problem> {
    let bad = |why: &str| Err(Problem::invalid(field, why));
    if b.is_empty() {
        return bad("must not be empty");
    }
    if b == "HEAD" || b == "@" || b.starts_with('-') {
        return bad("is not a valid branch name");
    }
    if b.chars().any(|c| c.is_control() || " ~^:?*[\\".contains(c)) {
        return bad("must not hold spaces, control characters or any of ~ ^ : ? * [ \\");
    }
    if b.contains("..") || b.contains("@{") || b.contains("//") {
        return bad("must not hold .., @{ or //");
    }
    if b.starts_with('/') || b.ends_with('/') || b.ends_with('.') {
        return bad("must not start with / or end with / or .");
    }
    if b.split('/')
        .any(|part| part.starts_with('.') || part.ends_with(".lock"))
    {
        return bad("has a part that starts with . or ends with .lock");
    }
    Ok(())
}

/// JSON that keeps every member of an object in order, duplicates too: the check of duplicate keys
/// needs them, and `serde_json::Value` keeps only the last.
#[derive(Debug)]
enum Json {
    Null,
    Bool(bool),
    Number(serde_json::Number),
    String(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    /// A short rendering of a value for a message.
    fn show(&self) -> String {
        match self {
            Json::Null => "null".into(),
            Json::Bool(b) => b.to_string(),
            Json::Number(n) => n.to_string(),
            Json::String(s) => format!("{s:?}"),
            Json::Array(_) => "(an array)".into(),
            Json::Object(_) => "(an object)".into(),
        }
    }
}

impl<'de> Deserialize<'de> for Json {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(JsonVisitor)
    }
}

struct JsonVisitor;

impl<'de> Visitor<'de> for JsonVisitor {
    type Value = Json;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("JSON")
    }
    fn visit_unit<E>(self) -> Result<Json, E> {
        Ok(Json::Null)
    }
    fn visit_bool<E>(self, b: bool) -> Result<Json, E> {
        Ok(Json::Bool(b))
    }
    fn visit_i64<E>(self, n: i64) -> Result<Json, E> {
        Ok(Json::Number(n.into()))
    }
    fn visit_u64<E>(self, n: u64) -> Result<Json, E> {
        Ok(Json::Number(n.into()))
    }
    fn visit_f64<E: de::Error>(self, n: f64) -> Result<Json, E> {
        serde_json::Number::from_f64(n)
            .map(Json::Number)
            .ok_or_else(|| E::custom("not a JSON number"))
    }
    fn visit_str<E>(self, s: &str) -> Result<Json, E> {
        Ok(Json::String(s.into()))
    }
    fn visit_string<E>(self, s: String) -> Result<Json, E> {
        Ok(Json::String(s))
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Json, A::Error> {
        let mut items = Vec::new();
        while let Some(item) = seq.next_element()? {
            items.push(item);
        }
        Ok(Json::Array(items))
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Json, A::Error> {
        let mut entries = Vec::new();
        while let Some((k, v)) = map.next_entry::<String, Json>()? {
            entries.push((k, v));
        }
        Ok(Json::Object(entries))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A40: &str = "4e055c5aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const B40: &str = "C32AD56BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB";

    fn good() -> String {
        format!(
            r#"{{"version":1,"project":"https://github.com/civic-tech-pioneer/watane-factory","slice":"JF1-1",
            "plan_revision":"{A40}","base":"{B40}","branch":"slice/JF1-1","scope":"The factory mod.",
            "acceptance":["Planning shows the fields."],"decisions":[{{"status":"open","text":"Who?"}}]}}"#
        )
    }

    fn code(text: &str) -> String {
        parse(text).expect_err("refused").code
    }

    fn with(key: &str, value: &str) -> String {
        let mut v: serde_json::Value = serde_json::from_str(&good()).unwrap();
        v[key] = serde_json::from_str(value).unwrap();
        v.to_string()
    }

    #[test]
    fn ac2_a_valid_snapshot_parses_with_lowercase_ids() {
        let s = parse(&good()).unwrap();
        assert_eq!(s.slice, "JF1-1");
        assert_eq!(s.base, "c32ad56bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb");
        assert_eq!(s.acceptance, vec!["Planning shows the fields.".to_string()]);
        assert_eq!(
            s.decisions,
            vec![Decision {
                status: DecisionStatus::Open,
                text: "Who?".into()
            }]
        );
        assert_eq!(s.open_decisions(), 1);
    }

    #[test]
    fn ac2_64_digit_ids_parse_and_a_mix_is_refused() {
        let a64 = "a".repeat(64);
        let both = with("plan_revision", &format!("\"{a64}\""));
        assert_eq!(code(&both), "invalid-field");
        let s = parse(&with("base", &format!("\"{a64}\"")).replace(A40, &a64)).unwrap();
        assert_eq!(s.plan_revision.len(), 64);
    }

    #[test]
    fn ac3_input_over_32_kib_is_refused_before_parsing() {
        let padded = format!("{}{}", good(), " ".repeat(32_768 - good().len() + 1));
        assert_eq!(padded.len(), 32_769);
        assert_eq!(code(&padded), "too-large");
        assert_eq!(code(&"x".repeat(40_000)), "too-large");
        let at_limit = format!("{}{}", good(), " ".repeat(32_768 - good().len()));
        assert!(parse(&at_limit).is_ok());
    }

    #[test]
    fn ac4_each_kind_of_bad_input_has_its_code() {
        assert_eq!(code("{"), "malformed");
        assert_eq!(code("[1]"), "malformed");
        assert_eq!(code(&with("version", "2")), "unsupported-version");
        assert_eq!(code(&with("version", "\"1\"")), "unsupported-version");
        assert_eq!(code(&with("version", "1.0")), "unsupported-version");
        assert_eq!(
            code(&good().replacen("\"slice\":\"JF1-1\"", "\"slice\":\"a\",\"slice\":\"b\"", 1)),
            "duplicate-key"
        );
        assert_eq!(
            code(&good().replacen("\"text\":\"Who?\"", "\"text\":\"a\",\"text\":\"b\"", 1)),
            "duplicate-key"
        );
        assert_eq!(code(&with("extra", "1")), "unknown-key");
        assert_eq!(
            code(&good().replacen("\"text\":\"Who?\"", "\"text\":\"a\",\"why\":\"b\"", 1)),
            "unknown-key"
        );
        assert_eq!(
            code(&good().replacen("\"scope\":\"The factory mod.\",", "", 1)),
            "missing-field"
        );
        assert_eq!(code(r#"{"project":"x"}"#), "missing-field");
        assert_eq!(code(&with("scope", "3")), "invalid-field");
    }

    #[test]
    fn ac4_messages_name_the_field() {
        let p = parse(&good().replacen("\"scope\":\"The factory mod.\",", "", 1)).unwrap_err();
        assert_eq!(p.message, "`scope` is missing");
        let p = parse(&good().replacen("\"text\":\"Who?\"", "\"text\":\"a\",\"text\":\"b\"", 1))
            .unwrap_err();
        assert_eq!(p.message, "`decisions[1].text` appears more than once");
        let p = parse(&with("acceptance", r#"["ok",""]"#)).unwrap_err();
        assert_eq!(p.message, "`acceptance[2]` must not be empty");
    }

    #[test]
    fn ac5_project_must_be_a_canonical_github_url() {
        for bad in [
            "http://github.com/a/b",
            "https://user:pw@github.com/a/b",
            "https://github.com/a/b/",
            "https://github.com/a/b.git",
            "https://github.com/a/b?x=1",
            "https://github.com/a/b#x",
            "https://github.com/a",
            "https://github.com/a/b/c",
            "https://gitlab.com/a/b",
            "https://github.com/-a/b",
        ] {
            assert_eq!(
                code(&with("project", &format!("\"{bad}\""))),
                "invalid-field",
                "{bad}"
            );
        }
        assert!(parse(&with("project", "\"https://github.com/Alice-1/my.repo_x\"")).is_ok());
    }

    #[test]
    fn s192_1_ac1_ac2_a_prefix_not_in_lowercase_is_named() {
        for bad in ["HTTPS://github.com/a/b", "https://GitHub.com/a/b", "Https://GITHUB.COM/A/B"] {
            assert_eq!(
                project(bad, "project").unwrap_err().message,
                "`project` must start with https://github.com/ in lowercase",
                "{bad}"
            );
        }
        // Other refusals keep the generic message, also with a short or multibyte input.
        for bad in ["HTTP://github.com/a/b", "github.com/a/b", "https://github.co", "https://gíthub.com/a/b"] {
            assert!(project(bad, "project").unwrap_err().message.starts_with("`project` must be https://github.com/"), "{bad}");
        }
        assert!(project("https://github.com/A/B", "project").is_ok());
    }

    #[test]
    fn ac5_texts_lists_and_statuses() {
        assert_eq!(code(&with("slice", "\"  \"")), "invalid-field");
        assert_eq!(code(&with("scope", "\"\"")), "invalid-field");
        assert_eq!(code(&with("acceptance", "[]")), "invalid-field");
        assert_eq!(code(&with("acceptance", "[1]")), "invalid-field");
        assert_eq!(
            code(&with("decisions", r#"[{"status":"maybe","text":"x"}]"#)),
            "invalid-field"
        );
        assert_eq!(
            code(&with("decisions", r#"[{"status":"open","text":""}]"#)),
            "invalid-field"
        );
        assert_eq!(
            code(&with("decisions", r#"[{"status":"open"}]"#)),
            "missing-field"
        );
        assert_eq!(code(&with("decisions", r#"["open"]"#)), "invalid-field");
        assert!(parse(&with("decisions", "[]")).is_ok());
    }

    #[test]
    fn ac5_branch_follows_check_ref_format() {
        for bad in [
            "",
            "-x",
            "HEAD",
            "@",
            "a b",
            "a~1",
            "a^",
            "a:b",
            "a?",
            "a*",
            "a[",
            "a\\b",
            "a..b",
            "a@{1}",
            "a//b",
            "/a",
            "a/",
            "a.",
            ".a",
            "a/.b",
            "a.lock",
            "a/b.lock/c",
            "a\tb",
        ] {
            assert_eq!(
                code(&with("branch", &serde_json::to_string(bad).unwrap())),
                "invalid-field",
                "{bad:?}"
            );
        }
        for ok in ["main", "slice/JF1-1", "feature/a.b", "a@b", "ünï"] {
            assert!(
                parse(&with("branch", &serde_json::to_string(ok).unwrap())).is_ok(),
                "{ok}"
            );
        }
    }

    #[test]
    fn ac6_the_writer_gives_table_order_and_reads_back() {
        let s = parse(&good()).unwrap();
        let text = write(&s).unwrap();
        let order: Vec<usize> = KEYS
            .iter()
            .map(|k| text.find(&format!("\"{k}\"")).unwrap())
            .collect();
        assert!(order.windows(2).all(|w| w[0] < w[1]), "{text}");
        assert!(text.starts_with("{\n  \"version\": 1,\n  \"project\": "));
        assert_eq!(parse(&text).unwrap(), s);
    }

    #[test]
    fn f1_1_check_refuses_a_version_other_than_1() {
        let s = Snapshot {
            version: 2,
            ..parse(&good()).unwrap()
        };
        let p = check(&s).unwrap_err();
        assert_eq!(p.code, "unsupported-version");
        assert_eq!(
            p.message,
            "version 2 is not supported; this factory reads version 1"
        );
    }

    #[test]
    fn ac6_the_writer_refuses_over_32_kib() {
        let mut s = parse(&good()).unwrap();
        s.scope = "x".repeat(40_000);
        assert_eq!(write(&s).unwrap_err().code, "too-large");
    }
}
