//! Nachrichten zwischen Prisma und Jarvis (Sprachassistent, eigenes Python-Programm).
//! Eine Zeile = ein JSON-Objekt. Jarvis meldet sich mit `{"hallo": "<Schlüssel>"}` und schickt
//! danach, was er sonst in seinem Fenster zeigen würde: `{"fn": "zustand", "args": ["denkt", ""]}`.
//! Prisma schickt Aktionen: `{"aktion": "klick"}`, `{"aktion": "antwort", "ja": true}`.

use serde::Serialize;
use serde_json::{json, Value};

/// Was Jarvis melden darf – alles andere wird verworfen.
const ALLOWED: [&str; 11] =
    ["zustand", "pegel", "du", "antwortStart", "antwortTeil", "antwort", "antwortEnde", "meldung", "frage", "frageEnde", "farbe"];
/// Längster Text, der weitergegeben wird (eine Antwort von Jarvis passt locker hinein).
const MAX_TEXT: usize = 4000;
const MAX_ARGS: usize = 3;
/// Längste Zeile, die gelesen wird – längere Zeilen sind kein Jarvis.
pub const MAX_LINE: usize = 64 * 1024;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct JarvisEvent {
    pub name: String,
    pub args: Vec<Value>,
}

/// Die erste Zeile: stimmt der Schlüssel?
pub fn is_hello(line: &str, token: &str) -> bool {
    serde_json::from_str::<Value>(line).ok().and_then(|v| v.get("hallo").and_then(Value::as_str).map(|t| t == token)).unwrap_or(false)
}

/// Eine Meldung von Jarvis prüfen: nur erlaubte Namen, höchstens drei einfache Werte, Texte gekürzt.
pub fn parse_event(line: &str) -> Option<JarvisEvent> {
    let value: Value = serde_json::from_str(line).ok()?;
    let name = value.get("fn")?.as_str()?;
    if !ALLOWED.contains(&name) {
        return None;
    }
    let args = match value.get("args") {
        Some(Value::Array(list)) => list.iter().take(MAX_ARGS).map(clean).collect::<Option<Vec<_>>>()?,
        None => Vec::new(),
        Some(_) => return None,
    };
    Some(JarvisEvent { name: name.to_string(), args })
}

/// Nur Text, Zahl, Ja/Nein oder nichts; Texte höchstens `MAX_TEXT` Zeichen.
fn clean(value: &Value) -> Option<Value> {
    match value {
        Value::String(text) => Some(Value::String(text.chars().take(MAX_TEXT).collect())),
        Value::Number(_) | Value::Bool(_) | Value::Null => Some(value.clone()),
        _ => None,
    }
}

/// Längste getippte Frage an Jarvis.
const MAX_QUESTION: usize = 2000;
/// Längster Anthropic-Schlüssel (echte sind ~110 Zeichen).
const MAX_KEY: usize = 300;

/// Aktion für Jarvis als Zeile (mit Zeilenende). Nur feste Aktionen; `senden` = getippte Frage.
pub fn action_line(action: &str, yes: Option<bool>, text: Option<&str>) -> Option<String> {
    let message = match action {
        "klick" | "doppelklick" | "fenster" | "stopp" => json!({ "aktion": action }),
        "antwort" => json!({ "aktion": "antwort", "ja": yes? }),
        "senden" => {
            let text: String = text?.trim().chars().take(MAX_QUESTION).collect();
            if text.is_empty() {
                return None;
            }
            json!({ "aktion": "senden", "text": text })
        }
        // Anthropic-Schlüssel aus den Einstellungen (leer = entfernen). Jarvis prüft ihn und legt ihn im
        // Windows-Tresor ab; Prisma speichert und loggt ihn nie.
        "schluessel" => {
            let key = text.unwrap_or("").trim();
            if key.chars().count() > MAX_KEY || key.chars().any(char::is_whitespace) {
                return None;
            }
            json!({ "aktion": "schluessel", "text": key })
        }
        _ => return None,
    };
    Some(format!("{message}\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hallo_nur_mit_richtigem_schluessel() {
        assert!(is_hello(r#"{"hallo":"abc"}"#, "abc"));
        assert!(!is_hello(r#"{"hallo":"falsch"}"#, "abc"));
        assert!(!is_hello("kein json", "abc"));
    }

    #[test]
    fn erlaubte_meldungen_werden_weitergegeben() {
        let event = parse_event(r#"{"fn":"zustand","args":["denkt","Moment …"]}"#).unwrap();
        assert_eq!(event.name, "zustand");
        assert_eq!(event.args, vec![json!("denkt"), json!("Moment …")]);
        assert_eq!(parse_event(r#"{"fn":"antwortEnde"}"#).unwrap().args, Vec::<Value>::new());
    }

    #[test]
    fn unbekanntes_und_verschachteltes_wird_verworfen() {
        assert!(parse_event(r#"{"fn":"eval","args":["x"]}"#).is_none());
        assert!(parse_event(r#"{"fn":"zeige","args":[{"titel":"x"}]}"#).is_none());
        assert!(parse_event(r#"{"fn":"du","args":[["a"]]}"#).is_none());
        assert!(parse_event(r#"{"fn":"du","args":"text"}"#).is_none());
    }

    #[test]
    fn lange_texte_werden_gekuerzt() {
        let long = "a".repeat(MAX_TEXT + 50);
        let event = parse_event(&format!(r#"{{"fn":"antwort","args":["{long}"]}}"#)).unwrap();
        assert_eq!(event.args[0].as_str().unwrap().len(), MAX_TEXT);
    }

    #[test]
    fn nur_feste_aktionen() {
        assert_eq!(action_line("klick", None, None).unwrap(), "{\"aktion\":\"klick\"}\n");
        assert_eq!(action_line("antwort", Some(true), None).unwrap(), "{\"aktion\":\"antwort\",\"ja\":true}\n");
        assert!(action_line("antwort", None, None).is_none());
        assert!(action_line("beenden", None, None).is_none());
        assert_eq!(action_line("senden", None, Some(" Wie wird das Wetter? ")).unwrap(), "{\"aktion\":\"senden\",\"text\":\"Wie wird das Wetter?\"}\n");
        assert!(action_line("senden", None, Some("   ")).is_none());
        assert_eq!(action_line("schluessel", None, Some(" sk-ant-abc ")).unwrap(), "{\"aktion\":\"schluessel\",\"text\":\"sk-ant-abc\"}\n");
        assert_eq!(action_line("schluessel", None, None).unwrap(), "{\"aktion\":\"schluessel\",\"text\":\"\"}\n");
        assert!(action_line("schluessel", None, Some("zwei teile")).is_none());
    }
}
