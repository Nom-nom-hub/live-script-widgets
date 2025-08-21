use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use std::collections::HashMap;
use tauri::State;
use tokio::sync::RwLock;
use std::fs;
use std::path::Path;
use std::io::Write;
use chrono::{DateTime, Utc};

#[derive(Serialize, Deserialize, Clone)]
struct Widget {
  id: i32,
  title: String,
  script: String,
  x: f64,
  y: f64,
  width: f64,
  height: f64,
}

#[derive(Serialize, Deserialize, Clone)]
struct WidgetPackage {
  id: Option<i32>,
  name: String,
  description: String,
  version: String,
  author: String,
  repository_url: String,
  script_url: String,
  icon_url: Option<String>,
  permissions: WidgetPermissions,
  tags: Vec<String>,
  installed: bool,
  installed_version: Option<String>,
}

#[derive(Serialize, Deserialize, Clone)]
struct WidgetSubmission {
  id: Option<i32>,
  package_name: String,
  repository_url: String,
  submitter_email: String,
  submitter_name: String,
  description: String,
  tags: Vec<String>,
  permissions: WidgetPermissions,
  submitted_at: DateTime<Utc>,
  status: SubmissionStatus,
  reviewer_notes: Option<String>,
  reviewed_at: Option<DateTime<Utc>>,
  reviewed_by: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
enum SubmissionStatus {
  Pending,
  Approved,
  Rejected,
  NeedsRevision,
}

#[derive(Serialize, Deserialize, Clone)]
struct WidgetPackageMetadata {
  name: String,
  description: String,
  version: String,
  author: String,
  permissions: WidgetPermissions,
  tags: Vec<String>,
}

struct WidgetRuntime {
  context: quick_js::Context,
  permissions: WidgetPermissions,
}

#[derive(Serialize, Deserialize, Clone)]
struct WidgetPermissions {
  allow_http: bool,
  allow_filesystem: bool,
  allow_network: bool,
}

impl Default for WidgetPermissions {
  fn default() -> Self {
    WidgetPermissions {
      allow_http: false,
      allow_filesystem: false,
      allow_network: false,
    }
  }
}

struct AppState {
  db: Mutex<rusqlite::Connection>,
  widget_runtimes: RwLock<HashMap<i32, WidgetRuntime>>,
}

async fn get_or_create_widget_runtime(
  state: &State<AppState>,
  widget_id: i32,
) -> Result<tokio::sync::RwLockWriteGuard<'_, HashMap<i32, WidgetRuntime>>, String> {
  let mut runtimes = state.widget_runtimes.write().await;

  if !runtimes.contains_key(&widget_id) {
    // Create a new sandboxed runtime for this widget
    let context = quick_js::Context::new().expect("Failed to create JS runtime");

    // Initialize with default permissions
    let permissions = WidgetPermissions::default();

    // Create advanced widget API with rich functionality
    let widget_api = format!(r#"
      var widget = {{
        // Basic functionality
        setText: function(text) {{
          return text;
        }},
        setHTML: function(html) {{
          return html;
        }},
        setSize: function(width, height) {{
          return {{ width: width, height: height }};
        }},
        setPosition: function(x, y) {{
          return {{ x: x, y: y }};
        }},

        // Event system
        on: function(event, ...args) {{
          if (event === "timer") {{
            const [interval, callback] = args;
            return setInterval(callback, interval);
          }} else if (event === "click") {{
            const [callback] = args;
            return __addEventListener("click", callback);
          }}
        }},
        off: function(eventId) {{
          clearInterval(eventId);
          return __removeEventListener(eventId);
        }},

        // Data persistence
        store: function(key, value) {{
          return __storeData("{widget_id}", key, JSON.stringify(value));
        }},
        retrieve: function(key) {{
          const data = __retrieveData("{widget_id}", key);
          return data ? JSON.parse(data) : null;
        }},
        remove: function(key) {{
          return __removeData("{widget_id}", key);
        }},
        listKeys: function() {{
          return __listKeys("{widget_id}");
        }},

        // Cross-widget communication
        broadcast: function(channel, data) {{
          return __broadcastMessage("{widget_id}", channel, JSON.stringify(data));
        }},
        subscribe: function(channel, callback) {{
          return __subscribeChannel("{widget_id}", channel, callback);
        }},
        unsubscribe: function(subscriptionId) {{
          return __unsubscribeChannel(subscriptionId);
        }},

        // Rich media support
        loadImage: function(url) {{
          if (!widget.permissions.allow_http) {{
            throw new Error("HTTP requests are not allowed for this widget");
          }}
          return __loadImage(url);
        }},
        playSound: function(url) {{
          if (!widget.permissions.allow_http) {{
            throw new Error("HTTP requests are not allowed for this widget");
          }}
          return __playSound(url);
        }},

        // Background tasks
        startBackgroundTask: function(name, interval, callback) {{
          return __startBackgroundTask("{widget_id}", name, interval, callback);
        }},
        stopBackgroundTask: function(taskId) {{
          return __stopBackgroundTask(taskId);
        }},

        // System information
        log: function(msg) {{
          console.log(msg);
        }},
        getCPUUsage: function() {{
          return __getSystemInfo().cpu_usage;
        }},
        getMemoryUsage: function() {{
          return __getSystemInfo().memory_usage_percent;
        }},
        getSystemInfo: function() {{
          return __getSystemInfo();
        }},

        // Network capabilities
        fetch: function(url) {{
          if (!widget.permissions.allow_http) {{
            throw new Error("HTTP requests are not allowed for this widget");
          }}
          return __httpFetch(url);
        }},
        readRSS: function(url) {{
          if (!widget.permissions.allow_network) {{
            throw new Error("Network access is not allowed for this widget");
          }}
          return __rssReader(url);
        }},
        websocket: function(url, callbacks) {{
          if (!widget.permissions.allow_network) {{
            throw new Error("Network access is not allowed for this widget");
          }}
          return __createWebSocket(url, callbacks);
        }},

        // File system (with restrictions)
        readFile: function(path) {{
          if (!widget.permissions.allow_filesystem) {{
            throw new Error("File system access is not allowed for this widget");
          }}
          return __readFile(path);
        }},
        writeFile: function(path, content) {{
          if (!widget.permissions.allow_filesystem) {{
            throw new Error("File system access is not allowed for this widget");
          }}
          return __writeFile(path, content);
        }},
        listDir: function(path) {{
          if (!widget.permissions.allow_filesystem) {{
            throw new Error("File system access is not allowed for this widget");
          }}
          return __listDir(path);
        }},

        // Widget metadata
        getId: function() {{
          return {widget_id};
        }},
        getName: function() {{
          return __getWidgetInfo("{widget_id}").name;
        }},
        getVersion: function() {{
          return __getWidgetInfo("{widget_id}").version;
        }},
        getAuthor: function() {{
          return __getWidgetInfo("{widget_id}").author;
        }},

        // Permissions info
        permissions: {{
          allow_http: {allow_http},
          allow_filesystem: {allow_filesystem},
          allow_network: {allow_network}
        }}
      }};
    "#, widget_id = widget_id,
       allow_http = permissions.allow_http,
       allow_filesystem = permissions.allow_filesystem,
       allow_network = permissions.allow_network);

    context.eval(widget_api).map_err(|e| e.to_string())?;

    let runtime = WidgetRuntime {
      context,
      permissions,
    };

    runtimes.insert(widget_id, runtime);
  }

  Ok(runtimes)
}

