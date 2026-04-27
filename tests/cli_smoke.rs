use std::path::PathBuf;

use predicates::str::contains;

fn locasta_cmd() -> assert_cmd::Command {
    assert_cmd::Command::cargo_bin("locasta").expect("binary should build for tests")
}

fn test_db_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "locasta_cli_test_{}_{}_{}.db",
        name,
        std::process::id(),
        uuid::Uuid::new_v4().simple()
    ))
}

#[test]
fn cli_crud_and_search_flow() {
    let db = test_db_path("crud");

    locasta_cmd()
        .arg("--db")
        .arg(&db)
        .arg("add")
        .arg("Write report")
        .arg("--at")
        .arg("Desk")
        .arg("--note")
        .arg("follow up with finance")
        .assert()
        .success()
        .stdout(contains("Captured"));

    locasta_cmd()
        .arg("--db")
        .arg(&db)
        .arg("list")
        .arg("--format")
        .arg("json")
        .assert()
        .success()
        .stdout(contains("\"activity\": \"Write report\""));

    locasta_cmd()
        .arg("--db")
        .arg(&db)
        .arg("search")
        .arg("fupfin")
        .arg("--format")
        .arg("json")
        .assert()
        .success()
        .stdout(contains("\"notes\": \"follow up with finance\""));

    let list_output = locasta_cmd()
        .arg("--db")
        .arg(&db)
        .arg("list")
        .arg("--format")
        .arg("json")
        .output()
        .expect("list should run");
    assert!(list_output.status.success());
    let text = String::from_utf8_lossy(&list_output.stdout);
    let parsed: serde_json::Value = serde_json::from_str(&text).expect("list json should parse");
    let full_id = parsed
        .as_array()
        .and_then(|arr| arr.first())
        .and_then(|entry| entry.get("id"))
        .and_then(|v| v.as_str())
        .expect("list json should include first id");
    let short_id = full_id.chars().filter(|c| *c != '-').take(8).collect::<String>();

    locasta_cmd()
        .arg("--db")
        .arg(&db)
        .arg("show")
        .arg(&short_id)
        .assert()
        .success()
        .stdout(contains("Note: follow up with finance"));

    locasta_cmd()
        .arg("--db")
        .arg(&db)
        .arg("delete")
        .arg(&short_id)
        .assert()
        .success()
        .stdout(contains("Entry removed."));

    locasta_cmd()
        .arg("--db")
        .arg(&db)
        .arg("list")
        .assert()
        .success()
        .stdout(contains("No entries yet."));

    let _ = std::fs::remove_file(db);
}

#[test]
fn self_check_without_release_fails_with_guidance() {
    let output = locasta_cmd()
        .arg("self")
        .arg("check")
        .output()
        .expect("self check should run");
    let out = String::from_utf8_lossy(&output.stdout);
    let err = String::from_utf8_lossy(&output.stderr);

    if output.status.success() {
        assert!(
            out.contains("You are on the latest published release.")
                || out.contains("A newer release is available:")
                || out.contains("This binary is newer than the latest GitHub release"),
            "unexpected success output: {}",
            out
        );
    } else {
        assert!(
            err.contains("No published GitHub Release"),
            "unexpected failure stderr: {}",
            err
        );
    }
}

#[test]
fn import_json_replace_restores_export() {
    let db = test_db_path("import");
    let backup = std::env::temp_dir().join(format!(
        "locasta_cli_import_{}_{}.json",
        std::process::id(),
        uuid::Uuid::new_v4().simple()
    ));

    locasta_cmd()
        .arg("--db")
        .arg(&db)
        .arg("add")
        .arg("Draft plan")
        .arg("--at")
        .arg("Home")
        .arg("--note")
        .arg("first copy")
        .assert()
        .success();

    let exported = locasta_cmd()
        .arg("--db")
        .arg(&db)
        .arg("export")
        .output()
        .expect("export should run");
    assert!(exported.status.success());
    std::fs::write(&backup, &exported.stdout).expect("should write backup json");

    locasta_cmd()
        .arg("--db")
        .arg(&db)
        .arg("delete")
        .arg(
            &{
                let list = locasta_cmd()
                    .arg("--db")
                    .arg(&db)
                    .arg("list")
                    .arg("--format")
                    .arg("json")
                    .output()
                    .expect("list should run");
                let parsed: serde_json::Value =
                    serde_json::from_slice(&list.stdout).expect("list json should parse");
                parsed
                    .as_array()
                    .and_then(|arr| arr.first())
                    .and_then(|e| e.get("id"))
                    .and_then(|id| id.as_str())
                    .map(|id| id.chars().filter(|c| *c != '-').take(8).collect::<String>())
                    .expect("id should exist")
            },
        )
        .assert()
        .success();

    locasta_cmd()
        .arg("--db")
        .arg(&db)
        .arg("import")
        .arg(&backup)
        .arg("--replace")
        .assert()
        .success()
        .stdout(contains("Imported 1 entry."));

    locasta_cmd()
        .arg("--db")
        .arg(&db)
        .arg("search")
        .arg("first copy")
        .arg("--format")
        .arg("json")
        .assert()
        .success()
        .stdout(contains("\"activity\": \"Draft plan\""));

    let _ = std::fs::remove_file(db);
    let _ = std::fs::remove_file(backup);
}
