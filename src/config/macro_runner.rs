use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::time::Duration;
use tokio::sync::{mpsc::Sender, Notify};
use tokio::time::sleep;

use crate::types::RuntimeMacroStep;

pub fn create_macro_runner(
    steps: Vec<RuntimeMacroStep>,
    macro_sender: &Sender<RuntimeMacroStep>, // Send steps straight to the main loop channel
) -> (Arc<AtomicBool>, Arc<Notify>) {
    let is_running = Arc::new(AtomicBool::new(false));
    let notify = Arc::new(Notify::new());

    let is_running_clone = Arc::clone(&is_running);
    let notify_clone = Arc::clone(&notify);
    let total_steps = steps.len();
    let sender = macro_sender.clone();

    tokio::spawn(async move {
        if total_steps == 0 {
            return;
        }

        let mut step_index: usize = 0;

        loop {
            // Check if running; if not, wait until notified
            while !is_running_clone.load(Ordering::Relaxed) {
                notify_clone.notified().await;
            }

            let current_step = &steps[step_index];

            // Direct channel dispatch instead of dynamic closures
            tracing::debug!("executing step {}", step_index);
            if let Err(_) = sender.send(current_step.clone()).await {
                // The main loop has terminated, close this thread task
                return;
            }

            let delay_time = Duration::from_millis(current_step.delay_ms);
            step_index = (step_index + 1) % total_steps;

            // Simple, un-interruptible sleep ensures timing consistency
            sleep(delay_time).await;
        }
    });

    (is_running, notify)
}
