use ash::{vk, Entry};
use std::ffi::CStr;

fn classify(vendor: u32, name: &str) -> &'static str {
    let n = name.to_ascii_lowercase();

    if n.contains("llvmpipe")
        || n.contains("lavapipe")
        || n.contains("softpipe")
        || n.contains("swiftshader")
    {
        return "SOFTWARE";
    }

    if vendor == 0x5143 {
        return "QUALCOMM_HARDWARE_CANDIDATE";
    }

    if vendor == 0x1002 || vendor == 0x8086 || vendor == 0x10de {
        return "HARDWARE_CANDIDATE";
    }

    "UNKNOWN"
}

fn main() {
    println!("FLG_DEVICE_AUDIT_BEGIN");

    let entry = match unsafe { Entry::load() } {
        Ok(v) => v,
        Err(e) => {
            eprintln!("VULKAN_LOADER_ERROR={e}");
            std::process::exit(2);
        }
    };

    let app = vk::ApplicationInfo::default()
        .application_name(c"FLG Forge Device Audit")
        .application_version(1)
        .engine_name(c"FLG Forge")
        .engine_version(3)
        .api_version(vk::API_VERSION_1_0);

    let create = vk::InstanceCreateInfo::default()
        .application_info(&app);

    let instance = match unsafe { entry.create_instance(&create, None) } {
        Ok(v) => v,
        Err(e) => {
            eprintln!("VULKAN_INSTANCE_ERROR={e}");
            std::process::exit(3);
        }
    };

    let devices = match unsafe { instance.enumerate_physical_devices() } {
        Ok(v) => v,
        Err(e) => {
            eprintln!("DEVICE_ENUMERATION_ERROR={e}");
            unsafe { instance.destroy_instance(None) };
            std::process::exit(4);
        }
    };

    println!("DEVICE_COUNT={}", devices.len());

    let mut hardware = 0usize;
    let mut software = 0usize;

    for (index, physical) in devices.iter().enumerate() {
        let props = unsafe {
            instance.get_physical_device_properties(*physical)
        };

        let name = unsafe {
            CStr::from_ptr(props.device_name.as_ptr())
        }.to_string_lossy().into_owned();

        let class = classify(props.vendor_id, &name);

        if class == "SOFTWARE" {
            software += 1;
        } else if class.contains("HARDWARE") {
            hardware += 1;
        }

        println!("DEVICE_BEGIN={index}");
        println!("DEVICE_NAME={name}");
        println!("DEVICE_VENDOR_ID={:#x}", props.vendor_id);
        println!("DEVICE_ID={:#x}", props.device_id);
        println!("DEVICE_TYPE={:?}", props.device_type);
        println!("DEVICE_CLASS={class}");
        println!("API_VERSION={}", props.api_version);
        println!("DRIVER_VERSION={}", props.driver_version);

        let queues = unsafe {
            instance.get_physical_device_queue_family_properties(*physical)
        };

        for (qi, queue) in queues.iter().enumerate() {
            println!(
                "QUEUE={qi},graphics={},compute={},transfer={},count={}",
                queue.queue_flags.contains(vk::QueueFlags::GRAPHICS),
                queue.queue_flags.contains(vk::QueueFlags::COMPUTE),
                queue.queue_flags.contains(vk::QueueFlags::TRANSFER),
                queue.queue_count
            );
        }

        let memory = unsafe {
            instance.get_physical_device_memory_properties(*physical)
        };

        let mut local_bytes = 0u64;
        let mut total_bytes = 0u64;

        for heap in memory.memory_heaps.iter()
            .take(memory.memory_heap_count as usize)
        {
            total_bytes += heap.size;
            if heap.flags.contains(vk::MemoryHeapFlags::DEVICE_LOCAL) {
                local_bytes += heap.size;
            }
        }

        println!("DEVICE_LOCAL_MEMORY_MB={}", local_bytes / 1_048_576);
        println!("TOTAL_HEAP_MEMORY_MB={}", total_bytes / 1_048_576);

        let extensions = unsafe {
            instance.enumerate_device_extension_properties(*physical)
        }.unwrap_or_default();

        let swapchain = extensions.iter().any(|ext| {
            let ext_name = unsafe {
                CStr::from_ptr(ext.extension_name.as_ptr())
            };
            ext_name.to_bytes() == b"VK_KHR_swapchain"
        });

        println!("SWAPCHAIN_EXTENSION={swapchain}");
        println!("DEVICE_END={index}");
    }

    println!("HARDWARE_CANDIDATES={hardware}");
    println!("SOFTWARE_DEVICES={software}");

    if hardware > 0 {
        println!("SELECTION_STATUS=HARDWARE_CANDIDATE_FOUND");
    } else {
        println!("SELECTION_STATUS=NO_HARDWARE_CANDIDATE");
    }

    println!("GPU_DISPATCH_ENABLED=false");
    println!("GPU_WORKLOADS_SUBMITTED=false");
    println!("FLG_DEVICE_AUDIT_END");

    unsafe {
        instance.destroy_instance(None);
    }
}
