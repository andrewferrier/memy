use core::error::Error;
use rusqlite::Connection;
use std::fs;
use std::path::PathBuf;
use tracing::{debug, info, instrument};
use xdg::BaseDirectories;

use crate::utils;
use crate::utils::db::TablePathsEntry;
use crate::utils::types::NotedCount;
use crate::utils::types::UnixTimestamp;

pub type FasdScore = f64;

fn from_fasd_str(s: &str) -> Result<TablePathsEntry, Box<dyn Error>> {
    let parts: Vec<&str> = s.split('|').collect();
    if parts.len() != 3 {
        return Err(format!("Invalid entry: {s}").into());
    }

    let filename = parts[0].to_owned();
    let score = parts[1]
        .parse::<FasdScore>()
        .map_err(|e| format!("Invalid score: {e}"))?;

    if score < 0.0 {
        return Err(format!("Score cannot be negative: {score}").into());
    }

    let timestamp = parts[2]
        .parse::<UnixTimestamp>()
        .map_err(|e| format!("Invalid timestamp: {e}"))?;

    #[allow(clippy::cast_possible_truncation, reason = "Round is intentional")]
    #[allow(clippy::cast_sign_loss, reason = "Round is intentional")]
    Ok(TablePathsEntry {
        path: filename,
        noted_count: score.round() as NotedCount,
        last_noted_timestamp: timestamp,
    })
}

fn from_whitespace_split_str(s: &str) -> Result<TablePathsEntry, Box<dyn Error>> {
    let trimmed = s.trim();
    let score_end = trimmed
        .find(char::is_whitespace)
        .ok_or_else(|| format!("Invalid entry: {s}"))?;
    let count_str = &trimmed[..score_end];
    let path = trimmed[score_end..].trim_start().to_owned();

    if path.is_empty() {
        return Err(format!("Invalid entry: {s}").into());
    }

    let count = count_str
        .parse::<f64>()
        .map_err(|e| format!("Invalid count: {e}"))?;
    let timestamp = utils::time::get_timestamp_now();

    if count < 0.0 {
        return Err(format!("Count cannot be negative: {count}").into());
    }

    Ok(TablePathsEntry {
        path,
        #[allow(clippy::cast_possible_truncation, reason = "Round is intentional")]
        #[allow(clippy::cast_sign_loss, reason = "Round is intentional")]
        noted_count: count.round() as u64,
        last_noted_timestamp: timestamp,
    })
}

fn parse_state_generic<F>(
    contents: &str,
    line_parser: F,
) -> Result<Vec<TablePathsEntry>, Box<dyn Error>>
where
    F: Fn(&str) -> Result<TablePathsEntry, Box<dyn Error>>,
{
    contents.lines().map(line_parser).collect()
}

fn parse_fasd_state(contents: &str) -> Result<Vec<TablePathsEntry>, Box<dyn Error>> {
    parse_state_generic(contents, from_fasd_str)
}

fn parse_zoxide_state(contents: &str) -> Result<Vec<TablePathsEntry>, Box<dyn Error>> {
    parse_state_generic(contents, from_whitespace_split_str)
}

fn parse_autojump_state(contents: &str) -> Result<Vec<TablePathsEntry>, Box<dyn Error>> {
    parse_state_generic(contents, from_whitespace_split_str)
}

fn insert_into_db(
    conn: &mut Connection,
    entries: Vec<TablePathsEntry>,
) -> Result<(), Box<dyn Error>> {
    let tx = conn.transaction().expect("Cannot start DB transaction");

    for entry in entries {
        #[allow(
            clippy::cast_possible_truncation,
            reason = "We expect this score will always fit in a u64"
        )]
        #[allow(
            clippy::cast_sign_loss,
            reason = "We expect this score will always fit in a u64"
        )]
        tx.execute(
            "INSERT INTO paths (path, noted_count, last_noted_timestamp) VALUES (?1, ?2, ?3)
             ON CONFLICT(path) DO UPDATE SET
             noted_count = noted_count + excluded.noted_count,
             last_noted_timestamp = excluded.last_noted_timestamp",
            rusqlite::params![
                entry.path,
                entry.noted_count.cast_signed(),
                entry.last_noted_timestamp
            ],
        )
        .map_err(|e| format!("Failed to insert or update entry into database: {e}"))?;
        debug!("Imported entry for file {}", entry.path);
    }

    tx.commit().expect("Cannot commit import transaction");

    Ok(())
}

