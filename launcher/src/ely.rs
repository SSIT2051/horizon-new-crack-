//! Ely.by sign-in: the Yggdrasil-compatible API at `authserver.ely.by` that launchers and
//! authlib-injector servers use. An Ely.by account signs in with its email (or username) and
//! password once; the launcher keeps the access token and the client token, renews them, and
//! hands the game a session file. Passwords are used for the one request and never stored.
//!
//! The API is Yggdrasil's: `/auth/authenticate`, `/auth/refresh`, `/auth/validate`, and the
//! profile at `/session/minecraft/profile/<uuid>` with its base64 `textures` property. Textures
//! live under `textures.ely.by`; their `http` URLs are rewritten to `https` because the
//! launcher's picture cache only speaks TLS.
use crate::account::{Account, Provider};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Where Ely.by's authserver is; `HORIZON_ELY_AUTH` overrides it (a mock, or a mirror).
pub const DEFAULT_AUTH: &str = "https://authserver.ely.by";
/// A token that doesn't read as a JWT is taken to last this long.
const ASSUMED_LIFE: u64 = 12 * 3600;

/// The authserver to talk to: the run-time override, or Ely.by's own.
pub fn base() -> String {
    std::env::var("HORIZON_ELY_AUTH")
        .ok()
        .map(|u| u.trim().trim_end_matches('/').to_owned())
        .filter(|u| !u.is_empty())
        .unwrap_or_else(|| DEFAULT_AUTH.to_owned())
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn request_to(method: &str, url: &str) -> ureq::Request {
    crate::proxy::agent(
        ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(20))
            .user_agent(&format!("horizon-launcher/{}", crate::backend::VERSION)),
        url,
    )
    .build()
    .request(method, url)
}

fn send(request: ureq::Request, body: Option<Value>, service: &str) -> Result<(u16, Value), Error> {
    let result = match body {
        None => request.call(),
        Some(value) => request.set("Accept", "application/json").send_json(value),
    };
    let response = match result {
        Ok(r) => r,
        Err(ureq::Error::Status(_, r)) => r,
        Err(ureq::Error::Transport(_)) => return Err(Error::Unreachable(service.to_owned())),
    };
    let status = response.status();
    let text = response.into_string().unwrap_or_default();
    Ok((status, serde_json::from_str(&text).unwrap_or(Value::Null)))
}

fn str_field(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(Value::as_str).map(str::to_owned)
}

/// Why an Ely.by request failed, in words a player can act on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The email/username and password don't match an Ely.by account.
    InvalidCredentials,
    /// The access token is no longer good (expired, revoked, or another account now).
    InvalidSession,
    /// No answer from Ely.by.
    Unreachable(String),
    /// Anything else, with the service's message.
    Other(String),
}

impl Error {
    pub fn message(&self) -> String {
        match self {
            Self::InvalidCredentials => "That Ely.by email or password is wrong.".into(),
            Self::InvalidSession => "Your Ely.by sign-in expired. Sign in again.".into(),
            Self::Unreachable(service) => {
                format!("Could not reach {service}. Check your internet connection.")
            }
            Self::Other(message) => message.clone(),
        }
    }

    /// Whether the player must sign in again rather than retry.
    pub fn sign_in_again(&self) -> bool {
        matches!(self, Self::InvalidSession)
    }
}

fn error_of(status: u16, v: &Value) -> Error {
    let code = v.get("error").and_then(Value::as_str).unwrap_or("");
    if matches!(status, 401 | 403) || code == "ForbiddenOperationException" {
        return Error::InvalidSession;
    }
    Error::Other(
        v.get("errorMessage")
            .and_then(Value::as_str)
            .map_or_else(|| format!("Ely.by answered {status}."), str::to_owned),
    )
}

