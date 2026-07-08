use chrono::{Datelike, NaiveDate, Utc};
use sqlx::PgPool;
use uuid::Uuid;

/// Pokreće scheduler koji svakih 60 sekundi proverava:
/// 1. Da li treba generisati nove mesečne obaveze
/// 2. Da li neke obaveze treba označiti kao OVERDUE
pub fn start_scheduler(pool: PgPool) {
    tokio::spawn(async move {
        tracing::info!("Obligation scheduler started");

        // Odmah pokreni pri startu
        run_all_tasks(&pool).await;

        // Pa onda svakih 60 sekundi
        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(60));
        loop {
            interval.tick().await;
            run_all_tasks(&pool).await;
        }
    });
}

async fn run_all_tasks(pool: &PgPool) {
    if let Err(e) = generate_monthly_obligations(pool).await {
        tracing::error!("Failed to generate monthly obligations: {}", e);
    }
    if let Err(e) = mark_overdue_obligations(pool).await {
        tracing::error!("Failed to mark overdue obligations: {}", e);
    }
}

/// Generiše mesečne obaveze za sve aktivne ugovore sa auto_generate = true
/// Za svaki ugovor proverava da li već postoji obaveza za tekući mesec
async fn generate_monthly_obligations(pool: &PgPool) -> Result<(), sqlx::Error> {
    let today = Utc::now().naive_utc().date();

    // Generiši za tekući mesec + naredna 2 meseca unapred
    for months_ahead in 0..3 {
        generate_for_period(pool, today, months_ahead).await?;
    }

    Ok(())
}

