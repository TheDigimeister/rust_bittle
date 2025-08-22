// Bittle X Servo Control Framework Library
// This allows the framework to be used as a library and tested independently

pub mod servo;
pub mod gpio;
pub mod bittle;
pub mod config;
pub mod examples;

// Re-export main types for easy use
pub use bittle::{BittleController, BittlePose, BittleError};
pub use config::{BittleConfig, servo_ids, gpio_ids, pins};
pub use servo::{ServoController, ServoConfig, ServoError, ServoId, ServoPosition};
pub use gpio::{GpioController, OutputConfig, InputConfig, GpioError, GpioId};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_framework_components() {
        // Test that we can create the main components
        let controller = BittleController::new();
        assert!(!controller.is_emergency_stop_active());
        
        let config = BittleConfig::default();
        assert!(config.validate().is_ok());
        
        let servo_controller = ServoController::new();
        assert_eq!(servo_controller.servo_count(), 0);
        
        let gpio_controller = GpioController::new();
        assert_eq!(gpio_controller.output_count(), 0);
        assert_eq!(gpio_controller.input_count(), 0);
    }

    #[test]
    fn test_pose_creation() {
        let mut pose = BittlePose::new("test", "Test pose");
        pose.add_position(servo_ids::HEAD, 90);
        pose.add_position(servo_ids::NECK, 45);
        
        assert_eq!(pose.name, "test");
        assert_eq!(pose.description, "Test pose");
        assert_eq!(pose.positions.len(), 2);
        assert_eq!(pose.positions[&servo_ids::HEAD], 90);
        assert_eq!(pose.positions[&servo_ids::NECK], 45);
    }

    #[test]
    fn test_default_poses() {
        let standing = BittlePose::standing();
        assert_eq!(standing.name, "standing");
        assert!(standing.positions.len() > 0);
        
        let sitting = BittlePose::sitting();
        assert_eq!(sitting.name, "sitting");
        assert!(sitting.positions.len() > 0);
    }

    #[test]
    fn test_servo_config() {
        let config = ServoConfig {
            id: 1,
            pin: 16,
            min_pulse_us: 500,
            max_pulse_us: 2500,
            inverted: false,
            trim_offset: 0,
        };
        
        assert_eq!(config.id, 1);
        assert_eq!(config.pin, 16);
        assert!(!config.inverted);
    }

    #[test]
    fn test_gpio_config() {
        let output_config = OutputConfig {
            id: 1,
            pin: 2,
            initial_state: false,
            inverted: false,
        };
        
        assert_eq!(output_config.id, 1);
        assert_eq!(output_config.pin, 2);
        assert!(!output_config.initial_state);
    }

    #[test]
    fn test_config_validation() {
        let config = BittleConfig::default();
        assert!(config.validate().is_ok());
        
        let minimal_config = BittleConfig::minimal();
        assert!(minimal_config.validate().is_ok());
    }

    #[test]
    fn test_emergency_stop() {
        let mut controller = BittleController::new();
        assert!(!controller.is_emergency_stop_active());
        
        controller.emergency_stop();
        assert!(controller.is_emergency_stop_active());
        
        let _ = controller.release_emergency_stop();
        assert!(!controller.is_emergency_stop_active());
    }
}
