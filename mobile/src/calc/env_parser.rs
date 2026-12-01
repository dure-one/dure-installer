//! .env file parser for Install Dure wizard
//!
//! Parses .env.example files into structured fields with comments and UI annotations.
//!
//! Annotation format (in comment lines):
//! - `# @section: Name` — section header
//! - `# @desc: Description` — section description (standalone line after @section)
//! - `# @control: textbox | @validate: email | @desc: Field hint`

use serde::{Deserialize, Serialize};

/// Control type for form UI rendering
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub enum ControlType {
    /// Single-line text input (default)
    #[default]
    Textbox,
    /// Password input (characters hidden)
    Password,
    /// Single-select dropdown
    Select { options: Vec<String> },
    /// Multi-select filter chips
    Multiselect { options: Vec<String> },
    /// Multi-line text area
    Multiline,
}

/// Validation rule for a field
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub enum ValidateRule {
    #[default]
    None,
    /// Free text, always valid
    Text,
    /// "host:port" with numeric port 1–65535
    HostPort,
    /// Minimum password length
    Password { min: usize },
    /// IPv4 dotted-decimal address
    Ip,
    /// Basic email (contains @, dot after @)
    Email,
}

/// A single environment variable field
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnvField {
    /// Variable name (e.g., "DB_HOST")
    pub key: String,
    /// Current value
    pub value: String,
    /// All comment lines above this field (preserves order for round-trip)
    pub comments: Vec<String>,
    /// Legacy single comment field (deprecated, kept for backward compat)
    #[serde(skip)]
    pub comment: Option<String>,
    /// @section name — set for every field in the section (None before first section)
    #[serde(default)]
    pub section: Option<String>,
    /// @desc for the section — set only on the first field of each section
    #[serde(default)]
    pub section_desc: Option<String>,
    /// Control type from @control annotation
    #[serde(default)]
    pub control: ControlType,
    /// Validation rule from @validate annotation
    #[serde(default)]
    pub validate: ValidateRule,
    /// Field description from @desc on the @control annotation line
    #[serde(default)]
    pub description: Option<String>,
    /// Whether this field is active (true) or commented-out (false).
    /// Defaults to true; set to false for fields parsed from `# KEY=value` lines.
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_true() -> bool {
    true
}

impl EnvField {
    pub fn new(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: value.into(),
            comments: Vec::new(),
            comment: None,
            section: None,
            section_desc: None,
            control: ControlType::default(),
            validate: ValidateRule::default(),
            description: None,
            enabled: true,
        }
    }

    /// Add a single comment (backward compatible)
    pub fn with_comment(mut self, comment: impl Into<String>) -> Self {
        self.comments.push(comment.into());
        self.comment = self.comments.last().cloned();
        self
    }

    /// Add multiple comments (preserves all)
    pub fn with_comments(mut self, comments: Vec<String>) -> Self {
        self.comments = comments;
        self.comment = self.comments.last().cloned();
        self
    }

    /// Returns comment lines suitable for form display (strips annotation lines starting with @)
    pub fn display_comments(&self) -> Vec<&str> {
        self.comments
            .iter()
            .map(String::as_str)
            .filter(|c| !c.starts_with('@'))
            .collect()
    }
}

