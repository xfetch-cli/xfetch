use crate::cli::Cli;
use crate::config::load_config_file;
use crate::error::XFetchError;
use crate::info::Info;
use crate::ui;
use crate::ui::nodes::RenderNode;
use serde::Serialize;
use std::collections::BTreeMap;
use std::io::{self, Write};

use super::config::share_config;

const SCHEMA_VERSION: u32 = 1;

#[derive(Serialize)]
struct ShareJson {
    schema_version: u32,
    values: BTreeMap<String, String>,
}

pub(crate) fn run(cli: &Cli) -> Result<(), XFetchError> {
    match render(cli) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        Err(error) => Err(XFetchError::Fatal(error.to_string())),
    }
}

fn render(cli: &Cli) -> io::Result<()> {
    let config = share_config(load_config_file(cli.config.clone()));
    let (info, _) = Info::with_config(&config, false);
    let nodes = crate::ui::nodes::prepare_render_tree(&info, &config.modules, &config);

    let mut output = io::stdout().lock();
    if cli.json {
        let report = ShareJson {
            schema_version: SCHEMA_VERSION,
            values: plain_values(&nodes),
        };
        let text = serde_json::to_string_pretty(&report).map_err(io::Error::other)?;
        return writeln!(output, "{text}");
    }

    for line in ui::render_plain(&nodes, &config) {
        writeln!(output, "{}", console::strip_ansi_codes(&line))?;
    }
    Ok(())
}

fn plain_values(nodes: &[RenderNode]) -> BTreeMap<String, String> {
    let mut values = BTreeMap::new();
    collect_values(nodes, &mut values);
    values
}

fn collect_values(nodes: &[RenderNode], values: &mut BTreeMap<String, String>) {
    for node in nodes {
        match node {
            RenderNode::Line { key, value, .. } => {
                values.insert(key.clone(), console::strip_ansi_codes(value).to_string());
            }
            RenderNode::Group { children, .. } => collect_values(children, values),
        }
    }
}
