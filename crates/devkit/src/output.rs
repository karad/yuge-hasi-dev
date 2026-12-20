use serde_json::{Value, json};
use std::io::{self, Write};
use yuge_hasi_devkit::{Result, failure};

/// Explicit output format; JSON remains the compatibility default.
#[derive(Clone, Copy, PartialEq, clap::ValueEnum)]
pub(crate) enum Format {
    Json,
    Jsonl,
}

/// Emit and flush lifecycle records, preserving staged errors and exit status.
pub(crate) fn run(
    mut writer: impl Write,
    name: &str,
    operation: impl FnOnce() -> Result<Value>,
) -> io::Result<i32> {
    record(
        &mut writer,
        json!({"protocol_version": 1, "type": "started", "operation": name}),
    )?;
    let (terminal, code) = match operation() {
        Ok(result) => (json!({"status": "succeeded", "result": result}), 0),
        Err(error) => {
            eprintln!("Error: {error}");
            (
                json!({"status": "failed", "error": failure::report(&error)["error"]}),
                1,
            )
        }
    };
    let mut terminal = terminal;
    terminal["protocol_version"] = 1.into();
    terminal["type"] = "finished".into();
    record(&mut writer, terminal)?;
    Ok(code)
}

fn record(writer: &mut impl Write, value: Value) -> io::Result<()> {
    serde_json::to_writer(&mut *writer, &value)?;
    writer.write_all(b"\n")?;
    writer.flush()
}
