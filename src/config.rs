use crate::servo::ServoConfig;
use crate::gpio::{OutputConfig, InputConfig};
use esp_idf_hal::gpio::Pull;

/// Bittle X servo assignments (standard configuration)
pub mod servo_ids {
    pub const HEAD: u8 = 0;
    pub const NECK: u8 = 1;
    
    // Front legs
    pub const FRONT_LEFT_SHOULDER: u8 = 8;
    pub const FRONT_LEFT_ARM: u8 = 9;
    pub const FRONT_RIGHT_SHOULDER: u8 = 10;
    pub const FRONT_RIGHT_ARM: u8 = 11;
    
    // Back legs  
    pub const BACK_LEFT_SHOULDER: u8 = 12;
    pub const BACK_LEFT_ARM: u8 = 13;
    pub const BACK_RIGHT_SHOULDER: u8 = 14;
    pub const BACK_RIGHT_ARM: u8 = 15;
}

/// Bittle X GPIO assignments
pub mod gpio_ids {
    // LEDs
    pub const STATUS_LED: u8 = 0;
    pub const USER_LED_1: u8 = 1;
    pub const USER_LED_2: u8 = 2;
    
    // Sensors/Inputs
    pub const TOUCH_SENSOR: u8 = 10;
    pub const DISTANCE_TRIGGER: u8 = 11;
    pub const DISTANCE_ECHO: u8 = 12;
    
    // Buzzers/Outputs
    pub const BUZZER: u8 = 20;
    pub const SPEAKER: u8 = 21;
}

/// Bittle X hardware pin assignments (ESP32 specific)
pub mod pins {
    // Servo pins (PWM capable pins)
    pub const HEAD_PIN: u8 = 16;
    pub const NECK_PIN: u8 = 17;
    
    pub const FRONT_LEFT_SHOULDER_PIN: u8 = 18;
    pub const FRONT_LEFT_ARM_PIN: u8 = 19;
    pub const FRONT_RIGHT_SHOULDER_PIN: u8 = 21;
    pub const FRONT_RIGHT_ARM_PIN: u8 = 22;
    
    pub const BACK_LEFT_SHOULDER_PIN: u8 = 23;
    pub const BACK_LEFT_ARM_PIN: u8 = 25;
    pub const BACK_RIGHT_SHOULDER_PIN: u8 = 26;
    pub const BACK_RIGHT_ARM_PIN: u8 = 27;
    
    // GPIO pins
    pub const STATUS_LED_PIN: u8 = 2;
    pub const USER_LED_1_PIN: u8 = 4;
    pub const USER_LED_2_PIN: u8 = 5;
    
    pub const TOUCH_SENSOR_PIN: u8 = 32;
    pub const DISTANCE_TRIGGER_PIN: u8 = 33;
    pub const DISTANCE_ECHO_PIN: u8 = 34;
    
    pub const BUZZER_PIN: u8 = 12;
    pub const SPEAKER_PIN: u8 = 13;
}

/// Create default servo configurations for Bittle X
pub fn create_default_servo_configs() -> Vec<ServoConfig> {
    vec![
        // Head and neck
        ServoConfig {
            id: servo_ids::HEAD,
            pin: pins::HEAD_PIN,
            min_pulse_us: 500,
            max_pulse_us: 2500,
            inverted: false,
            trim_offset: 0,
        },
        ServoConfig {
            id: servo_ids::NECK,
            pin: pins::NECK_PIN,
            min_pulse_us: 500,
            max_pulse_us: 2500,
            inverted: false,
            trim_offset: 0,
        },
        
        // Front legs
        ServoConfig {
            id: servo_ids::FRONT_LEFT_SHOULDER,
            pin: pins::FRONT_LEFT_SHOULDER_PIN,
            min_pulse_us: 500,
            max_pulse_us: 2500,
            inverted: false,
            trim_offset: 0,
        },
        ServoConfig {
            id: servo_ids::FRONT_LEFT_ARM,
            pin: pins::FRONT_LEFT_ARM_PIN,
            min_pulse_us: 500,
            max_pulse_us: 2500,
            inverted: false,
            trim_offset: 0,
        },
        ServoConfig {
            id: servo_ids::FRONT_RIGHT_SHOULDER,
            pin: pins::FRONT_RIGHT_SHOULDER_PIN,
            min_pulse_us: 500,
            max_pulse_us: 2500,
            inverted: true, // Right side might be mirrored
            trim_offset: 0,
        },
        ServoConfig {
            id: servo_ids::FRONT_RIGHT_ARM,
            pin: pins::FRONT_RIGHT_ARM_PIN,
            min_pulse_us: 500,
            max_pulse_us: 2500,
            inverted: true,
            trim_offset: 0,
        },
        
        // Back legs
        ServoConfig {
            id: servo_ids::BACK_LEFT_SHOULDER,
            pin: pins::BACK_LEFT_SHOULDER_PIN,
            min_pulse_us: 500,
            max_pulse_us: 2500,
            inverted: false,
            trim_offset: 0,
        },
        ServoConfig {
            id: servo_ids::BACK_LEFT_ARM,
            pin: pins::BACK_LEFT_ARM_PIN,
            min_pulse_us: 500,
            max_pulse_us: 2500,
            inverted: false,
            trim_offset: 0,
        },
        ServoConfig {
            id: servo_ids::BACK_RIGHT_SHOULDER,
            pin: pins::BACK_RIGHT_SHOULDER_PIN,
            min_pulse_us: 500,
            max_pulse_us: 2500,
            inverted: true,
            trim_offset: 0,
        },
        ServoConfig {
            id: servo_ids::BACK_RIGHT_ARM,
            pin: pins::BACK_RIGHT_ARM_PIN,
            min_pulse_us: 500,
            max_pulse_us: 2500,
            inverted: true,
            trim_offset: 0,
        },
    ]
}

