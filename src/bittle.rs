use crate::servo::{ServoController, ServoConfig, ServoError, ServoId, ServoPosition};
use crate::gpio::{GpioController, GpioError, GpioId, OutputConfig, InputConfig};
use esp_idf_hal::gpio::Pull;
use esp_idf_svc::sys::EspError;
use log::{info, warn, error};
use std::collections::HashMap;

/// Main controller errors
#[derive(Debug)]
pub enum BittleError {
    ServoError(ServoError),
    GpioError(GpioError),
    SystemError(String),
    ConfigurationError(String),
}

impl From<ServoError> for BittleError {
    fn from(err: ServoError) -> Self {
        BittleError::ServoError(err)
    }
}

impl From<GpioError> for BittleError {
    fn from(err: GpioError) -> Self {
        BittleError::GpioError(err)
    }
}

impl From<EspError> for BittleError {
    fn from(err: EspError) -> Self {
        BittleError::SystemError(format!("ESP error: {:?}", err))
    }
}

/// System status
#[derive(Debug, Clone)]
pub struct SystemStatus {
    pub servos_enabled: bool,
    pub emergency_stop: bool,
    pub servo_count: usize,
    pub gpio_output_count: usize,
    pub gpio_input_count: usize,
}

/// Bittle X robot pose/position
#[derive(Debug, Clone)]
pub struct BittlePose {
    pub positions: HashMap<ServoId, ServoPosition>,
    pub name: String,
    pub description: String,
}

impl BittlePose {
    /// Create a new pose
    pub fn new(name: &str, description: &str) -> Self {
        Self {
            positions: HashMap::new(),
            name: name.to_string(),
            description: description.to_string(),
        }
    }

    /// Add a servo position to the pose
    pub fn add_position(&mut self, servo_id: ServoId, position: ServoPosition) {
        self.positions.insert(servo_id, position);
    }

    /// Create a standing pose (example)
    pub fn standing() -> Self {
        let mut pose = Self::new("standing", "Default standing position");
        // Example servo positions for standing (adjust based on your Bittle configuration)
        pose.add_position(0, 90);  // Head
        pose.add_position(1, 90);  // Neck
        pose.add_position(8, 45);  // Front left shoulder
        pose.add_position(9, 135); // Front left leg
        pose.add_position(10, 135); // Front right shoulder
        pose.add_position(11, 45); // Front right leg
        pose.add_position(12, 45); // Back left shoulder
        pose.add_position(13, 135); // Back left leg
        pose.add_position(14, 135); // Back right shoulder
        pose.add_position(15, 45); // Back right leg
        pose
    }

    /// Create a sitting pose (example)
    pub fn sitting() -> Self {
        let mut pose = Self::new("sitting", "Sitting position");
        pose.add_position(0, 90);  // Head
        pose.add_position(1, 90);  // Neck
        pose.add_position(8, 45);  // Front left shoulder
        pose.add_position(9, 90);  // Front left leg
        pose.add_position(10, 135); // Front right shoulder
        pose.add_position(11, 90); // Front right leg
        pose.add_position(12, 90); // Back left shoulder
        pose.add_position(13, 45); // Back left leg
        pose.add_position(14, 90); // Back right shoulder
        pose.add_position(15, 135); // Back right leg
        pose
    }
}

/// Main Bittle X controller
pub struct BittleController<'a> {
    servo_controller: ServoController<'a>,
    gpio_controller: GpioController<'a>,
    current_pose: Option<BittlePose>,
    emergency_stop: bool,
    poses: HashMap<String, BittlePose>,
}

impl<'a> BittleController<'a> {
    /// Create a new Bittle controller
    pub fn new() -> Self {
        let mut controller = Self {
            servo_controller: ServoController::new(),
            gpio_controller: GpioController::new(),
            current_pose: None,
            emergency_stop: false,
            poses: HashMap::new(),
        };

        // Add default poses
        controller.add_pose(BittlePose::standing());
        controller.add_pose(BittlePose::sitting());

        info!("Bittle controller initialized");
        controller
    }

