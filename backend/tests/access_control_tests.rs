//! Contrôle d'accès testé à travers le routeur complet, avec les sessions en base.

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use backend::dto::user_full::UserFull;
use backend::router::create_router;
use backend::service::auth_service::AuthService;
use backend::session_store::MySqlStore;
use serde_json::{Value, json};
use sqlx::MySqlPool;
use tower::ServiceExt;
use tower_sessions::SessionManagerLayer;

const PASSWORD: &str = "MotDePasse-Test1!";
const COOKIE_NAME: &str = "greenscoreweb_sessions";

fn app(pool: &MySqlPool) -> Router {
    let layer = SessionManagerLayer::new(MySqlStore::new(pool.clone()))
        .with_secure(false)
        .with_name(COOKIE_NAME);
    create_router(pool.clone()).layer(layer)
}

struct Reply {
    status: StatusCode,
    cookie: Option<String>,
    body: Value,
}

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    body: Option<Value>,
) -> Reply {
    let mut request = Request::builder().method(method).uri(uri);
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    let request = match body {
        Some(json) => request
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json.to_string())),
        None => request.body(Body::empty()),
    }
    .unwrap();

    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let cookie = response
        .headers()
        .get(header::SET_COOKIE)
        .map(|v| v.to_str().unwrap().split(';').next().unwrap().to_string());
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Reply {
        status,
        cookie,
        body,
    }
}

/// Crée un compte et retourne son identifiant et son cookie de session.
async fn sign_up(app: &Router, pool: &MySqlPool, email: &str) -> (i64, String) {
    let reply = call(
        app,
        "POST",
        "/auth/inscription",
        None,
        Some(json!({"email": email, "password": PASSWORD, "firstname": "A", "lastname": "B"})),
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK);
    let id: i64 = sqlx::query_scalar("SELECT id FROM user WHERE email = ?")
        .bind(email)
        .fetch_one(pool)
        .await
        .unwrap();
    (id, reply.cookie.expect("cookie de session attendu"))
}

async fn join(pool: &MySqlPool, user_id: i64, org_id: i64, admin: bool) {
    sqlx::query(
        "INSERT INTO organisation_user (user_id, organisation_id, est_admin) VALUES (?, ?, ?)",
    )
    .bind(user_id)
    .bind(org_id)
    .bind(admin)
    .execute(pool)
    .await
    .unwrap();
}

async fn is_member(pool: &MySqlPool, user_id: i64, org_id: i64) -> bool {
    sqlx::query("SELECT 1 FROM organisation_user WHERE user_id = ? AND organisation_id = ?")
        .bind(user_id)
        .bind(org_id)
        .fetch_optional(pool)
        .await
        .unwrap()
        .is_some()
}

async fn count_measures(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM monitored_website")
        .fetch_one(pool)
        .await
        .unwrap()
}

fn measure(user_id: i64, footprint: f64) -> Value {
    json!({
        "id": 0, "user_id": user_id, "url_domain": "example.test", "queries_quantity": 1,
        "data_transferred": 10, "resources": 1, "loading_time": 0.5,
        "carbon_footprint": footprint, "url_full": "https://example.test/", "country": "France"
    })
}

const SAVE: &str = "/plugin/save_monitored_website_data";

#[sqlx::test]
async fn mesure_sans_session_refusee_et_non_enregistree(pool: MySqlPool) {
    let app = app(&pool);
    let before = count_measures(&pool).await;

    let unknown = format!("{COOKIE_NAME}=AAAAAAAAAAAAAAAAAAAAAA");
    for cookie in [None, Some(unknown.as_str())] {
        let reply = call(&app, "POST", SAVE, cookie, Some(measure(1, 5.0))).await;
        assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    }

    assert_eq!(count_measures(&pool).await, before);
}

#[sqlx::test]
async fn mesure_attribuee_a_l_utilisateur_de_la_session(pool: MySqlPool) {
    let app = app(&pool);
    let (id, cookie) = sign_up(&app, &pool, "mesure@example.test").await;

    // user_id = 1 dans le corps : il doit être ignoré.
    let reply = call(&app, "POST", SAVE, Some(&cookie), Some(measure(1, 5.5))).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.body["total_carbon_footprint"], 5.5);

    // Même requête sans user_id, avec une empreinte nulle (borne acceptée).
    let mut body = measure(0, 0.0);
    body.as_object_mut().unwrap().remove("user_id");
    let reply = call(&app, "POST", SAVE, Some(&cookie), Some(body)).await;
    assert_eq!(reply.status, StatusCode::OK);

    let owners: Vec<Option<i64>> =
        sqlx::query_scalar("SELECT user_id FROM monitored_website WHERE url_domain = ?")
            .bind("example.test")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(owners, vec![Some(id), Some(id)]);

    let victim_total: f64 =
        sqlx::query_scalar("SELECT total_carbon_footprint FROM user WHERE id = 1")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(victim_total, 100.0);
}

