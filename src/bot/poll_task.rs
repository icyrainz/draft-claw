use std::time::Duration;

use tokio::time::sleep;

use crate::{
    app_context::AppContext, db_access::get_last_draft_record, models::draft_data::DraftPick,
};

use super::log;

pub async fn poll_next_draft_selection(
    game_id: &str,
    current_pick: &DraftPick,
) -> Result<DraftPick, String> {
    const MAX_POLL_ATTEMPTS: u32 = 300; // 5 minutes with 1 second intervals
    let mut attempts = 0;

    log(format!(
        "Starting to poll for next pick after {} in game {}",
        current_pick.pick_str, game_id
    ));

    loop {
        attempts += 1;

        if attempts > MAX_POLL_ATTEMPTS {
            return Err(format!(
                "Polling timeout after {} attempts ({} seconds). No new pick found.",
                MAX_POLL_ATTEMPTS, MAX_POLL_ATTEMPTS
            ));
        }

        match get_last_draft_record(game_id).await {
            Ok(Some(record)) => {
                if record.pick.pick_id > current_pick.pick_id {
                    log(format!(
                        "Game {} has advanced to {} (after {} attempts)",
                        game_id, record.pick.pick_str, attempts
                    ));
                    return Ok(record.pick);
                } else if attempts % 10 == 0 {
                    // Log every 10 attempts to show we're still alive
                    log(format!(
                        "Still waiting for next pick... (attempt {}/{})",
                        attempts, MAX_POLL_ATTEMPTS
                    ));
                }
            }
            Ok(None) => {
                log(format!(
                    "No draft record found for game {} (attempt {})",
                    game_id, attempts
                ));
            }
            Err(e) => {
                log(format!(
                    "Error polling draft record for game {}: {} (attempt {})",
                    game_id, e, attempts
                ));

                // If we keep getting errors, give up after a while
                if attempts > 10 && attempts % 5 == 0 {
                    return Err(format!(
                        "Repeated errors polling game {}: {}. Giving up after {} attempts.",
                        game_id, e, attempts
                    ));
                }
            }
        }

        sleep(Duration::from_secs(1)).await;
    }
}
