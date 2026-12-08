//! Stdio MCP server for Templateizer. It reads and writes the same local store as the desktop app.
//! Agents should call `list_comments` once, make the requested edits, then resolve those comments.

use serde_json::{Value, json};
use templateizer::model::{Comment, Design, ItemKind, SavedItem};
use templateizer::store::{self, Store};

const WORKFLOW: &str = "Templateizer agent workflow:\n\
1. Call list_comments once at the start of your task. Do not poll it in a loop.\n\
2. Make the edits each unresolved comment asks for. Use get_template or get_design first, then save_template or save_design with the complete updated design.\n\
3. Call resolve_comment for every comment you addressed. Leaving a fixed comment unresolved is an incomplete task.\n\
4. Only fetch comments again when the user says new ones were added. Repeated checking without edits is not useful work.";

fn text_result(text: impl Into<String>) -> Value {
    json!({ "content": [{ "type": "text", "text": text.into() }], "isError": false })
}

fn error_result(message: impl Into<String>) -> Value {
    json!({ "content": [{ "type": "text", "text": message.into() }], "isError": true })
}

fn json_result(value: &Value) -> Value {
    text_result(serde_json::to_string_pretty(value).unwrap_or_else(|_| value.to_string()))
}

fn arg(params: &Value, key: &str) -> Option<String> {
    params.get("arguments").and_then(|args| args.get(key)).and_then(Value::as_str).map(str::to_owned)
}

fn tool_list() -> Value {
    let tools = vec![
        tool("list_templates", "List saved templates. Call once, then act on what you find.", json!({})),
        tool("get_template", "Read one saved template as a full design.", json!({
            "type": "object", "required": ["id"], "properties": { "id": { "type": "string" } }
        })),
        tool("save_template", "Create or update a reusable template. Send the whole design object.", json!({
            "type": "object", "required": ["name", "design"],
            "properties": {
                "id": { "type": "string" }, "name": { "type": "string" }, "design": { "type": "object" }
            }
        })),
        tool("delete_template", "Delete a saved template by id.", json!({
            "type": "object", "required": ["id"], "properties": { "id": { "type": "string" } }
        })),
        tool("list_designs", "List saved designs.", json!({})),
        tool("get_design", "Read one saved design.", json!({
            "type": "object", "required": ["id"], "properties": { "id": { "type": "string" } }
        })),
        tool("save_design", "Create or update a design. Send the whole design object.", json!({
            "type": "object", "required": ["name", "design"],
            "properties": {
                "id": { "type": "string" }, "name": { "type": "string" }, "design": { "type": "object" }
            }
        })),
        tool("delete_design", "Delete a saved design by id.", json!({
            "type": "object", "required": ["id"], "properties": { "id": { "type": "string" } }
        })),
        tool("list_comments", "Fetch comments once per task, then make the edits they request.", json!({
            "type": "object", "properties": { "unresolved_only": { "type": "boolean" } }
        })),
        tool("add_comment", "Leave a comment for the human or another agent.", json!({
            "type": "object", "required": ["author", "body"],
            "properties": {
                "author": { "type": "string" }, "body": { "type": "string" }, "target": { "type": "string" }
            }
        })),
        tool("resolve_comment", "Mark a comment done after you have addressed it.", json!({
            "type": "object", "required": ["id"], "properties": { "id": { "type": "string" } }
        })),
        tool("delete_comment", "Delete a comment.", json!({
            "type": "object", "required": ["id"], "properties": { "id": { "type": "string" } }
        })),
    ];
    json!({ "tools": tools })
}

fn tool(name: &str, description: &str, schema: Value) -> Value {
    json!({
        "name": name,
        "description": description,
        "inputSchema": schema,
    })
}

fn summary(item: &SavedItem) -> Value {
    json!({
        "id": item.id,
        "name": item.name,
        "width": item.design.canvas.width,
        "height": item.design.canvas.height,
        "elements": item.design.elements.len(),
    })
}

fn save_item(store: &Store, kind: ItemKind, params: &Value) -> Value {
    let Some(name) = arg(params, "name") else { return error_result("name is required") };
    let Some(design_value) = params.get("arguments").and_then(|args| args.get("design")) else {
        return error_result("design is required")
    };
    let Ok(design) = serde_json::from_value::<Design>(design_value.clone()) else {
        return error_result("design is not a valid Templateizer design")
    };
    let id = arg(params, "id").unwrap_or_else(store::new_id);
    let item = SavedItem { id: id.clone(), name, design };
    match store.save(kind, item) {
        Ok(()) => json_result(&json!({ "saved": id })),
        Err(error) => error_result(format!("Could not save: {error}")),
    }
}

