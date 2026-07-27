use crate::models::{Report, Status};

pub fn print_text_report(report: &Report) {
    println!("=========================================");
    println!(" NETWORK TRIAGE REPORT: {}:{}", report.target, report.port);
    println!("=========================================");

    for result in &report.checks {
        let symbol = match result.status {
            Status::Pass => "PASS",
            Status::Warn => "WARN",
            Status::Fail => "FAIL",
            Status::Skip => "SKIP",
        };

        println!(
            "{symbol:<4}  {:<8} {:>6} ms  {}",
            result.check, result.duration_ms, result.message
        );
    }

    println!("=========================================");
}