/// Create default GPIO output configurations
pub fn create_default_output_configs() -> Vec<OutputConfig> {
    vec![
        OutputConfig {
            id: gpio_ids::STATUS_LED,
            pin: pins::STATUS_LED_PIN,
            initial_state: false,
            inverted: false,
        },
        OutputConfig {
            id: gpio_ids::USER_LED_1,
            pin: pins::USER_LED_1_PIN,
            initial_state: false,
            inverted: false,
        },
        OutputConfig {
            id: gpio_ids::USER_LED_2,
            pin: pins::USER_LED_2_PIN,
            initial_state: false,
            inverted: false,
        },
        OutputConfig {
            id: gpio_ids::BUZZER,
            pin: pins::BUZZER_PIN,
            initial_state: false,
            inverted: false,
        },
        OutputConfig {
            id: gpio_ids::SPEAKER,
            pin: pins::SPEAKER_PIN,
            initial_state: false,
            inverted: false,
        },
        OutputConfig {
            id: gpio_ids::DISTANCE_TRIGGER,
            pin: pins::DISTANCE_TRIGGER_PIN,
            initial_state: false,
            inverted: false,
        },
    ]
}

/// Create default GPIO input configurations
pub fn create_default_input_configs() -> Vec<InputConfig> {
    vec![
        InputConfig {
            id: gpio_ids::TOUCH_SENSOR,
            pin: pins::TOUCH_SENSOR_PIN,
            pull: Pull::Up,
            inverted: true, // Touch sensors are often active low
        },
        InputConfig {
            id: gpio_ids::DISTANCE_ECHO,
            pin: pins::DISTANCE_ECHO_PIN,
            pull: Pull::Down,
            inverted: false,
        },
    ]
}

/// Bittle X calibration data
#[derive(Debug, Clone)]
pub struct CalibrationData {
    pub servo_trims: std::collections::HashMap<u8, i8>,
    pub servo_ranges: std::collections::HashMap<u8, (u32, u32)>, // (min_pulse, max_pulse)
}

impl Default for CalibrationData {
    fn default() -> Self {
        Self {
            servo_trims: std::collections::HashMap::new(),
            servo_ranges: std::collections::HashMap::new(),
        }
    }
}

impl CalibrationData {
    /// Apply calibration data to servo configs
    pub fn apply_to_configs(&self, configs: &mut [ServoConfig]) {
        for config in configs.iter_mut() {
            // Apply trim offset
            if let Some(&trim) = self.servo_trims.get(&config.id) {
                config.trim_offset = trim;
            }
            
            // Apply custom pulse ranges
            if let Some(&(min_pulse, max_pulse)) = self.servo_ranges.get(&config.id) {
                config.min_pulse_us = min_pulse;
                config.max_pulse_us = max_pulse;
            }
        }
    }
    
