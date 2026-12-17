//! Use cases tested against in-memory adapters: no database, no server.

use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;

use identity_application::{IdentityError, IdentityService, SESSION_TTL_SECONDS};
use identity_infrastructure::{Argon2Hasher, InMemoryIdentityStore, RandomTokenService};
use omniflow_kernel::Clock;

#[derive(Default)]
struct FakeClock(AtomicI64);

impl Clock for FakeClock {
    fn now_unix(&self) -> i64 {
        self.0.load(Ordering::SeqCst)
    }
}

fn service() -> (IdentityService, Arc<FakeClock>) {
    let store = Arc::new(InMemoryIdentityStore::default());
    let clock = Arc::new(FakeClock::default());
    let service = IdentityService::new(
        store.clone(),
        store,
        Arc::new(Argon2Hasher),
        Arc::new(RandomTokenService),
        clock.clone(),
    );
    (service, clock)
}

#[tokio::test]
async fn register_login_and_logout() {
    let (service, _) = service();
    service
        .register(
            "Budi Santoso",
            "budi.santoso93@gmail.com",
            "rahasia-kebun-12",
        )
        .await
        .unwrap();

    let signed_in = service
        .login("Budi.Santoso93@gmail.com", "rahasia-kebun-12")
        .await
        .unwrap();
    let profile = service.authenticate(&signed_in.token).await.unwrap();
    assert_eq!(profile.name, "Budi Santoso");

    service.logout(&signed_in.token).await.unwrap();
    assert!(matches!(
        service.authenticate(&signed_in.token).await,
        Err(IdentityError::Unauthenticated)
    ));
}

#[tokio::test]
async fn duplicate_email_and_wrong_password_are_rejected() {
    let (service, _) = service();
    service
        .register("Rina Wijaya", "rina.wijaya@gmail.com", "melati-putih-77")
        .await
        .unwrap();

    let again = service
        .register("Rina W", "RINA.wijaya@gmail.com", "melati-putih-77")
        .await;
    assert!(matches!(again, Err(IdentityError::EmailTaken)));

    let wrong = service
        .login("rina.wijaya@gmail.com", "salah-sandi-99")
        .await;
    assert!(matches!(wrong, Err(IdentityError::InvalidCredentials)));
}

#[tokio::test]
async fn expired_session_is_refused() {
    let (service, clock) = service();
    let signed_in = service
        .register("Dewi Lestari", "dewi.lestari@gmail.com", "hujan-sore-2019")
        .await
        .unwrap();

    clock.0.store(SESSION_TTL_SECONDS, Ordering::SeqCst);
    assert!(service.authenticate(&signed_in.token).await.is_err());
}