#[tauri::command]
async fn execute_script(
  state: State<AppState>,
  widget_id: i32,
  script: String,
) -> Result<String, String> {
  let runtimes = get_or_create_widget_runtime(&state, widget_id).await?;

  if let Some(runtime) = runtimes.get(&widget_id) {
    // Execute the user script in the isolated context
    match runtime.context.eval(&script) {
      Ok(result) => Ok(format!("{:?}", result)),
      Err(e) => Err(e.to_string()),
    }
  } else {
    Err("Widget runtime not found".to_string())
  }
}

#[tauri::command]
async fn create_widget_runtime(
  state: State<AppState>,
  widget_id: i32,
  permissions: Option<WidgetPermissions>,
) -> Result<(), String> {
  let mut runtimes = state.widget_runtimes.write().await;

  let context = quick_js::Context::new().expect("Failed to create JS runtime");
  let permissions = permissions.unwrap_or_default();

  // Initialize secure widget API
  let widget_api = format!(r#"
    var widget = {{
      setText: function(text) {{ return text; }},
      on: function(event, ...args) {{
        if (event === "timer") {{
          const [interval, callback] = args;
          setInterval(callback, interval);
        }}
      }},
      log: function(msg) {{ console.log(msg); }},
      getCPUUsage: function() {{ return __getSystemInfo().cpu_usage; }},
      getMemoryUsage: function() {{ return __getSystemInfo().memory_usage_percent; }},
      permissions: {{
        allow_http: {allow_http},
        allow_filesystem: {allow_filesystem},
        allow_network: {allow_network}
      }},
      fetch: function(url) {{
        if (!widget.permissions.allow_http) {{
          throw new Error("HTTP requests are not allowed for this widget");
        }}
        return __httpFetch(url);
      }},
      readRSS: function(url) {{
        if (!widget.permissions.allow_network) {{
          throw new Error("Network access is not allowed for this widget");
        }}
        return __rssReader(url);
      }}
    }};
  "#, allow_http = permissions.allow_http,
      allow_filesystem = permissions.allow_filesystem,
      allow_network = permissions.allow_network);

  context.eval(&widget_api).map_err(|e| e.to_string())?;

  let runtime = WidgetRuntime {
    context,
    permissions,
  };

  runtimes.insert(widget_id, runtime);
  Ok(())
}

#[tauri::command]
async fn remove_widget_runtime(
  state: State<AppState>,
  widget_id: i32,
) -> Result<(), String> {
  let mut runtimes = state.widget_runtimes.write().await;
  runtimes.remove(&widget_id);
  Ok(())
}

#[tauri::command]
fn load_widgets(state: State<AppState>) -> Result<Vec<Widget>, String> {
  let conn = state.db.lock().unwrap();

  let mut stmt = conn.prepare("SELECT id, title, script, x, y, width, height FROM widgets")
    .map_err(|e| e.to_string())?;

  let widgets = stmt.query_map([], |row| {
    Ok(Widget {
      id: row.get(0)?,
      title: row.get(1)?,
      script: row.get(2)?,
      x: row.get(3)?,
      y: row.get(4)?,
      width: row.get(5)?,
      height: row.get(6)?,
    })
  })
  .map_err(|e| e.to_string())?
  .collect::<Result<Vec<_>, _>>()
  .map_err(|e| e.to_string())?;

  Ok(widgets)
}

#[tauri::command]
fn save_widget(state: State<AppState>, widget: Widget) -> Result<(), String> {
  let conn = state.db.lock().unwrap();

  conn.execute(
    "INSERT OR REPLACE INTO widgets (id, title, script, x, y, width, height) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
    [widget.id, &widget.title, &widget.script, widget.x, widget.y, widget.width, widget.height],
  ).map_err(|e| e.to_string())?;

  Ok(())
}

#[tauri::command]
async fn create_widget(
  state: State<AppState>,
  title: String,
  script: String,
  permissions: Option<WidgetPermissions>,
) -> Result<i32, String> {
  let conn = state.db.lock().unwrap();

  // Get the next available ID
  let next_id: i32 = conn.query_row(
    "SELECT COALESCE(MAX(id), 0) + 1 FROM widgets",
    [],
    |row| row.get(0),
  ).map_err(|e| e.to_string())?;

  let widget = Widget {
    id: next_id,
    title,
    script,
    x: 100.0,
    y: 100.0,
    width: 200.0,
    height: 150.0,
  };

  conn.execute(
    "INSERT INTO widgets (id, title, script, x, y, width, height) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
    [widget.id, &widget.title, &widget.script, widget.x, widget.y, widget.width, widget.height],
  ).map_err(|e| e.to_string())?;

  // Create widget runtime with permissions
  create_widget_runtime(state, widget.id, permissions).await?;

  Ok(next_id)
}

#[tauri::command]
async fn delete_widget(state: State<AppState>, widget_id: i32) -> Result<(), String> {
  let conn = state.db.lock().unwrap();

  conn.execute("DELETE FROM widgets WHERE id = ?1", [widget_id])
    .map_err(|e| e.to_string())?;

  // Remove widget runtime
  remove_widget_runtime(state, widget_id).await?;

  Ok(())
}

// Advanced Widget API Commands

#[tauri::command]
fn store_widget_data(widget_id: i32, key: String, value: String) -> Result<(), String> {
  // Store widget data in a simple file-based approach
  // In a production app, you'd want a more robust storage solution
  let storage_dir = format!("widget_data/{}", widget_id);
  std::fs::create_dir_all(&storage_dir).map_err(|e| e.to_string())?;

  let file_path = format!("{}/{}.json", storage_dir, key);
  std::fs::write(&file_path, value).map_err(|e| e.to_string())?;

  Ok(())
}

#[tauri::command]
fn retrieve_widget_data(widget_id: i32, key: String) -> Result<Option<String>, String> {
  let file_path = format!("widget_data/{}/{}.json", widget_id, key);

  if std::path::Path::new(&file_path).exists() {
    let data = std::fs::read_to_string(&file_path).map_err(|e| e.to_string())?;
    Ok(Some(data))
  } else {
    Ok(None)
  }
}

#[tauri::command]
fn remove_widget_data(widget_id: i32, key: String) -> Result<(), String> {
  let file_path = format!("widget_data/{}/{}.json", widget_id, key);

  if std::path::Path::new(&file_path).exists() {
    std::fs::remove_file(&file_path).map_err(|e| e.to_string())?;
  }

  Ok(())
}

#[tauri::command]
fn list_widget_data_keys(widget_id: i32) -> Result<Vec<String>, String> {
  let storage_dir = format!("widget_data/{}", widget_id);

  if !std::path::Path::new(&storage_dir).exists() {
    return Ok(Vec::new());
  }

  let mut keys = Vec::new();
  let entries = std::fs::read_dir(&storage_dir).map_err(|e| e.to_string())?;

  for entry in entries {
    let entry = entry.map_err(|e| e.to_string())?;
    let file_name = entry.file_name();
    let file_name_str = file_name.to_string_lossy();

    if let Some(key) = file_name_str.strip_suffix(".json") {
      keys.push(key.to_string());
    }
  }

  Ok(keys)
}

#[tauri::command]
fn broadcast_message(from_widget_id: i32, channel: String, data: String) -> Result<(), String> {
  // In a real implementation, you'd want to use a proper pub/sub system
  // For now, we'll just log the message
  println!("Widget {} broadcast on channel '{}': {}", from_widget_id, channel, data);
  Ok(())
}

