// Example usage patterns for the Bittle X framework

use crate::bittle::{BittleController, BittlePose};
use crate::config::{servo_ids, gpio_ids, BittleConfig};
use crate::servo::ServoPosition;
use log::{info, warn};
use std::thread;
use std::time::Duration;

/// Example: Basic movement patterns
pub fn demo_basic_movements(bittle: &mut BittleController) -> Result<(), Box<dyn std::error::Error>> {
    info!("=== Basic Movement Demo ===");
    
    // Stand up
    bittle.stand_up(2000)?;
    thread::sleep(Duration::from_millis(1000));
    
    // Look around (move head)
    info!("Looking around...");
    bittle.set_servo_position(servo_ids::HEAD, 45)?;
    thread::sleep(Duration::from_millis(500));
    bittle.set_servo_position(servo_ids::HEAD, 135)?;
    thread::sleep(Duration::from_millis(500));
    bittle.set_servo_position(servo_ids::HEAD, 90)?;
    thread::sleep(Duration::from_millis(500));
    
    // Sit down
    bittle.sit_down(2000)?;
    
    Ok(())
}

/// Example: Custom pose creation and execution
pub fn demo_custom_poses(bittle: &mut BittleController) -> Result<(), Box<dyn std::error::Error>> {
    info!("=== Custom Pose Demo ===");
    
    // Create a custom "wave" pose
    let mut wave_pose = BittlePose::new("wave", "Waving with right front leg");
    wave_pose.add_position(servo_ids::HEAD, 90);
    wave_pose.add_position(servo_ids::NECK, 90);
    wave_pose.add_position(servo_ids::FRONT_LEFT_SHOULDER, 45);
    wave_pose.add_position(servo_ids::FRONT_LEFT_ARM, 135);
    wave_pose.add_position(servo_ids::FRONT_RIGHT_SHOULDER, 180); // Raised for waving
    wave_pose.add_position(servo_ids::FRONT_RIGHT_ARM, 45);       // Extended for waving
    wave_pose.add_position(servo_ids::BACK_LEFT_SHOULDER, 45);
    wave_pose.add_position(servo_ids::BACK_LEFT_ARM, 135);
    wave_pose.add_position(servo_ids::BACK_RIGHT_SHOULDER, 135);
    wave_pose.add_position(servo_ids::BACK_RIGHT_ARM, 45);
    
    bittle.add_pose(wave_pose);
    
    // Execute the wave pose
    bittle.execute_pose_by_name("wave")?;
    thread::sleep(Duration::from_millis(2000));
    
    // Return to standing
    bittle.execute_pose_by_name("standing")?;
    
    Ok(())
}

/// Example: Simple walking gait (very basic)
pub fn demo_simple_walk(bittle: &mut BittleController) -> Result<(), Box<dyn std::error::Error>> {
    info!("=== Simple Walk Demo ===");
    
    // This is a very simplified walking pattern
    // In a real implementation, you'd have more sophisticated gait patterns
    
    // Start in standing position
    bittle.execute_pose_by_name("standing")?;
    thread::sleep(Duration::from_millis(500));
    
    // Step 1: Lift front left and back right legs
    let mut step1 = BittlePose::new("step1", "Lift diagonal legs");
    step1.add_position(servo_ids::HEAD, 90);
    step1.add_position(servo_ids::NECK, 90);
    step1.add_position(servo_ids::FRONT_LEFT_SHOULDER, 90);  // Lift leg
    step1.add_position(servo_ids::FRONT_LEFT_ARM, 90);
    step1.add_position(servo_ids::FRONT_RIGHT_SHOULDER, 135);
    step1.add_position(servo_ids::FRONT_RIGHT_ARM, 45);
    step1.add_position(servo_ids::BACK_LEFT_SHOULDER, 45);
    step1.add_position(servo_ids::BACK_LEFT_ARM, 135);
    step1.add_position(servo_ids::BACK_RIGHT_SHOULDER, 90);   // Lift leg
    step1.add_position(servo_ids::BACK_RIGHT_ARM, 90);
    
    bittle.add_pose(step1);
    bittle.execute_pose_by_name("step1")?;
    thread::sleep(Duration::from_millis(300));
    
    // Step 2: Lower those legs, lift the others
    let mut step2 = BittlePose::new("step2", "Lift other diagonal legs");
    step2.add_position(servo_ids::HEAD, 90);
    step2.add_position(servo_ids::NECK, 90);
    step2.add_position(servo_ids::FRONT_LEFT_SHOULDER, 45);
    step2.add_position(servo_ids::FRONT_LEFT_ARM, 135);
    step2.add_position(servo_ids::FRONT_RIGHT_SHOULDER, 90);  // Lift leg
    step2.add_position(servo_ids::FRONT_RIGHT_ARM, 90);
    step2.add_position(servo_ids::BACK_LEFT_SHOULDER, 90);    // Lift leg
    step2.add_position(servo_ids::BACK_LEFT_ARM, 90);
    step2.add_position(servo_ids::BACK_RIGHT_SHOULDER, 135);
    step2.add_position(servo_ids::BACK_RIGHT_ARM, 45);
    
    bittle.add_pose(step2);
    bittle.execute_pose_by_name("step2")?;
    thread::sleep(Duration::from_millis(300));
    
    // Return to standing
    bittle.execute_pose_by_name("standing")?;
    
    info!("Simple walk pattern complete");
    Ok(())
}

