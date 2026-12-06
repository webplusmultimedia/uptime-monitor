use app::actions::monitors::prune_old_checks;
use app::models::Check;
use laravel::testing::prelude::*;

#[laravel::test]
async fn checks_older_than_30_days_are_pruned(app: Application) -> laravel::Result<()> {
    app.freeze_second();
    let old = Check::factory()
        .at(laravel::now().minus(31.days()).into())
        .create()
        .await?;
    let recent = Check::factory()
        .at(laravel::now().minus(29.days()).into())
        .create()
        .await?;

    assert_eq!(prune_old_checks().await?, 1);

    app.assert_model_missing(&old).await;
    app.assert_model_exists(&recent).await;

    Ok(())
}