#[tauri::command]
fn subscribe_channel(widget_id: i32, channel: String) -> Result<i32, String> {
  // Return a subscription ID (simplified implementation)
  println!("Widget {} subscribed to channel '{}'", widget_id, channel);
  Ok(widget_id * 1000 + channel.len() as i32) // Simple subscription ID generation
}

#[tauri::command]
fn unsubscribe_channel(subscription_id: i32) -> Result<(), String> {
  println!("Unsubscribed from subscription ID {}", subscription_id);
  Ok(())
}

#[tauri::command]
async fn load_image(url: String) -> Result<Vec<u8>, String> {
  let response = reqwest::get(&url).await
    .map_err(|e| format!("Failed to fetch image: {}", e))?;

  let bytes = response.bytes().await
    .map_err(|e| format!("Failed to read image data: {}", e))?;

  Ok(bytes.to_vec())
}

#[tauri::command]
async fn play_sound(url: String) -> Result<(), String> {
  // In a real implementation, you'd use a proper audio library
  // For now, we'll just simulate playing the sound
  println!("Playing sound from: {}", url);
  Ok(())
}

#[tauri::command]
fn start_background_task(widget_id: i32, name: String, interval: u64, _callback: String) -> Result<i32, String> {
  // In a real implementation, you'd spawn a background task
  // For now, we'll return a task ID
  let task_id = (widget_id * 10000 + name.len() as i32 + interval as i32) as i32;
  println!("Started background task '{}' for widget {} with interval {}ms (ID: {})",
           name, widget_id, interval, task_id);
  Ok(task_id)
}

#[tauri::command]
fn stop_background_task(task_id: i32) -> Result<(), String> {
  println!("Stopped background task with ID: {}", task_id);
  Ok(())
}

#[tauri::command]
async fn create_websocket(url: String, _callbacks: String) -> Result<i32, String> {
  // In a real implementation, you'd create a WebSocket connection
  // For now, we'll return a connection ID
  let connection_id = url.len() as i32 * 1000;
  println!("Created WebSocket connection to: {} (ID: {})", url, connection_id);
  Ok(connection_id)
}

#[tauri::command]
fn read_file(path: String) -> Result<String, String> {
  // Security: Only allow reading from specific directories
  if path.contains("..") || path.starts_with("/") || path.starts_with("\\") {
    return Err("Invalid file path".to_string());
  }

  let safe_path = format!("widget_files/{}", path);
  std::fs::read_to_string(&safe_path).map_err(|e| e.to_string())
}

#[tauri::command]
fn write_file(path: String, content: String) -> Result<(), String> {
  // Security: Only allow writing to specific directories
  if path.contains("..") || path.starts_with("/") || path.starts_with("\\") {
    return Err("Invalid file path".to_string());
  }

  let safe_path = format!("widget_files/{}", path);
  let parent_dir = std::path::Path::new(&safe_path).parent()
    .ok_or("Invalid file path")?;

  std::fs::create_dir_all(parent_dir).map_err(|e| e.to_string())?;
  std::fs::write(&safe_path, content).map_err(|e| e.to_string())?;

  Ok(())
}

#[tauri::command]
fn list_dir(path: String) -> Result<Vec<String>, String> {
  // Security: Only allow listing specific directories
  if path.contains("..") || path.starts_with("/") || path.starts_with("\\") {
    return Err("Invalid directory path".to_string());
  }

  let safe_path = format!("widget_files/{}", path);
  let entries = std::fs::read_dir(&safe_path).map_err(|e| e.to_string())?;

  let mut files = Vec::new();
  for entry in entries {
    let entry = entry.map_err(|e| e.to_string())?;
    let file_name = entry.file_name().to_string_lossy().to_string();
    files.push(file_name);
  }

  Ok(files)
}

#[tauri::command]
fn get_widget_info(widget_id: i32) -> Result<serde_json::Value, String> {
  // In a real implementation, you'd fetch this from the database
  // For now, return mock data
  Ok(serde_json::json!({
    "id": widget_id,
    "name": format!("Widget {}", widget_id),
    "version": "1.0.0",
    "author": "Widget Developer"
  }))
}

#[tauri::command]
fn add_event_listener(event_type: String, _callback: String) -> Result<i32, String> {
  // In a real implementation, you'd register event listeners
  // For now, return a listener ID
  let listener_id = event_type.len() as i32 * 100;
  println!("Added {} event listener (ID: {})", event_type, listener_id);
  Ok(listener_id)
}

#[tauri::command]
fn remove_event_listener(listener_id: i32) -> Result<(), String> {
  println!("Removed event listener with ID: {}", listener_id);
  Ok(())
}

// Analytics and User Profile Commands

#[tauri::command]
fn track_widget_event(
  state: State<AppState>,
  widget_id: i32,
  event_type: String,
  event_data: Option<String>,
  user_agent: Option<String>,
  session_id: Option<String>
) -> Result<(), String> {
  let conn = state.db.lock().unwrap();

  conn.execute(
    "INSERT INTO widget_analytics (widget_id, event_type, event_data, timestamp, user_agent, session_id)
     VALUES (?, ?, ?, ?, ?, ?)",
    [
      &widget_id.to_string(),
      &event_type,
      &event_data.unwrap_or_default(),
      &Utc::now().to_rfc3339(),
      &user_agent.unwrap_or_default(),
      &session_id.unwrap_or_default(),
    ],
  ).map_err(|e| e.to_string())?;

  Ok(())
}

#[tauri::command]
fn get_widget_analytics(
  state: State<AppState>,
  widget_id: Option<i32>,
  days: Option<i32>
) -> Result<Vec<serde_json::Value>, String> {
  let conn = state.db.lock().unwrap();

  let mut query = "SELECT widget_id, event_type, event_data, timestamp, COUNT(*) as count
                   FROM widget_analytics".to_string();
  let mut params = Vec::new();

  if let Some(wid) = widget_id {
    query.push_str(" WHERE widget_id = ?");
    params.push(wid.to_string());
  }

  if let Some(d) = days {
    let days_ago = Utc::now() - chrono::Duration::days(d as i64);
    if widget_id.is_some() {
      query.push_str(" AND timestamp >= ?");
    } else {
      query.push_str(" WHERE timestamp >= ?");
    }
    params.push(days_ago.to_rfc3339());
  }

  query.push_str(" GROUP BY widget_id, event_type, DATE(timestamp) ORDER BY timestamp DESC");

  let mut stmt = conn.prepare(&query).map_err(|e| e.to_string())?;
  let analytics_iter = stmt.query_map(&params, |row| {
    Ok(serde_json::json!({
      "widget_id": row.get::<_, i32>(0)?,
      "event_type": row.get::<_, String>(1)?,
      "event_data": row.get::<_, String>(2)?,
      "timestamp": row.get::<_, String>(3)?,
      "count": row.get::<_, i32>(4)?
    }))
  }).map_err(|e| e.to_string())?;

  let mut results = Vec::new();
  for analytic in analytics_iter {
    results.push(analytic.map_err(|e| e.to_string())?);
  }

  Ok(results)
}

