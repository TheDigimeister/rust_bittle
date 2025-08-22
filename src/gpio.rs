use esp_idf_hal::gpio::{Gpio, Input, Output, PinDriver, Pull, InputPin, OutputPin};
use esp_idf_hal::peripheral::Peripheral;
use esp_idf_svc::sys::EspError;
use log::{info, warn, error};
use std::collections::HashMap;

/// GPIO pin identifier
pub type GpioId = u8;

/// GPIO control errors
#[derive(Debug)]
pub enum GpioError {
    InvalidPin(u8),
    PinNotInitialized(u8),
    HardwareError(EspError),
    ConfigurationError(String),
}

impl From<EspError> for GpioError {
    fn from(err: EspError) -> Self {
        GpioError::HardwareError(err)
    }
}

/// GPIO pin configuration for outputs
#[derive(Debug, Clone)]
pub struct OutputConfig {
    pub id: GpioId,
    pub pin: u8,
    pub initial_state: bool,
    pub inverted: bool,
}

/// GPIO pin configuration for inputs
#[derive(Debug, Clone)]
pub struct InputConfig {
    pub id: GpioId,
    pub pin: u8,
    pub pull: Pull,
    pub inverted: bool,
}

/// Digital output pin wrapper
pub struct DigitalOutput<'a> {
    config: OutputConfig,
    driver: PinDriver<'a, impl OutputPin, Output>,
    current_state: bool,
}

impl<'a> DigitalOutput<'a> {
    /// Create a new digital output
    pub fn new<T>(
        config: OutputConfig,
        pin: impl Peripheral<P = T> + 'a,
    ) -> Result<Self, GpioError>
    where
        T: OutputPin,
    {
        let mut driver = PinDriver::output(pin)?;
        
        // Set initial state
        let initial_output = if config.inverted {
            !config.initial_state
        } else {
            config.initial_state
        };
        
        driver.set_level(initial_output.into())?;
        
        let output = Self {
            config: config.clone(),
            driver,
            current_state: config.initial_state,
        };
        
        info!("Digital output {} initialized on pin {} with initial state: {}", 
              config.id, config.pin, config.initial_state);
        
        Ok(output)
    }

    /// Set output state
    pub fn set_state(&mut self, state: bool) -> Result<(), GpioError> {
        let output_level = if self.config.inverted {
            !state
        } else {
            state
        };
        
        self.driver.set_level(output_level.into())?;
        self.current_state = state;
        
        info!("Digital output {} set to: {}", self.config.id, state);
        Ok(())
    }

    /// Get current state
    pub fn get_state(&self) -> bool {
        self.current_state
    }

    /// Turn on (set to true)
    pub fn turn_on(&mut self) -> Result<(), GpioError> {
        self.set_state(true)
    }

    /// Turn off (set to false)
    pub fn turn_off(&mut self) -> Result<(), GpioError> {
        self.set_state(false)
    }

    /// Toggle current state
    pub fn toggle(&mut self) -> Result<(), GpioError> {
        self.set_state(!self.current_state)
    }

    /// Get configuration
    pub fn get_config(&self) -> &OutputConfig {
        &self.config
    }
}

/// Digital input pin wrapper
pub struct DigitalInput<'a> {
    config: InputConfig,
    driver: PinDriver<'a, impl InputPin, Input>,
}

impl<'a> DigitalInput<'a> {
    /// Create a new digital input
    pub fn new<T>(
        config: InputConfig,
        pin: impl Peripheral<P = T> + 'a,
    ) -> Result<Self, GpioError>
    where
        T: InputPin,
    {
        let driver = PinDriver::input(pin)?;
        // Note: Pull configuration would need to be set during pin configuration
        
        let input = Self {
            config: config.clone(),
            driver,
        };
        
        info!("Digital input {} initialized on pin {}", config.id, config.pin);
        
        Ok(input)
    }

    /// Read current input state
    pub fn read(&self) -> Result<bool, GpioError> {
        let level = self.driver.is_high();
        let state = if self.config.inverted {
            !level
        } else {
            level
        };
        
        Ok(state)
    }

    /// Check if input is high
    pub fn is_high(&self) -> Result<bool, GpioError> {
        self.read()
    }

    /// Check if input is low
    pub fn is_low(&self) -> Result<bool, GpioError> {
        Ok(!self.read()?)
    }

    /// Get configuration
    pub fn get_config(&self) -> &InputConfig {
        &self.config
    }
}

/// GPIO controller for managing multiple digital I/O pins
pub struct GpioController<'a> {
    outputs: HashMap<GpioId, DigitalOutput<'a>>,
    inputs: HashMap<GpioId, DigitalInput<'a>>,
}