/// Example: LED patterns and feedback
pub fn demo_led_patterns(bittle: &mut BittleController) -> Result<(), Box<dyn std::error::Error>> {
    info!("=== LED Pattern Demo ===");
    
    // Blink status LED
    for _ in 0..5 {
        bittle.set_gpio_output(gpio_ids::STATUS_LED, true)?;
        thread::sleep(Duration::from_millis(200));
        bittle.set_gpio_output(gpio_ids::STATUS_LED, false)?;
        thread::sleep(Duration::from_millis(200));
    }
    
    // Chase pattern with user LEDs
    for _ in 0..3 {
        bittle.set_gpio_output(gpio_ids::USER_LED_1, true)?;
        thread::sleep(Duration::from_millis(150));
        bittle.set_gpio_output(gpio_ids::USER_LED_1, false)?;
        
        bittle.set_gpio_output(gpio_ids::USER_LED_2, true)?;
        thread::sleep(Duration::from_millis(150));
        bittle.set_gpio_output(gpio_ids::USER_LED_2, false)?;
    }
    
    Ok(())
}

/// Example: Sensor input handling
pub fn demo_sensor_input(bittle: &mut BittleController) -> Result<(), Box<dyn std::error::Error>> {
    info!("=== Sensor Input Demo ===");
    
    // Read touch sensor (simulated)
    match bittle.read_gpio_input(gpio_ids::TOUCH_SENSOR) {
        Ok(touched) => {
            if touched {
                info!("Touch detected! Waving...");
                bittle.execute_pose_by_name("wave")?;
            } else {
                info!("No touch detected");
            }
        }
        Err(e) => warn!("Could not read touch sensor: {:?}", e),
    }
    
    Ok(())
}

/// Example: Emergency procedures
pub fn demo_emergency_procedures(bittle: &mut BittleController) -> Result<(), Box<dyn std::error::Error>> {
    info!("=== Emergency Procedures Demo ===");
    
    // Simulate an emergency condition
    info!("Simulating emergency condition...");
    bittle.emergency_stop();
    
    // Show that commands are ignored during emergency stop
    if let Err(e) = bittle.set_servo_position(servo_ids::HEAD, 45) {
        info!("Command correctly ignored during emergency: {:?}", e);
    }
    
    // Release emergency stop
    thread::sleep(Duration::from_millis(1000));
    info!("Releasing emergency stop...");
    bittle.release_emergency_stop()?;
    
    // Resume normal operation
    bittle.execute_pose_by_name("standing")?;
    info!("Normal operation resumed");
    
    Ok(())
}

/// Example: Calibration procedure
pub fn demo_calibration(bittle: &mut BittleController) -> Result<(), Box<dyn std::error::Error>> {
    info!("=== Calibration Demo ===");
    
    // Calibrate individual servos
    info!("Calibrating head servo...");
    bittle.calibrate_servo(servo_ids::HEAD)?;
    thread::sleep(Duration::from_millis(500));
    
    info!("Calibrating neck servo...");
    bittle.calibrate_servo(servo_ids::NECK)?;
    thread::sleep(Duration::from_millis(500));
    
    // Calibrate all servos
    info!("Calibrating all servos...");
    bittle.calibrate_all_servos()?;
    thread::sleep(Duration::from_millis(2000));
    
    info!("Calibration complete");
    Ok(())
}

/// Example: System monitoring
pub fn demo_system_monitoring(bittle: &BittleController) -> Result<(), Box<dyn std::error::Error>> {
    info!("=== System Monitoring Demo ===");
    
    let status = bittle.get_system_status();
    info!("System Status:");
    info!("  Servos Enabled: {}", status.servos_enabled);
    info!("  Emergency Stop: {}", status.emergency_stop);
    info!("  Servo Count: {}", status.servo_count);
    info!("  GPIO Output Count: {}", status.gpio_output_count);
    info!("  GPIO Input Count: {}", status.gpio_input_count);
    
    let poses = bittle.get_pose_names();
    info!("Available Poses: {:?}", poses);
    
    if let Some(current_pose) = bittle.get_current_pose() {
        info!("Current Pose: {} - {}", current_pose.name, current_pose.description);
    } else {
        info!("No current pose set");
    }
    
    Ok(())
}

/// Run all demonstrations
pub fn run_all_demos(bittle: &mut BittleController) -> Result<(), Box<dyn std::error::Error>> {
    info!("=== Running All Demonstrations ===");
    
    demo_system_monitoring(bittle)?;
    thread::sleep(Duration::from_millis(1000));
    
    demo_basic_movements(bittle)?;
    thread::sleep(Duration::from_millis(1000));
    
    demo_custom_poses(bittle)?;
    thread::sleep(Duration::from_millis(1000));
    
    demo_simple_walk(bittle)?;
    thread::sleep(Duration::from_millis(1000));
    
    demo_led_patterns(bittle)?;
    thread::sleep(Duration::from_millis(1000));
    
    demo_sensor_input(bittle)?;
    thread::sleep(Duration::from_millis(1000));
    
    demo_calibration(bittle)?;
    thread::sleep(Duration::from_millis(1000));
    
    demo_emergency_procedures(bittle)?;
    
    info!("=== All Demonstrations Complete ===");
    Ok(())
}
