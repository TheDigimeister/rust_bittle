// Bittle X Servo Control Framework
mod servo;
mod gpio;
mod bittle;
mod config;
mod examples;

use bittle::BittleController;
use config::{BittleConfig, servo_ids, gpio_ids};
use examples::run_all_demos;
use esp_idf_hal::gpio::PinDriver;
use esp_idf_hal::peripherals::Peripherals;
use esp_idf_hal::prelude::*;
use esp_idf_svc::sys::EspError;
use log::{info, warn, error};
use std::thread;
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // It is necessary to call this function once. Otherwise some patches to the runtime
    // implemented by esp-idf-sys might not link properly. See https://github.com/esp-rs/esp-idf-template/issues/71
    esp_idf_svc::sys::link_patches();

    // Bind the log crate to the ESP Logging facilities
    esp_idf_svc::log::EspLogger::initialize_default();

    info!("=== Bittle X Controller Starting ===");

    // Get peripherals
    let peripherals = Peripherals::take().ok_or("Failed to take peripherals")?;

    // Load and validate configuration
    let config = BittleConfig::default();
    config.validate().map_err(|e| format!("Configuration validation failed: {}", e))?;
    
    info!("Configuration loaded and validated");
    info!("Servo count: {}", config.servo_configs.len());
    info!("GPIO output count: {}", config.output_configs.len());
    info!("GPIO input count: {}", config.input_configs.len());

    // Create the main controller
    let mut bittle = BittleController::new();

    // Initialize hardware (commented out as it needs actual hardware setup)
    /*
    // Example of how you would initialize servos with actual hardware:
    
    // Initialize servo timer
    bittle.servo_controller.init_timer(peripherals.ledc.timer0)?;
    
    // Add servos (you would need to specify the actual channels and pins)
    for servo_config in config.servo_configs {
        bittle.add_servo(
            servo_config,
            peripherals.ledc.channel0, // You'd use different channels for each servo
            peripherals.pins.gpio16,   // Actual pin from peripherals
        )?;
    }
    
    // Add GPIO outputs
    for output_config in config.output_configs {
        bittle.add_gpio_output(
            output_config,
            peripherals.pins.gpio2, // Actual pin from peripherals
        )?;
    }
    
    // Add GPIO inputs
    for input_config in config.input_configs {
        bittle.add_gpio_input(
            input_config,
            peripherals.pins.gpio32, // Actual pin from peripherals
        )?;
    }
    */

    // Demonstrate the framework capabilities
    demo_framework_capabilities(&mut bittle)?;

    // Run comprehensive demonstrations
    info!("Starting comprehensive framework demonstrations...");
    if let Err(e) = run_all_demos(&mut bittle) {
        warn!("Demo execution had issues (expected without hardware): {:?}", e);
    }

    info!("=== Bittle X Controller Demo Complete ===");
    Ok(())
}

fn demo_framework_capabilities(bittle: &mut BittleController) -> Result<(), Box<dyn std::error::Error>> {
    info!("=== Demonstrating Framework Capabilities ===");

    // Show system status
    let status = bittle.get_system_status();
    info!("System Status: {:?}", status);

    // Show available poses
    let poses = bittle.get_pose_names();
    info!("Available poses: {:?}", poses);

    // Demonstrate pose execution (simulated)
    info!("Executing standing pose...");
    if let Err(e) = bittle.execute_pose_by_name("standing") {
        warn!("Could not execute pose (no hardware): {:?}", e);
    }

    // Demonstrate individual servo control (simulated)
    info!("Moving head servo to 45 degrees...");
    if let Err(e) = bittle.set_servo_position(servo_ids::HEAD, 45) {
        warn!("Could not control servo (no hardware): {:?}", e);
    }

    // Demonstrate GPIO control (simulated)
    info!("Turning on status LED...");
    if let Err(e) = bittle.set_gpio_output(gpio_ids::STATUS_LED, true) {
        warn!("Could not control GPIO (no hardware): {:?}", e);
    }

    // Demonstrate calibration
    info!("Calibrating all servos...");
    if let Err(e) = bittle.calibrate_all_servos() {
        warn!("Could not calibrate servos (no hardware): {:?}", e);
    }

    // Demonstrate emergency stop
    info!("Testing emergency stop...");
    bittle.emergency_stop();
    
    // Try to move servo (should be ignored)
    if let Err(e) = bittle.set_servo_position(servo_ids::HEAD, 90) {
        warn!("Servo command during emergency stop: {:?}", e);
    }
    
    // Release emergency stop
    bittle.release_emergency_stop()?;
    info!("Emergency stop released");

    // Demonstrate self-test
    info!("Running self-test...");
    if let Err(e) = bittle.self_test() {
        warn!("Self-test failed (no hardware): {:?}", e);
    }

    // Show final status
    let final_status = bittle.get_system_status();
    info!("Final System Status: {:?}", final_status);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_validation() {
        let config = BittleConfig::default();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_minimal_config() {
        let config = BittleConfig::minimal();
        assert!(config.validate().is_ok());
        assert_eq!(config.servo_configs.len(), 1);
        assert_eq!(config.output_configs.len(), 1);
    }

    #[test]
    fn test_controller_creation() {
        let controller = BittleController::new();
        assert!(!controller.is_emergency_stop_active());
        assert!(controller.get_pose_names().contains(&"standing".to_string()));
        assert!(controller.get_pose_names().contains(&"sitting".to_string()));
    }
}
