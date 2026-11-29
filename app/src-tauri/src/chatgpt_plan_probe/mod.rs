//! An explicit Windows feasibility test. Product turns and Codex never call this module.
mod http;
mod windows_crypto;

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Write,
    path::Path,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Emitter, Url};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    sync::Mutex,
};

const ISSUER: &str = "https://auth.openai.com";
const AUTHORIZE: &str = "https://auth.openai.com/api/accounts/authorize";
const TOKEN: &str = "https://auth.openai.com/api/accounts/oauth/token";
const DISCOVERY: &str = "https://auth.openai.com/.well-known/openid-configuration";
const RESOURCE: &str = "https://api.openai.com/v1";
const PLAN_SCOPE: &str = "chatgpt.tokens.use.direct";
const SCOPES: &str = "openid profile email offline_access resource.invoke chatgpt.tokens.use.direct";
const DYNAMIC_CLIENT: &str = "dynamic_agent_client";
const CALLBACK: &str = "/auth/callback";
static SESSION: Mutex<()> = Mutex::const_new(());

#[derive(Deserialize, Serialize)]
struct Registration {
    client_id: String,
    subject: String,
    email: Option<String>,
    credentials: Option<Credentials>,
}

#[derive(Deserialize, Serialize)]
struct Credentials {
    access_token: String,
    refresh_token: String,
    id_token: String,
    scope: String,
    expires_at: u64,
}

impl Credentials {
    fn can_use_plan(&self) -> bool {
        [PLAN_SCOPE, "resource.invoke"]
            .iter()
            .all(|scope| self.scope.split_ascii_whitespace().any(|v| v == *scope))
    }
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    refresh_token: Option<String>,
    id_token: Option<String>,
    token_type: String,
    scope: Option<String>,
    expires_in: u64,
}

#[derive(Serialize)]
pub(crate) struct Status {
    registered: bool,
    signed_in: bool,
    plan_granted: bool,
    email: Option<String>,
}

#[derive(Deserialize, Serialize)]
pub(crate) struct Model {
    slug: String,
    display_name: String,
    #[serde(skip_serializing)]
    visibility: String,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn path(file: &str) -> std::path::PathBuf {
    crate::app_data().join("chatgpt-plan-probe").join(file)
}

fn save(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let parent = path.parent().ok_or("CHATGPT_PLAN_LOCAL_STORAGE")?;
    fs::create_dir_all(parent).map_err(|_| "CHATGPT_PLAN_LOCAL_STORAGE")?;
    let tmp = parent.join(format!("{}.tmp", crate::project_id()));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)
        .map_err(|_| "CHATGPT_PLAN_LOCAL_STORAGE")?;
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    if written.and_then(|()| fs::rename(&tmp, path)).is_err() {
        let _ = fs::remove_file(&tmp);
        return Err("CHATGPT_PLAN_LOCAL_STORAGE".into());
    }
    Ok(())
}