#[sqlx::test]
async fn empreinte_invalide_refusee(pool: MySqlPool) {
    let app = app(&pool);
    let (_, cookie) = sign_up(&app, &pool, "empreinte@example.test").await;
    let before = count_measures(&pool).await;

    let reply = call(&app, "POST", SAVE, Some(&cookie), Some(measure(0, -0.01))).await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    assert_eq!(reply.body["message"], "errors.invalid_carbon_footprint");

    // L'autre chemin d'écriture : les paramètres d'URL acceptent NaN et inf.
    for value in ["NaN", "inf", "-inf", "-1"] {
        let uri = format!(
            "/derniere-page-consultee?url_full=https%3A%2F%2Fexample.test&queries_quantity=1\
             &carbon_footprint={value}&data_transferred=1&loading_time=1&country=France"
        );
        let reply = call(&app, "GET", &uri, Some(&cookie), None).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "valeur {value}");
    }

    assert_eq!(count_measures(&pool).await, before);
}

#[sqlx::test]
async fn admin_retrograde_perd_ses_droits_sans_se_reconnecter(pool: MySqlPool) {
    let app = app(&pool);
    let (admin, _) = sign_up(&app, &pool, "admin@example.test").await;
    join(&pool, admin, 1, true).await;
    let login = json!({"email": "admin@example.test", "password": PASSWORD});
    let cookie = call(&app, "POST", "/auth/login", None, Some(login))
        .await
        .cookie
        .unwrap();

    // Contrôle : l'administrateur peut agir.
    let reply = call(
        &app,
        "POST",
        "/auth/create_service",
        Some(&cookie),
        Some(json!({"service_name": "Avant", "organisation_id": 1})),
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK);

    sqlx::query("UPDATE organisation_user SET est_admin = 0 WHERE user_id = ?")
        .bind(admin)
        .execute(&pool)
        .await
        .unwrap();

    let attempts = [
        (
            "POST",
            "/auth/create_service",
            json!({"service_name": "Après", "organisation_id": 1}),
        ),
        (
            "POST",
            "/account/organization/members/remove",
            json!({"userId": 1, "organisationId": 1}),
        ),
        (
            "POST",
            "/account/organization/services/delete",
            json!({"serviceId": 1, "organisationId": 1}),
        ),
        (
            "POST",
            "/account/organization/services/assign",
            json!({"serviceId": 1, "userId": 3, "organisationId": 1}),
        ),
        (
            "POST",
            "/account/organization/services/unassign",
            json!({"userId": 1, "organisationId": 1}),
        ),
        (
            "PATCH",
            "/account/organization/update",
            json!({"id": 1, "name": "Pirate"}),
        ),
        (
            "POST",
            "/account/delete-organization",
            json!({"organisationId": 1}),
        ),
    ];
    for (method, uri, body) in attempts {
        let reply = call(&app, method, uri, Some(&cookie), Some(body)).await;
        assert_eq!(reply.status, StatusCode::UNAUTHORIZED, "{uri}");
    }

    assert!(is_member(&pool, 1, 1).await);
    let name: String =
        sqlx::query_scalar("SELECT organisation_name FROM organisation WHERE id = 1")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(name, "Test Organisation");
}

