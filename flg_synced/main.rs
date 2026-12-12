use ash::{vk, Entry};
use std::ffi::CStr;

fn main() {
    println!("======================================");
    println!("FLG FORGE — VULKAN DEVICE PROBE");
    println!("======================================");

    println!("Runtime: {}", flg_runtime::identity());

    let entry = match unsafe { Entry::load() } {
        Ok(v) => v,
        Err(e) => {
            eprintln!("Vulkan loader unavailable: {e}");
            std::process::exit(2);
        }
    };

    let app_name = c"FLG Forge Device Probe";

    let app_info = vk::ApplicationInfo::default()
        .application_name(app_name)
        .application_version(1)
        .engine_name(c"FLG Native Runtime")
        .engine_version(1)
        .api_version(vk::API_VERSION_1_0);

    let create_info = vk::InstanceCreateInfo::default()
        .application_info(&app_info);

    let instance = match unsafe { entry.create_instance(&create_info, None) } {
        Ok(v) => v,
        Err(e) => {
            eprintln!("Vulkan instance creation failed: {e}");
            std::process::exit(3);
        }
    };

    let devices = match unsafe { instance.enumerate_physical_devices() } {
        Ok(v) => v,
        Err(e) => {
            eprintln!("Physical-device enumeration failed: {e}");
            unsafe { instance.destroy_instance(None) };
            std::process::exit(4);
        }
    };

    println!("Physical devices found: {}", devices.len());

    for (index, device) in devices.iter().enumerate() {
        let props = unsafe { instance.get_physical_device_properties(*device) };
        let name = unsafe { CStr::from_ptr(props.device_name.as_ptr()) };

        println!();
        println!("DEVICE {index}");
        println!("Name: {}", name.to_string_lossy());
        println!("Vendor ID: {:#x}", props.vendor_id);
        println!("Device ID: {:#x}", props.device_id);
        println!("API version: {}", vk::api_version_major(props.api_version));
        println!("Driver version: {}", props.driver_version);

        let queues = unsafe {
            instance.get_physical_device_queue_family_properties(*device)
        };

        for (i, queue) in queues.iter().enumerate() {
            println!(
                "Queue {i}: graphics={} compute={} transfer={} count={}",
                queue.queue_flags.contains(vk::QueueFlags::GRAPHICS),
                queue.queue_flags.contains(vk::QueueFlags::COMPUTE),
                queue.queue_flags.contains(vk::QueueFlags::TRANSFER),
                queue.queue_count
            );
        }

        let memory = unsafe {
            instance.get_physical_device_memory_properties(*device)
        };

        let mut total_local: u64 = 0;
        for heap in memory.memory_heaps.iter().take(memory.memory_heap_count as usize) {
            if heap.flags.contains(vk::MemoryHeapFlags::DEVICE_LOCAL) {
                total_local += heap.size;
            }
        }

        println!(
            "Device-local heaps: {} MB",
            total_local / (1024 * 1024)
        );
    }

    unsafe { instance.destroy_instance(None) };

    if devices.is_empty() {
        eprintln!("No Vulkan physical device discovered.");
        std::process::exit(5);
    }

    println!();
    println!("VULKAN ENUMERATION COMPLETE");
    println!("This probe does not submit GPU workloads.");
}
