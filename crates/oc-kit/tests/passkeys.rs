#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use oc_kit::auth::router;
use oc_kit::config::OcConfig;
use support::*;

async fn app(passkeys: bool) -> (tempfile::TempDir, Router) {
    let mut cfg = OcConfig::default();
    cfg.auth.passkeys = passkeys;
    let (d, st) = state_with(cfg).await;
    add_user(&st.pool, "ada", "pw-ada-123").await;
    let app = wrap(&st, Router::new().nest("/auth", router(st.clone())).with_state(st.clone())).await;
    (d, app)
}

fn json_post(uri: &str, body: &str, cookie: Option<&str>) -> Request<Body> {
    let mut r = Request::post(uri)
        .header(header::HOST, "localhost:8080")
        .header(header::ORIGIN, "http://localhost:8080")
        .header(header::CONTENT_TYPE, "application/json");
    if let Some(c) = cookie {
        r = r.header(header::COOKIE, c);
    }
    r.body(Body::from(body.to_owned())).unwrap()
}

#[tokio::test]
async fn passkey_routes_are_absent_when_disabled() {
    let (_d, app) = app(false).await;
    assert_eq!(send(&app, json_post("/auth/passkeys/login/start", "", None)).await.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn register_start_requires_sign_in() {
    let (_d, app) = app(true).await;
    assert_eq!(
        send(&app, json_post("/auth/passkeys/register/start", "", None)).await.status(),
        StatusCode::UNAUTHORIZED
    );
    let c = sign_in(&app, "ada", "pw-ada-123").await;
    let res = send(&app, json_post("/auth/passkeys/register/start", "", Some(&c))).await;
    assert_eq!(res.status(), StatusCode::OK);
    assert!(body(res).await.contains("\"challenge\""));
}

#[tokio::test]
async fn login_start_returns_a_challenge_and_finish_without_a_ceremony_is_rejected() {
    let (_d, app) = app(true).await;
    let res = send(&app, json_post("/auth/passkeys/login/start", "", None)).await;
    assert_eq!(res.status(), StatusCode::OK);
    let has_cookie = res.headers().contains_key(header::SET_COOKIE);
    assert!(body(res).await.contains("\"challenge\"") && has_cookie);
    let fin = send(&app, json_post("/auth/passkeys/login/finish", "{}", None)).await;
    assert!(fin.status().is_client_error(), "{}", fin.status());
}

#[tokio::test]
async fn a_removed_passkey_cannot_be_restored_after_an_hour() {
    let mut cfg = OcConfig::default();
    cfg.auth.passkeys = true;
    let (_d, st) = state_with(cfg).await;
    let u = add_user(&st.pool, "ada", "pw-ada-123").await;
    let app = wrap(&st, Router::new().nest("/auth", router(st.clone())).with_state(st.clone())).await;
    let old = (time::OffsetDateTime::now_utc() - time::Duration::hours(2)).to_string();
    sqlx::query("INSERT INTO oc_passkeys (id, user_id, name, credential, created_at, removed_at) VALUES (7, ?, 'old', '{}', ?, ?)")
        .bind(u.id)
        .bind(&old)
        .bind(&old)
        .execute(&st.pool)
        .await
        .unwrap();
    let c = sign_in(&app, "ada", "pw-ada-123").await;
    send(&app, json_post("/auth/passkeys/7/restore", "", Some(&c))).await;
    let removed: Option<String> = sqlx::query_scalar("SELECT removed_at FROM oc_passkeys WHERE id = 7")
        .fetch_optional(&st.pool)
        .await
        .unwrap()
        .flatten();
    assert!(removed.is_some(), "an old removal was undone");
}

use serde_json::Value;
use support::soft_key::SoftKey;

async fn json(res: axum::http::Response<Body>) -> Value {
    serde_json::from_str(&body(res).await).unwrap()
}

/// Ada signs in with her password, registers a soft key and gets her session cookie back.
async fn ada_with_key(app: &Router) -> (SoftKey, String) {
    let c = sign_in(app, "ada", "pw-ada-123").await;
    let start = json(send(app, json_post("/auth/passkeys/register/start", "", Some(&c))).await).await;
    let (key, cred) = SoftKey::create(&start);
    let fin = send(app, json_post("/auth/passkeys/register/finish?name=Key", &cred.to_string(), Some(&c))).await;
    assert_eq!(fin.status(), StatusCode::OK);
    (key, c)
}

/// Runs a usernameless sign-in answered by `key` and returns the finish response.
async fn login(app: &Router, key: &mut SoftKey, with_handle: bool) -> axum::http::Response<Body> {
    let res = send(app, json_post("/auth/passkeys/login/start", "", None)).await;
    assert_eq!(res.status(), StatusCode::OK);
    let c = cookie(&res);
    let answer = key.get(&json(res).await, with_handle);
    send(app, json_post("/auth/passkeys/login/finish?next=/x", &answer.to_string(), Some(&c))).await
}

#[tokio::test]
async fn registration_requires_a_discoverable_credential() {
    let (_d, app) = app(true).await;
    let c = sign_in(&app, "ada", "pw-ada-123").await;
    let start = json(send(&app, json_post("/auth/passkeys/register/start", "", Some(&c))).await).await;
    let sel = &start["publicKey"]["authenticatorSelection"];
    assert_eq!(sel["residentKey"], "required");
    assert_eq!(sel["requireResidentKey"], true);
    assert_eq!(sel["userVerification"], "required");
}

#[tokio::test]
async fn a_registered_key_signs_in_without_a_username() {
    let (_d, app) = app(true).await;
    let (mut key, _) = ada_with_key(&app).await;
    let fin = login(&app, &mut key, true).await;
    assert_eq!(fin.status(), StatusCode::OK);
    let c = cookie(&fin);
    assert_eq!(json(fin).await["next"], "/x");
    let me = send(&app, req_get("/auth/passkeys").header(header::COOKIE, c).body(Body::empty()).unwrap()).await;
    assert_eq!(me.status(), StatusCode::OK, "signed in");
    // The stored counter moved on, so the next sign-in still verifies.
    assert_eq!(login(&app, &mut key, true).await.status(), StatusCode::OK);
}

#[tokio::test]
async fn an_answer_without_a_user_handle_is_rejected() {
    let (_d, app) = app(true).await;
    let (mut key, _) = ada_with_key(&app).await;
    assert!(login(&app, &mut key, false).await.status().is_client_error());
}

#[tokio::test]
async fn new_passkeys_are_marked_discoverable_and_old_ones_carry_a_note() {
    let mut cfg = OcConfig::default();
    cfg.auth.passkeys = true;
    let (_d, st) = state_with(cfg).await;
    let u = add_user(&st.pool, "ada", "pw-ada-123").await;
    let app = wrap(&st, Router::new().nest("/auth", router(st.clone())).with_state(st.clone())).await;
    let (_, c) = ada_with_key(&app).await;
    let marked: Option<i64> =
        sqlx::query_scalar("SELECT discoverable FROM oc_passkeys").fetch_one(&st.pool).await.unwrap();
    assert_eq!(marked, Some(1));
    let list = |c: String| req_get("/auth/passkeys").header(header::COOKIE, c).body(Body::empty()).unwrap();
    let page = body(send(&app, list(c.clone())).await).await;
    assert!(!page.contains("Registered before"), "{page}");

    // A row as 2026.12.1 left it: the migration adds the column as NULL.
    sqlx::query("INSERT INTO oc_passkeys (user_id, name, credential, created_at) VALUES (?, 'Old key', '{}', ?)")
        .bind(u.id)
        .bind(time::OffsetDateTime::now_utc().to_string())
        .execute(&st.pool)
        .await
        .unwrap();
    let page = body(send(&app, list(c)).await).await;
    assert_eq!(page.matches("Registered before 2026.12.2: may not sign in. Remove it and add it again.").count(), 1);
    let old = page.split("Old key").nth(1).unwrap();
    assert!(old.contains("Registered before"), "the note sits on the old row: {page}");
}