/// A random client token, as Ely.by expects one for each sign-in; the one it returns is kept and
/// sent with every refresh.
pub fn client_token() -> String {
    let mut bytes = [0u8; 16];
    if getrandom::fill(&mut bytes).is_err() {
        return format!("{:x}{:x}", now(), std::process::id());
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A Yggdrasil token pair. Debug never shows either token.
#[derive(Clone)]
pub struct Tokens {
    pub access: String,
    pub client: String,
    pub expires_at: u64,
}

impl std::fmt::Debug for Tokens {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Tokens")
            .field("expires_at", &self.expires_at)
            .finish_non_exhaustive()
    }
}

/// The `exp` of a JWT access token, when it has one.
fn jwt_exp(token: &str) -> Option<u64> {
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
    let payload = token.split('.').nth(1)?;
    let bytes = URL_SAFE_NO_PAD.decode(payload).ok()?;
    let v: Value = serde_json::from_slice(&bytes).ok()?;
    v.get("exp")?.as_u64()
}

fn tokens(v: &Value, client: &str) -> Result<Tokens, Error> {
    let access = str_field(v, "accessToken")
        .ok_or_else(|| Error::Other("Ely.by sent no access token.".into()))?;
    let client = str_field(v, "clientToken").unwrap_or_else(|| client.to_owned());
    let expires_at = jwt_exp(&access).unwrap_or_else(|| now() + ASSUMED_LIFE);
    Ok(Tokens {
        access,
        client,
        expires_at,
    })
}

fn selected_profile(v: &Value) -> Option<Account> {
    let profile = v.get("selectedProfile")?;
    let id = profile.get("id")?.as_str()?;
    let name = profile.get("name")?.as_str()?;
    Some(Account {
        provider: Provider::ElyBy,
        uuid: id.replace('-', "").to_lowercase(),
        name: name.to_owned(),
        skin: None,
        cape: None,
    })
}

/// Sign in with an Ely.by email (or username) and password. Returns the tokens to keep and the
/// Minecraft profile, its skin and cape filled from the profile endpoint when it answers.
pub fn authenticate(
    base: &str,
    username: &str,
    password: &str,
    client: Option<&str>,
) -> Result<(Tokens, Account), Error> {
    let client = client.map(str::to_owned).unwrap_or_else(client_token);
    let body = json!({
        "username": username,
        "password": password,
        "clientToken": client,
        "agent": { "name": "Minecraft", "version": 1 },
        "requestUser": false,
    });
    let (status, v) = send(
        request_to("POST", &format!("{base}/auth/authenticate")),
        Some(body),
        "Ely.by",
    )?;
    if status != 200 {
        return Err(if matches!(status, 401 | 403) {
            Error::InvalidCredentials
        } else {
            error_of(status, &v)
        });
    }
    let tokens = tokens(&v, &client)?;
    let mut account = selected_profile(&v)
        .ok_or_else(|| Error::Other("This Ely.by account has no Minecraft profile.".into()))?;
    if let Ok(Some(profile)) = profile(base, &tokens.access, &account.uuid) {
        account = profile;
    }
    Ok((tokens, account))
}

/// Renew the access token with the client token. An invalid session means sign in again.
pub fn refresh(base: &str, access: &str, client: &str) -> Result<Tokens, Error> {
    let body = json!({
        "accessToken": access,
        "clientToken": client,
        "requestUser": false,
    });
    let (status, v) = send(
        request_to("POST", &format!("{base}/auth/refresh")),
        Some(body),
        "Ely.by",
    )?;
    if status != 200 {
        return Err(error_of(status, &v));
    }
    tokens(&v, client)
}

/// Whether the access token still holds. `Ok(false)` for a token Ely.by refuses.
pub fn validate(base: &str, access: &str, client: &str) -> Result<bool, Error> {
    let body = json!({ "accessToken": access, "clientToken": client });
    let (status, v) = send(
        request_to("POST", &format!("{base}/auth/validate")),
        Some(body),
        "Ely.by",
    )?;
    if matches!(status, 200..=204) {
        Ok(true)
    } else if matches!(status, 401 | 403) {
        Ok(false)
    } else {
        Err(error_of(status, &v))
    }
}

/// The Minecraft profile, with the active skin and cape from its `textures` property. `Ok(None)`
/// when Ely.by has no such profile.
pub fn profile(base: &str, _access: &str, uuid: &str) -> Result<Option<Account>, Error> {
    let uuid = uuid.replace('-', "").to_lowercase();
    let url = format!("{base}/session/minecraft/profile/{uuid}");
    let (status, v) = send(request_to("GET", &url), None, "Ely.by")?;
    if status == 404 || status == 204 {
        return Ok(None);
    }
    if status != 200 {
        return Err(error_of(status, &v));
    }
    let (Some(id), Some(name)) = (str_field(&v, "id"), str_field(&v, "name")) else {
        return Ok(None);
    };
    let mut account = Account {
        provider: Provider::ElyBy,
        uuid: id.replace('-', "").to_lowercase(),
        name,
        skin: None,
        cape: None,
    };
    let textures = v
        .get("properties")
        .and_then(Value::as_array)
        .and_then(|list| {
            list.iter()
                .find(|p| p.get("name").and_then(Value::as_str) == Some("textures"))
        })
        .and_then(|p| p.get("value"))
        .and_then(Value::as_str)
        .and_then(textures);
    if let Some((skin, cape)) = textures {
        account.skin = skin;
        account.cape = cape;
    }
    Ok(Some(account))
}

/// The `SKIN` (URL, model) and `CAPE` URL of a `textures` property's base64 payload.
fn textures(value: &str) -> Option<(Option<(String, String)>, Option<String>)> {
    use base64::{
        engine::general_purpose::{STANDARD, STANDARD_NO_PAD},
        Engine,
    };
    let bytes = STANDARD
        .decode(value)
        .or_else(|_| STANDARD_NO_PAD.decode(value))
        .ok()?;
    let json: Value = serde_json::from_slice(&bytes).ok()?;
    let textures = json.get("textures")?;
    let url = |kind: &str| textures.get(kind)?.get("url")?.as_str().map(https);
    let skin = url("SKIN").map(|url| {
        let slim = textures
            .get("SKIN")
            .and_then(|s| s.get("metadata"))
            .and_then(|m| m.get("model"))
            .and_then(|m| m.as_str())
            == Some("slim");
        (
            url,
            if slim {
                "slim".to_owned()
            } else {
                "classic".to_owned()
            },
        )
    });
    Some((skin, url("CAPE")))
}

/// The picture cache only speaks TLS: Ely.by still hands out `http` texture URLs.
fn https(url: &str) -> String {
    url.strip_prefix("http://")
        .map(|rest| format!("https://{rest}"))
        .unwrap_or_else(|| url.to_owned())
}

/// Ely.by's OAuth 2.0 endpoints for a desktop application. Desktop clients are public: the
/// device-code flow needs no client secret, and the code is confirmed in the browser.
pub const OAUTH_DEVICE_CODE: &str = "https://account.ely.by/api/oauth2/v1/devicecode";
pub const OAUTH_TOKEN: &str = "https://account.ely.by/api/oauth2/v1/token";
pub const OAUTH_INFO: &str = "https://account.ely.by/account/v1/info";
pub const OAUTH_SCOPE: &str = "account_info minecraft_server_session offline_access";

/// The desktop application's client ID: the environment first, then `settings.json`.
pub fn client_id() -> Option<String> {
    std::env::var("HORIZON_ELY_CLIENT_ID")
        .ok()
        .map(|id| id.trim().to_owned())
        .filter(|id| !id.is_empty())
        .or_else(|| crate::backend::Settings::load().ely_client_id)
}

/// A device-code sign-in the player confirms in the browser.
#[derive(Clone, Debug)]
pub struct DeviceCode {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub interval: u64,
    pub expires_in: u64,
}

/// The tokens Ely.by's OAuth flow returns. `access` is also the Minecraft session token.
#[derive(Clone)]
pub struct OAuthTokens {
    pub access: String,
    pub refresh: String,
    pub expires_at: u64,
}

impl std::fmt::Debug for OAuthTokens {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OAuthTokens")
            .field("expires_at", &self.expires_at)
            .finish_non_exhaustive()
    }
}