#[tauri::command]
fn get_widget_performance_metrics(state: State<AppState>) -> Result<Vec<serde_json::Value>, String> {
  let conn = state.db.lock().unwrap();

  // Get usage statistics
  let usage_stats = conn.query_row(
    "SELECT
       COUNT(DISTINCT widget_id) as total_widgets,
       COUNT(*) as total_events,
       COUNT(CASE WHEN event_type = 'widget_created' THEN 1 END) as widgets_created,
       COUNT(CASE WHEN event_type = 'widget_error' THEN 1 END) as error_count
     FROM widget_analytics",
    [],
    |row| {
      Ok(serde_json::json!({
        "total_widgets": row.get::<_, i32>(0)?,
        "total_events": row.get::<_, i32>(1)?,
        "widgets_created": row.get::<_, i32>(2)?,
        "error_count": row.get::<_, i32>(3)?,
        "error_rate": if row.get::<_, i32>(1)? > 0 {
          row.get::<_, i32>(3)? as f64 / row.get::<_, i32>(1)? as f64
        } else { 0.0 }
      }))
    }
  ).map_err(|e| e.to_string())?;

  // Get most popular widgets
  let popular_widgets = {
    let mut stmt = conn.prepare(
      "SELECT widget_id, COUNT(*) as usage_count
       FROM widget_analytics
       WHERE event_type IN ('widget_interaction', 'widget_view')
       GROUP BY widget_id
       ORDER BY usage_count DESC
       LIMIT 10"
    ).map_err(|e| e.to_string())?;

    let mut widgets = Vec::new();
    for row in stmt.query_map([], |row| {
      Ok(serde_json::json!({
        "widget_id": row.get::<_, i32>(0)?,
        "usage_count": row.get::<_, i32>(1)?
      }))
    }).map_err(|e| e.to_string())? {
      widgets.push(row.map_err(|e| e.to_string())?);
    }
    widgets
  };

  Ok(vec![
    serde_json::json!({
      "type": "usage_stats",
      "data": usage_stats
    }),
    serde_json::json!({
      "type": "popular_widgets",
      "data": popular_widgets
    })
  ])
}

#[tauri::command]
fn create_or_update_user_profile(
  state: State<AppState>,
  username: String,
  display_name: Option<String>,
  email: Option<String>,
  bio: Option<String>,
  avatar_url: Option<String>
) -> Result<i32, String> {
  let conn = state.db.lock().unwrap();
  let now = Utc::now().to_rfc3339();

  conn.execute(
    "INSERT OR REPLACE INTO user_profiles
     (id, username, display_name, email, bio, avatar_url, joined_at, last_active)
     VALUES (
       (SELECT id FROM user_profiles WHERE username = ?),
       ?, ?, ?, ?, ?, ?, ?
     )",
    [
      &username,
      &username,
      &display_name.unwrap_or_default(),
      &email.unwrap_or_default(),
      &bio.unwrap_or_default(),
      &avatar_url.unwrap_or_default(),
      &now,
      &now,
    ],
  ).map_err(|e| e.to_string())?;

  let user_id = conn.query_row(
    "SELECT id FROM user_profiles WHERE username = ?",
    [&username],
    |row| row.get(0)
  ).map_err(|e| e.to_string())?;

  Ok(user_id)
}

#[tauri::command]
fn get_user_profile(state: State<AppState>, username: String) -> Result<Option<serde_json::Value>, String> {
  let conn = state.db.lock().unwrap();

  let profile = conn.query_row(
    "SELECT id, username, display_name, email, bio, avatar_url, joined_at, last_active
     FROM user_profiles WHERE username = ?",
    [&username],
    |row| {
      Ok(serde_json::json!({
        "id": row.get::<_, i32>(0)?,
        "username": row.get::<_, String>(1)?,
        "display_name": row.get::<_, String>(2)?,
        "email": row.get::<_, String>(3)?,
        "bio": row.get::<_, String>(4)?,
        "avatar_url": row.get::<_, String>(5)?,
        "joined_at": row.get::<_, String>(6)?,
        "last_active": row.get::<_, String>(7)?
      }))
    }
  );

  match profile {
    Ok(profile) => Ok(Some(profile)),
    Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
    Err(e) => Err(e.to_string())
  }
}

#[tauri::command]
fn get_developer_stats(state: State<AppState>, username: String) -> Result<serde_json::Value, String> {
  let conn = state.db.lock().unwrap();

  // Get widgets created by this developer
  let widgets_created = conn.query_row(
    "SELECT COUNT(*) FROM widget_packages WHERE author = ?",
    [&username],
    |row| row.get::<_, i32>(0)
  ).map_err(|e| e.to_string())?;

  // Get total downloads (installations) of their widgets
  let total_installs = conn.query_row(
    "SELECT COUNT(*) FROM widget_packages
     WHERE author = ? AND installed = 1",
    [&username],
    |row| row.get::<_, i32>(0)
  ).map_err(|e| e.to_string())?;

  // Get average rating of their widgets
  let avg_rating = conn.query_row(
    "SELECT AVG(r.rating) FROM widget_ratings r
     JOIN widget_packages p ON r.widget_package_id = p.id
     WHERE p.author = ?",
    [&username],
    |row| row.get::<_, Option<f64>>(0)
  ).map_err(|e| e.to_string())?.unwrap_or(0.0);

  // Get total reviews received
  let total_reviews = conn.query_row(
    "SELECT COUNT(*) FROM widget_ratings r
     JOIN widget_packages p ON r.widget_package_id = p.id
     WHERE p.author = ?",
    [&username],
    |row| row.get::<_, i32>(0)
  ).map_err(|e| e.to_string())?;

  Ok(serde_json::json!({
    "widgets_created": widgets_created,
    "total_installs": total_installs,
    "average_rating": avg_rating,
    "total_reviews": total_reviews,
    "developer_score": (widgets_created * 10) + (total_installs * 2) + (avg_rating as i32 * 5) + total_reviews
  }))
}

#[tauri::command]
fn get_system_info() -> Result<serde_json::Value, String> {
  use sysinfo::{System, RefreshKind, CpuRefreshKind, MemoryRefreshKind};

  let mut system = System::new_with_specifics(
    RefreshKind::new()
      .with_cpu(CpuRefreshKind::everything())
      .with_memory(MemoryRefreshKind::everything())
  );

  system.refresh_all();

  let cpu_usage = system.global_cpu_info().cpu_usage();
  let total_memory = system.total_memory();
  let used_memory = system.used_memory();

  let info = serde_json::json!({
    "cpu_usage": cpu_usage,
    "total_memory": total_memory,
    "used_memory": used_memory,
    "memory_usage_percent": (used_memory as f64 / total_memory as f64) * 100.0
  });

  Ok(info)
}

#[tauri::command]
async fn http_fetch(url: String) -> Result<String, String> {
  match reqwest::get(&url).await {
    Ok(response) => match response.text().await {
      Ok(text) => Ok(text),
      Err(e) => Err(format!("Failed to read response: {}", e)),
    },
    Err(e) => Err(format!("Failed to fetch URL: {}", e)),
  }
}

#[tauri::command]
async fn rss_reader(url: String) -> Result<serde_json::Value, String> {
  match reqwest::get(&url).await {
    Ok(response) => match response.text().await {
      Ok(text) => {
        // Simple RSS parsing - in a real app you'd use a proper RSS parser
        match rss::Channel::read_from(text.as_bytes()) {
          Ok(channel) => {
            let items: Vec<_> = channel.items()
              .iter()
              .take(10) // Limit to 10 items
              .map(|item| serde_json::json!({
                "title": item.title(),
                "description": item.description(),
                "link": item.link(),
                "pub_date": item.pub_date()
              }))
              .collect();

            Ok(serde_json::json!({
              "title": channel.title(),
              "description": channel.description(),
              "items": items
            }))
          },
          Err(e) => Err(format!("Failed to parse RSS: {}", e)),
        }
      },
      Err(e) => Err(format!("Failed to read response: {}", e)),
    },
    Err(e) => Err(format!("Failed to fetch RSS: {}", e)),
  }
}

