use std::{
    fmt::Debug,
    path::{Path, PathBuf},
};

use cucumber::{codegen::WorldInventory, writer, World};

mod event_creation;
mod password_login_timeout;
mod password_renewal;

use event_creation::EventCreationWorld;
use password_login_timeout::PasswordLoginTimeoutWorld;
use password_renewal::PasswordRenewalWorld;

async fn run_bdd_test<W>(
    feature_file_name: &str,
    bdd_junit_test_path: &Path,
    bdd_features_path: &Path,
) where
    W: World + Debug + Default + WorldInventory,
{
    let junit_file =
        std::fs::File::create(bdd_junit_test_path.join(format!("{}_e2e.xml", feature_file_name)))
            .expect("Failed to create JUnit XML file");
    let junit_writer = writer::JUnit::new(junit_file, 0);

    W::cucumber()
        .with_writer(junit_writer)
        .before(|_feature, _rule, _scenario, _world| Box::pin(async move {}))
        .after(|_feature, _rule, _scenario, _scenario_finished, _world| Box::pin(async move {}))
        .run(bdd_features_path.join(format!("{}.feature", feature_file_name)))
        .await;
}

use std::env;

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();
    let bdd_junit_test_path = {
        let bdd_junit_test_path_raw =
            std::env::var("BDD_JUNIT_TEST_PATH").expect("BDD_JUNIT_TEST_PATH should be set");
        PathBuf::from(bdd_junit_test_path_raw)
    };
    eprintln!("bdd_junit_test_path: {:?}", bdd_junit_test_path);
    eprintln!("bdd_junit_test_path: {:?}", bdd_junit_test_path);
    eprintln!("cwd: {:?}", env::current_dir().unwrap());
    eprintln!("cwd: {:?}", env::current_dir().unwrap());
    let bdd_features_path = {
        let bdd_features_path_raw =
            std::env::var("BDD_FEATURES_PATH").expect("BDD_FEATURES_PATH should be set");
        PathBuf::from(bdd_features_path_raw)
    };

    run_bdd_test::<EventCreationWorld>("event_creation", &bdd_junit_test_path, &bdd_features_path)
        .await;

    run_bdd_test::<PasswordRenewalWorld>(
        "password_renewal",
        &bdd_junit_test_path,
        &bdd_features_path,
    )
    .await;

    run_bdd_test::<PasswordLoginTimeoutWorld>(
        "password_login_timeout",
        &bdd_junit_test_path,
        &bdd_features_path,
    )
    .await;
}