/// Why one poll of the device-code endpoint did not finish.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PollError {
    /// The player has not confirmed yet.
    Pending,
    /// Ely.by wants the launcher to wait longer.
    SlowDown,
    /// The code expired before the player confirmed it.
    Expired,
    /// The player refused the sign-in.
    Denied,
    /// Anything else, with Ely.by's message.
    Failed(String),
}

impl PollError {
    pub fn message(&self) -> String {
        match self {
            Self::Pending => "Waiting for Ely.by…".into(),
            Self::SlowDown => "Ely.by asked the launcher to slow down.".into(),
            Self::Expired => "The Ely.by code expired. Start again.".into(),
            Self::Denied => "Ely.by sign-in was denied.".into(),
            Self::Failed(message) => message.clone(),
        }
    }
}

fn form_body(pairs: &[(&str, &str)]) -> String {
    pairs
        .iter()
        .map(|(key, value)| format!("{key}={}", value.replace(' ', "+")))
        .collect::<Vec<_>>()
        .join("&")
}

fn send_form(url: &str, pairs: &[(&str, &str)]) -> Result<(u16, Value), Error> {
    let result = request_to("POST", url)
        .set("Content-Type", "application/x-www-form-urlencoded")
        .set("Accept", "application/json")
        .send_string(&form_body(pairs));
    let response = match result {
        Ok(r) => r,
        Err(ureq::Error::Status(_, r)) => r,
        Err(ureq::Error::Transport(_)) => return Err(Error::Unreachable("Ely.by".to_owned())),
    };
    let status = response.status();
    let text = response.into_string().unwrap_or_default();
    Ok((status, serde_json::from_str(&text).unwrap_or(Value::Null)))
}