    /// Initialize the system with hardware configuration
    pub fn initialize_hardware(&mut self) -> Result<(), BittleError> {
        // Initialize servo timer (you would specify the actual timer peripheral)
        // self.servo_controller.init_timer(timer_peripheral)?;
        
        info!("Hardware initialization completed");
        Ok(())
    }

    /// Add a servo to the system
    pub fn add_servo<T, C>(
        &mut self,
        config: ServoConfig,
        channel: impl esp_idf_hal::peripheral::Peripheral<P = C> + 'a,
        pin: impl esp_idf_hal::peripheral::Peripheral<P = T> + 'a,
    ) -> Result<(), BittleError>
    where
        T: esp_idf_hal::gpio::OutputPin,
        C: esp_idf_hal::ledc::LedcChannel,
    {
        self.servo_controller.add_servo(config, channel, pin)?;
        Ok(())
    }

    /// Add a GPIO output
    pub fn add_gpio_output<T>(
        &mut self,
        config: OutputConfig,
        pin: impl esp_idf_hal::peripheral::Peripheral<P = T> + 'a,
    ) -> Result<(), BittleError>
    where
        T: esp_idf_hal::gpio::OutputPin,
    {
        self.gpio_controller.add_output(config, pin)?;
        Ok(())
    }

    /// Add a GPIO input
    pub fn add_gpio_input<T>(
        &mut self,
        config: InputConfig,
        pin: impl esp_idf_hal::peripheral::Peripheral<P = T> + 'a,
    ) -> Result<(), BittleError>
    where
        T: esp_idf_hal::gpio::InputPin,
    {
        self.gpio_controller.add_input(config, pin)?;
        Ok(())
    }

    /// Set servo position
    pub fn set_servo_position(&mut self, servo_id: ServoId, position: ServoPosition) -> Result<(), BittleError> {
        if self.emergency_stop {
            warn!("Emergency stop active - servo commands ignored");
            return Ok(());
        }
        self.servo_controller.set_servo_position(servo_id, position)?;
        Ok(())
    }

    /// Set GPIO output
    pub fn set_gpio_output(&mut self, gpio_id: GpioId, state: bool) -> Result<(), BittleError> {
        if self.emergency_stop {
            warn!("Emergency stop active - GPIO output commands ignored");
            return Ok(());
        }
        self.gpio_controller.set_output(gpio_id, state)?;
        Ok(())
    }

    /// Read GPIO input
    pub fn read_gpio_input(&self, gpio_id: GpioId) -> Result<bool, BittleError> {
        Ok(self.gpio_controller.read_input(gpio_id)?)
    }

    /// Execute a pose
    pub fn execute_pose(&mut self, pose: &BittlePose) -> Result<(), BittleError> {
        if self.emergency_stop {
            warn!("Emergency stop active - pose execution ignored");
            return Ok(());
        }

        info!("Executing pose: {}", pose.name);
        
        for (&servo_id, &position) in &pose.positions {
            self.servo_controller.set_servo_position(servo_id, position)?;
        }
        
        self.current_pose = Some(pose.clone());
        info!("Pose '{}' executed successfully", pose.name);
        Ok(())
    }

    /// Execute a pose by name
    pub fn execute_pose_by_name(&mut self, pose_name: &str) -> Result<(), BittleError> {
        let pose = self.poses.get(pose_name)
            .ok_or_else(|| BittleError::ConfigurationError(format!("Pose '{}' not found", pose_name)))?
            .clone();
        
        self.execute_pose(&pose)
    }

    /// Add a pose to the library
    pub fn add_pose(&mut self, pose: BittlePose) {
        let name = pose.name.clone();
        self.poses.insert(name.clone(), pose);
        info!("Added pose: {}", name);
    }

    /// Get list of available poses
    pub fn get_pose_names(&self) -> Vec<String> {
        self.poses.keys().cloned().collect()
    }

    /// Get current pose
    pub fn get_current_pose(&self) -> Option<&BittlePose> {
        self.current_pose.as_ref()
    }