fn host() -> Result<String, String> {
    let path = path("host-id");
    match fs::read_to_string(&path) {
        Ok(id) if id.starts_with("urn:uuid:") && id.len() == 45 => return Ok(id),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        _ => return Err("CHATGPT_PLAN_LOCAL_STORAGE".into()),
    }
    let mut bytes = windows_crypto::random::<16>()?;
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let hex = bytes.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    let id = format!(
        "urn:uuid:{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    );
    save(&path, id.as_bytes())?;
    Ok(id)
}

fn registration() -> Result<Option<Registration>, String> {
    match fs::read(path("registration.dpapi")) {
        Ok(bytes) if bytes.len() <= 131_072 => {
            let mut clear = windows_crypto::protected(&bytes, false)?;
            let decoded = serde_json::from_slice(&clear).map_err(|_| "CHATGPT_PLAN_LOCAL_STORAGE");
            clear.fill(0);
            Ok(Some(decoded?))
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        _ => Err("CHATGPT_PLAN_LOCAL_STORAGE".into()),
    }
}

fn persist(registration: &Registration) -> Result<(), String> {
    let mut bytes = serde_json::to_vec(registration).map_err(|_| "CHATGPT_PLAN_LOCAL_STORAGE")?;
    let encrypted = windows_crypto::protected(&bytes, true);
    bytes.fill(0);
    save(&path("registration.dpapi"), &encrypted?)
}

fn status(registration: Option<&Registration>) -> Status {
    let credentials = registration.and_then(|row| row.credentials.as_ref());
    Status {
        registered: registration.is_some(),
        signed_in: credentials.is_some(),
        plan_granted: credentials.is_some_and(Credentials::can_use_plan),
        email: registration.and_then(|row| row.email.clone()),
    }
}

fn begin() -> Result<tokio::sync::MutexGuard<'static, ()>, String> {
    SESSION.try_lock().map_err(|_| "CHATGPT_PLAN_BUSY".into())
}

#[tauri::command]
pub(crate) fn chatgpt_plan_status() -> Result<Status, String> {
    Ok(status(registration()?.as_ref()))
}

fn callback_values(target: &str, state: &str) -> Option<Result<(String, Option<String>), &'static str>> {
    if !target.starts_with("/auth/callback?") || target.len() > 8192 {
        return None;
    }
    let url = Url::parse(&format!("http://127.0.0.1{target}")).ok()?;
    let single = |name: &str| {
        let mut values = url
            .query_pairs()
            .filter(|(key, _)| key == name)
            .map(|(_, value)| value.into_owned());
        let value = values.next()?;
        (values.next().is_none() && !value.is_empty()).then_some(value)
    };
    if single("state").as_deref() != Some(state) {
        return None;
    }
    if url.query_pairs().any(|(key, _)| key == "error") {
        return Some(Err("CHATGPT_PLAN_CONSENT_DENIED"));
    }
    let Some(code) = single("code") else {
        return Some(Err("CHATGPT_PLAN_CALLBACK_INVALID"));
    };
    let client = single("client_id");
    if client.is_none() && url.query_pairs().any(|(key, _)| key == "client_id") {
        return Some(Err("CHATGPT_PLAN_CALLBACK_INVALID"));
    }
    Some(Ok((code, client)))
}

async fn callback(listener: TcpListener, state: &str) -> Result<(String, Option<String>), String> {
    tokio::time::timeout(Duration::from_secs(240), async {
        loop {
            let (mut stream, _) = listener.accept().await.map_err(|_| "CHATGPT_PLAN_CALLBACK_INVALID")?;
            let request = tokio::time::timeout(Duration::from_secs(2), async {
                let mut bytes = Vec::new();
                let mut buffer = [0; 1024];
                while bytes.len() < 16384 {
                    let count = stream.read(&mut buffer).await.ok()?;
                    if count == 0 { return None; }
                    bytes.extend_from_slice(&buffer[..count]);
                    if bytes.windows(4).any(|w| w == b"\r\n\r\n") {
                        let first = std::str::from_utf8(&bytes).ok()?.lines().next()?;
                        return callback_values(first.strip_prefix("GET ")?.split_once(' ')?.0, state);
                    }
                }
                None
            }).await.ok().flatten();
            let (status, message) = match &request {
                Some(Ok(_)) => ("200 OK", "Return to Nexus to see the ChatGPT connection result."),
                Some(Err(_)) => ("400 Bad Request", "Authorization did not complete. Return to Nexus."),
                None => ("400 Bad Request", "No matching Nexus authorization attempt."),
            };
            let reply = format!("HTTP/1.1 {status}\r\nContent-Type: text/plain; charset=utf-8\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{message}", message.len());
            let _ = tokio::time::timeout(Duration::from_secs(1), stream.write_all(reply.as_bytes())).await;
            if let Some(result) = request { return result.map_err(str::to_owned); }
        }
    }).await.map_err(|_| "CHATGPT_PLAN_AUTH_TIMEOUT")?
}

async fn discovery_endpoint(field: &str) -> Result<String, String> {
    let metadata: Value = serde_json::from_str(&http::request(DISCOVERY, None, None).await?)
        .map_err(|_| "CHATGPT_PLAN_DISCOVERY_INVALID")?;
    let endpoint = metadata[field]
        .as_str()
        .and_then(|value| Url::parse(value).ok())
        .filter(|url| {
            url.scheme() == "https"
                && url.host_str() == Some("auth.openai.com")
                && url.port().is_none()
                && url.username().is_empty()
                && url.password().is_none()
                && url.fragment().is_none()
        })
        .ok_or("CHATGPT_PLAN_DISCOVERY_INVALID")?;
    if metadata["issuer"].as_str() != Some(ISSUER) {
        return Err("CHATGPT_PLAN_DISCOVERY_INVALID".into());
    }
    Ok(endpoint.to_string())
}