fn get_json(url: &str, bearer: &str) -> Result<(u16, Value), Error> {
    let result = request_to("GET", url)
        .set("Authorization", &format!("Bearer {bearer}"))
        .call();
    let response = match result {
        Ok(r) => r,
        Err(ureq::Error::Status(_, r)) => r,
        Err(ureq::Error::Transport(_)) => return Err(Error::Unreachable("Ely.by".to_owned())),
    };
    let status = response.status();
    let text = response.into_string().unwrap_or_default();
    Ok((status, serde_json::from_str(&text).unwrap_or(Value::Null)))
}

fn oauth_tokens(v: &Value) -> Result<OAuthTokens, Error> {
    let access = str_field(v, "access_token")
        .ok_or_else(|| Error::Other("Ely.by sent no access token.".into()))?;
    let refresh = str_field(v, "refresh_token").unwrap_or_default();
    let expires_at = v
        .get("expires_in")
        .and_then(Value::as_u64)
        .map(|seconds| now() + seconds)
        .or_else(|| jwt_exp(&access))
        .unwrap_or_else(|| now() + ASSUMED_LIFE);
    Ok(OAuthTokens {
        access,
        refresh,
        expires_at,
    })
}

fn poll_error(status: u16, v: &Value) -> PollError {
    match v.get("error").and_then(Value::as_str).unwrap_or("") {
        "authorization_pending" => PollError::Pending,
        "slow_down" => PollError::SlowDown,
        "expired_token" => PollError::Expired,
        "access_denied" => PollError::Denied,
        _ => PollError::Failed(
            v.get("error_description")
                .and_then(Value::as_str)
                .map_or_else(|| format!("Ely.by answered {status}."), str::to_owned),
        ),
    }
}

/// Start a device-code sign-in: the code the player confirms in the browser.
pub fn device_code(client_id: &str) -> Result<DeviceCode, Error> {
    let (status, v) = send_form(
        OAUTH_DEVICE_CODE,
        &[("client_id", client_id), ("scope", OAUTH_SCOPE)],
    )?;
    if status != 200 {
        return Err(error_of(status, &v));
    }
    let device_code = str_field(&v, "device_code")
        .ok_or_else(|| Error::Other("Ely.by sent no device code.".into()))?;
    let user_code = str_field(&v, "user_code")
        .ok_or_else(|| Error::Other("Ely.by sent no user code.".into()))?;
    let verification_uri =
        str_field(&v, "verification_uri").unwrap_or_else(|| "https://account.ely.by/code".into());
    let interval = v
        .get("interval")
        .and_then(Value::as_u64)
        .unwrap_or(5)
        .max(1);
    let expires_in = v.get("expires_in").and_then(Value::as_u64).unwrap_or(600);
    Ok(DeviceCode {
        device_code,
        user_code,
        verification_uri,
        interval,
        expires_in,
    })
}