    /// Load calibration from a configuration source (placeholder)
    pub fn load_from_config() -> Self {
        // In a real implementation, this might load from EEPROM, flash, or a config file
        let mut calibration = Self::default();
        
        // Example calibration values (you would replace these with actual calibrated values)
        calibration.servo_trims.insert(servo_ids::HEAD, 0);
        calibration.servo_trims.insert(servo_ids::NECK, 2);
        calibration.servo_trims.insert(servo_ids::FRONT_LEFT_SHOULDER, -3);
        calibration.servo_trims.insert(servo_ids::FRONT_LEFT_ARM, 1);
        calibration.servo_trims.insert(servo_ids::FRONT_RIGHT_SHOULDER, 0);
        calibration.servo_trims.insert(servo_ids::FRONT_RIGHT_ARM, -2);
        calibration.servo_trims.insert(servo_ids::BACK_LEFT_SHOULDER, 1);
        calibration.servo_trims.insert(servo_ids::BACK_LEFT_ARM, 0);
        calibration.servo_trims.insert(servo_ids::BACK_RIGHT_SHOULDER, -1);
        calibration.servo_trims.insert(servo_ids::BACK_RIGHT_ARM, 3);
        
        calibration
    }
    
    /// Save calibration to a configuration source (placeholder)
    pub fn save_to_config(&self) -> Result<(), &'static str> {
        // In a real implementation, this might save to EEPROM, flash, or a config file
        log::info!("Calibration data saved (placeholder)");
        Ok(())
    }
}

/// Bittle X system configuration
#[derive(Debug, Clone)]
pub struct BittleConfig {
    pub servo_configs: Vec<ServoConfig>,
    pub output_configs: Vec<OutputConfig>,
    pub input_configs: Vec<InputConfig>,
    pub calibration: CalibrationData,
}

impl Default for BittleConfig {
    fn default() -> Self {
        let mut servo_configs = create_default_servo_configs();
        let calibration = CalibrationData::load_from_config();
        
        // Apply calibration to servo configs
        calibration.apply_to_configs(&mut servo_configs);
        
        Self {
            servo_configs,
            output_configs: create_default_output_configs(),
            input_configs: create_default_input_configs(),
            calibration,
        }
    }
}

impl BittleConfig {
    /// Create a new configuration with default values
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Create a minimal configuration for testing
    pub fn minimal() -> Self {
        Self {
            servo_configs: vec![
                ServoConfig {
                    id: servo_ids::HEAD,
                    pin: pins::HEAD_PIN,
                    min_pulse_us: 500,
                    max_pulse_us: 2500,
                    inverted: false,
                    trim_offset: 0,
                },
            ],
            output_configs: vec![
                OutputConfig {
                    id: gpio_ids::STATUS_LED,
                    pin: pins::STATUS_LED_PIN,
                    initial_state: false,
                    inverted: false,
                },
            ],
            input_configs: vec![],
            calibration: CalibrationData::default(),
        }
    }
    
    /// Update servo trim for a specific servo
    pub fn set_servo_trim(&mut self, servo_id: u8, trim: i8) {
        self.calibration.servo_trims.insert(servo_id, trim);
        
        // Apply to existing config
        for config in &mut self.servo_configs {
            if config.id == servo_id {
                config.trim_offset = trim;
                break;
            }
        }
    }
    
    /// Get servo trim for a specific servo
    pub fn get_servo_trim(&self, servo_id: u8) -> i8 {
        self.calibration.servo_trims.get(&servo_id).copied().unwrap_or(0)
    }
    
    /// Validate configuration
    pub fn validate(&self) -> Result<(), String> {
        // Check for duplicate servo IDs
        let mut servo_ids = std::collections::HashSet::new();
        for config in &self.servo_configs {
            if !servo_ids.insert(config.id) {
                return Err(format!("Duplicate servo ID: {}", config.id));
            }
        }
        
        // Check for duplicate servo pins
        let mut servo_pins = std::collections::HashSet::new();
        for config in &self.servo_configs {
            if !servo_pins.insert(config.pin) {
                return Err(format!("Duplicate servo pin: {}", config.pin));
            }
        }
        
        // Check for duplicate output IDs
        let mut output_ids = std::collections::HashSet::new();
        for config in &self.output_configs {
            if !output_ids.insert(config.id) {
                return Err(format!("Duplicate output ID: {}", config.id));
            }
        }
        
        // Check for duplicate output pins
        let mut output_pins = std::collections::HashSet::new();
        for config in &self.output_configs {
            if !output_pins.insert(config.pin) {
                return Err(format!("Duplicate output pin: {}", config.pin));
            }
        }
        
        // Check for pin conflicts between servos and outputs
        for servo_config in &self.servo_configs {
            for output_config in &self.output_configs {
                if servo_config.pin == output_config.pin {
                    return Err(format!("Pin conflict: servo {} and output {} both use pin {}", 
                                     servo_config.id, output_config.id, servo_config.pin));
                }
            }
        }
        
        Ok(())
    }
}
