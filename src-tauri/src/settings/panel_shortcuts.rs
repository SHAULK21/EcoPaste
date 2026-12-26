use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct PanelBinding {
    pub enabled: Option<bool>,
    pub keys: Option<String>,
}

pub type PanelShortcuts = BTreeMap<String, PanelBinding>;

#[derive(Deserialize)]
struct Definition {
    id: String,
    keys: String,
    #[serde(default)]
    aliases: Vec<String>,
    editable: bool,
}

static DEFINITIONS: LazyLock<Vec<Definition>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../src/constants/panelShortcuts.json"))
        .expect("valid panel shortcut definitions")
});

pub fn canonical_panel_chord(value: &str) -> Option<String> {
    let mut modifiers = [false; 4];
    let mut key = None;
    for part in value.split('+') {
        let part = part.trim().to_ascii_lowercase();
        let modifier = match part.as_str() {
            "command" | "cmd" | "win" | "super" | "meta" => Some(0),
            "control" | "ctrl" => Some(1),
            "alt" | "option" => Some(2),
            "shift" => Some(3),
            _ => None,
        };
        if let Some(index) = modifier {
            if key.is_some() || std::mem::replace(&mut modifiers[index], true) {
                return None;
            }
        } else {
            if key.is_some() {
                return None;
            }
            key = Some(match part.as_str() {
                "esc" => "escape".to_owned(),
                _ => part,
            });
        }
    }
    let key = key?;
    let function = key
        .strip_prefix('f')
        .and_then(|number| number.parse::<u8>().ok())
        .is_some_and(|number| (1..=20).contains(&number));
    let named = matches!(
        key.as_str(),
        "space"
            | "tab"
            | "enter"
            | "backspace"
            | "delete"
            | "escape"
            | "home"
            | "end"
            | "pageup"
            | "pagedown"
            | "arrowup"
            | "arrowdown"
            | "arrowleft"
            | "arrowright"
    );
    let printable = key.len() == 1
        && b"abcdefghijklmnopqrstuvwxyz0123456789-=[]\\;',./`".contains(&key.as_bytes()[0]);
    if !named && !function && !printable {
        return None;
    }
    let mut chord = String::new();
    for (modifier, pressed) in ["command", "control", "alt", "shift"]
        .into_iter()
        .zip(modifiers)
    {
        if pressed {
            chord.push_str(modifier);
            chord.push('+');
        }
    }
    chord.push_str(&key);
    Some(chord)
}

fn primary(value: &str) -> String {
    value.replace(
        "Primary",
        if cfg!(target_os = "macos") {
            "Command"
        } else {
            "Control"
        },
    )
}

fn chords(definition: &Definition, binding: Option<&PanelBinding>) -> Vec<String> {
    let default_keys = canonical_panel_chord(&primary(&definition.keys));
    let keys = binding
        .and_then(|binding| binding.keys.as_deref())
        .filter(|_| definition.editable);
    let chord = keys
        .map(canonical_panel_chord)
        .unwrap_or_else(|| default_keys.clone());
    if definition.id == "pasteNth" {
        return (0..10)
            .map(|digit| primary(&format!("Primary+{digit}")).to_ascii_lowercase())
            .collect();
    }
    let mut result: Vec<_> = chord.clone().into_iter().collect();
    if chord == default_keys {
        result.extend(
            definition
                .aliases
                .iter()
                .filter_map(|alias| canonical_panel_chord(&primary(alias))),
        );
    }
    result
}

const EXTRA_KEYS: &[&str] = &[
    "Primary+Q",
    "Primary+,",
    "ArrowLeft",
    "ArrowRight",
    "Tab",
    "Shift+Tab",
];

pub fn panel_accepts_chord(bindings: &PanelShortcuts, chord: &str) -> bool {
    let Some(chord) = canonical_panel_chord(chord) else {
        return false;
    };
    DEFINITIONS.iter().any(|definition| {
        let binding = bindings.get(&definition.id);
        binding.and_then(|binding| binding.enabled).unwrap_or(true)
            && chords(definition, binding).contains(&chord)
    }) || EXTRA_KEYS
        .iter()
        .any(|key| canonical_panel_chord(&primary(key)).as_ref() == Some(&chord))
}

pub fn validate_panel_shortcuts(bindings: &PanelShortcuts) -> anyhow::Result<()> {
    for (id, binding) in bindings {
        let Some(definition) = DEFINITIONS.iter().find(|definition| &definition.id == id) else {
            anyhow::bail!("Unknown panel shortcut: {id}");
        };
        if let Some(keys) = &binding.keys {
            let Some(chord) = canonical_panel_chord(keys) else {
                anyhow::bail!("Invalid panel shortcut: {keys}");
            };
            let key = chord.rsplit('+').next().unwrap_or_default();
            let function = key
                .strip_prefix('f')
                .and_then(|number| number.parse::<u8>().ok())
                .is_some_and(|number| (1..=12).contains(&number));
            if !definition.editable
                || (!function
                    && if chord.contains('+') {
                        ["command+", "control+", "alt+"]
                            .iter()
                            .all(|modifier| !chord.contains(modifier))
                    } else {
                        !matches!(
                            key,
                            "tab"
                                | "enter"
                                | "backspace"
                                | "delete"
                                | "space"
                                | "escape"
                                | "home"
                                | "end"
                                | "pageup"
                                | "pagedown"
                                | "arrowup"
                                | "arrowdown"
                                | "arrowleft"
                                | "arrowright"
                        )
                    })
            {
                anyhow::bail!("Invalid panel shortcut: {keys}");
            }
        }
    }
    let mut used = BTreeSet::new();
    for definition in DEFINITIONS.iter() {
        for key in chords(definition, bindings.get(&definition.id)) {
            if !used.insert(key.clone()) {
                anyhow::bail!("Panel shortcuts must be unique: {key}");
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_shortcuts_bind_and_release_default_aliases() {
        let mut bindings = PanelShortcuts::new();
        assert!(validate_panel_shortcuts(&bindings).is_ok());
        assert!(panel_accepts_chord(&bindings, "Delete"));
        bindings.insert(
            "delete".into(),
            PanelBinding {
                enabled: Some(true),
                keys: Some("F8".into()),
            },
        );
        assert!(validate_panel_shortcuts(&bindings).is_ok());
        assert!(panel_accepts_chord(&bindings, "F8"));
        assert!(!panel_accepts_chord(&bindings, "Delete"));
        bindings.get_mut("delete").unwrap().enabled = Some(false);
        assert!(!panel_accepts_chord(&bindings, "F8"));
    }

    #[test]
    fn rejects_reserved_and_duplicate_shortcuts() {
        for key in ["Home", "Escape", "Shift+X", "A", &primary("Primary+C")] {
            let bindings = PanelShortcuts::from([(
                "delete".into(),
                PanelBinding {
                    enabled: None,
                    keys: Some(key.into()),
                },
            )]);
            assert!(validate_panel_shortcuts(&bindings).is_err(), "{key}");
        }
    }
}