/// One poll. `Pending` and `SlowDown` mean wait and poll again; the caller owns the sleep.
pub fn poll_token(client_id: &str, device: &DeviceCode) -> Result<OAuthTokens, PollError> {
    let (status, v) = send_form(
        OAUTH_TOKEN,
        &[
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
            ("device_code", device.device_code.as_str()),
            ("client_id", client_id),
        ],
    )
    .map_err(|e| PollError::Failed(e.message()))?;
    if status == 200 {
        return oauth_tokens(&v).map_err(|e| PollError::Failed(e.message()));
    }
    Err(poll_error(status, &v))
}

/// Renew an OAuth session with its refresh token. No client secret: desktop clients are public.
pub fn oauth_refresh(client_id: &str, refresh: &str) -> Result<OAuthTokens, Error> {
    let (status, v) = send_form(
        OAUTH_TOKEN,
        &[
            ("grant_type", "refresh_token"),
            ("client_id", client_id),
            ("refresh_token", refresh),
        ],
    )?;
    if status != 200 {
        return Err(error_of(status, &v));
    }
    let mut tokens = oauth_tokens(&v)?;
    if tokens.refresh.is_empty() {
        tokens.refresh = refresh.to_owned();
    }
    Ok(tokens)
}

/// The profile behind an OAuth access token: `account/v1/info` gives the UUID and name, then the
/// usual profile endpoint fills the skin and cape.
pub fn oauth_profile(base: &str, access: &str) -> Result<Account, Error> {
    let (status, v) = get_json(OAUTH_INFO, access)?;
    if status != 200 {
        return Err(error_of(status, &v));
    }
    let uuid = str_field(&v, "uuid").ok_or_else(|| Error::Other("Ely.by sent no UUID.".into()))?;
    let name =
        str_field(&v, "username").ok_or_else(|| Error::Other("Ely.by sent no username.".into()))?;
    let mut account = Account {
        provider: Provider::ElyBy,
        uuid: uuid.replace('-', "").to_lowercase(),
        name,
        skin: None,
        cape: None,
    };
    if let Ok(Some(profile)) = profile(base, access, &account.uuid) {
        account = profile;
    }
    Ok(account)
}

/// authlib-injector's release metadata (its `download_url` and `sha256`).
pub const INJECTOR_LATEST: &str = "https://authlib-injector.yushi.moe/artifact/latest.json";
/// What the agent is pointed at: Ely.by's own authlib-injector entry.
pub const INJECTOR_AGENT: &str = "ely.by";

