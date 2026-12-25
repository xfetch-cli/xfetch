use super::output::CommandDescription;

pub(super) fn parse_description(name: &str, output: &[u8]) -> Result<CommandDescription, String> {
    let value: serde_json::Value = serde_json::from_slice(output)
        .map_err(|err| format!("Command '{name}' returned invalid describe JSON: {err}"))?;
    Ok(CommandDescription {
        name: value
            .get("name")
            .and_then(|value| value.as_str())
            .unwrap_or(name)
            .to_string(),
        version: value
            .get("version")
            .and_then(|value| value.as_str())
            .unwrap_or_default()
            .to_string(),
        description: value
            .get("description")
            .and_then(|value| value.as_str())
            .unwrap_or_default()
            .to_string(),
        usage: value
            .get("usage")
            .and_then(|value| value.as_str())
            .unwrap_or_default()
            .to_string(),
    })
}