fn decode(value: &str) -> Result<Vec<u8>, &'static str> {
    URL_SAFE_NO_PAD
        .decode(value)
        .map_err(|_| "CHATGPT_PLAN_ID_TOKEN_INVALID")
}

async fn identity(token: &str, client_id: &str, nonce: &str) -> Result<(String, Option<String>), String> {
    const INVALID: &str = "CHATGPT_PLAN_ID_TOKEN_INVALID";
    let (input, sig) = token.rsplit_once('.').ok_or(INVALID)?;
    let (header, claims) = input.split_once('.').ok_or(INVALID)?;
    let header: Value = serde_json::from_slice(&decode(header)?).map_err(|_| INVALID)?;
    let kid = header["kid"]
        .as_str()
        .filter(|kid| !kid.is_empty())
        .ok_or(INVALID)?;
    if header["alg"].as_str() != Some("RS256") || header.get("crit").is_some() {
        return Err(INVALID.into());
    }
    let jwks_url = discovery_endpoint("jwks_uri").await?;
    let jwks: Value =
        serde_json::from_str(&http::request(&jwks_url, None, None).await?).map_err(|_| INVALID)?;
    let key = jwks["keys"]
        .as_array()
        .and_then(|keys| {
            keys.iter().find(|key| {
                key["kid"].as_str() == Some(kid)
                    && key["kty"].as_str() == Some("RSA")
                    && key["alg"].as_str().unwrap_or("RS256") == "RS256"
                    && key["use"].as_str().unwrap_or("sig") == "sig"
            })
        })
        .ok_or(INVALID)?;
    let modulus = decode(key["n"].as_str().ok_or(INVALID)?)?;
    let exponent = decode(key["e"].as_str().ok_or(INVALID)?)?;
    if !windows_crypto::verify_rs256(
        &modulus,
        &exponent,
        &Sha256::digest(input.as_bytes()),
        &decode(sig)?,
    ) {
        return Err(INVALID.into());
    }
    let claims: Value = serde_json::from_slice(&decode(claims)?).map_err(|_| INVALID)?;
    let audience = &claims["aud"];
    let valid_audience = audience.as_str() == Some(client_id)
        || audience.as_array().is_some_and(|entries| {
            entries.iter().any(|entry| entry.as_str() == Some(client_id))
                && (entries.len() == 1 || claims["azp"].as_str() == Some(client_id))
        });
    if claims["iss"].as_str() != Some(ISSUER)
        || !valid_audience
        || claims
            .get("azp")
            .is_some_and(|azp| azp.as_str() != Some(client_id))
        || claims["exp"].as_u64().is_none_or(|exp| exp <= now())
        || claims["nonce"].as_str() != Some(nonce)
    {
        return Err(INVALID.into());
    }
    let subject = claims["sub"]
        .as_str()
        .filter(|value| !value.is_empty())
        .ok_or(INVALID)?;
    Ok((subject.into(), claims["email"].as_str().map(str::to_owned)))
}

async fn tokens(fields: &[(&str, &str)]) -> Result<TokenResponse, String> {
    let response = http::request(TOKEN, None, Some(&http::form(fields))).await?;
    let value: TokenResponse = serde_json::from_str(&response).map_err(|_| "CHATGPT_PLAN_TOKEN_INVALID")?;
    if !value.token_type.eq_ignore_ascii_case("bearer")
        || value.access_token.is_empty()
        || value.expires_in == 0
    {
        return Err("CHATGPT_PLAN_TOKEN_INVALID".into());
    }
    Ok(value)
}

