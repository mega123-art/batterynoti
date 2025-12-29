use battery::Manager;
use notify_rust::Notification;
use std::thread;
use std::time::Duration;

fn main() -> Result<(), battery::Error> {
    let manager = Manager::new()?;
    let mut sent_warning = false;

    println!("Battery monitor started...");

    loop {
        
        if let Some(Ok(battery)) = manager.batteries()?.next() {
            let percentage = battery.state_of_charge().value() * 100.0;
            let state = battery.state();

            println!("Current battery: {:.2}% ({:?})", percentage, state);

            
            if percentage < 20.0 && state == battery::State::Discharging {
                if !sent_warning {
                    Notification::new()
                        .summary("Battery Low!")
                        .body(&format!("Your battery is at {:.0}%. Plug in soon!", percentage))
                        .icon("battery-caution")
                        .show()
                        .unwrap();
                    
                    sent_warning = true; 
                }
            } else if percentage > 25.0 {
                sent_warning = false; 
            }
        }

        
        thread::sleep(Duration::from_secs(60));
    }
}