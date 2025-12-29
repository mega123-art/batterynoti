use battery::Manager;
use notify_rust::Notification;
use std::thread;
use std::time::Duration;

fn main() -> Result<(), battery::Error> {
    let manager = Manager::new()?;
    let mut low_warning_sent = false;
    let mut full_warning_sent = false;

    println!("Advanced Battery monitor active...");

    loop {
        if let Some(Ok(battery)) = manager.batteries()?.next() {
            let percentage = battery.state_of_charge().value() * 100.0;
            let state = battery.state();

            
            if percentage < 20.0 && state == battery::State::Discharging {
                if !low_warning_sent {
                    send_alert("Battery Low!", &format!("{:.0}% remaining.", percentage));
                    low_warning_sent = true;
                }
            } else if percentage > 25.0 {
                low_warning_sent = false; 
            }

            
            
            if percentage >= 95.0 && state == battery::State::Charging {
                if !full_warning_sent {
                    send_alert("Battery Full!", "Unplug to preserve battery health.");
                    full_warning_sent = true;
                }
            } else if percentage < 90.0 {
                full_warning_sent = false;
            }
        }
        thread::sleep(Duration::from_secs(60));
    }
}


fn send_alert(title: &str, message: &str) {
    Notification::new()
        .summary(title)
        .body(message)
        .icon("battery-full")
        .timeout(0) 
        .show()
        .unwrap();
}