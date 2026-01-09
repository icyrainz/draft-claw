use std::time::Duration;

use tokio::time::sleep;

use crate::{
    app_context::AppContext, db_access::get_last_draft_record, models::draft_data::DraftPick,
};

use super::log;

pub async fn poll_next_draft_selection(
    game_id: &str,
    current_pick: &DraftPick,
) {
    loop {
        match get_last_draft_record(game_id).await {
            Ok(record) if record.is_some() => {
                let record = record.unwrap();

                if record.pick.pick_id > current_pick.pick_id {
                    log(format!("Game {} has advanced to {}", game_id, record.pick.pick_str));
                    return;
                } else {
                    log("Waiting for next pick...".to_string());
                }
            }
            other => {
                log(format!("Failed to get last draft record: {:?}", other));
            }
        }
        sleep(Duration::from_secs(1)).await;
    }
}