#[tauri::command]
pub(crate) async fn chatgpt_plan_authorize() -> Result<Status, String> {
    let _guard = begin()?;
    let previous = registration()?;
    let client = previous
        .as_ref()
        .map_or(DYNAMIC_CLIENT, |row| row.client_id.as_str());
    let host = host()?;
    let state = URL_SAFE_NO_PAD.encode(windows_crypto::random::<32>()?);
    let nonce = URL_SAFE_NO_PAD.encode(windows_crypto::random::<32>()?);
    let verifier = URL_SAFE_NO_PAD.encode(windows_crypto::random::<32>()?);
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
        .await
        .map_err(|_| "CHATGPT_PLAN_CALLBACK_INVALID")?;
    let port = listener
        .local_addr()
        .map_err(|_| "CHATGPT_PLAN_CALLBACK_INVALID")?
        .port();
    let redirect = format!("http://127.0.0.1:{port}{CALLBACK}");
    let mut auth = Url::parse(AUTHORIZE).expect("fixed URL");
    {
        let mut params = auth.query_pairs_mut();
        params.extend_pairs([
            ("client_id", client),
            ("ext_agent_host_id", &host),
            ("response_type", "code"),
            ("redirect_uri", &redirect),
            ("scope", SCOPES),
            ("resource", RESOURCE),
            ("state", &state),
            ("nonce", &nonce),
            ("code_challenge_method", "S256"),
            ("code_challenge", &challenge),
        ]);
        if client == DYNAMIC_CLIENT {
            params.append_pair("agent_name_hint", "Nexus");
        } else if !previous
            .as_ref()
            .and_then(|row| row.credentials.as_ref())
            .is_some_and(Credentials::can_use_plan)
        {
            params.append_pair("prompt", "consent");
        }
    }
    crate::windows_desktop::open(std::ffi::OsStr::new(auth.as_str()))
        .map_err(|_| "CHATGPT_PLAN_BROWSER_UNAVAILABLE")?;
    let (code, issued) = callback(listener, &state).await?;
    let issued = if client == DYNAMIC_CLIENT {
        issued
            .filter(|value| value.starts_with("oaiapp_"))
            .ok_or("CHATGPT_PLAN_CALLBACK_INVALID")?
    } else if issued.as_deref().is_none_or(|value| value == client) {
        client.to_owned()
    } else {
        return Err("CHATGPT_PLAN_CALLBACK_INVALID".into());
    };
    let result = tokens(&[
        ("grant_type", "authorization_code"),
        ("client_id", &issued),
        ("code", &code),
        ("code_verifier", &verifier),
        ("redirect_uri", &redirect),
        ("resource", RESOURCE),
    ])
    .await?;
    let id_token = result.id_token.ok_or("CHATGPT_PLAN_ID_TOKEN_INVALID")?;
    let (subject, email) = identity(&id_token, &issued, &nonce).await?;
    if previous.as_ref().is_some_and(|row| row.subject != subject) {
        return Err("CHATGPT_PLAN_ID_TOKEN_INVALID".into());
    }
    let row = Registration {
        client_id: issued,
        subject,
        email,
        credentials: Some(Credentials {
            id_token,
            refresh_token: result.refresh_token.unwrap_or_default(),
            access_token: result.access_token,
            scope: result.scope.unwrap_or_default(),
            expires_at: now().saturating_add(result.expires_in),
        }),
    };
    persist(&row)?;
    Ok(status(Some(&row)))
}

async fn session(refresh: bool) -> Result<Registration, String> {
    let mut row = registration()?.ok_or("CHATGPT_PLAN_REAUTHORIZE")?;
    let credentials = row.credentials.as_mut().ok_or("CHATGPT_PLAN_REAUTHORIZE")?;
    if !credentials.can_use_plan() {
        return Err("CHATGPT_PLAN_CONSENT_DENIED".into());
    }
    if refresh || credentials.expires_at <= now().saturating_add(90) {
        if credentials.refresh_token.is_empty() {
            return Err("CHATGPT_PLAN_REAUTHORIZE".into());
        }
        let result = tokens(&[
            ("grant_type", "refresh_token"),
            ("client_id", &row.client_id),
            ("refresh_token", &credentials.refresh_token),
            ("resource", RESOURCE),
        ])
        .await;
        let result = match result {
            Err(error) if error == "CHATGPT_PLAN_REAUTHORIZE" => {
                row.credentials = None;
                persist(&row)?;
                return Err(error);
            }
            other => other?,
        };
        credentials.access_token = result.access_token;
        credentials.expires_at = now().saturating_add(result.expires_in);
        if let Some(refresh_token) = result.refresh_token {
            credentials.refresh_token = refresh_token;
        }
        if let Some(scope) = result.scope {
            credentials.scope = scope;
        }
        persist(&row)?;
        if !row.credentials.as_ref().is_some_and(Credentials::can_use_plan) {
            return Err("CHATGPT_PLAN_CONSENT_DENIED".into());
        }
    }
    Ok(row)
}

