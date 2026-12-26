use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::Path;

use anyhow::Context;
use base64::prelude::{Engine as _, BASE64_STANDARD};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::sqlite::{SqliteConnectOptions, SqliteConnection};
use sqlx::{Connection, Executor};

use super::{CipherHeader, KdfHeader, ARGON2_MEMORY_KIB, ARGON2_PARALLELISM, ARGON2_TIME_COST};
use crate::core::Result;
use crate::settings::{
    canonical_panel_chord, Language, PanelBinding, PanelShortcuts, SourceAppRule,
};

#[derive(Deserialize)]
struct Header {
    salt: String,
    nonce: String,
}

pub(super) fn read_encrypted_header(reader: &mut impl Read) -> Result<(KdfHeader, CipherHeader)> {
    let mut length = [0; 4];
    reader
        .read_exact(&mut length)
        .context("Invalid v2 backup header")?;
    let length = u32::from_le_bytes(length) as usize;
    if !(1..=64 * 1024).contains(&length) {
        return super::app_error("Invalid v2 backup header length");
    }
    let mut bytes = vec![0; length];
    reader
        .read_exact(&mut bytes)
        .context("Invalid v2 backup header")?;
    let header: Header = serde_json::from_slice(&bytes).context("Invalid v2 backup header")?;
    let salt = BASE64_STANDARD
        .decode(header.salt)
        .context("Invalid backup salt")?;
    let nonce = BASE64_STANDARD
        .decode(header.nonce)
        .context("Invalid backup nonce")?;
    if salt.len() != super::SALT_LEN || nonce.len() != super::NONCE_LEN {
        return super::app_error("Invalid v2 backup header");
    }
    Ok((
        KdfHeader {
            algorithm: "argon2id".into(),
            memory_kib: ARGON2_MEMORY_KIB,
            time_cost: ARGON2_TIME_COST,
            parallelism: ARGON2_PARALLELISM,
            salt,
        },
        CipherHeader {
            algorithm: "xchacha20poly1305".into(),
            nonce,
        },
    ))
}