async fn generate_for_period(pool: &PgPool, today: NaiveDate, months_ahead: i32) -> Result<(), sqlx::Error> {
    // Izračunaj ciljni mesec/godinu (today + months_ahead meseci)
    let mut target_month = today.month() as i32 + months_ahead;
    let mut target_year = today.year();
    while target_month > 12 {
        target_month -= 12;
        target_year += 1;
    }

    // Dohvati aktivne ugovore koji nemaju obavezu za ciljni period
    // Napomena: uklonjeno "cc.start_date <= $1 AND cc.end_date >= $1" jer se odnosilo na 'today',
    // sad proveravamo da li ugovor pokriva ciljni period
    let target_period_date = NaiveDate::from_ymd_opt(target_year, target_month as u32, 1).unwrap();

    let contracts = sqlx::query_as::<_, ContractCache>(
        r#"
        SELECT cc.* FROM contracts_cache cc
        WHERE cc.status = 'ACTIVE'
          AND cc.auto_generate = TRUE
          AND cc.start_date <= $1
          AND cc.end_date >= $1
          AND NOT EXISTS (
            SELECT 1 FROM generated_obligations_log gol
            WHERE gol.contract_id = cc.id
              AND gol.period_month = $2
              AND gol.period_year = $3
          )
        "#,
    )
    .bind(target_period_date)
    .bind(target_month)
    .bind(target_year)
    .fetch_all(pool)
    .await?;

    if contracts.is_empty() {
        return Ok(());
    }

    tracing::info!(
        "Generating obligations for {} contracts (period {}/{})",
        contracts.len(), target_month, target_year
    );

    for contract in contracts {
        let due_day = contract.payment_day.min(28);
        let due_date = NaiveDate::from_ymd_opt(target_year, target_month as u32, due_day as u32)
            .unwrap_or(target_period_date);

        let obligation_id = Uuid::new_v4();
        let description = format!("Kirija za {}/{}", target_month, target_year);

        sqlx::query(
            r#"
            INSERT INTO obligations
                (id, contract_id, tenant_id, landlord_id, obligation_type, amount, due_date, status, description, is_auto, period_month, period_year)
            VALUES ($1, $2, $3, $4, 'RENT', $5, $6, 'PENDING', $7, TRUE, $8, $9)
            "#,
        )
        .bind(obligation_id)
        .bind(contract.id)
        .bind(contract.tenant_id)
        .bind(contract.landlord_id)
        .bind(contract.monthly_rent)
        .bind(due_date)
        .bind(&description)
        .bind(target_month)
        .bind(target_year)
        .execute(pool)
        .await?;

        sqlx::query(
            r#"
            INSERT INTO generated_obligations_log (id, contract_id, obligation_id, period_month, period_year)
            VALUES ($1, $2, $3, $4, $5)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(contract.id)
        .bind(obligation_id)
        .bind(target_month)
        .bind(target_year)
        .execute(pool)
        .await?;

        tracing::info!(
            "Generated obligation {} for contract {} ({}/{})",
            obligation_id, contract.id, target_month, target_year
        );
    }

    Ok(())
}
// async fn generate_monthly_obligations(pool: &PgPool) -> Result<(), sqlx::Error> {
//     let today = Utc::now().naive_utc().date();
//     let current_month = today.month() as i32;
//     let current_year = today.year();

//     // Dohvati aktivne ugovore koji nemaju obavezu za ovaj mesec
//     let contracts = sqlx::query_as::<_, ContractCache>(
//         r#"
//         SELECT cc.* FROM contracts_cache cc
//         WHERE cc.status = 'ACTIVE'
//           AND cc.auto_generate = TRUE
//           AND cc.start_date <= $1
//           AND cc.end_date >= $1
//           AND NOT EXISTS (
//             SELECT 1 FROM generated_obligations_log gol
//             WHERE gol.contract_id = cc.id
//               AND gol.period_month = $2
//               AND gol.period_year = $3
//           )
//         "#,
//     )
//     .bind(today)
//     .bind(current_month)
//     .bind(current_year)
//     .fetch_all(pool)
//     .await?;

//     if contracts.is_empty() {
//         return Ok(());
//     }

//     tracing::info!("Generating obligations for {} contracts", contracts.len());

//     for contract in contracts {
//         let due_day = contract.payment_day.min(28); // max 28 da izbegnemo probleme sa feb
//         let due_date = NaiveDate::from_ymd_opt(current_year, current_month as u32, due_day as u32)
//             .unwrap_or(today);

//         let obligation_id = Uuid::new_v4();
//         let description = format!(
//             "Kirija za {}/{}",
//             current_month, current_year
//         );

//         // Kreiraj obavezu
//         sqlx::query(
//             r#"
//             INSERT INTO obligations
//                 (id, contract_id, tenant_id, landlord_id, obligation_type, amount, due_date, status, description, is_auto, period_month, period_year)
//             VALUES ($1, $2, $3, $4, 'RENT', $5, $6, 'PENDING', $7, TRUE, $8, $9)
//             "#,
//         )
//         .bind(obligation_id)
//         .bind(contract.id)
//         .bind(contract.tenant_id)
//         .bind(contract.landlord_id)
//         .bind(contract.monthly_rent)
//         .bind(due_date)
//         .bind(&description)
//         .bind(current_month)
//         .bind(current_year)
//         .execute(pool)
//         .await?;

//         // Zapiši u log (sprečava duplikate)
//         sqlx::query(
//             r#"
//             INSERT INTO generated_obligations_log (id, contract_id, obligation_id, period_month, period_year)
//             VALUES ($1, $2, $3, $4, $5)
//             "#,
//         )
//         .bind(Uuid::new_v4())
//         .bind(contract.id)
//         .bind(obligation_id)
//         .bind(current_month)
//         .bind(current_year)
//         .execute(pool)
//         .await?;

//         tracing::info!(
//             "Generated obligation {} for contract {} ({}/{})",
//             obligation_id, contract.id, current_month, current_year
//         );
//     }

//     Ok(())
// }

/// Označava obaveze koje su prošle rok a nisu plaćene kao OVERDUE
async fn mark_overdue_obligations(pool: &PgPool) -> Result<(), sqlx::Error> {
    let today = Utc::now().naive_utc().date();

    let result = sqlx::query(
        r#"
        UPDATE obligations
        SET status = 'OVERDUE', updated_at = NOW()
        WHERE status = 'PENDING'
          AND due_date < $1
        "#,
    )
    .bind(today)
    .execute(pool)
    .await?;

    if result.rows_affected() > 0 {
        tracing::info!("Marked {} obligations as OVERDUE", result.rows_affected());
    }

    Ok(())
}

// ─── Modeli za scheduler ───

#[derive(Debug, sqlx::FromRow)]
struct ContractCache {
    pub id: Uuid,
    pub property_id: Uuid,
    pub landlord_id: Uuid,
    pub tenant_id: Uuid,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub monthly_rent: f64,
    pub status: String,
    pub payment_day: i32,
    pub auto_generate: bool,
    pub created_at: chrono::NaiveDateTime,
}
