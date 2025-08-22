use esp_idf_hal::gpio::{Gpio, Output, OutputPin, PinDriver};
use esp_idf_hal::ledc::{LedcChannel, LedcDriver, LedcTimer, LedcTimerDriver};
use esp_idf_hal::peripheral::Peripheral;
use esp_idf_hal::prelude::*;
use esp_idf_svc::sys::{EspError, ESP_OK};
use log::{error, info, warn};
use std::collections::HashMap;

/// Servo position in degrees (0-180)
pub type ServoPosition = u8;

/// Servo ID for identification
pub type ServoId = u8;

/// PWM frequency for servo control (typically 50Hz)
const SERVO_FREQUENCY: u32 = 50;

/// PWM resolution in bits
const PWM_RESOLUTION: u32 = 16;

/// Minimum pulse width in microseconds (typically 500-1000μs)
const MIN_PULSE_WIDTH_US: u32 = 500;

/// Maximum pulse width in microseconds (typically 2000-2500μs)  
const MAX_PULSE_WIDTH_US: u32 = 2500;

/// Period in microseconds for 50Hz (20ms)
const PERIOD_US: u32 = 20000;

/// Servo control errors
#[derive(Debug)]
pub enum ServoError {
    InvalidPosition(u8),
    InvalidServoId(u8),
    HardwareError(EspError),
    ServoNotInitialized(u8),
    ConfigurationError(String),
}

impl From<EspError> for ServoError {
    fn from(err: EspError) -> Self {
        ServoError::HardwareError(err)
    }
}

/// Servo configuration
#[derive(Debug, Clone)]
pub struct ServoConfig {
    pub id: ServoId,
    pub pin: u8,
    pub min_pulse_us: u32,
    pub max_pulse_us: u32,
    pub inverted: bool,
    pub trim_offset: i8, // Trim adjustment in degrees
}

impl Default for ServoConfig {
    fn default() -> Self {
        Self {
            id: 0,
            pin: 0,
            min_pulse_us: MIN_PULSE_WIDTH_US,
            max_pulse_us: MAX_PULSE_WIDTH_US,
            inverted: false,
            trim_offset: 0,
        }
    }
}

/// Individual servo controller
pub struct Servo<'a> {
    config: ServoConfig,
    driver: LedcDriver<'a>,
    current_position: ServoPosition,
    enabled: bool,
}

impl<'a> Servo<'a> {
    /// Create a new servo instance
    pub fn new<T, C>(
        config: ServoConfig,
        timer: LedcTimerDriver<'a>,
        channel: impl Peripheral<P = C> + 'a,
        pin: impl Peripheral<P = T> + 'a,
    ) -> Result<Self, ServoError>
    where
        T: OutputPin,
        C: LedcChannel,
    {
        let driver = LedcDriver::new(channel, timer, pin)?;
        
        let mut servo = Self {
            config,
            driver,
            current_position: 90, // Start at center position
            enabled: false,
        };
        
        // Initialize to center position
        servo.set_position(90)?;
        servo.enable()?;
        
        Ok(servo)
    }

    /// Set servo position (0-180 degrees)
    pub fn set_position(&mut self, position: ServoPosition) -> Result<(), ServoError> {
        if position > 180 {
            return Err(ServoError::InvalidPosition(position));
        }

        if !self.enabled {
            warn!("Servo {} is disabled, position command ignored", self.config.id);
            return Ok(());
        }

        // Apply trim offset
        let adjusted_position = ((position as i16 + self.config.trim_offset as i16).max(0).min(180)) as u8;
        
        // Apply inversion if configured
        let final_position = if self.config.inverted {
            180 - adjusted_position
        } else {
            adjusted_position
        };

        // Calculate pulse width
        let pulse_width_us = self.config.min_pulse_us + 
            ((self.config.max_pulse_us - self.config.min_pulse_us) * final_position as u32) / 180;

        // Convert to duty cycle
        let max_duty = (1 << PWM_RESOLUTION) - 1;
        let duty = (pulse_width_us * max_duty) / PERIOD_US;

        self.driver.set_duty(duty)?;
        self.current_position = position;
        
        info!("Servo {} moved to position {} degrees (duty: {})", 
              self.config.id, position, duty);
        
        Ok(())
    }

    /// Get current position
    pub fn get_position(&self) -> ServoPosition {
        self.current_position
    }

    /// Enable servo (apply PWM signal)
    pub fn enable(&mut self) -> Result<(), ServoError> {
        self.driver.enable()?;
        self.enabled = true;
        info!("Servo {} enabled", self.config.id);
        Ok(())
    }

    /// Disable servo (stop PWM signal)
    pub fn disable(&mut self) -> Result<(), ServoError> {
        self.driver.disable()?;
        self.enabled = false;
        info!("Servo {} disabled", self.config.id);
        Ok(())
    }

    /// Check if servo is enabled
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Get servo configuration
    pub fn get_config(&self) -> &ServoConfig {
        &self.config
    }

    /// Update servo configuration
    pub fn update_config(&mut self, config: ServoConfig) {
        self.config = config;
        info!("Servo {} configuration updated", self.config.id);
    }

    /// Move to position gradually with specified steps and delay
    pub fn move_gradual(&mut self, target_position: ServoPosition, steps: u8, delay_ms: u64) -> Result<(), ServoError> {
        if target_position > 180 {
            return Err(ServoError::InvalidPosition(target_position));
        }

        let current = self.current_position as i16;
        let target = target_position as i16;
        let step_size = (target - current) as f32 / steps as f32;

        for i in 1..=steps {
            let intermediate_position = (current as f32 + step_size * i as f32).round() as u8;
            self.set_position(intermediate_position)?;
            
            // Simple delay (in a real implementation, you might want to use a timer)
            std::thread::sleep(std::time::Duration::from_millis(delay_ms));
        }

        Ok(())
    }
}