pub(super) async fn convert(root: &Path) -> Result<()> {
    let source = root.join("db/clipboard.db");
    let target = root.join("db/converted.db");
    let options = SqliteConnectOptions::new()
        .filename(&target)
        .create_if_missing(true)
        .foreign_keys(true);
    let mut connection = SqliteConnection::connect_with(&options)
        .await
        .context("Create converted backup database")?;
    sqlx::migrate!("./migrations")
        .run_direct(None, &mut connection, false)
        .await
        .context("Initialize converted backup")?;
    let mut source_url = url::Url::from_file_path(&source)
        .map_err(|_| anyhow::anyhow!("Invalid backup database path"))?;
    source_url.set_query(Some("mode=ro&immutable=1"));
    sqlx::query("ATTACH DATABASE ? AS imported")
        .bind(source_url.as_str())
        .execute(&mut connection)
        .await
        .context("Open EcoPaste 2.x history")?;
    let platform = super::current_platform();
    let mut transaction = connection
        .begin()
        .await
        .context("Begin backup conversion")?;
    transaction.execute(
        "INSERT INTO clipboard_groups (id, name, icon, sort_order, created_at, updated_at)
         SELECT id, name, 'i-lucide:folder', row_number() OVER (ORDER BY created_at, id) - 1, created_at, updated_at
         FROM imported.clipboard_groups"
    ).await.context("Convert backup groups")?;
    sqlx::query(
        "INSERT INTO clipboard_apps (id, name, icon_file, platform, created_at, updated_at)
         SELECT id, name, CASE WHEN length(icon_file)=68 AND substr(icon_file,65)='.png'
                               AND substr(icon_file,1,64) NOT GLOB '*[^0-9a-f]*' THEN icon_file END,
                CASE WHEN instr(id, ':')=2 OR substr(id,1,2)=char(92)||char(92) THEN 'windows' ELSE ? END,
                created_at, updated_at
         FROM imported.clipboard_apps"
    ).bind(platform).execute(&mut *transaction).await.context("Convert backup applications")?;
    let invalid_images: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM imported.clipboard_items WHERE kind='image' AND
         (length(content)<>68 OR substr(content,65)<>'.png' OR substr(content,1,64) GLOB '*[^0-9a-f]*')"
    ).fetch_one(&mut *transaction).await.context("Validate backup image names")?;
    if invalid_images > 0 {
        return super::app_error("Invalid image name in backup history");
    }
    sqlx::query(
        "INSERT INTO clipboard_items (id, kind, sub_kind, group_id, source_app_id,
             content, content_hash, search_text, summary, file_types, size, width, height,
             use_count, is_favorite, is_pinned, is_sensitive, platform, note, created_at, updated_at)
         SELECT i.id, i.kind,
            CASE WHEN i.sub_kind IN ('rtf','html','url','email','color','path') THEN i.sub_kind END,
            g.id, a.id, i.content, i.content_hash, i.search_text, i.summary, i.file_types,
            i.size, i.width, i.height, MAX(i.use_count, 1), i.is_favorite, i.is_pinned,
            i.is_sensitive, COALESCE(a.platform, ?), i.note, i.created_at, i.updated_at
         FROM imported.clipboard_items i
         LEFT JOIN clipboard_apps a ON a.id=i.source_app_id
         LEFT JOIN clipboard_groups g ON g.id=i.group_id
         WHERE i.kind IN ('text','image','files')"
    ).bind(platform).execute(&mut *transaction).await.context("Convert backup history entries")?;
    let has_icons = has_table(&mut transaction, "file_type_icons").await?;
    if has_icons {
        sqlx::query(
            "INSERT INTO file_type_icons (cache_key, platform, icon_file, created_at, updated_at)
             SELECT cache_key, ?, icon_file, created_at, updated_at FROM imported.file_type_icons
             WHERE length(icon_file)=68 AND substr(icon_file,65)='.png'
                 AND substr(icon_file,1,64) NOT GLOB '*[^0-9a-f]*'",
        )
        .bind(platform)
        .execute(&mut *transaction)
        .await
        .context("Convert backup file icons")?;
    }
    let raw_rules: Vec<(String, String)> =
        if has_table(&mut transaction, "clipboard_app_permissions").await? {
            sqlx::query_as("SELECT app_id, mode FROM imported.clipboard_app_permissions")
                .fetch_all(&mut *transaction)
                .await
                .context("Read backup application rules")?
        } else {
            Vec::new()
        };
    transaction
        .commit()
        .await
        .context("Commit backup conversion")?;
    connection
        .close()
        .await
        .context("Close converted backup database")?;
    let path = root.join("config/settings.json");
    let settings = super::read_json_file(&path)?;
    let converted = convert_settings(settings, raw_rules)?;
    fs::write(
        &path,
        serde_json::to_vec(&converted).context("Encode converted settings")?,
    )
    .context("Write converted settings")?;
    fs::remove_file(&source).context("Remove staged source database")?;
    fs::rename(target, source).context("Promote converted backup database")?;
    Ok(())
}

async fn has_table(connection: &mut SqliteConnection, table: &str) -> Result<bool> {
    let exists: i64 = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM imported.sqlite_schema WHERE type='table' AND name=?)",
    )
    .bind(table)
    .fetch_one(connection)
    .await
    .context("Read backup schema")?;
    Ok(exists != 0)
}

