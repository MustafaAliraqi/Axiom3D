#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod agent;
mod scene_validation;

use axiom_blender_adapter::{BridgeRequest, BridgeResponse, BlenderOperation, MAX_LINE_BYTES};
use std::{
    fs,
    io::{BufRead, Write},
    path::PathBuf,
    process::{Child, ChildStdin, Command, Stdio},
    sync::{mpsc, Mutex},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Manager, State};
use axiom_scene_model::{write_file_safely, Scene};
use axiom_transactions::SceneTransaction;

const BLENDER_BRIDGE: &str = include_str!("../../../../integrations/blender/axiom_blender_bridge.py");
const BLENDER_REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_PROJECT_BYTES: u64 = 16 * 1024 * 1024;

struct BlenderSession {
    child: Child,
    stdin: ChildStdin,
    responses: mpsc::Receiver<Result<Vec<u8>, String>>,
}

impl Drop for BlenderSession {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[derive(Default)]
struct BlenderSessionState(Mutex<Option<BlenderSession>>);

#[derive(Default)]
struct CanonicalSceneState(Mutex<Scene>);

fn commit_preview_scene(target: &mut Scene, incoming: Scene) -> Result<u64, String> {
    let mut transaction = SceneTransaction::begin(target);
    {
        let working = transaction.scene_mut();
        working.schema_version = incoming.schema_version;
        working.nodes = incoming.nodes;
        working.relations = incoming.relations;
        working.constraints = incoming.constraints;
    }
    transaction.commit(target).map_err(|error| format!("Scene transaction rejected: {error:?}"))
}

fn safe_project_target(root: &std::path::Path, name: &str) -> Result<PathBuf, String> {
    let target = root.join(name);
    let canonical_root = fs::canonicalize(root).map_err(|error| error.to_string())?;
    match fs::canonicalize(&target) {
        Ok(canonical_target) if !canonical_target.starts_with(&canonical_root) => {
            Err("Project path resolves outside the projects directory.".into())
        }
        Ok(_) => Ok(target),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(target),
        Err(error) => Err(format!("Could not validate project path: {error}")),
    }
}

fn project_path(app: &AppHandle, name: &str) -> Result<PathBuf, String> {
    let path = std::path::Path::new(name);
    let valid = path.components().count() == 1
        && path.file_name().and_then(|v| v.to_str()) == Some(name)
        && name.ends_with(".axiom.json")
        && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'));
    if !valid {
        return Err("Project name must be a simple .axiom.json filename.".into());
    }
    let root = app.path().app_data_dir().map_err(|e| e.to_string())?.join("projects");
    fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    safe_project_target(&root, name)
}

#[tauri::command]
fn save_scene(app: AppHandle, name: String, scene: serde_json::Value) -> Result<String, String> {
    scene_validation::validate_preview_scene(&scene)?;
    let target = project_path(&app, &name)?;
    let bytes = serde_json::to_vec_pretty(&scene).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_PROJECT_BYTES {
        return Err(format!("Project exceeds the {} MiB size limit.", MAX_PROJECT_BYTES / (1024 * 1024)));
    }
    write_file_safely(&target, &bytes).map_err(|error| format!("{error:?}"))?;
    Ok(target.to_string_lossy().into_owned())
}

#[tauri::command]
fn load_scene(app: AppHandle, name: String) -> Result<serde_json::Value, String> {
    let target = project_path(&app, &name)?;
    let metadata = fs::metadata(&target).map_err(|e| e.to_string())?;
    if metadata.len() > MAX_PROJECT_BYTES {
        return Err(format!("Project exceeds the {} MiB size limit.", MAX_PROJECT_BYTES / (1024 * 1024)));
    }
    let bytes = fs::read(target).map_err(|e| e.to_string())?;
    let scene: serde_json::Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    scene_validation::validate_preview_scene(&scene)?;
    Ok(scene)
}

fn blender_paths(app: &AppHandle) -> Result<(PathBuf, PathBuf), String> {
    let data = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let bridge_dir = data.join("bridge");
    let workspace = data.join("blender-workspace");
    fs::create_dir_all(&bridge_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&workspace).map_err(|e| e.to_string())?;
    let script = bridge_dir.join("axiom_blender_bridge.py");
    fs::write(&script, BLENDER_BRIDGE).map_err(|e| e.to_string())?;
    Ok((script, workspace))
}

fn send_blender_request(
    session: &mut BlenderSession,
    operation: BlenderOperation,
    args: serde_json::Value,
) -> Result<serde_json::Value, String> {
    if session.child.try_wait().map_err(|e| e.to_string())?.is_some() {
        return Err("Blender bridge process has exited. Reconnect to Blender.".into());
    }
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?.as_nanos();
    let request_id = format!("axiom-{nonce}");
    let request = BridgeRequest::new(request_id.clone(), operation, args)
        .map_err(|e| format!("Invalid Blender bridge request: {e:?}"))?;
    let encoded = request.encode_line().map_err(|e| format!("Could not encode Blender request: {e:?}"))?;
    session.stdin.write_all(&encoded).map_err(|e| format!("Could not write to Blender bridge: {e}"))?;
    session.stdin.flush().map_err(|e| format!("Could not flush Blender request: {e}"))?;

    let line = session.responses.recv_timeout(BLENDER_REQUEST_TIMEOUT)
        .map_err(|error| match error {
            mpsc::RecvTimeoutError::Timeout => "Blender request timed out after 30 seconds.".to_owned(),
            mpsc::RecvTimeoutError::Disconnected => "Blender bridge output closed unexpectedly.".to_owned(),
        })??;
    if line.len() > MAX_LINE_BYTES {
        return Err("Blender response exceeded the 4 MiB protocol limit.".into());
    }
    let response = BridgeResponse::decode_line(&line, &request_id)
        .map_err(|e| format!("Invalid Blender bridge response: {e:?}"))?;
    if !response.ok {
        return Err(response.error.map(|e| format!("Blender {}: {}", e.code, e.message))
            .unwrap_or_else(|| "Blender returned an unspecified error.".into()));
    }
    response.result.ok_or_else(|| "Blender returned no result payload.".into())
}

fn spawn_blender_session(app: &AppHandle) -> Result<BlenderSession, String> {
    let executable = std::env::var("AXIOM3D_BLENDER_EXECUTABLE").unwrap_or_else(|_| "blender".into());
    let (script, workspace) = blender_paths(app)?;
    let mut child = Command::new(&executable)
        .args(["--background", "--factory-startup", "--python"])
        .arg(&script)
        .args(["--", "--stdio"])
        .current_dir(&workspace)
        .env("AXIOM3D_WORKSPACE", &workspace)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Could not launch Blender ({executable}): {e}. Set AXIOM3D_BLENDER_EXECUTABLE if Blender is not on PATH."))?;

    let stdin = child.stdin.take().ok_or("Blender stdin pipe was unavailable.")?;
    let stdout = child.stdout.take().ok_or("Blender stdout pipe was unavailable.")?;
    let (sender, responses) = mpsc::channel();
    thread::spawn(move || {
        let mut reader = std::io::BufReader::new(stdout);
        loop {
            let mut line = Vec::new();
            loop {
                let available = match reader.fill_buf() {
                    Ok(bytes) => bytes,
                    Err(error) => {
                        let _ = sender.send(Err(format!("Could not read Blender response: {error}")));
                        return;
                    }
                };
                if available.is_empty() {
                    let message = if line.is_empty() {
                        "Blender closed its stdout pipe.".to_owned()
                    } else {
                        "Blender closed stdout in the middle of a response line.".to_owned()
                    };
                    let _ = sender.send(Err(message));
                    return;
                }
                let newline = available.iter().position(|byte| *byte == b'\n');
                let take = newline.map_or(available.len(), |position| position + 1);
                if line.len() + take > MAX_LINE_BYTES {
                    let _ = sender.send(Err("Blender response exceeded the 4 MiB protocol limit.".into()));
                    return;
                }
                let chunk = available[..take].to_vec();
                reader.consume(take);
                line.extend_from_slice(&chunk);
                if newline.is_some() {
                    break;
                }
            }
            if sender.send(Ok(line)).is_err() {
                break;
            }
        }
    });

    Ok(BlenderSession { child, stdin, responses })
}

#[tauri::command]
fn blender_connect(app: AppHandle, state: State<'_, BlenderSessionState>) -> Result<serde_json::Value, String> {
    let mut guard = state.0.lock().map_err(|_| "Blender session lock is poisoned.")?;
    if guard.as_mut().and_then(|session| session.child.try_wait().ok().flatten()).is_some() {
        *guard = None;
    }
    if guard.is_none() {
        *guard = Some(spawn_blender_session(&app)?);
    }
    let session = guard.as_mut().ok_or("Blender session could not be started.")?;
    match send_blender_request(session, BlenderOperation::Capabilities, serde_json::json!({})) {
        Ok(capabilities) => Ok(capabilities),
        Err(error) => {
            *guard = None;
            Err(error)
        }
    }
}

#[tauri::command]
fn blender_request(
    state: State<'_, BlenderSessionState>,
    operation: BlenderOperation,
    args: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let mut guard = state.0.lock().map_err(|_| "Blender session lock is poisoned.")?;
    let session = guard.as_mut().ok_or("Blender is not connected. Connect first.")?;
    let result = send_blender_request(session, operation, args);
    if result.is_err() {
        *guard = None;
    }
    result
}

#[tauri::command]
fn validate_scene(scene: serde_json::Value) -> Result<serde_json::Value, String> {
    scene_validation::validate_preview_scene(&scene)
}

#[tauri::command]
fn commit_scene_transaction(
    scene: serde_json::Value,
    state: State<'_, CanonicalSceneState>,
) -> Result<serde_json::Value, String> {
    let incoming = scene_validation::build_preview_scene(&scene)?;
    let mut current = state.0.lock().map_err(|_| "Canonical scene lock is poisoned.")?;
    let revision = commit_preview_scene(&mut current, incoming)?;
    Ok(serde_json::json!({
        "revision": revision,
        "node_count": current.nodes.len(),
        "committed": true
    }))
}

#[tauri::command]
fn blender_disconnect(state: State<'_, BlenderSessionState>) -> Result<(), String> {
    let mut guard = state.0.lock().map_err(|_| "Blender session lock is poisoned.")?;
    *guard = None;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(BlenderSessionState::default())
        .manage(CanonicalSceneState::default())
        .invoke_handler(tauri::generate_handler![
            save_scene,
            load_scene,
            validate_scene,
            commit_scene_transaction,
            blender_connect,
            blender_request,
            blender_disconnect,
            agent::agent_chat
        ])
        .run(tauri::generate_context!())
        .expect("failed to launch Axiom3D desktop shell");
}


#[cfg(test)]
mod atomic_save_tests {
    use super::{commit_preview_scene, safe_project_target, scene_validation, write_file_safely, Scene};
    use std::{fs, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};