impl<'a> GpioController<'a> {
    /// Create a new GPIO controller
    pub fn new() -> Self {
        Self {
            outputs: HashMap::new(),
            inputs: HashMap::new(),
        }
    }

    /// Add a digital output pin
    pub fn add_output<T>(
        &mut self,
        config: OutputConfig,
        pin: impl Peripheral<P = T> + 'a,
    ) -> Result<(), GpioError>
    where
        T: OutputPin,
    {
        if self.outputs.contains_key(&config.id) {
            return Err(GpioError::ConfigurationError(
                format!("Output with ID {} already exists", config.id)
            ));
        }

        let output = DigitalOutput::new(config.clone(), pin)?;
        self.outputs.insert(config.id, output);
        
        info!("Added digital output {} on pin {}", config.id, config.pin);
        Ok(())
    }

    /// Add a digital input pin
    pub fn add_input<T>(
        &mut self,
        config: InputConfig,
        pin: impl Peripheral<P = T> + 'a,
    ) -> Result<(), GpioError>
    where
        T: InputPin,
    {
        if self.inputs.contains_key(&config.id) {
            return Err(GpioError::ConfigurationError(
                format!("Input with ID {} already exists", config.id)
            ));
        }

        let input = DigitalInput::new(config.clone(), pin)?;
        self.inputs.insert(config.id, input);
        
        info!("Added digital input {} on pin {}", config.id, config.pin);
        Ok(())
    }

    /// Set state of a digital output
    pub fn set_output(&mut self, gpio_id: GpioId, state: bool) -> Result<(), GpioError> {
        match self.outputs.get_mut(&gpio_id) {
            Some(output) => output.set_state(state),
            None => Err(GpioError::PinNotInitialized(gpio_id)),
        }
    }

    /// Get state of a digital output
    pub fn get_output_state(&self, gpio_id: GpioId) -> Result<bool, GpioError> {
        match self.outputs.get(&gpio_id) {
            Some(output) => Ok(output.get_state()),
            None => Err(GpioError::PinNotInitialized(gpio_id)),
        }
    }

    /// Read state of a digital input
    pub fn read_input(&self, gpio_id: GpioId) -> Result<bool, GpioError> {
        match self.inputs.get(&gpio_id) {
            Some(input) => input.read(),
            None => Err(GpioError::PinNotInitialized(gpio_id)),
        }
    }

    /// Turn on a digital output
    pub fn turn_on(&mut self, gpio_id: GpioId) -> Result<(), GpioError> {
        self.set_output(gpio_id, true)
    }

    /// Turn off a digital output
    pub fn turn_off(&mut self, gpio_id: GpioId) -> Result<(), GpioError> {
        self.set_output(gpio_id, false)
    }

    /// Toggle a digital output
    pub fn toggle_output(&mut self, gpio_id: GpioId) -> Result<(), GpioError> {
        match self.outputs.get_mut(&gpio_id) {
            Some(output) => output.toggle(),
            None => Err(GpioError::PinNotInitialized(gpio_id)),
        }
    }

    /// Set multiple outputs simultaneously
    pub fn set_multiple_outputs(&mut self, states: &[(GpioId, bool)]) -> Result<(), GpioError> {
        for &(gpio_id, state) in states {
            self.set_output(gpio_id, state)?;
        }
        Ok(())
    }

    /// Read multiple inputs simultaneously
    pub fn read_multiple_inputs(&self, gpio_ids: &[GpioId]) -> Result<Vec<(GpioId, bool)>, GpioError> {
        let mut results = Vec::new();
        for &gpio_id in gpio_ids {
            let state = self.read_input(gpio_id)?;
            results.push((gpio_id, state));
        }
        Ok(results)
    }

    /// Get all output IDs
    pub fn get_output_ids(&self) -> Vec<GpioId> {
        self.outputs.keys().cloned().collect()
    }

    /// Get all input IDs
    pub fn get_input_ids(&self) -> Vec<GpioId> {
        self.inputs.keys().cloned().collect()
    }

    /// Get number of outputs
    pub fn output_count(&self) -> usize {
        self.outputs.len()
    }

    /// Get number of inputs
    pub fn input_count(&self) -> usize {
        self.inputs.len()
    }

    /// Emergency shutdown - turn off all outputs
    pub fn emergency_shutdown(&mut self) {
        for (id, output) in &mut self.outputs {
            if let Err(e) = output.turn_off() {
                error!("Failed to turn off output {} during emergency shutdown: {:?}", id, e);
            }
        }
        warn!("Emergency shutdown - all outputs turned off");
    }
}

impl<'a> Default for GpioController<'a> {
    fn default() -> Self {
        Self::new()
    }
}
