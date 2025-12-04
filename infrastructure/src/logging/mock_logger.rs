use application::logging::logger::Logger;
use uuid::Uuid;

#[derive(Debug)]
pub struct MockLogger;

impl Logger for MockLogger {
    fn trace(&self, _id: Uuid, _message: &str) {
        // trace!("{}", message);
    }

    fn debug(&self, _id: Uuid, _message: &str) {
        // debug!("{}", message);
    }

    fn info(&self, _id: Uuid, _message: &str) {
        // info!("{}", message);
    }

    fn warn(&self, _id: Uuid, _message: &str) {
        // warn!("{}", message);
    }

    fn error(&self, _id: Uuid, _message: &str) {
        // error!("{}", message);
    }

    fn critical(&self, _id: Uuid, _message: &str) {
        // error!("CRITICAL: {}", message);
    }
}