async fn models(token: &str) -> Result<Vec<Model>, String> {
    #[derive(Deserialize)]
    struct Catalog {
        models: Vec<Model>,
    }
    let catalog = http::request("https://api.openai.com/v1/models", Some(token), None).await?;
    let catalog: Catalog = serde_json::from_str(&catalog).map_err(|_| "CHATGPT_PLAN_CATALOG_INVALID")?;
    let models: Vec<_> = catalog
        .models
        .into_iter()
        .filter(|model| model.visibility == "list" && !model.slug.is_empty())
        .collect();
    if models.is_empty() {
        return Err("CHATGPT_PLAN_MODEL_UNAVAILABLE".into());
    }
    Ok(models)
}

#[tauri::command]
pub(crate) async fn chatgpt_plan_models(refresh: bool) -> Result<Vec<Model>, String> {
    let _guard = begin()?;
    let row = session(refresh).await?;
    let token = &row
        .credentials
        .as_ref()
        .ok_or("CHATGPT_PLAN_REAUTHORIZE")?
        .access_token;
    models(token).await
}

#[tauri::command]
pub(crate) async fn chatgpt_plan_test(app: AppHandle, model: String) -> Result<Value, String> {
    let _guard = begin()?;
    let row = session(false).await?;
    let token = &row
        .credentials
        .as_ref()
        .ok_or("CHATGPT_PLAN_REAUTHORIZE")?
        .access_token;
    if !models(token).await?.iter().any(|entry| entry.slug == model) {
        return Err("CHATGPT_PLAN_MODEL_UNAVAILABLE".into());
    }
    let reported_model = http::infer(token, &model, |delta| {
        let _ = app.emit("chatgpt-plan-probe-delta", delta);
    })
    .await?;
    Ok(json!({"event":"response.completed", "requestedModel":model, "reportedModel":reported_model}))
}

#[tauri::command]
pub(crate) async fn chatgpt_plan_disconnect() -> Result<bool, String> {
    let _guard = begin()?;
    let Some(mut row) = registration()? else {
        return Ok(true);
    };
    let Some(credentials) = row.credentials.take() else {
        return Ok(true);
    };
    let mut revoked = false;
    if !credentials.refresh_token.is_empty() {
        let attempt = async {
            let endpoint = discovery_endpoint("revocation_endpoint").await?;
            let body = http::form(&[
                ("token", &credentials.refresh_token),
                ("token_type_hint", "refresh_token"),
                ("client_id", &row.client_id),
            ]);
            let reply = http::request(&endpoint, None, Some(&body)).await?;
            Ok::<_, String>(reply.trim().is_empty())
        };
        revoked = tokio::time::timeout(Duration::from_secs(20), attempt)
            .await
            .is_ok_and(|result| result.unwrap_or(false));
    }
    persist(&row)?;
    Ok(revoked)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn callback_is_bound_to_state_and_checks_denial_before_code() {
        assert_eq!(
            callback_values("/auth/callback?state=wrong&code=mock", "state"),
            None
        );
        assert_eq!(
            callback_values("/auth/callback?state=state&state=state&code=mock", "state"),
            None
        );
        assert_eq!(
            callback_values(
                "/auth/callback?state=state&code=mock&error=access_denied",
                "state"
            ),
            Some(Err("CHATGPT_PLAN_CONSENT_DENIED"))
        );
        assert_eq!(
            callback_values("/auth/callback?state=state&code=mock&client_id=oaiapp_1", "state"),
            Some(Ok(("mock".into(), Some("oaiapp_1".into()))))
        );
    }
}