/// Servo controller managing multiple servos
pub struct ServoController<'a> {
    servos: HashMap<ServoId, Servo<'a>>,
    timer_driver: Option<LedcTimerDriver<'a>>,
}

impl<'a> ServoController<'a> {
    /// Create a new servo controller
    pub fn new() -> Self {
        Self {
            servos: HashMap::new(),
            timer_driver: None,
        }
    }

    /// Initialize the timer for servo control
    pub fn init_timer<T>(&mut self, timer: impl Peripheral<P = T> + 'a) -> Result<(), ServoError>
    where
        T: LedcTimer,
    {
        let timer_config = esp_idf_hal::ledc::config::TimerConfig::new()
            .frequency(SERVO_FREQUENCY.Hz())
            .resolution(esp_idf_hal::ledc::Resolution::Bits16);
            
        let timer_driver = LedcTimerDriver::new(timer, &timer_config)?;
        self.timer_driver = Some(timer_driver);
        
        info!("Servo timer initialized at {}Hz", SERVO_FREQUENCY);
        Ok(())
    }

    /// Add a new servo to the controller
    pub fn add_servo<T, C>(
        &mut self, 
        config: ServoConfig,
        channel: impl Peripheral<P = C> + 'a,
        pin: impl Peripheral<P = T> + 'a,
    ) -> Result<(), ServoError>
    where
        T: OutputPin,
        C: LedcChannel,
    {
        if self.servos.contains_key(&config.id) {
            return Err(ServoError::ConfigurationError(
                format!("Servo with ID {} already exists", config.id)
            ));
        }

        let timer = self.timer_driver.as_ref()
            .ok_or_else(|| ServoError::ConfigurationError("Timer not initialized".to_string()))?;

        // Note: In a real implementation, you'd need to clone or share the timer driver
        // This is a simplified approach for demonstration
        let timer_config = esp_idf_hal::ledc::config::TimerConfig::new()
            .frequency(SERVO_FREQUENCY.Hz())
            .resolution(esp_idf_hal::ledc::Resolution::Bits16);
            
        let new_timer = LedcTimerDriver::new(timer.timer(), &timer_config)?;
        let servo = Servo::new(config.clone(), new_timer, channel, pin)?;
        
        self.servos.insert(config.id, servo);
        info!("Added servo {} on pin {}", config.id, config.pin);
        
        Ok(())
    }

    /// Set position for a specific servo
    pub fn set_servo_position(&mut self, servo_id: ServoId, position: ServoPosition) -> Result<(), ServoError> {
        match self.servos.get_mut(&servo_id) {
            Some(servo) => servo.set_position(position),
            None => Err(ServoError::ServoNotInitialized(servo_id)),
        }
    }

    /// Get position of a specific servo
    pub fn get_servo_position(&self, servo_id: ServoId) -> Result<ServoPosition, ServoError> {
        match self.servos.get(&servo_id) {
            Some(servo) => Ok(servo.get_position()),
            None => Err(ServoError::ServoNotInitialized(servo_id)),
        }
    }

    /// Enable a specific servo
    pub fn enable_servo(&mut self, servo_id: ServoId) -> Result<(), ServoError> {
        match self.servos.get_mut(&servo_id) {
            Some(servo) => servo.enable(),
            None => Err(ServoError::ServoNotInitialized(servo_id)),
        }
    }

    /// Disable a specific servo
    pub fn disable_servo(&mut self, servo_id: ServoId) -> Result<(), ServoError> {
        match self.servos.get_mut(&servo_id) {
            Some(servo) => servo.disable(),
            None => Err(ServoError::ServoNotInitialized(servo_id)),
        }
    }

    /// Enable all servos
    pub fn enable_all_servos(&mut self) -> Result<(), ServoError> {
        for servo in self.servos.values_mut() {
            servo.enable()?;
        }
        info!("All servos enabled");
        Ok(())
    }

    /// Disable all servos
    pub fn disable_all_servos(&mut self) -> Result<(), ServoError> {
        for servo in self.servos.values_mut() {
            servo.disable()?;
        }
        info!("All servos disabled");
        Ok(())
    }

    /// Set multiple servo positions simultaneously
    pub fn set_multiple_positions(&mut self, positions: &[(ServoId, ServoPosition)]) -> Result<(), ServoError> {
        for &(servo_id, position) in positions {
            self.set_servo_position(servo_id, position)?;
        }
        Ok(())
    }

    /// Get the number of registered servos
    pub fn servo_count(&self) -> usize {
        self.servos.len()
    }

    /// Get list of all servo IDs
    pub fn get_servo_ids(&self) -> Vec<ServoId> {
        self.servos.keys().cloned().collect()
    }

    /// Emergency stop - disable all servos immediately
    pub fn emergency_stop(&mut self) {
        for servo in self.servos.values_mut() {
            if let Err(e) = servo.disable() {
                error!("Failed to disable servo {} during emergency stop: {:?}", 
                       servo.get_config().id, e);
            }
        }
        warn!("Emergency stop activated - all servos disabled");
    }
}

impl<'a> Default for ServoController<'a> {
    fn default() -> Self {
        Self::new()
    }
}
