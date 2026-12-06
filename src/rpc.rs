use std::{collections::HashMap, path::Path};

use anyhow::anyhow;
use cln_plugin::Plugin;
use serde_json::json;
use tokio::fs;

use crate::{CLNADDRESS_USERS_FILENAME, PluginState, structs::UserMetadata};

pub async fn user_add(
    plugin: Plugin<PluginState>,
    args: serde_json::Value,
) -> Result<serde_json::Value, anyhow::Error> {
    let result;
    let user;
    let metadata;
    let users_clone;
    {
        let mut users = plugin.state().users.lock();
        (user, metadata) = parse_user_add_args(&args)?;
        result = users.insert(user.clone(), metadata.clone());
        users_clone = users.clone();
    }
    save_users(&plugin.state().plugin_dir, users_clone).await?;
    let mut mode = if let Some(_res) = result {
        json!({"mode":"updated"})
    } else {
        json!({"mode":"added"})
    };

    mode.as_object_mut()
        .unwrap()
        .extend(json!({"user":user}).as_object().unwrap().clone());
    mode.as_object_mut()
        .unwrap()
        .extend(json!(metadata).as_object().unwrap().clone());

    Ok(mode)
}

pub fn parse_user_add_args(
    args: &serde_json::Value,
) -> Result<(String, UserMetadata), anyhow::Error> {
    let (user, metadata) = match args {
        serde_json::Value::String(s) => (
            s.clone(),
            UserMetadata {
                is_email: None,
                description: None,
            },
        ),
        serde_json::Value::Number(n) => (
            n.to_string(),
            UserMetadata {
                is_email: None,
                description: None,
            },
        ),
        serde_json::Value::Array(values) => {
            if values.is_empty() {
                return Err(anyhow!("Empty array input"));
            }

            let user_val = values.first().ok_or_else(|| anyhow!("Empty array input"))?;
            let user_string = match user_val {
                serde_json::Value::Number(number) => number.to_string(),
                serde_json::Value::String(s) => s.to_owned(),
                _ => return Err(anyhow!("Array user element has invalid type")),
            };

            let is_email_val = values.get(1);
            log::debug!("{is_email_val:?}");
            let is_email = if let Some(val) = is_email_val {
                match val {
                    serde_json::Value::Bool(b) => Some(*b),
                    serde_json::Value::String(s) => Some(s.parse()?),
                    _ => return Err(anyhow!("`is_email` has invalid type")),
                }
            } else {
                None
            };
            let description_val = values.get(2);
            let description = if let Some(desc) = description_val {
                match desc {
                    serde_json::Value::Number(number) => Some(number.to_string()),
                    serde_json::Value::String(s) => Some(s.to_owned()),
                    _ => return Err(anyhow!("`description` has invalid type")),
                }
            } else {
                None
            };

            (
                user_string,
                UserMetadata {
                    is_email,
                    description,
                },
            )
        }
        serde_json::Value::Object(map) => {
            let is_email_val = map.get("is_email");
            let is_email = if let Some(val) = is_email_val {
                match val {
                    serde_json::Value::Bool(b) => Some(*b),
                    serde_json::Value::String(s) => Some(s.parse()?),
                    _ => return Err(anyhow!("`is_email` has invalid type")),
                }
            } else {
                None
            };
            let description_val = map.get("description");
            let description = if let Some(desc) = description_val {
                match desc {
                    serde_json::Value::Number(number) => Some(number.to_string()),
                    serde_json::Value::String(s) => Some(s.to_owned()),
                    _ => return Err(anyhow!("`description` has invalid type")),
                }
            } else {
                None
            };

            let user_val = map
                .get("user")
                .ok_or_else(|| anyhow!("`user` field not found in object"))?;
            let user_string = match user_val {
                serde_json::Value::Number(number) => number.to_string(),
                serde_json::Value::String(s) => s.to_owned(),
                _ => return Err(anyhow!("`user` field has invalid type")),
            };

            (
                user_string,
                UserMetadata {
                    is_email,
                    description,
                },
            )
        }
        _ => return Err(anyhow!("Not a valid input type")),
    };

    validate_username(&user)?;
    Ok((user, metadata))
}

fn validate_username(user: &str) -> Result<(), anyhow::Error> {
    if user.is_empty() || user == "." || user == ".." {
        return Err(anyhow!("Invalid username: `{user}`"));
    }
    if !user
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '+'))
    {
        return Err(anyhow!(
            "Invalid username `{user}`: only ASCII letters, digits, `-`, `_`, `.`, and `+` are allowed"
        ));
    }
    Ok(())
}

