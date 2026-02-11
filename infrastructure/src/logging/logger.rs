use application::logging::logger::{Logger, SampleRate};
use domain::errors::ApiError;
use log::{debug, error, info, trace, warn};
use uuid::Uuid;

pub struct LogLogger {
    sample_rate: SampleRate,
}

impl LogLogger {
    pub fn new(rate: u32) -> Result<Self, ApiError> {
        let sample_rate = SampleRate::new(rate)?;
        Ok(Self { sample_rate })
    }

    fn should_log(&self, id: Uuid) -> bool {
        let bytes = id.as_bytes();
        let uuid_num = u32::from_le_bytes(
            bytes[0..=3]
                .try_into()
                .expect("Can't perform byte conversion to Uuid v4"),
        );
        let res = uuid_num % 100 < self.sample_rate.0;
        debug!(
            "uuid_num: {}; sample_rate: {}; res: {}",
            uuid_num, self.sample_rate.0, res
        );
        res
    }
}

impl Logger for LogLogger {
    fn trace(&self, id: Uuid, message: &str) {
        if self.should_log(id) {
            trace!("[{}] {}", id, message);
        }
    }

    fn debug(&self, id: Uuid, message: &str) {
        if self.should_log(id) {
            debug!("[{}] {}", id, message);
        }
    }

    fn info(&self, id: Uuid, message: &str) {
        if self.should_log(id) {
            info!("[{}] {}", id, message);
        }
    }

    fn warn(&self, id: Uuid, message: &str) {
        warn!("[{}] {}", id, message);
    }

    fn error(&self, id: Uuid, message: &str) {
        error!("[{}] {}", id, message);
    }

    fn critical(&self, id: Uuid, message: &str) {
        error!("CRITICAL: [{}] {}", id, message);
    }
}