// Widget Package Management Commands

#[tauri::command]
fn load_widget_packages(state: State<AppState>) -> Result<Vec<WidgetPackage>, String> {
  let conn = state.db.lock().unwrap();

  let mut stmt = conn.prepare(
    "SELECT id, name, description, version, author, repository_url, script_url, icon_url,
            permissions_allow_http, permissions_allow_filesystem, permissions_allow_network,
            tags, installed, installed_version
     FROM widget_packages"
  ).map_err(|e| e.to_string())?;

  let packages = stmt.query_map([], |row| {
    let tags_json: String = row.get(11)?;
    let tags: Vec<String> = serde_json::from_str(&tags_json).unwrap_or_default();

    Ok(WidgetPackage {
      id: row.get(0)?,
      name: row.get(1)?,
      description: row.get(2)?,
      version: row.get(3)?,
      author: row.get(4)?,
      repository_url: row.get(5)?,
      script_url: row.get(6)?,
      icon_url: row.get(7)?,
      permissions: WidgetPermissions {
        allow_http: row.get(8)?,
        allow_filesystem: row.get(9)?,
        allow_network: row.get(10)?,
      },
      tags,
      installed: row.get(12)?,
      installed_version: row.get(13)?,
    })
  })
  .map_err(|e| e.to_string())?
  .collect::<Result<Vec<_>, _>>()
  .map_err(|e| e.to_string())?;

  Ok(packages)
}

#[tauri::command]
fn save_widget_package(state: State<AppState>, package: WidgetPackage) -> Result<(), String> {
  let conn = state.db.lock().unwrap();
  let tags_json = serde_json::to_string(&package.tags).unwrap_or_else(|_| "[]".to_string());

  conn.execute(
    "INSERT OR REPLACE INTO widget_packages
     (id, name, description, version, author, repository_url, script_url, icon_url,
      permissions_allow_http, permissions_allow_filesystem, permissions_allow_network,
      tags, installed, installed_version)
     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
    [
      &package.id,
      &package.name,
      &package.description,
      &package.version,
      &package.author,
      &package.repository_url,
      &package.script_url,
      &package.icon_url,
      &package.permissions.allow_http,
      &package.permissions.allow_filesystem,
      &package.permissions.allow_network,
      &tags_json,
      &package.installed,
      &package.installed_version,
    ],
  ).map_err(|e| e.to_string())?;

  Ok(())
}

#[tauri::command]
async fn fetch_widget_package_metadata(repo_url: String) -> Result<WidgetPackageMetadata, String> {
  // Construct the raw GitHub URL for widget.json
  let metadata_url = if repo_url.contains("github.com") {
    repo_url.replace("github.com", "raw.githubusercontent.com").replace("/tree/", "/")
      + "/main/widget.json"
  } else {
    return Err("Only GitHub repositories are supported".to_string());
  };

  match reqwest::get(&metadata_url).await {
    Ok(response) => match response.text().await {
      Ok(text) => {
        match serde_json::from_str::<WidgetPackageMetadata>(&text) {
          Ok(metadata) => Ok(metadata),
          Err(e) => Err(format!("Failed to parse widget.json: {}", e)),
        }
      },
      Err(e) => Err(format!("Failed to read response: {}", e)),
    },
    Err(e) => Err(format!("Failed to fetch metadata: {}", e)),
  }
}

#[tauri::command]
async fn download_and_install_widget(
  state: State<AppState>,
  package: WidgetPackage
) -> Result<i32, String> {
  // Create packages directory if it doesn't exist
  let packages_dir = "widget_packages";
  fs::create_dir_all(packages_dir).map_err(|e| format!("Failed to create packages directory: {}", e))?;

  // Download script file
  let script_response = reqwest::get(&package.script_url).await
    .map_err(|e| format!("Failed to download script: {}", e))?;

  let script_content = script_response.text().await
    .map_err(|e| format!("Failed to read script content: {}", e))?;

  // Validate script (basic security check)
  if script_content.contains("__getSystemInfo") || script_content.contains("__httpFetch") {
    return Err("Script contains potentially dangerous system calls".to_string());
  }

  // Create package directory
  let package_dir = format!("{}/{}", packages_dir, package.name);
  fs::create_dir_all(&package_dir).map_err(|e| format!("Failed to create package directory: {}", e))?;

  // Save script file
  let script_path = format!("{}/script.js", package_dir);
  let mut script_file = fs::File::create(&script_path)
    .map_err(|e| format!("Failed to create script file: {}", e))?;
  script_file.write_all(script_content.as_bytes())
    .map_err(|e| format!("Failed to write script file: {}", e))?;

  // Download icon if available
  if let Some(icon_url) = &package.icon_url {
    match reqwest::get(icon_url).await {
      Ok(icon_response) => {
        if let Ok(icon_data) = icon_response.bytes().await {
          let icon_path = format!("{}/icon.png", package_dir);
          let mut icon_file = fs::File::create(&icon_path)
            .map_err(|e| format!("Failed to create icon file: {}", e))?;
          icon_file.write_all(&icon_data)
            .map_err(|e| format!("Failed to write icon file: {}", e))?;
        }
      },
      Err(_) => {}, // Icon download failed, continue without it
    }
  }

  // Create widget from package
  let widget_title = format!("{} v{}", package.name, package.version);
  let widget_script = format!("// Package: {} v{}\n// Author: {}\n{}",
    package.name, package.version, package.author, script_content);

  // Create the widget in the database
  create_widget(
    state.clone(),
    widget_title,
    widget_script,
    Some(package.permissions.clone())
  ).await?;

  // Mark package as installed
  let mut installed_package = package.clone();
  installed_package.installed = true;
  installed_package.installed_version = Some(package.version.clone());
  save_widget_package(state, installed_package)?;

  // Get the created widget ID
  let conn = state.db.lock().unwrap();
  let widget_id: i32 = conn.query_row(
    "SELECT id FROM widgets ORDER BY id DESC LIMIT 1",
    [],
    |row| row.get(0),
  ).map_err(|e| e.to_string())?;

  Ok(widget_id)
}

#[tauri::command]
fn search_widget_packages(
  state: State<AppState>,
  query: String,
  tags: Option<Vec<String>>
) -> Result<Vec<WidgetPackage>, String> {
  let conn = state.db.lock().unwrap();
  let mut packages = load_widget_packages(state)?;

  // Filter by search query
  if !query.is_empty() {
    packages.retain(|pkg|
      pkg.name.to_lowercase().contains(&query.to_lowercase()) ||
      pkg.description.to_lowercase().contains(&query.to_lowercase()) ||
      pkg.author.to_lowercase().contains(&query.to_lowercase())
    );
  }

  // Filter by tags
  if let Some(filter_tags) = tags {
    if !filter_tags.is_empty() {
      packages.retain(|pkg| {
        filter_tags.iter().any(|tag| pkg.tags.contains(tag))
      });
    }
  }

  Ok(packages)
}

