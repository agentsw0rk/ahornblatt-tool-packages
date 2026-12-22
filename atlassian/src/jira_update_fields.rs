// Code body of the tool jira_update_fields (tool ABI v2); helpers are in shared.rs.
// Only fields that config.allowed_fields lists are set; without that setting the tool refuses.
let key = match issue_key(&args)? {
    Ok(key) => key,
    Err(message) => return Ok(message),
};
let Some(fields) = args["fields"].as_object() else {
    return Ok("missing field 'fields' (object of field id to value)".to_owned());
};
if fields.is_empty() {
    return Ok("fields is empty: nothing to update".to_owned());
}
if fields.len() > 20 {
    return Ok(format!("too many fields: {} (at most 20)", fields.len()));
}
let Some(allowed) = config_list("allowed_fields")? else {
    return Ok("jira_update_fields is not enabled: config.allowed_fields is not set".to_owned());
};
for (name, value) in fields {
    let name = name.trim();
    if ["status", "assignee", "reporter", "project", "issuetype"].contains(&name) {
        return Ok(format!(
            "field '{name}' cannot be set with jira_update_fields (use the dedicated tools)"
        ));
    }
    if !allowed.iter().any(|field| field == name) {
        return Ok(format!(
            "field '{name}' is not allowed for this agent (allowed: {})",
            allowed.join(", ")
        ));
    }
    let simple = value.is_string() || value.is_number() || value.is_boolean();
    let strings = value.as_array().is_some_and(|items| items.iter().all(|item| item.is_string()));
    if !simple && !strings {
        return Ok(format!(
            "field '{name}': the value must be a string, number, boolean or a list of strings"
        ));
    }
}
let mut set = serde_json::Map::new();
for (name, value) in fields {
    set.insert(name.trim().to_owned(), value.clone());
}
let body = serde_json::json!({ "fields": set });
if body.to_string().len() > 16384 {
    return Ok("fields are too large (at most 16 KiB)".to_owned());
}
Ok(call("PUT", &format!("/rest/api/3/issue/{key}"), &[], Some(body))?.text())