    fn test_dir() -> PathBuf {
        let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let path = std::env::temp_dir().join(format!("axiom3d-atomic-save-{}-{nonce}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn atomically_creates_and_replaces_project_without_removing_old_copy_first() {
        let dir = test_dir();
        let target = dir.join("project.axiom.json");
        write_file_safely(&target, br#"{"revision":1}"#).unwrap();
        assert_eq!(fs::read(&target).unwrap(), br#"{"revision":1}"#);

        write_file_safely(&target, br#"{"revision":2}"#).unwrap();
        assert_eq!(fs::read(&target).unwrap(), br#"{"revision":2}"#);

        let leftovers: Vec<_> = fs::read_dir(&dir).unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|name| name.ends_with(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "temporary files were left behind: {leftovers:?}");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn failed_staging_does_not_modify_existing_project() {
        let dir = test_dir();
        let target = dir.join("project.axiom.json");
        fs::write(&target, b"known-good").unwrap();
        let missing_parent_target = dir.join("missing").join("project.axiom.json");
        assert!(write_file_safely(&missing_parent_target, b"replacement").is_err());
        assert_eq!(fs::read(&target).unwrap(), b"known-good");
        fs::remove_dir_all(dir).unwrap();
    }
    #[cfg(unix)]
    #[test]
    fn rejects_project_symlinks_that_escape_the_projects_directory() {
        use std::os::unix::fs::symlink;
        let dir = test_dir();
        let root = dir.join("projects");
        fs::create_dir_all(&root).unwrap();
        let outside = dir.join("outside.axiom.json");
        fs::write(&outside, b"outside").unwrap();
        symlink(&outside, root.join("linked.axiom.json")).unwrap();
        assert!(safe_project_target(&root, "linked.axiom.json").is_err());
        fs::remove_dir_all(dir).unwrap();
    }


    #[test]
    fn preview_edits_commit_through_revision_checked_scene_transactions() {
        let mut canonical = Scene::default();
        let first = scene_validation::build_preview_scene(&serde_json::json!({
            "schema_version": 1,
            "nodes": [{
                "id":"cube-1","name":"Cube","kind":"cube",
                "transform":{"translation":[0.0,0.6,0.0],"scale":[1.0,1.0,1.0]}
            }]
        })).unwrap();
        assert_eq!(commit_preview_scene(&mut canonical, first), Ok(1));
        assert_eq!(canonical.nodes.len(), 1);

        let second = scene_validation::build_preview_scene(&serde_json::json!({
            "schema_version": 1,
            "nodes": [{
                "id":"cube-1","name":"Cube","kind":"cube",
                "transform":{"translation":[2.0,0.6,0.0],"scale":[1.0,1.0,1.0]}
            }]
        })).unwrap();
        assert_eq!(commit_preview_scene(&mut canonical, second), Ok(2));
        assert_eq!(canonical.revision, 2);
        assert_eq!(canonical.nodes.values().next().unwrap().transform.translation.x, 2.0);
    }

    #[test]
    fn invalid_preview_scene_never_advances_canonical_revision() {
        let canonical = Scene::default();
        let invalid = scene_validation::build_preview_scene(&serde_json::json!({
            "schema_version": 1,
            "nodes": [{
                "id":"bad","name":"Bad","kind":"cube",
                "transform":{"translation":[0.0,0.0,0.0],"scale":[1.0,0.0,1.0]}
            }]
        }));
        assert!(invalid.is_err());
        assert_eq!(canonical.revision, 0);
        assert!(canonical.nodes.is_empty());
    }


}