fn convert_settings(mut value: Value, raw_rules: Vec<(String, String)>) -> Result<Value> {
    if !value.is_object() {
        return super::app_error("Backup settings must be an object");
    }
    if let Some(appearance) = value.get_mut("appearance").and_then(Value::as_object_mut) {
        if appearance.get("language").and_then(Value::as_str) == Some("auto") {
            let language = tauri_plugin_os::locale()
                .map(|tag| Language::from_system_locale(&tag))
                .unwrap_or(Language::EnUS);
            appearance.insert("language".into(), json!(language));
        }
    }
    if let Some(shortcuts) = value.get_mut("shortcuts").and_then(Value::as_object_mut) {
        for key in ["openClipboard", "openPreference"] {
            if let Some(binding) = shortcuts.get_mut(key).filter(|binding| binding.is_object()) {
                let keys = if binding.get("enabled").and_then(Value::as_bool) == Some(true) {
                    binding.get("keys").and_then(Value::as_str).unwrap_or("")
                } else {
                    ""
                };
                *binding = json!(keys);
            }
        }
        if let Some(window) = shortcuts.get("window").and_then(Value::as_object) {
            let mut converted = PanelShortcuts::new();
            for (id, binding) in window {
                let enabled = binding.get("enabled").and_then(Value::as_bool);
                let keys = binding
                    .get("keys")
                    .and_then(Value::as_str)
                    .and_then(canonical_panel_chord);
                let keys = if matches!(
                    id.as_str(),
                    "pasteNth"
                        | "preview"
                        | "moveUp"
                        | "moveDown"
                        | "jumpFirst"
                        | "jumpLast"
                        | "pageUp"
                        | "pageDown"
                        | "close"
                ) {
                    None
                } else {
                    keys
                };
                converted.insert(id.clone(), PanelBinding { enabled, keys });
            }
            shortcuts.insert("window".into(), json!(converted));
        }
    }
    let rules: BTreeMap<_, _> = raw_rules
        .into_iter()
        .filter(|(id, _)| !id.is_empty())
        .map(|(id, flags)| {
            let rules: Vec<SourceAppRule> = flags
                .split('+')
                .filter_map(|flag| serde_json::from_value(json!(flag)).ok())
                .collect();
            (id, rules)
        })
        .collect();
    if !value.get("clipboard").is_some_and(Value::is_object) {
        value["clipboard"] = json!({});
    }
    let clipboard = &mut value["clipboard"];
    if let Some(handling) = clipboard
        .pointer("/sensitive/handling")
        .and_then(Value::as_str)
    {
        clipboard["sensitive"] = json!({
            "collectSecrets": handling != "skip",
            "redactSecrets": handling != "show",
        });
    }
    if let Some(density) = clipboard
        .pointer("/display/density")
        .and_then(Value::as_str)
    {
        let (lines, height, files) = match density {
            "compact" => (1, 40, 2),
            "comfortable" => (5, 100, 4),
            _ => (3, 64, 3),
        };
        clipboard["display"] =
            json!({"textMaxLines":lines,"imageMaxHeight":height,"fileMaxCount":files});
    }
    if let Some(enabled) = clipboard
        .pointer("/sounds/copy/enabled")
        .and_then(Value::as_bool)
    {
        clipboard["feedback"] = json!({"copySound":enabled});
    }
    if let Some(clear) = clipboard
        .pointer("/window/clearFiltersOnOpen")
        .and_then(Value::as_bool)
    {
        let filter = if clear { "all" } else { "preserve" };
        clipboard["window"]["selectRangeOnOpen"] = json!(filter);
        clipboard["window"]["selectCategoryOnOpen"] = json!(filter);
        clipboard["window"]["selectGroupOnOpen"] = json!(filter);
        clipboard["search"] = json!({"clearOnHide":clear});
    }
    if !rules.is_empty() {
        clipboard["filters"] = json!({"appRules":rules});
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Write};

    use super::*;
    use crate::backup::{self, BackupContainerMode};

    #[test]
    fn detects_and_decrypts_v2_container_with_the_supplied_password() {
        let payload = b"test ZIP payload";
        let password = "localized-test-password";
        let encrypted = backup::encrypt_payload(payload, password).unwrap();
        let header = json!({
            "salt": BASE64_STANDARD.encode(encrypted.header.kdf.unwrap().salt),
            "nonce": BASE64_STANDARD.encode(encrypted.header.cipher.unwrap().nonce),
        });
        let header = serde_json::to_vec(&header).unwrap();
        let mut container = backup::MAGIC_V2.to_vec();
        container.extend_from_slice(&(header.len() as u32).to_le_bytes());
        container.extend_from_slice(&header);
        container.extend_from_slice(&encrypted.ciphertext);
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(&container).unwrap();
        assert!(matches!(
            backup::inspect_backup_reader(&mut Cursor::new(container)).unwrap(),
            BackupContainerMode::Encrypted
        ));
        assert_eq!(
            backup::read_backup_payload(file.path(), Some(password)).unwrap(),
            (payload.to_vec(), Some(2))
        );
        assert!(backup::read_backup_payload(file.path(), Some("wrong")).is_err());
    }

    #[tokio::test]
    async fn imports_v2_schema_without_replacing_the_live_schema() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join("db")).unwrap();
        fs::create_dir_all(root.path().join("config")).unwrap();
        fs::write(root.path().join("manifest.json"), br#"{"formatVersion":2}"#).unwrap();
        fs::write(root.path().join("config/settings.json"), br#"{
            "appearance":{"language":"uk-UA"},
            "shortcuts":{"openClipboard":{"enabled":false,"keys":"Alt+C"},"window":{"delete":{"enabled":true,"keys":"F8"}}},
            "clipboard":{"sensitive":{"handling":"skip"},"window":{"clearFiltersOnOpen":true}}
        }"#).unwrap();
        let options = SqliteConnectOptions::new()
            .filename(root.path().join("db/clipboard.db"))
            .create_if_missing(true);
        let mut source = SqliteConnection::connect_with(&options).await.unwrap();
        sqlx::raw_sql("
            CREATE TABLE clipboard_groups(id TEXT, name TEXT, created_at TEXT, updated_at TEXT);
            CREATE TABLE clipboard_apps(id TEXT, name TEXT, icon_file TEXT, created_at TEXT, updated_at TEXT);
            CREATE TABLE clipboard_items(id TEXT, kind TEXT, sub_kind TEXT, group_id TEXT, source_app_id TEXT,
                content TEXT, content_hash TEXT, search_text TEXT, summary TEXT, file_types TEXT, size INTEGER,
                width INTEGER, height INTEGER, use_count INTEGER, is_favorite INTEGER, is_pinned INTEGER,
                is_sensitive INTEGER, note TEXT, created_at TEXT, updated_at TEXT);
            CREATE TABLE clipboard_app_permissions(app_id TEXT, mode TEXT, origin TEXT, created_at TEXT, updated_at TEXT);
            INSERT INTO clipboard_groups VALUES ('g', 'Робота', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z');
            INSERT INTO clipboard_apps VALUES ('C:/example.exe', 'Example', NULL, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z');
            INSERT INTO clipboard_items VALUES ('i','text',NULL,'g','C:/example.exe','Привіт','hash','Привіт','Привіт',
                NULL,12,NULL,NULL,2,1,1,0,'Нотатка','2026-01-01T00:00:00Z','2026-01-02T00:00:00Z');
            INSERT INTO clipboard_app_permissions VALUES ('C:/example.exe','blockWake+pastePlain','user',
                '2026-01-01T00:00:00Z','2026-01-01T00:00:00Z');
        ").execute(&mut source).await.unwrap();
        source.close().await.unwrap();

        assert_eq!(backup::validate_extracted_payload(root.path()).unwrap(), 2);
        convert(root.path()).await.unwrap();
        let converted = backup::open_backup_db(&root.path().join("db/clipboard.db"))
            .await
            .unwrap();
        let options = SqliteConnectOptions::new()
            .in_memory(true)
            .foreign_keys(true);
        let live = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(options)
            .await
            .unwrap();
        sqlx::migrate!("./migrations").run(&live).await.unwrap();
        assert_eq!(
            backup::merge_history(&live, &converted)
                .await
                .unwrap()
                .imported_items,
            1
        );
        assert_eq!(
            backup::merge_history(&live, &converted)
                .await
                .unwrap()
                .skipped_items,
            1
        );
        let row: (String, String, String, bool, bool) = sqlx::query_as(
            "SELECT content, note, group_id, is_favorite, is_pinned FROM clipboard_items WHERE id='i'"
        ).fetch_one(&live).await.unwrap();
        assert_eq!(
            row,
            ("Привіт".into(), "Нотатка".into(), "g".into(), true, true)
        );
        let settings: crate::settings::Settings = serde_json::from_value(
            backup::read_json_file(&root.path().join("config/settings.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(settings.appearance.language, Language::UkUA);
        assert_eq!(
            settings.shortcuts.window["delete"].keys.as_deref(),
            Some("f8")
        );
        assert_eq!(settings.shortcuts.open_clipboard, "");
        assert!(!settings.clipboard.sensitive.collect_secrets);
        assert!(settings
            .clipboard
            .filters
            .applies(Some("C:/example.exe"), SourceAppRule::PastePlain));
        crate::settings::validate_settings(&settings).unwrap();
        converted.close().await;
    }
}