pub async fn user_del(
    plugin: Plugin<PluginState>,
    args: serde_json::Value,
) -> Result<serde_json::Value, anyhow::Error> {
    let result;
    let user;
    let users_clone;
    {
        let mut users = plugin.state().users.lock();
        user = match args {
            serde_json::Value::String(s) => s,
            serde_json::Value::Array(values) => {
                let user_val = values.first().ok_or_else(|| anyhow!("Empty array input"))?;
                match user_val {
                    serde_json::Value::Number(number) => number.to_string(),
                    serde_json::Value::String(s) => s.to_owned(),
                    _ => return Err(anyhow!("Array user element has invalid type")),
                }
            }
            serde_json::Value::Object(map) => {
                let user_val = map
                    .get("user")
                    .ok_or_else(|| anyhow!("`user` field not found in object"))?;
                match user_val {
                    serde_json::Value::Number(number) => number.to_string(),
                    serde_json::Value::String(s) => s.to_owned(),
                    _ => return Err(anyhow!("`user` field has invalid type")),
                }
            }
            serde_json::Value::Number(n) => n.to_string(),
            _ => return Err(anyhow!("Not a valid input type")),
        };
        result = users.remove(&user);
        users_clone = users.clone();
    }
    if let Some(res) = result {
        save_users(&plugin.state().plugin_dir, users_clone).await?;
        let mut mode = json!({"mode":"deleted"});

        mode.as_object_mut()
            .unwrap()
            .extend(json!({"user":user}).as_object().unwrap().clone());
        mode.as_object_mut()
            .unwrap()
            .extend(json!(res).as_object().unwrap().clone());

        Ok(mode)
    } else {
        Err(anyhow!("User not found"))
    }
}

pub async fn user_list(
    plugin: Plugin<PluginState>,
    args: serde_json::Value,
) -> Result<serde_json::Value, anyhow::Error> {
    let mut users = plugin.state().users.lock().clone();
    let user = match args {
        serde_json::Value::String(s) => Some(s),
        serde_json::Value::Array(values) => {
            if values.is_empty() {
                None
            } else {
                let user_val = values.first().ok_or_else(|| anyhow!("Empty array input"))?;
                match user_val {
                    serde_json::Value::Number(number) => Some(number.to_string()),
                    serde_json::Value::String(s) => Some(s.to_owned()),
                    _ => return Err(anyhow!("Array user element has invalid type")),
                }
            }
        }
        serde_json::Value::Object(map) => match map.get("user") {
            None | Some(serde_json::Value::Null) => None,
            Some(serde_json::Value::Number(number)) => Some(number.to_string()),
            Some(serde_json::Value::String(s)) => Some(s.to_owned()),
            Some(_) => return Err(anyhow!("`user` field has invalid type")),
        },
        serde_json::Value::Number(n) => Some(n.to_string()),
        serde_json::Value::Null => None,
        _ => return Err(anyhow!("Not a valid input type")),
    };

    if let Some(usr) = user {
        users.retain(|u, _v| u.eq(&usr));
        if users.is_empty() {
            return Err(anyhow!("User `{usr}` not found!"));
        }
    }

    let array: Vec<serde_json::Value> = users
        .into_iter()
        .map(|(key, data)| {
            let data_value = serde_json::to_value(&data).unwrap_or(serde_json::Value::Null);
            if let serde_json::Value::Object(mut map) = data_value {
                map.insert("user".to_string(), serde_json::Value::String(key));
                serde_json::Value::Object(map)
            } else {
                json!({
                    "user": key
                })
            }
        })
        .collect();

    Ok(serde_json::Value::Array(array))
}

pub async fn save_users(
    path: &Path,
    users: HashMap<String, UserMetadata>,
) -> Result<(), anyhow::Error> {
    let serialized = serde_json::to_string(&users)?;
    fs::write(
        path.join(format!("{CLNADDRESS_USERS_FILENAME}.tmp")),
        serialized,
    )
    .await?;
    fs::rename(
        path.join(format!("{CLNADDRESS_USERS_FILENAME}.tmp")),
        path.join(CLNADDRESS_USERS_FILENAME),
    )
    .await?;
    Ok(())
}