#[sqlx::test]
async fn membre_retire_ne_lit_plus_les_donnees_de_l_organisation(pool: MySqlPool) {
    let app = app(&pool);
    let (member, _) = sign_up(&app, &pool, "membre@example.test").await;
    join(&pool, member, 1, false).await;
    let login = json!({"email": "membre@example.test", "password": PASSWORD});
    let cookie = call(&app, "POST", "/auth/login", None, Some(login))
        .await
        .cookie
        .unwrap();
    let members = "/account/organization/members";
    let body = json!({"organisation_id": 1});

    let reply = call(&app, "POST", members, Some(&cookie), Some(body.clone())).await;
    assert_eq!(reply.status, StatusCode::OK);

    sqlx::query("DELETE FROM organisation_user WHERE user_id = ?")
        .bind(member)
        .execute(&pool)
        .await
        .unwrap();

    let reply = call(&app, "POST", members, Some(&cookie), Some(body)).await;
    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    let reply = call(
        &app,
        "GET",
        "/mon-organisation?org_id=1",
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    let reply = call(&app, "POST", "/auth/get-account", Some(&cookie), None).await;
    assert_eq!(reply.body["user_full"]["organisation"], json!([]));
}

#[sqlx::test]
async fn promotion_visible_sans_se_reconnecter(pool: MySqlPool) {
    let app = app(&pool);
    let (user, cookie) = sign_up(&app, &pool, "promu@example.test").await;
    join(&pool, user, 1, true).await;

    let reply = call(
        &app,
        "POST",
        "/account/organization/members/remove",
        Some(&cookie),
        Some(json!({"userId": 1, "organisationId": 1})),
    )
    .await;

    assert_eq!(reply.status, StatusCode::OK);
    assert!(!is_member(&pool, 1, 1).await);
}

#[sqlx::test]
async fn compte_supprime_refuse_avec_une_session_encore_active(pool: MySqlPool) {
    let app = app(&pool);
    let (user, cookie) = sign_up(&app, &pool, "supprime@example.test").await;
    sqlx::query("DELETE FROM user WHERE id = ?")
        .bind(user)
        .execute(&pool)
        .await
        .unwrap();

    let reply = call(&app, "POST", SAVE, Some(&cookie), Some(measure(1, 1.0))).await;
    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn desassignation_limitee_aux_services_de_l_organisation(pool: MySqlPool) {
    let app = app(&pool);
    let (admin, cookie) = sign_up(&app, &pool, "admin2@example.test").await;
    sqlx::query("INSERT INTO organisation (id, organisation_name, organisation_code) VALUES (2, 'Autre', 'AUTRE')")
        .execute(&pool)
        .await
        .unwrap();
    join(&pool, admin, 2, true).await;
    // L'utilisateur 1 est dans les deux organisations, son service est dans la première.
    join(&pool, 1, 2, false).await;

    call(
        &app,
        "POST",
        "/account/organization/services/unassign",
        Some(&cookie),
        Some(json!({"userId": 1, "organisationId": 2})),
    )
    .await;

    let service: Option<i64> = sqlx::query_scalar("SELECT service_id FROM user WHERE id = 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(service, Some(1));
}

#[sqlx::test]
async fn identifiant_de_session_renouvele_a_la_connexion_et_a_l_inscription(pool: MySqlPool) {
    let app = app(&pool);
    let (_, first) = sign_up(&app, &pool, "fixation@example.test").await;

    let login = json!({"email": "fixation@example.test", "password": PASSWORD});
    let second = call(&app, "POST", "/auth/login", Some(&first), Some(login))
        .await
        .cookie
        .expect("nouveau cookie attendu à la connexion");
    assert_ne!(first, second);

    let signup = json!({"email": "fixation2@example.test", "password": PASSWORD,
                        "firstname": "A", "lastname": "B"});
    let third = call(
        &app,
        "POST",
        "/auth/inscription",
        Some(&second),
        Some(signup),
    )
    .await
    .cookie
    .expect("nouveau cookie attendu à l'inscription");
    assert_ne!(second, third);

    // Les anciens identifiants ne donnent plus accès à rien.
    for old in [&first, &second] {
        let reply = call(&app, "POST", "/auth/get-account", Some(old), None).await;
        assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    }
    let reply = call(&app, "POST", "/auth/get-account", Some(&third), None).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(
        reply.body["user_full"]["user"]["email"],
        "fixation2@example.test"
    );
}

#[sqlx::test]
async fn connexion_refusee_garde_la_session_en_cours(pool: MySqlPool) {
    let app = app(&pool);
    let (_, cookie) = sign_up(&app, &pool, "echec@example.test").await;

    let login = json!({"email": "echec@example.test", "password": "faux"});
    let reply = call(&app, "POST", "/auth/login", Some(&cookie), Some(login)).await;
    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);

    let reply = call(&app, "POST", "/auth/get-account", Some(&cookie), None).await;
    assert_eq!(reply.status, StatusCode::OK);
}

#[sqlx::test]
async fn erreur_de_base_ne_donne_pas_acces(pool: MySqlPool) {
    let user: UserFull = serde_json::from_value(json!({
        "user": {"id": 1, "email": "test@example.com", "prenom": "A", "nom": "B"},
        "organisation": [{"id": 1, "nom": "x", "code": "x", "siret": null, "est_admin": true}],
        "service": null
    }))
    .unwrap();
    pool.close().await;
    assert!(AuthService::refresh_access(&pool, user).await.is_err());
}