    /// Enable all servos
    pub fn enable_servos(&mut self) -> Result<(), BittleError> {
        if self.emergency_stop {
            warn!("Cannot enable servos - emergency stop is active");
            return Ok(());
        }
        self.servo_controller.enable_all_servos()?;
        Ok(())
    }

    /// Disable all servos
    pub fn disable_servos(&mut self) -> Result<(), BittleError> {
        self.servo_controller.disable_all_servos()?;
        Ok(())
    }

    /// Activate emergency stop
    pub fn emergency_stop(&mut self) {
        self.emergency_stop = true;
        self.servo_controller.emergency_stop();
        self.gpio_controller.emergency_shutdown();
        error!("EMERGENCY STOP ACTIVATED");
    }

    /// Release emergency stop
    pub fn release_emergency_stop(&mut self) -> Result<(), BittleError> {
        self.emergency_stop = false;
        info!("Emergency stop released");
        Ok(())
    }

    /// Check if emergency stop is active
    pub fn is_emergency_stop_active(&self) -> bool {
        self.emergency_stop
    }

    /// Get system status
    pub fn get_system_status(&self) -> SystemStatus {
        SystemStatus {
            servos_enabled: !self.emergency_stop,
            emergency_stop: self.emergency_stop,
            servo_count: self.servo_controller.servo_count(),
            gpio_output_count: self.gpio_controller.output_count(),
            gpio_input_count: self.gpio_controller.input_count(),
        }
    }

    /// Calibrate servo to center position
    pub fn calibrate_servo(&mut self, servo_id: ServoId) -> Result<(), BittleError> {
        info!("Calibrating servo {} to center position", servo_id);
        self.set_servo_position(servo_id, 90)?;
        Ok(())
    }

    /// Calibrate all servos to center position
    pub fn calibrate_all_servos(&mut self) -> Result<(), BittleError> {
        info!("Calibrating all servos to center position");
        let servo_ids = self.servo_controller.get_servo_ids();
        for servo_id in servo_ids {
            self.calibrate_servo(servo_id)?;
        }
        Ok(())
    }

    /// Perform system self-test
    pub fn self_test(&mut self) -> Result<(), BittleError> {
        info!("Starting system self-test");
        
        // Test servos
        let servo_ids = self.servo_controller.get_servo_ids();
        for servo_id in &servo_ids {
            info!("Testing servo {}", servo_id);
            self.set_servo_position(*servo_id, 90)?;
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
        
        // Test GPIO outputs
        let output_ids = self.gpio_controller.get_output_ids();
        for output_id in &output_ids {
            info!("Testing GPIO output {}", output_id);
            self.set_gpio_output(*output_id, true)?;
            std::thread::sleep(std::time::Duration::from_millis(200));
            self.set_gpio_output(*output_id, false)?;
        }
        
        info!("System self-test completed successfully");
        Ok(())
    }

    /// Move to standing pose gradually
    pub fn stand_up(&mut self, transition_time_ms: u64) -> Result<(), BittleError> {
        let standing_pose = self.poses.get("standing")
            .ok_or_else(|| BittleError::ConfigurationError("Standing pose not defined".to_string()))?
            .clone();
        
        info!("Standing up...");
        
        // For a smooth transition, you could implement gradual movement
        // This is a simplified version that just executes the pose
        self.execute_pose(&standing_pose)?;
        
        // In a real implementation, you might want to move each servo gradually
        std::thread::sleep(std::time::Duration::from_millis(transition_time_ms));
        
        info!("Standing complete");
        Ok(())
    }

    /// Move to sitting pose gradually
    pub fn sit_down(&mut self, transition_time_ms: u64) -> Result<(), BittleError> {
        let sitting_pose = self.poses.get("sitting")
            .ok_or_else(|| BittleError::ConfigurationError("Sitting pose not defined".to_string()))?
            .clone();
        
        info!("Sitting down...");
        self.execute_pose(&sitting_pose)?;
        std::thread::sleep(std::time::Duration::from_millis(transition_time_ms));
        info!("Sitting complete");
        Ok(())
    }
}

impl<'a> Default for BittleController<'a> {
    fn default() -> Self {
        Self::new()
    }
}
