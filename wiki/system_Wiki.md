# SigmaOS-system Component Wiki

## Overview
SigmaOS-system is the base system orchestration, process supervision, and resource management component of the SigmaOS sovereign operating system. This component provides the critical link between the SigmaOS-sigma-kernel and the higher-level component architecture, managing system-wide resources, process supervision, and coordinating with the kernel for hardware abstraction and service provisioning.

## Principles
- **Single Responsibility**: System orchestration and process supervision — a single well-defined purpose of managing SigmaOS processes, resources, and their lifecycle across the component fleet
- **Abstraction**: Clear abstraction over the component's APIs and functionality, hiding kernel interaction details from upper-layer components and providing a uniform API for process and resource management
- **Fail-Fast on Initialization Errors**: Fail-fast principle for initialization errors — the system component panics immediately rather than continuing in an inconsistent state, following Linux kernel philosophy and Omarchy sovereign design
- **Deterministic Setup**: Deterministic initialization and configuration — the system startup process is reproducible and predictable, reflecting Arch Linux's KISS principle and SigmaOS's goal-based architecture
- **Clear Abstraction Over APIs**: Well-defined, clear system management APIs that are stable and versioned, enabling component compatibility across SigmaOS releases
- **Composition over Inheritance for Extensions**: Use composition patterns for system extensions and plugins rather than class inheritance, following SigmaOS modular architecture principles

## Architecture
SigmaOS-system follows a system-supervision architecture structured as follows:

### Core Subsystems
- **Process Supervisor**: Monitors and manages SigmaOS processes, ensuring they run within expected parameters and restarting failed processes, inspired by Linux init system philosophy and Omarchy sovereign supervision
- **Resource Manager**: Allocates and tracks system resources (memory, CPU time, file descriptors) across all SigmaOS components, drawing from Linux cgroup philosophy and Arch Linux resource management
- **Service Coordinator**: Coordinates startup and shutdown of system services in proper dependency order, following Linux systemd dependency-injection philosophy
- **Configuration Manager**: Manages system configuration, providing default values and override mechanisms for all SigmaOS subsystems
- **Kernel Interface**: Communicates with SigmaOS-sigma-kernel through system calls and shared memory, providing process management, memory allocation, and interrupt services

### Boot Process
1. Kernel initializes and becomes ready for system calls
2. SigmaOS-system initializes process supervisor and resource manager
3. System services register with the service coordinator
4. Configuration loaded and applied
5. System enters operational state, accepting component requests

### Service Lifecycle
- **Start**: Service registration → Dependency resolution → Startup execution → Health check → Registered as active
- **Stop**: Graceful shutdown request → Dependency notification → Cleanup execution → Resource release → Registered as inactive
- **Restart**: Stop → Cleanup → Start → Health check → Re-registered
- **Failure**: Supervisor detects issue → Restart attempt (configurable max attempts) → Fallback to safe mode if persistent

### Resource Tracking
- Process ID (PID) management and allocation
- Memory footprint tracking per process
- CPU time accounting (tick-based)
- File descriptor per-process tracking
- Service dependency graph management

## API
SigmaOS-system provides the following public APIs for component interaction:

### Process Management
- `sigmaos_system_process_start(name, priority)` - Start a new system process
- `sigmaos_system_process_stop(pid)` - Stop a running process
- `sigmaos_system_process_restart(pid)` - Restart a process
- `sigmaos_system_process_status(pid)` - Get process status and resource usage

### Resource Management
- `sigmaos_system_resource_alloc(type, amount)` - Request system resource allocation
- `sigmaos_system_resource_free(handle)` - Release allocated resource
- `sigmaos_system_resource_status(handle)` - Get resource allocation status

### Service Management
- `sigmaos_system_service_register(name, dependencies)` - Register a system service
- `sigmaos_system_service_unregister(name)` - Unregister a system service
- `sigmaos_system_service_start(name)` - Start a system service
- `sigmaos_system_service_stop(name)` - Stop a system service
- `sigmaos_system_service_status(name)` - Get service status

### System Information
- `sigmaos_system_info_get()` - Get overall system state and statistics
- `sigmaos_system_cpu_info_get()` - Get CPU information and usage
- `sigmaos_system_memory_info_get()` - Get memory usage statistics

### Kernel Interaction
- `sigmaos_system_kernel_call(syscall, args...)` - Make kernel syscall through system layer
- `sigmaos_system_memory_alloc(size)` - Request kernel memory allocation
- `sigmaos_system_interrupt_register(handler)` - Register interrupt handler

## Test Structure (Arrange-Act-ASSERT)
All system component tests follow the AAA (Arrange-Act-ASSERT) pattern:

1. **Arrange**: Set up test environment with specific system configuration
   - Initialize system supervisor
   - Configure process priorities and resource limits
   - Set up service dependencies
   - Prepare test process states and resource allocations

2. **Act**: Execute the code under test
   - Process start/stop/restart operations
   - Service registration and management
   - Resource allocation and deallocation
   - System information queries

3. **Assert**: Verify the expected system results
   - Return values match expected values
   - Process states transition correctly
   - Resource accounting is accurate
   - Service dependencies are respected
   - No resource leaks or deadlocks

### Example Test: Process Start
```
Arrange: Initialize system supervisor with no running processes
Act: Call sigmaos_system_process_start("test_service", PRIORITY_NORMAL)
Assert: Returns valid PID, process state becomes RUNNING, resource limits applied
```

### Example Test: Service Lifecycle
```
Arrange: Register test service with dependency on resource manager
Act: Start service, verify it's running, stop service, verify it's stopped
Assert: Service transitions through STARTED -> RUNNING -> STOPPED states,
        resources released, no orphan processes
```

## Development
- Follow best practices with clear abstraction boundaries between system supervision and kernel interaction
- System initialization is best-effort; gracefully degrades on unsupported configurations
- Comprehensive error types for all system failure scenarios (ENOENT, EACCES, EINVAL, ENOMEM, EBUSY)
- Unit tests provided for system management and configuration
- Integration tests for full SigmaOS system with actual system-supervision integration
- Follow SigmaOS coding standards: single responsibility, defensive programming, fail-fast
- All system subsystems must pass `make hub-test` and `cargo test` before merging
- Maintain backward compatibility for system APIs across releases
- Document all system APIs with function signatures, return values, and error codes

## TODO
- Implement full process scheduler integration with kernel scheduler
- Add cgroup-like resource tracking and limiting for all processes
- Implement systemd-like service dependency graph with automatic ordering
- Add system health monitoring with automatic recovery actions
- Write comprehensive system API documentation in docs/system/
- Add system failover and high-availability features
- Implement system backup and restore functionality
- Add system performance profiling and metrics collection
- Write system licensing and compliance documentation
- Implement remote system management API
- Add system configuration versioning and migration tools
- Write system disaster recovery procedures