use log::error;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;
use sysinfo::System;
use tokio::runtime::Handle;

pub struct SystemMetrics {
    cpu_load: f32,
    cpu_io_wait: f32,
    memory_used: u64,
    tokio_pending_tasks: usize,
}

pub fn get_iowait_percentage() -> Option<f32> {
    let output = Command::new("iostat")
        .arg("-c")
        .arg("1")
        .arg("2")
        .output()
        .expect("Incorrect iowait options");

    if !output.status.success() {
        error!(
            "`iostat` failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        return None;
    }

    let output_str = String::from_utf8_lossy(&output.stdout).into_owned();
    parse_iowait_from_iostat(output_str.as_str())
}

fn parse_iowait_from_iostat(output: &str) -> Option<f32> {
    let mut lines = output.lines();
    let mut prev_line = None;

    for line in lines.by_ref().rev() {
        if line.contains("avg-cpu:") {
            break;
        }
        if !line.trim().is_empty() {
            prev_line = Some(line);
        }
    }

    let values_line = prev_line.expect("line should not be empty");
    let values: Vec<&str> = values_line.split_whitespace().collect();
    let value = values.get(3).and_then(|s| s.parse::<f32>().ok());
    value
}

pub async fn collect_metrics(sys: &mut System) -> SystemMetrics {
    sys.refresh_cpu_usage();

    SystemMetrics {
        cpu_load: sys.global_cpu_usage(),
        cpu_io_wait: get_iowait_percentage().expect("cpu statistics should be available"),
        memory_used: sys.used_memory(),
        tokio_pending_tasks: Handle::current().metrics().num_workers(),
    }
}

pub fn calculate_sample_rate(sys: &System, metrics: &SystemMetrics) -> u32 {
    let mut new_rate = 100;

    let disk_penalty = if metrics.cpu_io_wait > 30.0 { 0.3 } else { 1.0 };
    new_rate = (new_rate as f32 * disk_penalty) as u32;

    if metrics.cpu_load > 70.0 {
        new_rate = (new_rate as f32 * 0.5) as u32;
    }
    if metrics.memory_used > sys.total_memory() * 7 / 8 {
        new_rate = 1;
    }

    if metrics.tokio_pending_tasks > 100 {
        new_rate = 1;
    }

    new_rate.clamp(1, 100)
}

#[derive(Debug)]
pub struct Sampler {
    pub sample_rate: AtomicU32,
}

impl Sampler {
    pub fn new(rate: u32) -> Self {
        Sampler {
            sample_rate: AtomicU32::new(rate),
        }
    }

    pub fn set_rate(&self, new_rate: u32) {
        self.sample_rate.store(new_rate, Ordering::Relaxed);
    }
}

pub async fn monitor_load(sampler: Arc<Sampler>) {
    use sysinfo::System;
    let mut sys = System::new();

    loop {
        let metrics = collect_metrics(&mut sys).await;
        let new_rate = calculate_sample_rate(&sys, &metrics);
        // if new_rate < 100 {
        //     info!("sample_rate: {}", new_rate);
        // }
        sampler.set_rate(new_rate);
        tokio::time::sleep(Duration::from_secs(5)).await;
    }
}