#[tauri::command]
fn advanced_search_widgets(
  state: State<AppState>,
  search_params: serde_json::Value
) -> Result<Vec<serde_json::Value>, String> {
  let conn = state.db.lock().unwrap();

  let query = search_params.get("query").and_then(|q| q.as_str()).unwrap_or("");
  let tags = search_params.get("tags").and_then(|t| t.as_array())
    .map(|arr| arr.iter().filter_map(|v| v.as_str()).map(|s| s.to_string()).collect::<Vec<_>>());
  let author = search_params.get("author").and_then(|a| a.as_str());
  let min_rating = search_params.get("min_rating").and_then(|r| r.as_f64()).unwrap_or(0.0);
  let sort_by = search_params.get("sort_by").and_then(|s| s.as_str()).unwrap_or("name");
  let sort_order = search_params.get("sort_order").and_then(|s| s.as_str()).unwrap_or("asc");
  let limit = search_params.get("limit").and_then(|l| l.as_i64()).unwrap_or(50) as i32;

  // Build the query dynamically
  let mut query_parts = Vec::new();
  let mut params = Vec::new();

  query_parts.push("
    SELECT
      p.id, p.name, p.description, p.version, p.author, p.repository_url,
      p.script_url, p.icon_url, p.permissions_allow_http, p.permissions_allow_filesystem,
      p.permissions_allow_network, p.tags, p.installed, p.installed_version,
      AVG(r.rating) as avg_rating, COUNT(r.id) as review_count,
      COUNT(a.id) as usage_count
    FROM widget_packages p
    LEFT JOIN widget_ratings r ON p.id = r.widget_package_id
    LEFT JOIN widget_analytics a ON p.id = a.widget_id AND a.event_type = 'widget_interaction'
  ");

  // Add WHERE conditions
  let mut where_parts = Vec::new();

  if !query.is_empty() {
    where_parts.push("(
      p.name LIKE '%' || ? || '%' OR
      p.description LIKE '%' || ? || '%' OR
      p.author LIKE '%' || ? || '%'
    )");
    params.push(query.to_string());
    params.push(query.to_string());
    params.push(query.to_string());
  }

  if let Some(author) = author {
    if !author.is_empty() {
      where_parts.push("p.author LIKE '%' || ? || '%'");
      params.push(author.to_string());
    }
  }

  if let Some(tags) = &tags {
    if !tags.is_empty() {
      let tag_placeholders = tags.iter().map(|_| "?").collect::<Vec<_>>().join(",");
      where_parts.push(&format!("EXISTS (
        SELECT 1 FROM json_each(p.tags) WHERE json_each.value IN ({})
      )", tag_placeholders));
      params.extend(tags.clone());
    }
  }

  if where_parts.len() > 0 {
    query_parts.push("WHERE");
    query_parts.push(&where_parts.join(" AND "));
  }

  // Add GROUP BY and HAVING
  query_parts.push("
    GROUP BY p.id, p.name, p.description, p.version, p.author, p.repository_url,
             p.script_url, p.icon_url, p.permissions_allow_http, p.permissions_allow_filesystem,
             p.permissions_allow_network, p.tags, p.installed, p.installed_version
    HAVING AVG(r.rating) >= ?
  ");
  params.push(min_rating.to_string());

  // Add ORDER BY
  let order_clause = match sort_by {
    "name" => "p.name",
    "rating" => "avg_rating",
    "downloads" => "p.installed",
    "usage" => "usage_count",
    "date" => "p.id",
    _ => "p.name"
  };

  let order_direction = if sort_order == "desc" { "DESC" } else { "ASC" };
  query_parts.push(&format!("ORDER BY {} {}", order_clause, order_direction));

  // Add LIMIT
  query_parts.push(&format!("LIMIT {}", limit));

  let final_query = query_parts.join(" ");

  let mut stmt = conn.prepare(&final_query).map_err(|e| e.to_string())?;
  let search_results = stmt.query_map(
    params.iter().map(|p| p.as_str()).collect::<Vec<_>>(),
    |row| {
      let tags_json: String = row.get(11)?;
      let tags: Vec<String> = serde_json::from_str(&tags_json).unwrap_or_default();

      Ok(serde_json::json!({
        "id": row.get::<_, Option<i32>>(0)?,
        "name": row.get::<_, String>(1)?,
        "description": row.get::<_, String>(2)?,
        "version": row.get::<_, String>(3)?,
        "author": row.get::<_, String>(4)?,
        "repository_url": row.get::<_, String>(5)?,
        "script_url": row.get::<_, String>(6)?,
        "icon_url": row.get::<_, Option<String>>(7)?,
        "permissions": {
          "allow_http": row.get::<_, bool>(8)?,
          "allow_filesystem": row.get::<_, bool>(9)?,
          "allow_network": row.get::<_, bool>(10)?
        },
        "tags": tags,
        "installed": row.get::<_, bool>(12)?,
        "installed_version": row.get::<_, Option<String>>(13)?,
        "average_rating": row.get::<_, Option<f64>>(14)?.unwrap_or(0.0),
        "review_count": row.get::<_, i32>(15)?,
        "usage_count": row.get::<_, i32>(16)?
      }))
    }
  ).map_err(|e| e.to_string())?;

  let mut results = Vec::new();
  for result in search_results {
    results.push(result.map_err(|e| e.to_string())?);
  }

  Ok(results)
}

#[tauri::command]
fn get_search_filters(state: State<AppState>) -> Result<serde_json::Value, String> {
  let conn = state.db.lock().unwrap();

  // Get all unique tags
  let mut tags = std::collections::HashSet::new();
  {
    let mut stmt = conn.prepare("SELECT tags FROM widget_packages").map_err(|e| e.to_string())?;
    let tag_rows = stmt.query_map([], |row| row.get::<_, String>(0)).map_err(|e| e.to_string())?;

    for tag_row in tag_rows {
      let tag_json = tag_row.map_err(|e| e.to_string())?;
      if let Ok(tag_list) = serde_json::from_str::<Vec<String>>(&tag_json) {
        for tag in tag_list {
          tags.insert(tag);
        }
      }
    }
  }

  // Get all unique authors
  let mut authors = std::collections::HashSet::new();
  {
    let mut stmt = conn.prepare("SELECT DISTINCT author FROM widget_packages").map_err(|e| e.to_string())?;
    let author_rows = stmt.query_map([], |row| row.get::<_, String>(0)).map_err(|e| e.to_string())?;

    for author in author_rows {
      authors.insert(author.map_err(|e| e.to_string())?);
    }
  }

  // Get rating distribution
  let rating_distribution = conn.query_row(
    "SELECT
       COUNT(CASE WHEN rating >= 4.0 THEN 1 END) as excellent,
       COUNT(CASE WHEN rating >= 3.0 AND rating < 4.0 THEN 1 END) as good,
       COUNT(CASE WHEN rating >= 2.0 AND rating < 3.0 THEN 1 END) as fair,
       COUNT(CASE WHEN rating < 2.0 THEN 1 END) as poor
     FROM widget_ratings",
    [],
    |row| {
      Ok(serde_json::json!({
        "excellent": row.get::<_, i32>(0)?, // 4+ stars
        "good": row.get::<_, i32>(1)?,      // 3+ stars
        "fair": row.get::<_, i32>(2)?,      // 2+ stars
        "poor": row.get::<_, i32>(3)?       // < 2 stars
      }))
    }
  ).map_err(|e| e.to_string())?;

  Ok(serde_json::json!({
    "available_tags": tags.into_iter().collect::<Vec<_>>(),
    "available_authors": authors.into_iter().collect::<Vec<_>>(),
    "rating_distribution": rating_distribution,
    "total_widgets": conn.query_row("SELECT COUNT(*) FROM widget_packages", [], |row| row.get::<_, i32>(0))
      .unwrap_or(0),
    "total_reviews": conn.query_row("SELECT COUNT(*) FROM widget_ratings", [], |row| row.get::<_, i32>(0))
      .unwrap_or(0),
    "total_users": conn.query_row("SELECT COUNT(*) FROM user_profiles", [], |row| row.get::<_, i32>(0))
      .unwrap_or(0)
  }))
}

#[tauri::command]
fn get_popular_tags(state: State<AppState>, limit: Option<i32>) -> Result<Vec<serde_json::Value>, String> {
  let conn = state.db.lock().unwrap();
  let limit = limit.unwrap_or(20);

  let query = format!("
    SELECT
      json_each.value as tag,
      COUNT(*) as usage_count
    FROM widget_packages, json_each(widget_packages.tags)
    GROUP BY tag
    ORDER BY usage_count DESC
    LIMIT {}
  ", limit);

  let mut stmt = conn.prepare(&query).map_err(|e| e.to_string())?;
  let tag_results = stmt.query_map([], |row| {
    Ok(serde_json::json!({
      "tag": row.get::<_, String>(0)?,
      "usage_count": row.get::<_, i32>(1)?
    }))
  }).map_err(|e| e.to_string())?;

  let mut results = Vec::new();
  for result in tag_results {
    results.push(result.map_err(|e| e.to_string())?);
  }

  Ok(results)
}

#[tauri::command]
fn get_recommended_widgets(
  state: State<AppState>,
  user_id: Option<String>,
  limit: Option<i32>
) -> Result<Vec<WidgetPackage>, String> {
  let conn = state.db.lock().unwrap();
  let limit = limit.unwrap_or(10);

  // Simple recommendation algorithm:
  // 1. Highly rated widgets (4+ stars)
  // 2. Popular widgets (high usage)
  // 3. New widgets from trusted authors
  // 4. Widgets similar to user's existing installations

  let query = format!("
    SELECT
      p.id, p.name, p.description, p.version, p.author, p.repository_url,
      p.script_url, p.icon_url, p.permissions_allow_http, p.permissions_allow_filesystem,
      p.permissions_allow_network, p.tags, p.installed, p.installed_version
    FROM widget_packages p
    LEFT JOIN (
      SELECT widget_package_id, AVG(rating) as avg_rating, COUNT(*) as review_count
      FROM widget_ratings
      GROUP BY widget_package_id
    ) r ON p.id = r.widget_package_id
    LEFT JOIN (
      SELECT widget_id, COUNT(*) as usage_count
      FROM widget_analytics
      WHERE event_type = 'widget_interaction'
      GROUP BY widget_id
    ) a ON p.id = a.widget_id
    WHERE p.installed = 0
    ORDER BY
      (COALESCE(avg_rating, 0) * 0.4) +
      (COALESCE(usage_count, 0) * 0.3) +
      (CASE WHEN review_count > 5 THEN 0.3 ELSE 0 END) DESC
    LIMIT {}
  ", limit);

  let mut stmt = conn.prepare(&query).map_err(|e| e.to_string())?;
  let recommendations = stmt.query_map([], |row| {
    let tags_json: String = row.get(11)?;
    let tags: Vec<String> = serde_json::from_str(&tags_json).unwrap_or_default();

    Ok(WidgetPackage {
      id: row.get(0)?,
      name: row.get(1)?,
      description: row.get(2)?,
      version: row.get(3)?,
      author: row.get(4)?,
      repository_url: row.get(5)?,
      script_url: row.get(6)?,
      icon_url: row.get(7)?,
      permissions: WidgetPermissions {
        allow_http: row.get(8)?,
        allow_filesystem: row.get(9)?,
        allow_network: row.get(10)?,
      },
      tags,
      installed: row.get(12)?,
      installed_version: row.get(13)?,
    })
  }).map_err(|e| e.to_string())?;

  let mut results = Vec::new();
  for recommendation in recommendations {
    results.push(recommendation.map_err(|e| e.to_string())?);
  }

  Ok(results)
}

// Widget Submission Commands

#[tauri::command]
fn submit_widget(
  state: State<AppState>,
  submission: WidgetSubmission
) -> Result<(), String> {
  let conn = state.db.lock().unwrap();
  let tags_json = serde_json::to_string(&submission.tags).unwrap_or_else(|_| "[]".to_string());

  conn.execute(
    "INSERT INTO widget_submissions
     (package_name, repository_url, submitter_email, submitter_name, description, tags,
      permissions_allow_http, permissions_allow_filesystem, permissions_allow_network,
      submitted_at, status)
     VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    [
      &submission.package_name,
      &submission.repository_url,
      &submission.submitter_email,
      &submission.submitter_name,
      &submission.description,
      &tags_json,
      &submission.permissions.allow_http,
      &submission.permissions.allow_filesystem,
      &submission.permissions.allow_network,
      &submission.submitted_at.to_rfc3339(),
      &match submission.status {
        SubmissionStatus::Pending => "pending",
        SubmissionStatus::Approved => "approved",
        SubmissionStatus::Rejected => "rejected",
        SubmissionStatus::NeedsRevision => "needs_revision",
      },
    ],
  ).map_err(|e| e.to_string())?;

  Ok(())
}

#[tauri::command]
fn load_widget_submissions(state: State<AppState>) -> Result<Vec<WidgetSubmission>, String> {
  let conn = state.db.lock().unwrap();

  let mut stmt = conn.prepare(
    "SELECT id, package_name, repository_url, submitter_email, submitter_name,
            description, tags, permissions_allow_http, permissions_allow_filesystem,
            permissions_allow_network, submitted_at, status, reviewer_notes,
            reviewed_at, reviewed_by
     FROM widget_submissions ORDER BY submitted_at DESC"
  ).map_err(|e| e.to_string())?;

  let submissions = stmt.query_map([], |row| {
    let tags_json: String = row.get(11)?;
    let tags: Vec<String> = serde_json::from_str(&tags_json).unwrap_or_default();
    let status_str: String = row.get(10)?;

    let status = match status_str.as_str() {
      "pending" => SubmissionStatus::Pending,
      "approved" => SubmissionStatus::Approved,
      "rejected" => SubmissionStatus::Rejected,
      "needs_revision" => SubmissionStatus::NeedsRevision,
      _ => SubmissionStatus::Pending,
    };

    Ok(WidgetSubmission {
      id: row.get(0)?,
      package_name: row.get(1)?,
      repository_url: row.get(2)?,
      submitter_email: row.get(3)?,
      submitter_name: row.get(4)?,
      description: row.get(5)?,
      tags,
      permissions: WidgetPermissions {
        allow_http: row.get(6)?,
        allow_filesystem: row.get(7)?,
        allow_network: row.get(8)?,
      },
      submitted_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(9)?)
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now()),
      status,
      reviewer_notes: row.get(12)?,
      reviewed_at: row.get::<_, Option<String>>(13)?
        .map(|s| DateTime::parse_from_rfc3339(&s)
          .map(|dt| dt.with_timezone(&Utc))
          .unwrap_or_else(|_| Utc::now())),
      reviewed_by: row.get(14)?,
    })
  })
  .map_err(|e| e.to_string())?
  .collect::<Result<Vec<_>, _>>()
  .map_err(|e| e.to_string())?;

  Ok(submissions)
}

#[tauri::command]
fn review_widget_submission(
  state: State<AppState>,
  submission_id: i32,
  status: String,
  reviewer_notes: Option<String>,
  reviewer_name: String
) -> Result<(), String> {
  let conn = state.db.lock().unwrap();

  conn.execute(
    "UPDATE widget_submissions
     SET status = ?, reviewer_notes = ?, reviewed_at = ?, reviewed_by = ?
     WHERE id = ?",
    [
      &status,
      &reviewer_notes,
      &Utc::now().to_rfc3339(),
      &reviewer_name,
      &submission_id.to_string(),
    ],
  ).map_err(|e| e.to_string())?;

  Ok(())
}

#[tauri::command]
async fn approve_and_publish_widget(
  state: State<AppState>,
  submission_id: i32,
  reviewer_name: String
) -> Result<(), String> {
  // First, mark the submission as approved
  review_widget_submission(
    state.clone(),
    submission_id,
    "approved".to_string(),
    Some("Widget approved and published to community repository".to_string()),
    reviewer_name
  ).await?;

  // Load the submission to get package details
  let submissions = load_widget_submissions(state.clone())?;
  let submission = submissions.into_iter()
    .find(|s| s.id == Some(submission_id))
    .ok_or_else(|| "Submission not found".to_string())?;

  // Create a widget package from the submission
  let package = WidgetPackage {
    id: None,
    name: submission.package_name,
    description: submission.description,
    version: "1.0.0".to_string(), // Default version for new packages
    author: submission.submitter_name,
    repository_url: submission.repository_url,
    script_url: submission.repository_url
      .replace("github.com", "raw.githubusercontent.com")
      .replace("/tree/", "/") + "/main/script.js",
    icon_url: Some(submission.repository_url
      .replace("github.com", "raw.githubusercontent.com")
      .replace("/tree/", "/") + "/main/icon.png"),
    permissions: submission.permissions,
    tags: submission.tags,
    installed: false,
    installed_version: None,
  };

  // Save the package to the repository
  save_widget_package(state, package)?;

  Ok(())
}

fn init_database() -> rusqlite::Connection {
  let conn = rusqlite::Connection::open("widgets.db").expect("Failed to open database");

  conn.execute(
    "CREATE TABLE IF NOT EXISTS widgets (
      id INTEGER PRIMARY KEY,
      title TEXT NOT NULL,
      script TEXT NOT NULL,
      x REAL NOT NULL DEFAULT 100,
      y REAL NOT NULL DEFAULT 100,
      width REAL NOT NULL DEFAULT 200,
      height REAL NOT NULL DEFAULT 150
    )",
    [],
  ).expect("Failed to create widgets table");

  conn.execute(
    "CREATE TABLE IF NOT EXISTS widget_packages (
      id INTEGER PRIMARY KEY,
      name TEXT NOT NULL UNIQUE,
      description TEXT NOT NULL,
      version TEXT NOT NULL,
      author TEXT NOT NULL,
      repository_url TEXT NOT NULL,
      script_url TEXT NOT NULL,
      icon_url TEXT,
      permissions_allow_http BOOLEAN NOT NULL DEFAULT 0,
      permissions_allow_filesystem BOOLEAN NOT NULL DEFAULT 0,
      permissions_allow_network BOOLEAN NOT NULL DEFAULT 0,
      tags TEXT NOT NULL DEFAULT '[]',
      installed BOOLEAN NOT NULL DEFAULT 0,
      installed_version TEXT
    )",
    [],
  ).expect("Failed to create widget_packages table");

  conn.execute(
    "CREATE TABLE IF NOT EXISTS widget_submissions (
      id INTEGER PRIMARY KEY,
      package_name TEXT NOT NULL,
      repository_url TEXT NOT NULL,
      submitter_email TEXT NOT NULL,
      submitter_name TEXT NOT NULL,
      description TEXT NOT NULL,
      tags TEXT NOT NULL DEFAULT '[]',
      permissions_allow_http BOOLEAN NOT NULL DEFAULT 0,
      permissions_allow_filesystem BOOLEAN NOT NULL DEFAULT 0,
      permissions_allow_network BOOLEAN NOT NULL DEFAULT 0,
      submitted_at TEXT NOT NULL,
      status TEXT NOT NULL DEFAULT 'pending',
      reviewer_notes TEXT,
      reviewed_at TEXT,
      reviewed_by TEXT
    )",
    [],
  ).expect("Failed to create widget_submissions table");

  conn.execute(
    "CREATE TABLE IF NOT EXISTS widget_ratings (
      id INTEGER PRIMARY KEY,
      widget_package_id INTEGER NOT NULL,
      user_id TEXT NOT NULL,
      rating INTEGER NOT NULL CHECK (rating >= 1 AND rating <= 5),
      review_text TEXT,
      created_at TEXT NOT NULL,
      updated_at TEXT NOT NULL,
      UNIQUE(widget_package_id, user_id)
    )",
    [],
  ).expect("Failed to create widget_ratings table");

  conn.execute(
    "CREATE TABLE IF NOT EXISTS widget_analytics (
      id INTEGER PRIMARY KEY,
      widget_id INTEGER NOT NULL,
      event_type TEXT NOT NULL,
      event_data TEXT,
      timestamp TEXT NOT NULL,
      user_agent TEXT,
      session_id TEXT
    )",
    [],
  ).expect("Failed to create widget_analytics table");

  conn.execute(
    "CREATE TABLE IF NOT EXISTS user_profiles (
      id INTEGER PRIMARY KEY,
      username TEXT NOT NULL UNIQUE,
      display_name TEXT,
      email TEXT,
      bio TEXT,
      avatar_url TEXT,
      joined_at TEXT NOT NULL,
      last_active TEXT NOT NULL
    )",
    [],
  ).expect("Failed to create user_profiles table");

  // Insert default clock widget if none exists
  let count: i32 = conn.query_row("SELECT COUNT(*) FROM widgets", [], |row| row.get(0))
    .expect("Failed to count widgets");

  if count == 0 {
    conn.execute(
      "INSERT INTO widgets (id, title, script, x, y, width, height) VALUES (1, 'Clock', 'widget.setText(new Date().toLocaleTimeString());widget.on(\"timer\", 1000, () => {widget.setText(new Date().toLocaleTimeString());});', 100, 100, 200, 150)",
      [],
    ).expect("Failed to insert default widget");
  }

  conn
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub async fn run() {
  let db = init_database();

  tauri::Builder::default()
    .manage(AppState {
      db: Mutex::new(db),
      widget_runtimes: RwLock::new(HashMap::new()),
    })
    .invoke_handler(tauri::generate_handler![
      execute_script,
      create_widget_runtime,
      remove_widget_runtime,
      load_widgets,
      save_widget,
      create_widget,
      delete_widget,
      get_system_info,
      http_fetch,
      rss_reader,
      load_widget_packages,
      save_widget_package,
      fetch_widget_package_metadata,
      download_and_install_widget,
      search_widget_packages,
      submit_widget,
      load_widget_submissions,
      review_widget_submission,
      approve_and_publish_widget,
      store_widget_data,
      retrieve_widget_data,
      remove_widget_data,
      list_widget_data_keys,
      broadcast_message,
      subscribe_channel,
      unsubscribe_channel,
      load_image,
      play_sound,
      start_background_task,
      stop_background_task,
      create_websocket,
      read_file,
      write_file,
      list_dir,
      get_widget_info,
      add_event_listener,
      remove_event_listener,
      track_widget_event,
      get_widget_analytics,
      get_widget_performance_metrics,
      create_or_update_user_profile,
      get_user_profile,
      get_developer_stats,
      advanced_search_widgets,
      get_search_filters,
      get_popular_tags,
      get_recommended_widgets
    ])
    .setup(|app| {
      if cfg!(debug_assertions) {
        app.handle().plugin(
          tauri_plugin_log::Builder::default()
            .level(log::LevelFilter::Info)
            .build(),
        )?;
      }
      Ok(())
    })
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