fn process_file<F>(file_path: &str, conn: &mut Connection, parser: F) -> Result<(), Box<dyn Error>>
where
    F: Fn(&str) -> Result<Vec<TablePathsEntry>, Box<dyn Error>>,
{
    info!("Importing from database {file_path}...");

    let contents = fs::read_to_string(file_path)?;
    let entries = parser(&contents)?;

    insert_into_db(conn, entries)?;

    info!("Imported database {file_path}");

    Ok(())
}

#[instrument(level = "trace")]
fn process_fasd_file(file_path: &str, conn: &mut Connection) -> Result<(), Box<dyn Error>> {
    process_file(file_path, conn, parse_fasd_state)
}

#[instrument(level = "trace")]
fn process_autojump_file(file_path: &str, conn: &mut Connection) -> Result<(), Box<dyn Error>> {
    process_file(file_path, conn, parse_autojump_state)
}

fn from_jumper_str(s: &str) -> Result<TablePathsEntry, Box<dyn Error>> {
    let parts: Vec<&str> = s.split('|').collect();
    if parts.len() != 3 {
        return Err(format!("Invalid entry: {s}").into());
    }

    let path = parts[0].to_owned();
    let count = parts[1]
        .parse::<f64>()
        .map_err(|e| format!("Invalid count: {e}"))?;

    if count < 0.0 {
        return Err(format!("Count cannot be negative: {count}").into());
    }

    let timestamp = parts[2]
        .parse::<UnixTimestamp>()
        .map_err(|e| format!("Invalid timestamp: {e}"))?;

    #[allow(clippy::cast_possible_truncation, reason = "Round is intentional")]
    #[allow(clippy::cast_sign_loss, reason = "Round is intentional")]
    Ok(TablePathsEntry {
        path,
        noted_count: count.round() as NotedCount,
        last_noted_timestamp: timestamp,
    })
}

fn parse_jumper_state(contents: &str) -> Result<Vec<TablePathsEntry>, Box<dyn Error>> {
    parse_state_generic(contents, from_jumper_str)
}

#[instrument(level = "trace")]
fn process_jumper_files(conn: &mut Connection) {
    let home_dir = std::env::home_dir();

    let folders_path = std::env::var("__JUMPER_FOLDERS")
        .map(PathBuf::from)
        .ok()
        .or_else(|| home_dir.as_ref().map(|h| h.join(".jfolders")));

    let files_path = std::env::var("__JUMPER_FILES")
        .map(PathBuf::from)
        .ok()
        .or_else(|| home_dir.as_ref().map(|h| h.join(".jfiles")));

    for path in [folders_path, files_path].into_iter().flatten() {
        if path.exists() {
            let Some(path_str) = path.to_str() else {
                continue;
            };
            match process_file(path_str, conn, parse_jumper_state) {
                Ok(()) => info!("Imported jumper state from {path_str}"),
                Err(err) => debug!("Failed to process jumper file {path_str}: {err}"),
            }
        }
    }
}

#[instrument(level = "trace")]
fn process_zoxide_query(conn: &mut Connection) {
    let Ok(output) = std::process::Command::new("zoxide")
        .args(["query", "--list", "--all", "--score"])
        .output()
    else {
        return;
    };

    if !output.status.success() {
        return;
    }

    let Ok(stdout) = String::from_utf8(output.stdout) else {
        return;
    };

    let Ok(entries) = parse_zoxide_state(&stdout) else {
        return;
    };

    let Ok(()) = insert_into_db(conn, entries) else {
        return;
    };

    info!("Imported zoxide state");
}