/// Parse .env file content into structured fields
pub fn parse_env_file(content: &str) -> Vec<EnvField> {
    let mut fields = Vec::new();
    let mut pending_comments: Vec<String> = Vec::new();
    let mut current_section: Option<String> = None;
    let mut current_section_desc: Option<String> = None;
    let mut pending_control = ControlType::default();
    let mut pending_validate = ValidateRule::default();
    let mut pending_field_desc: Option<String> = None;
    let mut has_annotation = false;

    for line in content.lines() {
        let trimmed = line.trim();

        if trimmed.is_empty() {
            continue;
        }

        if trimmed.starts_with('#') {
            let comment_text = trimmed.trim_start_matches('#').trim();

            if let Some(rest) = comment_text.strip_prefix("@section:") {
                current_section = Some(rest.trim().to_string());
                current_section_desc = None;
                pending_comments.push(comment_text.to_string());
            } else if comment_text.starts_with("@desc:") && !comment_text.contains("@control:") {
                current_section_desc = Some(
                    comment_text
                        .trim_start_matches("@desc:")
                        .trim()
                        .to_string(),
                );
                pending_comments.push(comment_text.to_string());
            } else if comment_text.contains("@control:") {
                let (ctrl, val, desc) = parse_annotation_comment(comment_text);
                pending_control = ctrl;
                pending_validate = val;
                pending_field_desc = desc;
                has_annotation = true;
                pending_comments.push(comment_text.to_string());
            } else if has_annotation {
                // Check for a commented-out variable: `# KEY=value`
                if let Some((k, v)) = comment_text.split_once('=') {
                    let k = k.trim();
                    if !k.is_empty() && k.chars().all(|c| c.is_alphanumeric() || c == '_') {
                        let field = EnvField {
                            key: k.to_string(),
                            value: strip_quotes(v.trim()).to_string(),
                            comment: None,
                            comments: std::mem::take(&mut pending_comments),
                            section: current_section.clone(),
                            section_desc: current_section_desc.take(),
                            control: std::mem::take(&mut pending_control),
                            validate: std::mem::take(&mut pending_validate),
                            description: pending_field_desc.take(),
                            enabled: false,
                        };
                        has_annotation = false;
                        fields.push(field);
                        continue;
                    }
                }
                pending_comments.push(comment_text.to_string());
            } else {
                pending_comments.push(comment_text.to_string());
            }
            continue;
        }

        if let Some((key, value)) = trimmed.split_once('=') {
            let key_trimmed = key.trim();
            let value_trimmed = value.trim();
            let value_unquoted = strip_quotes(value_trimmed);

            let field = EnvField {
                key: key_trimmed.to_string(),
                value: value_unquoted.to_string(),
                comment: pending_comments
                    .iter()
                    .rev()
                    .find(|c| !c.starts_with('@'))
                    .cloned(),
                comments: std::mem::take(&mut pending_comments),
                section: current_section.clone(),
                section_desc: current_section_desc.take(),
                control: std::mem::take(&mut pending_control),
                validate: std::mem::take(&mut pending_validate),
                description: pending_field_desc.take(),
                enabled: true,
            };

            has_annotation = false;
            fields.push(field);
        }
    }

    fields
}

/// Generate .env file content from fields (round-trips all comments including annotations)
pub fn generate_env_file(fields: &[EnvField]) -> String {
    let mut output = String::new();

    for field in fields {
        for comment in &field.comments {
            if comment.is_empty() {
                output.push_str("#\n");
            } else {
                output.push_str(&format!("# {}\n", comment));
            }
        }

        let value = &field.value;

        if !field.enabled {
            output.push_str(&format!("# {}={}\n", field.key, value));
        } else {
            let needs_quotes =
                value != value.trim() || value.starts_with('"') || value.starts_with('\'');
            if needs_quotes {
                output.push_str(&format!("{}=\"{}\"\n", field.key, value));
            } else {
                output.push_str(&format!("{}={}\n", field.key, value));
            }
        }
    }

    output
}

/// Validate a field value against a rule.
/// Returns `None` if valid, `Some(message)` if invalid. Empty values are skipped.
pub fn validate_field(value: &str, rule: &ValidateRule) -> Option<String> {
    if value.is_empty() {
        return None;
    }
    match rule {
        ValidateRule::None | ValidateRule::Text => None,
        ValidateRule::HostPort => {
            if let Some(colon_pos) = value.rfind(':') {
                let host = &value[..colon_pos];
                let port_str = &value[colon_pos + 1..];
                if host.is_empty() {
                    return Some("Host cannot be empty".to_string());
                }
                match port_str.parse::<u16>() {
                    Ok(0) => Some("Port must be 1–65535".to_string()),
                    Ok(_) => None,
                    Err(_) => Some("Port must be a number 1–65535".to_string()),
                }
            } else {
                Some("Must be host:port (e.g., localhost:5432)".to_string())
            }
        }
        ValidateRule::Password { min } => {
            if value.len() >= *min {
                None
            } else {
                Some(format!("Must be at least {} characters", min))
            }
        }
        ValidateRule::Ip => {
            let parts: Vec<&str> = value.split('.').collect();
            if parts.len() == 4 && parts.iter().all(|p| p.parse::<u8>().is_ok()) {
                None
            } else {
                Some("Must be a valid IPv4 address (e.g., 192.168.1.1)".to_string())
            }
        }
        ValidateRule::Email => {
            let valid = value.find('@').map_or(false, |pos| {
                value[pos + 1..].contains('.')
            });
            if valid {
                None
            } else {
                Some("Must be a valid email address".to_string())
            }
        }
    }
}