/// The game's authlib-injector jar, downloaded (and checksum-verified) into `dir` once.
/// `HORIZON_ELY_INJECTOR` overrides the release metadata, `HORIZON_ELY_INJECTOR_JAR` the jar
/// itself (a local copy, or a test's).
pub fn ensure_injector(
    dir: &Path,
    fetch: &dyn Fn(&str) -> Result<Vec<u8>, String>,
    log: &dyn Fn(String),
) -> Result<PathBuf, String> {
    if let Ok(path) = std::env::var("HORIZON_ELY_INJECTOR_JAR") {
        let path = PathBuf::from(path);
        return path
            .is_file()
            .then_some(path.clone())
            .ok_or_else(|| format!("{}: not found", path.display()));
    }
    let jar = dir.join("authlib-injector.jar");
    if jar.is_file() && std::fs::metadata(&jar).is_ok_and(|m| m.len() > 0) {
        return Ok(jar);
    }
    let latest = std::env::var("HORIZON_ELY_INJECTOR").unwrap_or_else(|_| INJECTOR_LATEST.into());
    let meta: Value = serde_json::from_slice(&fetch(&latest)?)
        .map_err(|e| format!("authlib-injector's release: {e}"))?;
    let url = meta["download_url"]
        .as_str()
        .ok_or("authlib-injector's release has no download_url")?;
    let sha = meta["checksums"]["sha256"]
        .as_str()
        .ok_or("authlib-injector's release has no sha256")?;
    log("Downloading authlib-injector".into());
    let bytes = fetch(url)?;
    let got = format!("{:x}", Sha256::digest(&bytes));
    if got != sha {
        return Err("authlib-injector's download did not match its checksum".into());
    }
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let part = jar.with_extension("jar.part");
    std::fs::write(&part, &bytes).map_err(|e| e.to_string())?;
    std::fs::rename(&part, &jar).map_err(|e| e.to_string())?;
    Ok(jar)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b64(value: &str) -> String {
        use base64::{engine::general_purpose::STANDARD, Engine};
        STANDARD.encode(value)
    }

    #[test]
    fn textures_read_the_skin_and_cape() {
        let value = b64(
            r#"{"textures":{"SKIN":{"url":"http://textures.ely.by/skin/abc","metadata":{"model":"slim"}},"CAPE":{"url":"http://textures.ely.by/cape/def"}}}"#,
        );
        let (skin, cape) = textures(&value).unwrap();
        assert_eq!(
            skin,
            Some(("https://textures.ely.by/skin/abc".into(), "slim".into()))
        );
        assert_eq!(cape.as_deref(), Some("https://textures.ely.by/cape/def"));
        assert_eq!(textures("not base64"), None);
    }

    #[test]
    fn a_token_past_its_exp_is_known() {
        let payload = b64(r#"{"exp":1700000000}"#)
            .replace('+', "-")
            .replace('/', "_")
            .replace('=', "");
        let token = format!("e30.{payload}.sig");
        assert_eq!(jwt_exp(&token), Some(1_700_000_000));
        assert_eq!(jwt_exp("not-a-jwt"), None);
    }

    #[test]
    fn a_refused_token_means_sign_in_again() {
        assert!(error_of(403, &json!({"error": "ForbiddenOperationException"})).sign_in_again());
        assert!(error_of(401, &json!({})).sign_in_again());
        assert!(!error_of(500, &json!({})).sign_in_again());
        assert_eq!(
            Error::InvalidCredentials.message(),
            "That Ely.by email or password is wrong."
        );
    }

    #[test]
    fn client_tokens_are_hex_and_unique() {
        let a = client_token();
        let b = client_token();
        assert_eq!(a.len(), 32);
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, b);
    }

    #[test]
    fn oauth_form_bodies_and_poll_errors_are_known() {
        assert_eq!(form_body(&[("scope", "a b")]), "scope=a+b");
        assert_eq!(
            poll_error(400, &json!({"error": "authorization_pending"})),
            PollError::Pending
        );
        assert_eq!(
            poll_error(400, &json!({"error": "slow_down"})),
            PollError::SlowDown
        );
        assert_eq!(
            poll_error(400, &json!({"error": "expired_token"})),
            PollError::Expired
        );
        assert_eq!(
            poll_error(400, &json!({"error": "access_denied"})),
            PollError::Denied
        );
        assert!(matches!(
            poll_error(500, &json!({"error": "server_error"})),
            PollError::Failed(_)
        ));
    }

    #[test]
    fn the_injector_is_downloaded_once_and_checked() {
        let dir = std::env::temp_dir().join(format!("horizon-ely-{}", client_token()));
        let jar = b"jar bytes".to_vec();
        let sha = format!("{:x}", Sha256::digest(&jar));
        let meta = json!({
            "download_url": "https://example.invalid/authlib-injector.jar",
            "checksums": { "sha256": sha },
        })
        .to_string();
        let fetch = |url: &str| -> Result<Vec<u8>, String> {
            Ok(if url.contains("latest.json") {
                meta.clone().into_bytes()
            } else {
                jar.clone()
            })
        };
        let log = |_: String| {};
        let path = ensure_injector(&dir, &fetch, &log).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), jar);
        let again = |_: &str| -> Result<Vec<u8>, String> { panic!("fetched again") };
        assert_eq!(ensure_injector(&dir, &again, &log).unwrap(), path);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
