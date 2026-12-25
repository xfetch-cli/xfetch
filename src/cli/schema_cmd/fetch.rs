use serde_json::{Value, json};

pub(super) fn fetch_schema() -> Value {
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$id": "https://xfetch-cli.github.io/web/schemas/fetch.json",
        "title": "xfetch fetch output",
        "type": "object",
        "properties": {
            "schema_version": { "type": "integer", "const": 1 },
            "name": { "type": "string", "const": "xfetch" },
            "version": { "type": "string" },
            "os": { "type": "string" },
            "kernel": { "type": "string" },
            "hostname": { "type": "string" },
            "user": { "type": "string" },
            "shell": { "type": "string" },
            "terminal": { "type": "string" },
            "desktop": { "type": "string" },
            "cpu": { "type": "string" },
            "cpu_temperature": { "type": "string" },
            "cpu_power": { "type": "string" },
            "gpu": { "type": "array", "items": { "type": "string" } },
            "memory": { "type": "string" },
            "swap": { "type": "string" },
            "disks": { "type": "array", "items": { "type": "string" } },
            "disk_health": { "type": "string" },
            "disk_io": { "type": "string" },
            "disk_inodes": { "type": "string" },
            "battery": { "type": "string" },
            "uptime": { "type": "string" },
            "packages": { "type": "string" },
            "packages_breakdown": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "manager": { "type": "string" },
                        "count": { "type": "string" }
                    },
                    "required": ["manager", "count"]
                }
            },
            "datetime": { "type": "string" },
            "local_ip": { "type": "string" },
            "local_ip_v6": { "type": "string" },
            "public_ip": { "type": "string" },
            "network_interfaces": { "type": "string" },
            "dns_servers": { "type": "string" },
            "wifi": { "type": "string" },
            "plugins": {
                "type": "object",
                "additionalProperties": {
                    "type": "array",
                    "items": { "type": "string" }
                }
            },
            "benchmark": {
                "type": "array",
                "items": { "type": "string" }
            }
        },
        "required": [
            "schema_version", "name", "version", "os", "kernel", "hostname",
            "user", "shell", "terminal", "desktop", "cpu", "gpu", "memory",
            "swap", "disks", "battery", "uptime", "packages",
            "packages_breakdown", "datetime", "local_ip", "local_ip_v6",
            "public_ip", "network_interfaces", "plugins"
        ]
    })
}