/// Extract domain from env fields
pub fn get_domain_from_env(fields: &[EnvField]) -> Option<String> {
    for key in &["MYCART_DOMAIN", "XMPP_DOMAIN"] {
        if let Some(field) = fields.iter().find(|f| f.key == *key) {
            let trimmed = field.value.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

/// Get environment variable value by key
pub fn get_env_value(fields: &[EnvField], key: &str) -> Option<String> {
    fields
        .iter()
        .find(|f| f.key == key)
        .map(|f| f.value.clone())
}

/// Parse a `@control: ... | @validate: ... | @desc: ...` annotation line
fn parse_annotation_comment(text: &str) -> (ControlType, ValidateRule, Option<String>) {
    let mut control = ControlType::default();
    let mut validate = ValidateRule::default();
    let mut desc = None;

    for part in text.split(" | ") {
        let part = part.trim();
        if let Some(rest) = part.strip_prefix("@control:") {
            control = parse_control_type(rest.trim());
        } else if let Some(rest) = part.strip_prefix("@validate:") {
            validate = parse_validate_rule(rest.trim());
        } else if let Some(rest) = part.strip_prefix("@desc:") {
            desc = Some(rest.trim().to_string());
        }
    }

    (control, validate, desc)
}

fn parse_control_type(s: &str) -> ControlType {
    match s {
        "textbox" => ControlType::Textbox,
        "password" => ControlType::Password,
        "multiline" => ControlType::Multiline,
        _ if s.starts_with("select(") && s.ends_with(')') => {
            let inner = &s["select(".len()..s.len() - 1];
            let options = inner.split(',').map(|o| o.trim().to_string()).collect();
            ControlType::Select { options }
        }
        _ if s.starts_with("multiselect(") && s.ends_with(')') => {
            let inner = &s["multiselect(".len()..s.len() - 1];
            let options = inner.split(',').map(|o| o.trim().to_string()).collect();
            ControlType::Multiselect { options }
        }
        _ => ControlType::Textbox,
    }
}

fn parse_validate_rule(s: &str) -> ValidateRule {
    match s {
        "text" => ValidateRule::Text,
        "host:port" => ValidateRule::HostPort,
        "ip" => ValidateRule::Ip,
        "email" => ValidateRule::Email,
        _ if s.starts_with("password(") && s.ends_with(')') => {
            let inner = &s["password(".len()..s.len() - 1];
            let min = inner
                .strip_prefix("min=")
                .and_then(|n| n.parse().ok())
                .unwrap_or(0);
            ValidateRule::Password { min }
        }
        _ => ValidateRule::None,
    }
}

fn strip_quotes(s: &str) -> &str {
    if s.len() >= 2
        && ((s.starts_with('"') && s.ends_with('"'))
            || (s.starts_with('\'') && s.ends_with('\'')))
    {
        &s[1..s.len() - 1]
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_env() {
        let input = "DB_HOST=localhost\nDB_PORT=5432\n";
        let fields = parse_env_file(input);

        assert_eq!(fields.len(), 2);
        assert_eq!(fields[0].key, "DB_HOST");
        assert_eq!(fields[0].value, "localhost");
        assert_eq!(fields[1].key, "DB_PORT");
        assert_eq!(fields[1].value, "5432");
    }

    #[test]
    fn test_parse_with_comments() {
        let input = r#"# Database host
DB_HOST=localhost
# Database port
DB_PORT=5432
"#;
        let fields = parse_env_file(input);

        assert_eq!(fields.len(), 2);
        assert_eq!(fields[0].key, "DB_HOST");
        assert_eq!(fields[0].comments, vec!["Database host"]);
        assert_eq!(fields[0].comment, Some("Database host".to_string()));
        assert_eq!(fields[1].key, "DB_PORT");
        assert_eq!(fields[1].comments, vec!["Database port"]);
        assert_eq!(fields[1].comment, Some("Database port".to_string()));
    }

    #[test]
    fn test_parse_with_empty_lines() {
        let input = r#"
DB_HOST=localhost

DB_PORT=5432

"#;
        let fields = parse_env_file(input);
        assert_eq!(fields.len(), 2);
    }

    #[test]
    fn test_parse_with_spaces() {
        let input = "  KEY1  =  value1  \n  KEY2=value2\n";
        let fields = parse_env_file(input);

        assert_eq!(fields.len(), 2);
        assert_eq!(fields[0].key, "KEY1");
        assert_eq!(fields[0].value, "value1");
    }

    #[test]
    fn test_parse_empty_value() {
        let input = "EMPTY_KEY=\n";
        let fields = parse_env_file(input);

        assert_eq!(fields.len(), 1);
        assert_eq!(fields[0].key, "EMPTY_KEY");
        assert_eq!(fields[0].value, "");
    }

    #[test]
    fn test_parse_value_with_equals() {
        let input = "URL=https://example.com?foo=bar\n";
        let fields = parse_env_file(input);

        assert_eq!(fields.len(), 1);
        assert_eq!(fields[0].key, "URL");
        assert_eq!(fields[0].value, "https://example.com?foo=bar");
    }

    #[test]
    fn test_generate_env_file() {
        let fields = vec![
            EnvField::new("KEY1", "value1").with_comment("First key"),
            EnvField::new("KEY2", "value2"),
        ];

        let output = generate_env_file(&fields);
        let expected = "# First key\nKEY1=value1\nKEY2=value2\n";
        assert_eq!(output, expected);
    }

    #[test]
    fn test_generate_with_spaces() {
        let fields = vec![
            EnvField::new("MSG", "Hello world"),
            EnvField::new("PATH", "/usr/bin"),
            EnvField::new("SPACED", " value "),
        ];

        let output = generate_env_file(&fields);
        assert!(output.contains("MSG=Hello world\n"));
        assert!(output.contains("PATH=/usr/bin\n"));
        assert!(output.contains("SPACED=\" value \"\n"));
    }

    #[test]
    fn test_parse_quoted_values() {
        let input = "KEY1=\"value with spaces\"\nKEY2='single quoted'\nKEY3=unquoted\n";
        let fields = parse_env_file(input);

        assert_eq!(fields.len(), 3);
        assert_eq!(fields[0].value, "value with spaces");
        assert_eq!(fields[1].value, "single quoted");
        assert_eq!(fields[2].value, "unquoted");
    }

    #[test]
    fn test_roundtrip() {
        let input = r#"# Comment 1
KEY1=value1
# Comment 2
KEY2=value2
"#;
        let fields = parse_env_file(input);
        let output = generate_env_file(&fields);
        assert_eq!(output, input);
    }

    #[test]
    fn test_get_domain_from_env_mycart() {
        let fields = vec![
            EnvField::new("OTHER_KEY", "value"),
            EnvField::new("MYCART_DOMAIN", "dure.co"),
            EnvField::new("XMPP_DOMAIN", "xmpp.dure.co"),
        ];

        let domain = get_domain_from_env(&fields);
        assert_eq!(domain, Some("dure.co".to_string()));
    }

    #[test]
    fn test_get_domain_from_env_xmpp_fallback() {
        let fields = vec![
            EnvField::new("OTHER_KEY", "value"),
            EnvField::new("XMPP_DOMAIN", "xmpp.dure.co"),
        ];

        let domain = get_domain_from_env(&fields);
        assert_eq!(domain, Some("xmpp.dure.co".to_string()));
    }

    #[test]
    fn test_get_domain_from_env_empty() {
        let fields = vec![
            EnvField::new("MYCART_DOMAIN", ""),
            EnvField::new("XMPP_DOMAIN", "   "),
        ];

        let domain = get_domain_from_env(&fields);
        assert_eq!(domain, None);
    }

    #[test]
    fn test_get_domain_from_env_none() {
        let fields = vec![EnvField::new("OTHER_KEY", "value")];

        let domain = get_domain_from_env(&fields);
        assert_eq!(domain, None);
    }

    #[test]
    fn test_get_env_value_exists() {
        let fields = vec![
            EnvField::new("KEY1", "value1"),
            EnvField::new("KEY2", "value2"),
        ];

        let value = get_env_value(&fields, "KEY2");
        assert_eq!(value, Some("value2".to_string()));
    }

    #[test]
    fn test_get_env_value_missing() {
        let fields = vec![EnvField::new("KEY1", "value1")];

        let value = get_env_value(&fields, "MISSING");
        assert_eq!(value, None);
    }

    #[test]
    fn test_parse_section_annotation() {
        let input = r#"# @section: Database
# @desc: Core database settings.

# @control: textbox | @validate: host:port | @desc: Database host and port
DB_ADDRESS=localhost:5432

# @control: select(postgres, mysql, sqlite) | @validate: text | @desc: Primary SQL engine
DB_DRIVER=postgres
"#;
        let fields = parse_env_file(input);
        assert_eq!(fields.len(), 2);

        let f0 = &fields[0];
        assert_eq!(f0.key, "DB_ADDRESS");
        assert_eq!(f0.section, Some("Database".to_string()));
        assert_eq!(f0.section_desc, Some("Core database settings.".to_string()));
        assert_eq!(f0.control, ControlType::Textbox);
        assert_eq!(f0.validate, ValidateRule::HostPort);
        assert_eq!(f0.description, Some("Database host and port".to_string()));

        let f1 = &fields[1];
        assert_eq!(f1.key, "DB_DRIVER");
        assert_eq!(f1.section, Some("Database".to_string()));
        assert_eq!(f1.section_desc, None); // only on first field of section
        assert_eq!(
            f1.control,
            ControlType::Select {
                options: vec![
                    "postgres".to_string(),
                    "mysql".to_string(),
                    "sqlite".to_string()
                ]
            }
        );
        assert_eq!(f1.validate, ValidateRule::Text);
    }

    #[test]
    fn test_parse_multiselect_annotation() {
        let input = "# @control: multiselect(http, https, ws, wss) | @validate: text | @desc: Protocols\nALLOWED_PROTOCOLS=https,wss\n";
        let fields = parse_env_file(input);
        assert_eq!(fields.len(), 1);
        assert_eq!(
            fields[0].control,
            ControlType::Multiselect {
                options: vec![
                    "http".to_string(),
                    "https".to_string(),
                    "ws".to_string(),
                    "wss".to_string()
                ]
            }
        );
        assert_eq!(fields[0].value, "https,wss");
        assert_eq!(fields[0].description, Some("Protocols".to_string()));
    }

    #[test]
    fn test_parse_multiple_sections() {
        let input = r#"# @section: Database
# @desc: DB settings.
# @control: textbox
DB_HOST=localhost
# @section: Network
# @desc: Network settings.
# @control: textbox | @validate: ip
BIND_IP=127.0.0.1
"#;
        let fields = parse_env_file(input);
        assert_eq!(fields.len(), 2);
        assert_eq!(fields[0].section, Some("Database".to_string()));
        assert_eq!(
            fields[0].section_desc,
            Some("DB settings.".to_string())
        );
        assert_eq!(fields[1].section, Some("Network".to_string()));
        assert_eq!(
            fields[1].section_desc,
            Some("Network settings.".to_string())
        );
        assert_eq!(fields[1].validate, ValidateRule::Ip);
    }

    #[test]
    fn test_display_comments_filters_annotations() {
        let input = "# @section: Database\n# @desc: DB settings.\n# @control: textbox | @validate: email\n# Regular comment\nDB_HOST=localhost\n";
        let fields = parse_env_file(input);
        let display = fields[0].display_comments();
        assert_eq!(display, vec!["Regular comment"]);
    }

    #[test]
    fn test_validate_field_host_port() {
        assert!(validate_field("localhost:5432", &ValidateRule::HostPort).is_none());
        assert!(validate_field("192.168.1.1:8080", &ValidateRule::HostPort).is_none());
        assert!(validate_field("localhost", &ValidateRule::HostPort).is_some());
        assert!(validate_field(":5432", &ValidateRule::HostPort).is_some());
        assert!(validate_field("host:0", &ValidateRule::HostPort).is_some());
        assert!(validate_field("host:abc", &ValidateRule::HostPort).is_some());
        assert!(validate_field("", &ValidateRule::HostPort).is_none()); // empty = skip
    }

    #[test]
    fn test_validate_field_password() {
        let rule = ValidateRule::Password { min: 12 };
        assert!(validate_field("short", &rule).is_some());
        assert!(validate_field("longpassword123", &rule).is_none());
        assert!(validate_field("exactly12chars", &rule).is_none());
        assert!(validate_field("", &rule).is_none()); // empty = skip
    }

    #[test]
    fn test_validate_field_ip() {
        assert!(validate_field("192.168.1.1", &ValidateRule::Ip).is_none());
        assert!(validate_field("0.0.0.0", &ValidateRule::Ip).is_none());
        assert!(validate_field("255.255.255.255", &ValidateRule::Ip).is_none());
        assert!(validate_field("256.0.0.1", &ValidateRule::Ip).is_some());
        assert!(validate_field("127.0.0", &ValidateRule::Ip).is_some());
        assert!(validate_field("not.an.ip.addr", &ValidateRule::Ip).is_some());
    }

    #[test]
    fn test_validate_field_email() {
        assert!(validate_field("user@example.com", &ValidateRule::Email).is_none());
        assert!(validate_field("a@b.co", &ValidateRule::Email).is_none());
        assert!(validate_field("notanemail", &ValidateRule::Email).is_some());
        assert!(validate_field("user@nodot", &ValidateRule::Email).is_some());
        assert!(validate_field("@nodot", &ValidateRule::Email).is_some());
        assert!(validate_field("", &ValidateRule::Email).is_none()); // empty = skip
    }

    #[test]
    fn test_annotation_roundtrip_preserves_comments() {
        let input = r#"# @section: Database
# @desc: Core database settings.
# @control: textbox | @validate: host:port | @desc: DB host and port
DB_ADDRESS=localhost:5432
"#;
        let fields = parse_env_file(input);
        let output = generate_env_file(&fields);
        assert_eq!(output, input); // annotation comments round-trip unchanged
    }

    // --- enabled / commented-value tests ---

    #[test]
    fn test_enabled_default_true() {
        let fields = parse_env_file("KEY=value\n");
        assert!(fields[0].enabled);
    }

    #[test]
    fn test_parse_commented_field_no_annotation_skipped() {
        // Without @control, bare commented variable should NOT become a field
        let fields = parse_env_file("# FAIL2BAN_MAX_RETRY=5\n");
        assert!(fields.is_empty(), "bare # KEY=val without @control should not be parsed");
    }

    #[test]
    fn test_parse_commented_field_with_annotation() {
        let input = "# @control: textbox | @desc: Max retries\n# FAIL2BAN_MAX_RETRY=5\n";
        let fields = parse_env_file(input);
        assert_eq!(fields.len(), 1);
        assert_eq!(fields[0].key, "FAIL2BAN_MAX_RETRY");
        assert_eq!(fields[0].value, "5");
        assert!(!fields[0].enabled);
        assert_eq!(fields[0].description, Some("Max retries".to_string()));
    }

    #[test]
    fn test_parse_commented_field_time_value() {
        let input = "# @control: textbox | @desc: Ban duration (default: 1h)\n# FAIL2BAN_BAN_TIME=1h\n";
        let fields = parse_env_file(input);
        assert_eq!(fields.len(), 1);
        assert_eq!(fields[0].value, "1h");
        assert!(!fields[0].enabled);
    }

    #[test]
    fn test_generate_disabled_field_outputs_comment() {
        let mut field = EnvField::new("FAIL2BAN_BAN_TIME", "1h");
        field.enabled = false;
        let out = generate_env_file(&[field]);
        assert!(out.contains("# FAIL2BAN_BAN_TIME=1h\n"));
        assert!(!out.contains("\nFAIL2BAN_BAN_TIME=1h"));
    }

    #[test]
    fn test_generate_enabled_field_unchanged() {
        let field = EnvField::new("KEY", "val"); // enabled: true by default
        let out = generate_env_file(&[field]);
        assert!(out.contains("KEY=val\n"));
    }

    #[test]
    fn test_roundtrip_commented_field() {
        let input = "# @control: textbox | @desc: Ban duration\n# FAIL2BAN_BAN_TIME=1h\n";
        let fields = parse_env_file(input);
        let output = generate_env_file(&fields);
        // Re-parsing the output should produce the same field with enabled=false
        let fields2 = parse_env_file(&output);
        assert_eq!(fields2.len(), 1);
        assert_eq!(fields2[0].key, "FAIL2BAN_BAN_TIME");
        assert_eq!(fields2[0].value, "1h");
        assert!(!fields2[0].enabled);
    }

    #[test]
    fn test_mixed_enabled_disabled_fields() {
        let input = r#"# @control: textbox | @desc: Active value
ACTIVE=yes
# @control: textbox | @desc: Optional override
# OPTIONAL=default
"#;
        let fields = parse_env_file(input);
        assert_eq!(fields.len(), 2);
        assert!(fields[0].enabled);
        assert_eq!(fields[0].key, "ACTIVE");
        assert!(!fields[1].enabled);
        assert_eq!(fields[1].key, "OPTIONAL");
    }
}