#[instrument(level = "trace")]
pub fn run_importers(conn: &mut Connection) {
    if let Some(fasd_state_path) = BaseDirectories::new().find_cache_file("fasd")
        && fasd_state_path.exists()
    {
        let fasd_state_path_str = fasd_state_path
            .to_str()
            .expect("Cannot convert PathBuf to str");

        process_fasd_file(fasd_state_path_str, conn).expect("Failed to process fasd state file");
    }

    if let Some(autojump_share_path) =
        BaseDirectories::with_prefix("autojump").find_data_file("autojump.txt")
        && autojump_share_path.exists()
    {
        let autojump_share_path_str = autojump_share_path
            .to_str()
            .expect("Cannot convert PathBuf to str");

        process_autojump_file(autojump_share_path_str, conn)
            .expect("Failed to process autojump state file");
    }

    process_jumper_files(conn);
    process_zoxide_query(conn);
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    #[allow(clippy::float_cmp, reason = "Exact comparisons are desirable here")]
    fn test_parse_fasd_state_valid_input() {
        let input = "file1.txt|10.5|1633036800\nfile2.txt|20.0|1633123200";
        let result = parse_fasd_state(input).expect("Couldn't parse fasd state");

        assert_eq!(result.len(), 2);
        assert_eq!(result[0].path, "file1.txt");
        assert_eq!(result[0].noted_count, 11);
        assert_eq!(result[0].last_noted_timestamp, 1_633_036_800);
        assert_eq!(result[1].path, "file2.txt");
        assert_eq!(result[1].noted_count, 20);
        assert_eq!(result[1].last_noted_timestamp, 1_633_123_200);
    }

    #[test]
    fn test_parse_fasd_state_missing_fields() {
        let input = "file1.txt|10.5";
        let result = parse_fasd_state(input);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_fasd_state_invalid_score() {
        let input = "file1.txt|invalid_score|1633036800";
        let result = parse_fasd_state(input);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_fasd_state_negative_score() {
        let input = "file1.txt|-5|1633036800";
        let result = parse_fasd_state(input);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_fasd_state_invalid_timestamp() {
        let input = "file1.txt|10.5|invalid_timestamp";
        let result = parse_fasd_state(input);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_fasd_state_negative_timestamp() {
        let input = "file1.txt|10.5|-5";
        let result = parse_fasd_state(input).expect("Couldn't parse fasd state");

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].path, "file1.txt");
        assert_eq!(result[0].noted_count, 11);
        assert_eq!(result[0].last_noted_timestamp, -5);
    }

    #[test]
    #[allow(clippy::float_cmp, reason = "Exact comparisons are desirable here")]
    fn test_parse_zoxide_state_valid_input() {
        let input = "   12.0    /home/user/docs\n2.0 /tmp\n0.5 /home/user/.local/share";
        let result = parse_zoxide_state(input).expect("Couldn't parse zoxide state");

        assert_eq!(result.len(), 3);
        assert_eq!(result[0].path, "/home/user/docs");
        assert_eq!(result[0].noted_count, 12);
        assert!(result[0].last_noted_timestamp > 0);
        assert_eq!(result[1].path, "/tmp");
        assert_eq!(result[1].noted_count, 2);
        assert!(result[1].last_noted_timestamp > 0);
        assert_eq!(result[2].path, "/home/user/.local/share");
        assert_eq!(result[2].noted_count, 1);
        assert!(result[2].last_noted_timestamp > 0);
    }

    #[test]
    fn test_parse_zoxide_state_missing_fields() {
        let input = "12.0";
        let result = parse_zoxide_state(input);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_zoxide_state_invalid_count() {
        let input = "invalid_count /home/docs/paperwork";
        let result = parse_zoxide_state(input);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_zoxide_state_negative_count() {
        let input = "-12.0 /home/docs";
        let result = parse_zoxide_state(input);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_zoxide_state_path_with_spaces() {
        let input = "4.0 /home/user/Foo Bar";
        let result = parse_zoxide_state(input).expect("Couldn't parse zoxide state with spaces");

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].path, "/home/user/Foo Bar");
        assert_eq!(result[0].noted_count, 4);
    }

    #[test]
    fn test_parse_zoxide_state_path_with_unicode() {
        let input = "2.0 /home/user/文書";
        let result = parse_zoxide_state(input).expect("Couldn't parse zoxide state with unicode");

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].path, "/home/user/文書");
        assert_eq!(result[0].noted_count, 2);
    }

    #[test]
    fn test_parse_autojump_state_path_with_spaces() {
        let input = "5.0\t/home/user/test dir with spaces";
        let result =
            parse_autojump_state(input).expect("Couldn't parse autojump state with spaces");

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].path, "/home/user/test dir with spaces");
        assert_eq!(result[0].noted_count, 5);
    }

    #[test]
    fn test_parse_autojump_state_path_with_unicode() {
        let input = "3.0\t/home/user/日本語dir";
        let result =
            parse_autojump_state(input).expect("Couldn't parse autojump state with unicode");

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].path, "/home/user/日本語dir");
        assert_eq!(result[0].noted_count, 3);
    }

    #[test]
    fn test_parse_jumper_state_valid_input() {
        let input = "/home/user/projects|0.600000|1780252584\n/home/user/docs|1.900000|1780252589";
        let result = parse_jumper_state(input).expect("Couldn't parse jumper state");

        assert_eq!(result.len(), 2);
        assert_eq!(result[0].path, "/home/user/projects");
        assert_eq!(result[0].noted_count, 1);
        assert_eq!(result[0].last_noted_timestamp, 1_780_252_584);
        assert_eq!(result[1].path, "/home/user/docs");
        assert_eq!(result[1].noted_count, 2);
        assert_eq!(result[1].last_noted_timestamp, 1_780_252_589);
    }

    #[test]
    fn test_parse_jumper_state_missing_fields() {
        let input = "/home/user/projects|1.5";
        let result = parse_jumper_state(input);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_jumper_state_invalid_count() {
        let input = "/home/user/projects|invalid|1780252584";
        let result = parse_jumper_state(input);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_jumper_state_negative_count() {
        let input = "/home/user/projects|-1.5|1780252584";
        let result = parse_jumper_state(input);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_jumper_state_invalid_timestamp() {
        let input = "/home/user/projects|1.5|invalid_timestamp";
        let result = parse_jumper_state(input);

        assert!(result.is_err());
    }

    proptest! {
        #[test]
        fn prop_parse_jumper_str_valid_entry(
            path in "/[a-z/]{1,50}",
            count in 0u64..=10_000u64,
            frac in 0u64..=9u64,
            timestamp in 0i64..=i64::MAX,
        ) {
            let input = format!("{path}|{count}.{frac}00000|{timestamp}");
            let result = from_jumper_str(&input).expect("valid jumper entry should parse");
            prop_assert_eq!(&result.path, &path);
            prop_assert_eq!(result.noted_count, if frac >= 5 { count + 1 } else { count });
            prop_assert_eq!(result.last_noted_timestamp, timestamp);
        }
    }

    proptest! {
        #[test]
        fn prop_parse_fasd_str_valid_entry(
            filename in "[^|\\n\\r]{1,50}",
            score in 0u64..=10_000u64,
            timestamp in 0i64..=i64::MAX,
        ) {
            let input = format!("{filename}|{score}.0|{timestamp}");
            let result = from_fasd_str(&input).expect("valid fasd entry should parse");
            prop_assert_eq!(&result.path, &filename);
            prop_assert_eq!(result.noted_count, score, "count should equal rounded score");
            prop_assert_eq!(result.last_noted_timestamp, timestamp);
        }

        #[test]
        fn prop_parse_whitespace_str_valid_entry(
            count in 0u64..=10_000u64,
            path in "/[a-z/]{1,50}",
        ) {
            let input = format!("{count}.0 {path}");
            let result = from_whitespace_split_str(&input).expect("valid whitespace entry should parse");
            prop_assert_eq!(&result.path, &path);
            prop_assert_eq!(result.noted_count, count, "count should equal rounded score");
            prop_assert!(result.last_noted_timestamp > 0, "timestamp should be positive");
        }

        #[test]
        fn prop_parse_whitespace_str_path_with_spaces(
            count in 0u64..=10_000u64,
            segment1 in "[a-z]{1,20}",
            segment2 in "[a-z]{1,20}",
        ) {
            let path = format!("/home/{segment1} {segment2}");
            let input = format!("{count}.0 {path}");
            let result = from_whitespace_split_str(&input).expect("path with spaces should parse");
            prop_assert_eq!(&result.path, &path);
            prop_assert_eq!(result.noted_count, count, "count should equal rounded score");
            prop_assert!(result.last_noted_timestamp > 0, "timestamp should be positive");
        }
    }
}
