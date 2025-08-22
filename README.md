# Bittle X Rust Control Framework

A comprehensive Rust framework for controlling the Bittle X quadruped robot using ESP32 hardware.

## Features

- **Servo Control**: Full PWM-based servo control with calibration support
- **GPIO Management**: Digital input/output control for LEDs, sensors, and other peripherals
- **Pose System**: Define and execute complex robot poses
- **Safety Systems**: Emergency stop functionality and hardware protection
- **Configuration Management**: Easy hardware configuration and calibration
- **Extensible Architecture**: Modular design for easy customization

## Architecture

The framework is organized into several modules:

### Core Modules

- **`servo.rs`**: Servo control with PWM, calibration, and safety features
- **`gpio.rs`**: Digital I/O management for sensors and actuators
- **`bittle.rs`**: Main robot controller coordinating all subsystems
- **`config.rs`**: Hardware configuration and calibration data
- **`examples.rs`**: Usage examples and demonstration code

### Hardware Support

- **ESP32**: Primary microcontroller support
- **PWM Servos**: Standard hobby servos (SG90, MG996R, etc.)
- **Digital I/O**: LEDs, buttons, sensors, buzzers
- **Extensible**: Easy to add new hardware types

## Quick Start

### Basic Usage

```rust
use bittle::{BittleController, BittlePose};
use config::{BittleConfig, servo_ids, gpio_ids};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize the controller
    let mut bittle = BittleController::new();
    
    // Load configuration
    let config = BittleConfig::default();
    
    // Set up hardware (with actual peripherals)
    // bittle.add_servo(servo_config, channel, pin)?;
    // bittle.add_gpio_output(output_config, pin)?;
    
    // Execute a pose
    bittle.execute_pose_by_name("standing")?;
    
    // Control individual servos
    bittle.set_servo_position(servo_ids::HEAD, 45)?;
    
    // Control GPIO
    bittle.set_gpio_output(gpio_ids::STATUS_LED, true)?;
    
    Ok(())
}
```

### Creating Custom Poses

```rust
// Create a custom pose
let mut wave_pose = BittlePose::new("wave", "Waving gesture");
wave_pose.add_position(servo_ids::HEAD, 90);
wave_pose.add_position(servo_ids::FRONT_RIGHT_SHOULDER, 180);
wave_pose.add_position(servo_ids::FRONT_RIGHT_ARM, 45);

// Add to controller and execute
bittle.add_pose(wave_pose);
bittle.execute_pose_by_name("wave")?;
```

## Hardware Configuration

### Servo Mapping

The default configuration assumes the following servo layout:

| Servo ID | Body Part | Default Pin |
|----------|-----------|-------------|
| 0 | Head | 16 |
| 1 | Neck | 17 |
| 8 | Front Left Shoulder | 18 |
| 9 | Front Left Arm | 19 |
| 10 | Front Right Shoulder | 21 |
| 11 | Front Right Arm | 22 |
| 12 | Back Left Shoulder | 23 |
| 13 | Back Left Arm | 25 |
| 14 | Back Right Shoulder | 26 |
| 15 | Back Right Arm | 27 |

### GPIO Mapping

| GPIO ID | Function | Default Pin |
|---------|----------|-------------|
| 0 | Status LED | 2 |
| 1 | User LED 1 | 4 |
| 2 | User LED 2 | 5 |
| 10 | Touch Sensor | 32 |
| 11 | Distance Trigger | 33 |
| 12 | Distance Echo | 34 |
| 20 | Buzzer | 12 |
| 21 | Speaker | 13 |

## Calibration

The framework supports servo calibration to compensate for mechanical variations:

```rust
// Load calibration data
let mut config = BittleConfig::default();

// Set trim adjustments
config.set_servo_trim(servo_ids::HEAD, -2); // -2 degrees trim

// Calibrate to center position
bittle.calibrate_all_servos()?;
```

## Safety Features

### Emergency Stop

```rust
// Activate emergency stop (disables all servos and outputs)
bittle.emergency_stop();

// Release emergency stop
bittle.release_emergency_stop()?;
```

### System Monitoring

```rust
// Get system status
let status = bittle.get_system_status();
println!("Emergency Stop: {}", status.emergency_stop);
println!("Servo Count: {}", status.servo_count);
```

## Examples

The `examples.rs` module contains comprehensive demonstrations:

- **Basic Movements**: Standing, sitting, looking around
- **Custom Poses**: Creating and executing custom positions
- **Walking Gait**: Simple walking pattern implementation
- **LED Patterns**: Visual feedback and status indication
- **Sensor Input**: Reading and responding to sensor data
- **Emergency Procedures**: Safety system demonstrations
- **Calibration**: Servo calibration procedures
- **System Monitoring**: Status checking and diagnostics

## Building

```bash
# Build for ESP32
cargo build

# Flash to device
cargo run
```

## Configuration

### Custom Hardware Setup

To use with different hardware configurations:

1. Modify `config.rs` to match your pin assignments
2. Update servo IDs and GPIO mappings
3. Adjust calibration data as needed
4. Test with your specific hardware

### Dependencies

The framework requires:

- `esp-idf-hal`: ESP32 hardware abstraction layer
- `esp-idf-svc`: ESP-IDF services
- `log`: Logging support

## Troubleshooting

### Common Issues

1. **Servo not responding**
   - Check PWM pin assignment
   - Verify servo power supply
   - Check calibration settings

2. **GPIO not working**
   - Verify pin configuration
   - Check for pin conflicts
   - Ensure proper pull-up/pull-down settings

3. **Build errors**
   - Ensure ESP32 toolchain is installed
   - Check dependency versions
   - Verify target configuration

### Debug Logging

Enable debug logging for troubleshooting:

```rust
esp_idf_svc::log::EspLogger::initialize_default();
log::set_max_level(log::LevelFilter::Debug);
```

## Contributing

1. Fork the repository
2. Create a feature branch
3. Add tests for new functionality
4. Submit a pull request

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Acknowledgments

- Petoi Bittle X robot platform
- ESP-RS community for ESP32 Rust support
- Contributors and testers