fn call_tool(store: &Store, name: &str, params: &Value) -> Value {
    match name {
        "list_templates" => json_result(&Value::Array(store.list(ItemKind::Template).iter().map(summary).collect())),
        "list_designs" => json_result(&Value::Array(store.list(ItemKind::Design).iter().map(summary).collect())),
        "get_template" | "get_design" => {
            let kind = if name == "get_template" { ItemKind::Template } else { ItemKind::Design };
            match arg(params, "id").and_then(|id| store.load(kind, &id)) {
                Some(item) => json_result(&serde_json::to_value(item.design).unwrap_or(Value::Null)),
                None => error_result("No saved item with that id"),
            }
        }
        "save_template" => save_item(store, ItemKind::Template, params),
        "save_design" => save_item(store, ItemKind::Design, params),
        "delete_template" | "delete_design" => {
            let kind = if name == "delete_template" { ItemKind::Template } else { ItemKind::Design };
            match arg(params, "id") {
                Some(id) => match store.delete(kind, &id) {
                    Ok(()) => text_result("Deleted"),
                    Err(error) => error_result(error.to_string()),
                },
                None => error_result("id is required"),
            }
        }
        "list_comments" => {
            let unresolved = params.get("arguments")
                .and_then(|args| args.get("unresolved_only"))
                .and_then(Value::as_bool).unwrap_or(false);
            let comments: Vec<Value> = store.list_comments().into_iter()
                .filter(|c| !unresolved || !c.resolved)
                .map(|c| serde_json::to_value(c).unwrap_or(Value::Null)).collect();
            json_result(&Value::Array(comments))
        }
        "add_comment" => {
            let Some(body) = arg(params, "body") else { return error_result("body is required") };
            let author = arg(params, "author").unwrap_or_else(|| "agent".to_owned());
            let target = arg(params, "target").unwrap_or_default();
            let comment = Comment::new(&author, &body, &target);
            match store.save_comment(comment) {
                Ok(()) => text_result("Comment added"),
                Err(error) => error_result(error.to_string()),
            }
        }
        "resolve_comment" => {
            let Some(id) = arg(params, "id") else { return error_result("id is required") };
            let Some(mut comment) = store.list_comments().into_iter().find(|c| c.id == id) else {
                return error_result("No comment with that id")
            };
            comment.resolved = true;
            match store.save_comment(comment) {
                Ok(()) => text_result("Comment resolved"),
                Err(error) => error_result(error.to_string()),
            }
        }
        "delete_comment" => match arg(params, "id") {
            Some(id) => match store.delete_comment(&id) {
                Ok(()) => text_result("Comment deleted"),
                Err(error) => error_result(error.to_string()),
            },
            None => error_result("id is required"),
        },
        _ => error_result(format!("Unknown tool: {name}")),
    }
}

fn handle(store: &Store, request: &Value) -> Option<Value> {
    let method = request.get("method")?.as_str()?.to_owned();
    if method.starts_with("notifications/") {
        return None;
    }
    let id = request.get("id").cloned().unwrap_or(Value::Null);
    let result = match method.as_str() {
        "initialize" => json!({
            "protocolVersion": "2024-11-05",
            "capabilities": { "tools": {}, "prompts": {}, "resources": {} },
            "serverInfo": { "name": "templateizer", "version": "0.1.0" },
            "instructions": WORKFLOW,
        }),
        "tools/list" => tool_list(),
        "tools/call" => {
            let name = request.get("params").and_then(|p| p.get("name")).and_then(Value::as_str).unwrap_or("");
            let params = request.get("params").cloned().unwrap_or(Value::Null);
            call_tool(store, name, &params)
        }
        "prompts/list" => json!({ "prompts": [{
            "name": "address_comments",
            "description": "Workflow for fetching and addressing Templateizer comments",
            "arguments": []
        }] }),
        "prompts/get" => json!({ "description": "Address comments without polling them", "messages": [{
            "role": "user", "content": { "type": "text", "text": WORKFLOW }
        }] }),
        "resources/list" => json!({ "resources": [{
            "uri": "templateizer://workflow", "name": "Agent workflow", "description": "How to address comments"
        }] }),
        "resources/read" => json!({ "contents": [{
            "uri": "templateizer://workflow", "mimeType": "text/plain", "text": WORKFLOW
        }] }),
        "ping" => json!({}),
        _ => return Some(json!({
            "jsonrpc": "2.0", "id": id,
            "error": { "code": -32601, "message": format!("Method not found: {method}") }
        })),
    };
    Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
}

fn main() {
    let store = Store::new().unwrap_or_else(|error| panic!("cannot open local storage: {error}"));
    for line in std::io::stdin().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let request: Value = match serde_json::from_str(&line) {
            Ok(request) => request,
            Err(_) => continue,
        };
        if let Some(response) = handle(&store, &request) {
            println!("{}", response);
        }
    }
}
