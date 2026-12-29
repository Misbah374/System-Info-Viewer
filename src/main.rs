use sysinfo::{Disks, System};
use std::fs;
use std::{thread, time::Duration};

fn inspect_disks() {
    println!("===== Disk Scheduler Information =====");
    let entries = match fs::read_dir("/sys/block") {
        Ok(entries) => entries, Err(err) => {
            println!("Unable to read block devices: {}", err);
            return;
        }
    };
    for entry in entries {
        let entry = match entry {Ok(entry) => entry, Err(_) => continue,};
        let device_name = entry.file_name().to_string_lossy().to_string();
        let scheduler_path = entry.path().join("queue").join("scheduler");
        match fs::read_to_string(&scheduler_path){
            Ok(contents) => {
                let schedulers: Vec<&str> = contents.split_whitespace().collect();
                let active_scheduler = schedulers.iter().find(|s| s.starts_with('[') && s.ends_with(']')).map(|s| s.trim_matches(&['[',']'][..])).unwrap_or("Unknown");
                let available_schedulers: Vec<&str> = schedulers.iter().map(|s| s.trim_matches(&['[',']'][..])).collect();
                println!("Device: {}", device_name);
                println!("Active Scheduler: {}", active_scheduler);
                println!("Available Schedulers: {}", available_schedulers.join(", "));
                println!();
            }
            Err(_) => {
                println!("Device: {}", device_name);
                println!("Scheduler information unavailable");
            }
        }
    }
}

fn main() {
    let mut system = System::new_all();

    system.refresh_all();

    // First CPU measurement
    thread::sleep(Duration::from_secs(1));

    system.refresh_cpu_usage();

    println!("===== General information =====");
    println!("OS Name: {:?}", System::name());
    println!("Kernel: {:?}", System::kernel_version());
    println!("Hostname: {:?}", System::host_name());

    println!();

    println!("===== Memory =====");
    println!(
        "Total RAM: {} MB",
        system.total_memory() / 1024 / 1024
    );

    println!(
        "Used RAM: {} MB",
        system.used_memory() / 1024 / 1024
    );
    println!(
        "Available RAM: {} MB",
        system.available_memory() / 1024 / 1024
    );
    let percentageram = (system.used_memory() as f64 / system.total_memory() as f64) * 100.0;

    println!("RAM usage: {:.2}%", percentageram);

    println!();
    println!("Total Swap: {} MB", system.total_swap() / 1024 / 1024);
    println!("Used Swap: {} MB", system.used_swap() / 1024 / 1024);
    println!();

    println!("===== CPU count =====");
    println!("CPU Count: {}", system.cpus().len());

    println!("------------------------------");

    for (index, cpu) in system.cpus().iter().enumerate() {
        println!(
            "CPU {} Usage: {:.2}%",
            index,
            cpu.cpu_usage()
        );
    }
    println!();
    
    println!("===== Disk Information =====");
    let disks = Disks::new_with_refreshed_list();
    for disk in disks.list() {
        println!("Disk: {:?}", disk.name());
        println!("Mount point: {:?}", disk.mount_point());
        println!("File System: {:?}", disk.file_system());
        println!("Total Space: {} MB", disk.total_space() / 1024 / 1024);
        println!("Available Space: {} MB", disk.available_space() / 1024 / 1024);
        println!();
    }
    println!();
    inspect_disks();
}
